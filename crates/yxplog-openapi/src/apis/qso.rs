use async_trait::async_trait;
use axum::extract::*;
use axum_extra::extract::CookieJar;
use bytes::Bytes;
use headers::Host;
use http::Method;
use serde::{Deserialize, Serialize};

use crate::{models, types::*};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum EditQsoResponse {
    /// QSO edit result
    Status200_QSOEditResult
    (models::EditQsoResponse)
    ,
    /// Invalid edit payload
    Status400_InvalidEditPayload
    (models::EditQsoResponse)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum ExportLogsResponse {
    /// Exported QSO log in plain text
    Status200_ExportedQSOLogInPlainText
    {
        body: String,
        content_disposition:
        Option<
        String
        >
    }
    ,
    /// Missing or invalid start/end parameters
    Status400_MissingOrInvalidStart
    (String)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum GetQsosResponse {
    /// List of QSOs enriched with DXCC country flags
    Status200_ListOfQSOsEnrichedWithDXCCCountryFlags
    (Vec<models::QsoWithFlag>)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum ImportCsvResponse {
    /// CSV import result
    Status200_CSVImportResult
    (models::ImportResponse)
    ,
    /// No file uploaded or invalid CSV
    Status400_NoFileUploadedOrInvalidCSV
    (String)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum RegisterQsoResponse {
    /// QSO registration result
    Status200_QSORegistrationResult
    (models::RegisterQsoResponse)
    ,
    /// Invalid QSO payload
    Status400_InvalidQSOPayload
    (models::RegisterQsoResponse)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum SearchQsosResponse {
    /// Matching QSOs
    Status200_MatchingQSOs
    (models::SearchQsoResponse)
}




/// Qso
#[async_trait]
#[allow(clippy::ptr_arg)]
pub trait Qso<E: std::fmt::Debug + Send + Sync + 'static = ()>: super::ErrorHandler<E> {
    /// Edit an existing QSO entry by ID.
    ///
    /// EditQso - POST /api/edit
    async fn edit_qso(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
            body: &models::EditQsoRequest,
    ) -> Result<EditQsoResponse, E>;

    /// Export QSOs within an epoch-second range in JARL text format.
    ///
    /// ExportLogs - GET /api/export
    async fn export_logs(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
      query_params: &models::ExportLogsQueryParams,
    ) -> Result<ExportLogsResponse, E>;

    /// Retrieve recent QSOs or QSOs since a given ID.
    ///
    /// GetQsos - POST /api/get
    async fn get_qsos(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
            body: &Option<models::GetQsoRequest>,
    ) -> Result<GetQsosResponse, E>;

    /// Import QSOs from a CTESTWIN CSV file.
    ///
    /// ImportCsv - POST /api/import
    async fn import_csv(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
    body: Multipart,
    ) -> Result<ImportCsvResponse, E>;

    /// Register a new QSO entry.
    ///
    /// RegisterQso - POST /api/register
    async fn register_qso(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
            body: &models::QsoInput,
    ) -> Result<RegisterQsoResponse, E>;

    /// Search QSOs by callsign substring.
    ///
    /// SearchQsos - POST /api/search
    async fn search_qsos(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
            body: &Option<models::SearchQsoRequest>,
    ) -> Result<SearchQsosResponse, E>;
}
