use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use axum::extract::Multipart;
use axum_extra::extract::CookieJar;
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
use headers::Host;
use http::Method;
use yxplog_openapi::apis::{contests, qso, system, ErrorHandler};
use yxplog_openapi::models;

use crate::dxcc::DxccDatabase;
use crate::status::{now_epoch_ms, StatusTracker};
use crate::store::{DeleteContestError, Store};
use crate::CLIENT_IP;

const FALLBACK_FLAG: &str = "🏳️";

pub struct ServerState {
    pub store: Store,
    pub dxcc: DxccDatabase,
    pub status: StatusTracker,
}

#[derive(Clone)]
pub struct ApiServer {
    pub state: Arc<ServerState>,
}

impl AsRef<ApiServer> for ApiServer {
    fn as_ref(&self) -> &ApiServer {
        self
    }
}

impl ErrorHandler<String> for ApiServer {}

fn input_to_qso(input: &models::QsoInput, fallback_id: i64, uppercase_call: bool) -> models::Qso {
    models::Qso {
        id: input.id.unwrap_or(fallback_id),
        band: input.band.clone(),
        mode: input.mode.clone(),
        call: if uppercase_call {
            input.call.to_uppercase()
        } else {
            input.call.clone()
        },
        rrst: input.rrst.clone(),
        srst: input.srst.clone(),
        memo: input.memo.clone(),
        operator: input.operator.clone(),
        pw: input.pw.clone(),
    }
}

#[async_trait]
impl qso::Qso<String> for ApiServer {
    async fn register_qso(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        body: &models::QsoInput,
    ) -> Result<qso::RegisterQsoResponse, String> {
        let entry = input_to_qso(body, now_epoch_ms(), true);
        self.state
            .store
            .register(entry.clone())
            .await
            .map_err(|e| e.to_string())?;

        Ok(qso::RegisterQsoResponse::Status200_QSORegistrationResult(
            models::RegisterQsoResponse {
                status: true,
                qso: Some(entry),
                message: None,
            },
        ))
    }

    async fn get_qsos(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        body: &Option<models::GetQsoRequest>,
    ) -> Result<qso::GetQsosResponse, String> {
        if let Some(req) = body
            && let (Some(agent), Some(operator)) = (&req.agent, &req.operator)
        {
            let agent_str = agent.trim();
            let operator_str = operator.trim();
            if !agent_str.is_empty() && agent_str != "unknown" {
                let prefix: String = agent_str.chars().take(50).collect();
                let session_id = format!("{operator_str}-{prefix}");
                self.state.status.record_activity(
                    session_id,
                    if operator_str.is_empty() {
                        "Anonymous".to_string()
                    } else {
                        operator_str.to_string()
                    },
                    agent_str.to_string(),
                    Some("/api/get".to_string()),
                );
            }
        }

        let since_id = body.as_ref().and_then(|b| b.id);
        let logs = self.state.store.get_since(since_id).await;
        let enriched = logs
            .into_iter()
            .map(|log| {
                let flag = self
                    .state
                    .dxcc
                    .lookup(&log.call)
                    .map(|e| e.flag.clone())
                    .unwrap_or_else(|| FALLBACK_FLAG.to_string());
                models::QsoWithFlag {
                    id: log.id,
                    band: log.band,
                    mode: log.mode,
                    call: log.call,
                    rrst: log.rrst,
                    srst: log.srst,
                    memo: log.memo,
                    operator: log.operator,
                    pw: log.pw,
                    flag,
                }
            })
            .collect();

        Ok(
            qso::GetQsosResponse::Status200_ListOfQSOsEnrichedWithDXCCCountryFlags(enriched),
        )
    }

    async fn edit_qso(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        body: &models::EditQsoRequest,
    ) -> Result<qso::EditQsoResponse, String> {
        let updated = input_to_qso(&body.qso, body.id, false);
        self.state
            .store
            .edit(body.id, updated.clone())
            .await
            .map_err(|e| e.to_string())?;

        Ok(qso::EditQsoResponse::Status200_QSOEditResult(
            models::EditQsoResponse {
                status: true,
                qso: Some(updated),
                msg: None,
            },
        ))
    }

