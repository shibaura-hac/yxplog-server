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
pub enum GetClientIpResponse {
    /// Client IP address
    Status200_ClientIPAddress
    (models::IpResponse)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum GetQsoTimeStatsResponse {
    /// Hourly QSO counts sorted by timestamp ascending
    Status200_HourlyQSOCountsSortedByTimestampAscending
    (Vec<models::QsoTimePoint>)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum GetStatusResponse {
    /// Current server status and statistics
    Status200_CurrentServerStatusAndStatistics
    (models::ServerStatus)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum LookupCountryResponse {
    /// DXCC lookup result
    Status200_DXCCLookupResult
    (models::CountryResponse)
    ,
    /// Missing callsign parameter
    Status400_MissingCallsignParameter
    (String)
}




/// System
#[async_trait]
#[allow(clippy::ptr_arg)]
pub trait System<E: std::fmt::Debug + Send + Sync + 'static = ()>: super::ErrorHandler<E> {
    /// Get the requesting client's IP address.
    ///
    /// GetClientIp - GET /api/ip
    async fn get_client_ip(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
    ) -> Result<GetClientIpResponse, E>;

    /// Get hourly QSO counts over time.
    ///
    /// GetQsoTimeStats - GET /api/stats/qso_time
    async fn get_qso_time_stats(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
    ) -> Result<GetQsoTimeStatsResponse, E>;

    /// Get server uptime, active sessions, and QSO statistics.
    ///
    /// GetStatus - GET /api/status
    async fn get_status(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
    ) -> Result<GetStatusResponse, E>;

    /// Look up DXCC country information for a callsign.
    ///
    /// LookupCountry - GET /api/country
    async fn lookup_country(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
      query_params: &models::LookupCountryQueryParams,
    ) -> Result<LookupCountryResponse, E>;
}
