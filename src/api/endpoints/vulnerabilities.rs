use crate::api::client::PlerionClient;
use crate::api::models::vulnerabilities::{VulnerabilitiesResponse, ExemptionsResponse};
use crate::api::endpoints::path::segment;
use crate::error::PlerionError;

#[derive(Debug, Default, Clone)]
pub struct ListVulnerabilitiesParams {
    pub vulnerability_ids: Option<String>,
    pub asset_ids: Option<String>,
    pub providers: Option<String>,
    pub integration_ids: Option<String>,
    pub integration_categories: Option<String>,
    pub asset_group_ids: Option<String>,
    pub environment_ids: Option<String>,
    pub package_name: Option<String>,
    pub regions: Option<String>,
    pub has_kev: Option<bool>,
    pub epss_score_gte: Option<f64>,
    pub epss_score_lte: Option<f64>,
    pub has_epss_score: Option<bool>,
    pub is_exempted: Option<bool>,
    pub is_exploitable: Option<bool>,
    pub has_exploit: Option<bool>,
    pub has_vendor_fix: Option<bool>,
    pub severity_levels: Option<String>,
    pub first_observed_at_start: Option<String>,
    pub first_observed_at_end: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub execution_ids: Option<String>,
    pub target_name: Option<String>,
    pub target_type: Option<String>,
    pub target_class: Option<String>,
    pub scan: Option<bool>,
    pub cursor: Option<String>,
}

pub async fn list_vulnerabilities(
    client: &PlerionClient,
    params: &ListVulnerabilitiesParams,
) -> Result<VulnerabilitiesResponse, PlerionError> {
    let mut req = client.get("/v1/tenant/vulnerabilities");

    if let Some(v) = &params.vulnerability_ids { req = req.query(&[("vulnerabilityIds", v)]); }
    if let Some(v) = &params.asset_ids { req = req.query(&[("assetIds", v)]); }
    if let Some(v) = &params.providers { req = req.query(&[("providers", v)]); }
    if let Some(v) = &params.integration_ids { req = req.query(&[("integrationIds", v)]); }
    if let Some(v) = &params.integration_categories { req = req.query(&[("integrationCategories", v)]); }
    if let Some(v) = &params.asset_group_ids { req = req.query(&[("assetGroupIds", v)]); }
    if let Some(v) = &params.environment_ids { req = req.query(&[("environmentIds", v)]); }
    if let Some(v) = &params.package_name { req = req.query(&[("packageName", v)]); }
    if let Some(v) = &params.regions { req = req.query(&[("regions", v)]); }
    if let Some(v) = params.has_kev { req = req.query(&[("hasKev", v)]); }
    if let Some(v) = params.epss_score_gte { req = req.query(&[("epssScoreGte", v)]); }
    if let Some(v) = params.epss_score_lte { req = req.query(&[("epssScoreLte", v)]); }
    if let Some(v) = params.has_epss_score { req = req.query(&[("hasEpssScore", v)]); }
    if let Some(v) = params.is_exempted { req = req.query(&[("isExempted", v)]); }
    if let Some(v) = params.is_exploitable { req = req.query(&[("isExploitable", v)]); }
    if let Some(v) = params.has_exploit { req = req.query(&[("hasExploit", v)]); }
    if let Some(v) = params.has_vendor_fix { req = req.query(&[("hasVendorFix", v)]); }
    if let Some(v) = &params.severity_levels { req = req.query(&[("severityLevels", v)]); }
    if let Some(v) = &params.first_observed_at_start { req = req.query(&[("firstObservedAtStart", v)]); }
    if let Some(v) = &params.first_observed_at_end { req = req.query(&[("firstObservedAtEnd", v)]); }
    if let Some(v) = &params.sort_by { req = req.query(&[("sortBy", v)]); }
    if let Some(v) = &params.sort_order { req = req.query(&[("sortOrder", v)]); }
    if let Some(v) = params.page { req = req.query(&[("page", v)]); }
    if let Some(v) = params.per_page { req = req.query(&[("perPage", v)]); }
    if let Some(v) = &params.execution_ids { req = req.query(&[("executionIds", v)]); }
    if let Some(v) = &params.target_name { req = req.query(&[("targetName", v)]); }
    if let Some(v) = &params.target_type { req = req.query(&[("targetType", v)]); }
    if let Some(v) = &params.target_class { req = req.query(&[("targetClass", v)]); }
    if let Some(v) = params.scan { req = req.query(&[("scan", v)]); }
    if let Some(v) = &params.cursor { req = req.query(&[("cursor", v)]); }

    client.execute(req).await
}

fn exemptions_path(profile_id: &str) -> Result<String, PlerionError> {
    Ok(format!(
        "/v1/tenant/profiles/{}/vulnerability/exemptions",
        segment(profile_id, "profile ID")?
    ))
}

fn exemption_path(profile_id: &str, exemption_id: &str) -> Result<String, PlerionError> {
    Ok(format!(
        "{}/{}",
        exemptions_path(profile_id)?,
        segment(exemption_id, "exemption ID")?
    ))
}

pub async fn list_exemptions(
    client: &PlerionClient,
    profile_id: &str,
    limit: Option<u32>,
    cursor: Option<&str>,
) -> Result<ExemptionsResponse, PlerionError> {
    let mut req = client.get(&exemptions_path(profile_id)?);
    if let Some(v) = limit { req = req.query(&[("limit", v)]); }
    if let Some(v) = cursor { req = req.query(&[("cursor", v)]); }
    client.execute(req).await
}

pub async fn get_exemption(
    client: &PlerionClient,
    profile_id: &str,
    exemption_id: &str,
) -> Result<serde_json::Value, PlerionError> {
    client
        .execute(client.get(&exemption_path(profile_id, exemption_id)?))
        .await
}

pub async fn create_exemption(
    client: &PlerionClient,
    profile_id: &str,
    body: serde_json::Value,
) -> Result<serde_json::Value, PlerionError> {
    client
        .execute(
            client
                .post(&exemptions_path(profile_id)?)
                .json(&body),
        )
        .await
}

pub async fn update_exemption(
    client: &PlerionClient,
    profile_id: &str,
    exemption_id: &str,
    body: serde_json::Value,
) -> Result<serde_json::Value, PlerionError> {
    client
        .execute(
            client
                .patch(&exemption_path(profile_id, exemption_id)?)
                .json(&body),
        )
        .await
}

pub async fn delete_exemption(
    client: &PlerionClient,
    profile_id: &str,
    exemption_id: &str,
) -> Result<(), PlerionError> {
    let req = client.delete(&exemption_path(profile_id, exemption_id)?);
    let resp = req.send().await?;
    if resp.status().is_success() {
        Ok(())
    } else {
        let status = resp.status().as_u16();
        let message = resp.text().await.unwrap_or_default();
        Err(PlerionError::ApiError { status, message })
    }
}