    async fn search_qsos(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        body: &Option<models::SearchQsoRequest>,
    ) -> Result<qso::SearchQsosResponse, String> {
        let Some(call) = body.as_ref().and_then(|b| b.call.as_deref()) else {
            return Ok(qso::SearchQsosResponse::Status200_MatchingQSOs(
                models::SearchQsoResponse {
                    status: false,
                    logs: None,
                    msg: Some("error: no search query provided".to_string()),
                },
            ));
        };

        let logs = self.state.store.search_by_call(call).await;
        Ok(qso::SearchQsosResponse::Status200_MatchingQSOs(
            models::SearchQsoResponse {
                status: true,
                logs: Some(logs),
                msg: None,
            },
        ))
    }

    async fn import_csv(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        mut body: Multipart,
    ) -> Result<qso::ImportCsvResponse, String> {
        let mut file_bytes = None;
        while let Some(field) = body.next_field().await.map_err(|e| e.to_string())? {
            if field.name() == Some("file") {
                file_bytes = Some(field.bytes().await.map_err(|e| e.to_string())?);
                break;
            }
        }

        let Some(bytes) = file_bytes else {
            return Ok(qso::ImportCsvResponse::Status400_NoFileUploadedOrInvalidCSV(
                "No file uploaded".to_string(),
            ));
        };

        let decoded = match std::str::from_utf8(&bytes) {
            Ok(text) => text.to_string(),
            Err(_) => encoding_rs::SHIFT_JIS.decode(&bytes).0.into_owned(),
        };
        let cleaned = decoded.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());

        let mut reader = csv::ReaderBuilder::new()
            .has_headers(true)
            .flexible(true)
            .from_reader(cleaned.as_bytes());

        let mut qsos = Vec::new();
        for row in reader.records() {
            let Ok(rec) = row else { continue };
            let date = rec.get(0).unwrap_or("").trim();
            let time = rec.get(1).unwrap_or("").trim();
            let tz = rec.get(2).unwrap_or("").trim();
            let call = rec.get(3).unwrap_or("").trim();
            if date.is_empty() || time.is_empty() || call.is_empty() {
                continue;
            }

            let Some(timestamp) = parse_csv_timestamp(date, time, tz) else {
                continue;
            };

            let srst = rec.get(4).unwrap_or("").trim().to_string();
            let rrst = rec.get(6).unwrap_or("").trim().to_string();
            let nr_rcvd = rec.get(7).unwrap_or("").trim();
            let mode = rec.get(9).unwrap_or("").trim().to_string();
            let band = rec.get(10).unwrap_or("").trim().to_string();
            let operator = rec.get(17).unwrap_or("").trim();
            let memo = rec.get(18).unwrap_or("").trim();

            qsos.push(models::Qso {
                id: timestamp,
                call: call.to_uppercase(),
                band,
                mode,
                rrst,
                srst,
                memo: if !memo.is_empty() {
                    memo.to_string()
                } else {
                    nr_rcvd.to_string()
                },
                operator: Some(if operator.is_empty() {
                    "Imported".to_string()
                } else {
                    operator.to_string()
                }),
                pw: None,
            });
        }

        let imported = qsos.len();
        self.state
            .store
            .register_many(qsos)
            .await
            .map_err(|e| e.to_string())?;

