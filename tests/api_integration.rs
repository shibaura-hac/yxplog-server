use std::path::PathBuf;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tempfile::TempDir;
use tower::ServiceExt;
use yxplog_server::{build_app, AppConfig};

fn test_app() -> (axum::Router, TempDir) {
    let dir = TempDir::new().expect("temp dir");
    let config = AppConfig {
        db_path: dir.path().join("db.json"),
        contests_dir: dir.path().join("contests_data"),
        templates_path: PathBuf::from("./settings/templates.json"),
        dxcc_path: PathBuf::from("./settings/dxcc.json"),
    };
    let app = build_app(config).expect("build app");
    (app, dir)
}

async fn send_json(app: &axum::Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("host", "localhost:8080")
        .header("user-agent", "yxplog-test/1.0");
    let req_body = if let Some(b) = body {
        builder = builder.header("content-type", "application/json");
        Body::from(b.to_string())
    } else {
        Body::empty()
    };
    let res = app
        .clone()
        .oneshot(builder.body(req_body).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, val)
}

#[tokio::test]
async fn qso_crud_search_stats_export_and_status() {
    let (app, _dir) = test_app();

    // 1. Register two QSOs (also verify callsign uppercasing and explicit vs generated ID)
    let (status, r1) = send_json(
        &app,
        "POST",
        "/api/register",
        Some(json!({
            "id": 1_700_000_000_000i64,
            "band": "7",
            "mode": "CW",
            "call": "ja1yxp",
            "rrst": "599",
            "srst": "599",
            "memo": "10",
            "operator": "OP1"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r1["status"], true);
    assert_eq!(r1["qso"]["call"], "JA1YXP");
    assert_eq!(r1["qso"]["id"], 1_700_000_000_000i64);

    let (status, r2) = send_json(
        &app,
        "POST",
        "/api/register",
        Some(json!({
            "id": 1_700_003_600_000i64,
            "band": "14",
            "mode": "SSB",
            "call": "W1AW",
            "rrst": "59",
            "srst": "59",
            "memo": "ARRL"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r2["status"], true);

    // 2. Get latest logs with DXCC flags & session activity recording
    let (status, logs) = send_json(
        &app,
        "POST",
        "/api/get",
        Some(json!({
            "agent": "TestLogger/2.0",
            "operator": "JA1YXP"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let arr = logs.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["call"], "JA1YXP");
    assert_eq!(arr[0]["flag"], "🇯🇵");
    assert_eq!(arr[1]["call"], "W1AW");

    // 3. Get since first ID -> only second log returned
    let (status, since) = send_json(
        &app,
        "POST",
        "/api/get",
        Some(json!({ "id": 1_700_000_000_000i64 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(since.as_array().unwrap().len(), 1);
    assert_eq!(since[0]["call"], "W1AW");

    // 4. Edit first QSO
    let (status, edited) = send_json(
        &app,
        "POST",
        "/api/edit",
        Some(json!({
            "id": 1_700_000_000_000i64,
            "qso": {
                "band": "50",
                "mode": "FM",
                "call": "JA1YXP",
                "rrst": "59",
                "srst": "59",
                "memo": "edited"
            }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(edited["status"], true);
    assert_eq!(edited["qso"]["band"], "50");
    assert_eq!(edited["qso"]["id"], 1_700_000_000_000i64);

    // 5. Search by callsign and empty search
    let (status, found) = send_json(&app, "POST", "/api/search", Some(json!({ "call": "yxp" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found["status"], true);
    assert_eq!(found["logs"].as_array().unwrap().len(), 1);
    assert_eq!(found["logs"][0]["memo"], "edited");

    let (status, empty_search) = send_json(&app, "POST", "/api/search", Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty_search["status"], false);

    // 6. Export logs in JARL format
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/export?start=1699999000&end=1700001000")
                .header("host", "localhost:8080")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res
        .headers()
        .get("content-disposition")
        .unwrap()
        .to_str()
        .unwrap()
        .contains("logs_1699999000_1700001000.txt"));
    let exported = String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    assert!(exported.starts_with("DATE (JST) TIME   BAND MODE"));
    assert!(exported.contains("JA1YXP"));
    assert!(!exported.contains("W1AW"));

    // 7. Hourly QSO time stats
    let (status, stats) = send_json(&app, "GET", "/api/stats/qso_time", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stats.as_array().unwrap().len(), 2);

    // 8. Server status
    let (status, srv_status) = send_json(&app, "GET", "/api/status", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(srv_status["totalQSOs"], 2);
    assert_eq!(srv_status["uniqueCallsigns"], 2);
    assert!(srv_status["activeClients"].as_i64().unwrap() >= 1);

    // 9. Country lookup
    let (status, country) = send_json(&app, "GET", "/api/country?callsign=JA1YXP", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(country["status"], true);
    assert_eq!(country["code"], "JP");
    assert_eq!(country["flag"], "🇯🇵");

    let (status, unknown_country) = send_json(&app, "GET", "/api/country?callsign=000INVALID", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(unknown_country["status"], false);

    // 10. Client IP
    let (status, ip_resp) = send_json(&app, "GET", "/api/ip", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(ip_resp["ip"].is_string());
}

#[tokio::test]
async fn contests_templates_and_path_traversal_guard() {
    let (app, _dir) = test_app();

    // Templates
    let (status, templates) = send_json(&app, "GET", "/api/templates", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(templates[0]["id"], "allja");

    // Create contest
    let (status, created) = send_json(
        &app,
        "POST",
        "/api/contests",
        Some(json!({
            "name": "ALL JA 2026",
            "contest_type": "allja",
            "year": 2026,
            "start": 1_777_166_400i64,
            "end": 1_777_252_800i64
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id = created["id"].as_str().unwrap().to_string();

    // List contests
    let (status, list) = send_json(&app, "GET", "/api/contests", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["id"], id);

    // Path traversal blocked
    let (status, _) = send_json(&app, "DELETE", "/api/contests?id=..%2Fdb", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Delete valid contest
    let (status, _) = send_json(&app, "DELETE", &format!("/api/contests?id={id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Deleting again returns 404
    let (status, _) = send_json(&app, "DELETE", &format!("/api/contests?id={id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn import_csv_utf8_and_shift_jis() {
    let (app, _dir) = test_app();

    let csv_utf8 = "Date,Time,TimeZone,CallSign,RSTSent,NrSent,RSTRcvd,NrRcvd,Serial,Mode,Band,Power,Multi1,Multi2,NewMulti1,NewMulti2,Points,Operator,Memo\n\
                    2026/04/26,12:30,JST,ja1yxp,599,10M,599,11M,1,CW,7,M,,,,,,OP_A,TestMemo\n";

    let boundary = "----yxplogboundary";
    let multipart_body = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"file\"; filename=\"log.csv\"\r\n\
         Content-Type: text/csv\r\n\r\n\
         {csv_utf8}\r\n\
         --{boundary}--\r\n"
    );

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/import")
                .header("host", "localhost:8080")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(multipart_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: Value = serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(body["status"], true);
    assert_eq!(body["message"], "Successfully imported 1 QSOs");

    // Shift-JIS CSV import
    let (sjis_bytes, _, _) = encoding_rs::SHIFT_JIS.encode(
        "Date,Time,TimeZone,CallSign,RSTSent,NrSent,RSTRcvd,NrRcvd,Serial,Mode,Band,Power,Multi1,Multi2,NewMulti1,NewMulti2,Points,Operator,Memo\n\
         2026/04/26,13:00,JST,jh1nbb,59,10,59,12,2,SSB,21,M,,,,,,OP_B,日本語メモ\n",
    );
    let mut raw_body = Vec::new();
    raw_body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"sjis.csv\"\r\nContent-Type: text/csv\r\n\r\n"
        )
        .as_bytes(),
    );
    raw_body.extend_from_slice(&sjis_bytes);
    raw_body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/import")
                .header("host", "localhost:8080")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(raw_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let (status, search) = send_json(&app, "POST", "/api/search", Some(json!({ "call": "JH1NBB" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(search["logs"][0]["memo"], "日本語メモ");
}
