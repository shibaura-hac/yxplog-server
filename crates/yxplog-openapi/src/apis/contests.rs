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
pub enum CreateContestResponse {
    /// Created contest with generated UUID
    Status200_CreatedContestWithGeneratedUUID
    (models::Contest)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum DeleteContestResponse {
    /// Contest deleted
    Status204_ContestDeleted
    ,
    /// Missing or invalid contest ID
    Status400_MissingOrInvalidContestID
    (String)
    ,
    /// Contest not found
    Status404_ContestNotFound
    (String)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum ListContestsResponse {
    /// List of contests
    Status200_ListOfContests
    (Vec<models::Contest>)
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum ListTemplatesResponse {
    /// List of contest templates
    Status200_ListOfContestTemplates
    (Vec<models::ContestTemplate>)
}




/// Contests
#[async_trait]
#[allow(clippy::ptr_arg)]
pub trait Contests<E: std::fmt::Debug + Send + Sync + 'static = ()>: super::ErrorHandler<E> {
    /// Create a new contest definition.
    ///
    /// CreateContest - POST /api/contests
    async fn create_contest(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
            body: &models::CreateContestRequest,
    ) -> Result<CreateContestResponse, E>;

    /// Delete a contest by ID.
    ///
    /// DeleteContest - DELETE /api/contests
    async fn delete_contest(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
      query_params: &models::DeleteContestQueryParams,
    ) -> Result<DeleteContestResponse, E>;

    /// List all defined contests.
    ///
    /// ListContests - GET /api/contests
    async fn list_contests(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
    ) -> Result<ListContestsResponse, E>;

    /// List available contest templates.
    ///
    /// ListTemplates - GET /api/templates
    async fn list_templates(
    &self,
    
    method: &Method,
    host: &Host,
    cookies: &CookieJar,
    ) -> Result<ListTemplatesResponse, E>;
}