        Ok(qso::ImportCsvResponse::Status200_CSVImportResult(
            models::ImportResponse {
                status: true,
                message: format!("Successfully imported {imported} QSOs"),
            },
        ))
    }

    async fn export_logs(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        query_params: &models::ExportLogsQueryParams,
    ) -> Result<qso::ExportLogsResponse, String> {
        let start = query_params.start;
        let end = query_params.end;
        if start <= 0 || end <= 0 {
            return Ok(qso::ExportLogsResponse::Status400_MissingOrInvalidStart(
                "Missing start or end parameters".to_string(),
            ));
        }

        let start_ms = start.saturating_mul(1000);
        let end_ms = end.saturating_mul(1000);
        let jst = FixedOffset::east_opt(9 * 3600).expect("valid JST offset");

        let mut output = String::from(
            "DATE (JST) TIME   BAND MODE  CALLSIGN      SENTNo      RCVDNo      Mlt    Pts\n",
        );

        for log in self.state.store.all_logs().await {
            if log.id < start_ms || log.id > end_ms {
                continue;
            }
            let dt = DateTime::<Utc>::from_timestamp_millis(log.id)
                .unwrap_or(DateTime::UNIX_EPOCH)
                .with_timezone(&jst);
            let date_str = dt.format("%Y-%m-%d");
            let time_str = dt.format("%H:%M");
            let sent_no = format!("{} {}", log.srst, log.memo).trim().to_string();
            let rcvd_no = format!("{} {}", log.rrst, log.memo).trim().to_string();

            output.push_str(&format!(
                "{date_str} {time_str}   {:<4} {:<5}  {:<13} {:<11} {:<11} {:<7} 1\n",
                log.band, log.mode, log.call, sent_no, rcvd_no, "10"
            ));
        }

        let filename = format!("logs_{start}_{end}.txt");
        Ok(qso::ExportLogsResponse::Status200_ExportedQSOLogInPlainText {
            body: output,
            content_disposition: Some(format!("attachment; filename=\"{filename}\"")),
        })
    }
}

#[async_trait]
impl contests::Contests<String> for ApiServer {
    async fn list_contests(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
    ) -> Result<contests::ListContestsResponse, String> {
        let contests = self
            .state
            .store
            .list_contests()
            .await
            .map_err(|e| e.to_string())?;
        Ok(contests::ListContestsResponse::Status200_ListOfContests(
            contests,
        ))
    }

    async fn create_contest(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        body: &models::CreateContestRequest,
    ) -> Result<contests::CreateContestResponse, String> {
        let contest = self
            .state
            .store
            .create_contest(body)
            .await
            .map_err(|e| e.to_string())?;
        Ok(contests::CreateContestResponse::Status200_CreatedContestWithGeneratedUUID(contest))
    }

    async fn delete_contest(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        query_params: &models::DeleteContestQueryParams,
    ) -> Result<contests::DeleteContestResponse, String> {
        match self.state.store.delete_contest(&query_params.id).await {
            Ok(()) => Ok(contests::DeleteContestResponse::Status204_ContestDeleted),
            Err(DeleteContestError::InvalidId) => {
                Ok(contests::DeleteContestResponse::Status400_MissingOrInvalidContestID(
                    "Invalid contest id".to_string(),
                ))
            }
            Err(DeleteContestError::NotFound) => {
                Ok(contests::DeleteContestResponse::Status404_ContestNotFound(
                    "Contest not found".to_string(),
                ))
            }
            Err(DeleteContestError::Io(e)) => Err(e.to_string()),
        }
    }

    async fn list_templates(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
    ) -> Result<contests::ListTemplatesResponse, String> {
        let templates = self.state.store.list_templates().await;
        Ok(contests::ListTemplatesResponse::Status200_ListOfContestTemplates(templates))
    }
}

#[async_trait]
impl system::System<String> for ApiServer {
    async fn lookup_country(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        query_params: &models::LookupCountryQueryParams,
    ) -> Result<system::LookupCountryResponse, String> {
        let callsign = query_params.callsign.trim();
        if callsign.is_empty() {
            return Ok(
                system::LookupCountryResponse::Status400_MissingCallsignParameter(
                    "Missing callsign parameter".to_string(),
                ),
            );
        }

        let resp = match self.state.dxcc.lookup(callsign) {
            Some(entity) => models::CountryResponse {
                status: true,
                name: Some(entity.name.clone()),
                code: Some(entity.country_code.clone()),
                flag: Some(entity.flag.clone()),
                message: None,
            },
            None => models::CountryResponse {
                status: false,
                name: None,
                code: None,
                flag: None,
                message: Some("Country not found".to_string()),
            },
        };

        Ok(system::LookupCountryResponse::Status200_DXCCLookupResult(resp))
    }

    async fn get_status(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
    ) -> Result<system::GetStatusResponse, String> {
        let logs = self.state.store.all_logs().await;
        let total_qsos = logs.len() as i64;
        let mut unique_calls = HashSet::new();
        let mut call_counts: HashMap<String, i64> = HashMap::new();
        let mut country_counts: HashMap<String, (i64, String)> = HashMap::new();

        for log in &logs {
            unique_calls.insert(log.call.as_str());
            *call_counts.entry(log.call.clone()).or_insert(0) += 1;

            let (name, flag) = match self.state.dxcc.lookup(&log.call) {
                Some(entity) => (entity.name.clone(), entity.flag.clone()),
                None => ("Unknown".to_string(), FALLBACK_FLAG.to_string()),
            };
            let entry = country_counts.entry(name).or_insert((0, flag));
            entry.0 += 1;
        }

        let mut top_callsigns: Vec<models::CallsignStat> = call_counts
            .into_iter()
            .map(|(call, count)| models::CallsignStat { call, count })
            .collect();
        top_callsigns.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.call.cmp(&b.call)));
        top_callsigns.truncate(5);

        let mut top_countries: Vec<models::CountryStat> = country_counts
            .into_iter()
            .map(|(name, (count, flag))| models::CountryStat { name, count, flag })
            .collect();
        top_countries.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
        top_countries.truncate(5);

        let active_sessions = self.state.status.active_sessions();
        let status = models::ServerStatus {
            uptime: self.state.status.uptime_secs(),
            active_clients: active_sessions.len() as i64,
            active_sessions,
            total_qsos,
            unique_callsigns: unique_calls.len() as i64,
            top_callsigns,
            top_countries,
        };

        Ok(system::GetStatusResponse::Status200_CurrentServerStatusAndStatistics(status))
    }

    async fn get_qso_time_stats(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
    ) -> Result<system::GetQsoTimeStatsResponse, String> {
        let mut hourly: BTreeMap<i64, i64> = BTreeMap::new();
        for log in self.state.store.all_logs().await {
            let secs = log.id.div_euclid(1000);
            let hour_bucket = secs - secs.rem_euclid(3600);
            *hourly.entry(hour_bucket).or_insert(0) += 1;
        }

        let points = hourly
            .into_iter()
            .map(|(time, value)| models::QsoTimePoint { time, value })
            .collect();

        Ok(
            system::GetQsoTimeStatsResponse::Status200_HourlyQSOCountsSortedByTimestampAscending(
                points,
            ),
        )
    }

    async fn get_client_ip(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
    ) -> Result<system::GetClientIpResponse, String> {
        let ip = CLIENT_IP
            .try_with(Clone::clone)
            .unwrap_or_else(|_| "unknown".to_string());
        Ok(system::GetClientIpResponse::Status200_ClientIPAddress(
            models::IpResponse { ip },
        ))
    }
}

fn parse_csv_timestamp(date: &str, time: &str, tz: &str) -> Option<i64> {
    let normalized = format!("{} {}", date.replace('/', "-"), time);
    let naive = NaiveDateTime::parse_from_str(&normalized, "%Y-%m-%d %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(&normalized, "%Y-%m-%d %H:%M"))
        .ok()?;

    let tz_upper = tz.to_uppercase();
    if tz_upper.contains("UTC") || tz_upper == "Z" || tz_upper == "+00:00" {
        Some(Utc.from_utc_datetime(&naive).timestamp_millis())
    } else {
        // CTESTWIN logs default to JST (+09:00) when timezone is JST or omitted.
        let jst = FixedOffset::east_opt(9 * 3600)?;
        jst.from_local_datetime(&naive)
            .single()
            .map(|dt| dt.timestamp_millis())
    }
}
