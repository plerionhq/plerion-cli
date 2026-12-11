pub mod access_grants;
pub mod alerts;
pub mod asset_groups;
pub mod assets;
pub mod audit_logs;
pub mod aws;
pub mod compliance;
pub mod configure;
pub mod custom_checks;
pub mod custom_reports;
pub mod findings;
pub mod iac;
pub mod integrations;
pub mod metrics;
pub mod profiles;
pub mod risks;
pub mod tenant;
pub mod triage;
pub mod vulnerabilities;
pub mod well_architected;
pub mod workload_scans;

use clap::{Parser, Subcommand};
use crate::api::models::assets::ScanMeta;
use crate::output::OutputFormat;

#[derive(Parser, Debug)]
#[command(
    name = "plerion",
    version,
    about = "Plerion CLI — manage cloud security findings, assets, risks and more",
    long_about = None
)]
pub struct Cli {
    /// AWS CLI-style profile name from ~/.plerion/credentials
    #[arg(long, global = true, env = "PLERION_PROFILE")]
    pub profile: Option<String>,

    /// Override the API region (au, sg1, in1, us1, kr1)
    #[arg(long, global = true, env = "PLERION_REGION")]
    pub region: Option<String>,

    /// Override the API key
    #[arg(long, global = true, env = "PLERION_API_KEY", hide_env_values = true)]
    pub api_key: Option<String>,

    /// Override the API base URL (e.g. https://au.develop2.plerionaut.com)
    #[arg(long, global = true, env = "PLERION_ENDPOINT_URL")]
    pub endpoint_url: Option<String>,

    /// Output format: table (default), json, yaml, text
    #[arg(long, global = true, value_parser = parse_output_format)]
    pub output: Option<OutputFormat>,

    /// JMESPath query to filter/transform output
    #[arg(long, global = true)]
    pub query: Option<String>,

    /// Disable color output
    #[arg(long, global = true)]
    pub no_color: bool,

    #[command(subcommand)]
    pub command: Commands,
}

fn parse_output_format(s: &str) -> Result<OutputFormat, String> {
    s.parse()
}

/// Parses a comma-separated list of integration categories (cloud, code).
pub fn parse_integration_categories(input: &str) -> Result<String, String> {
    let mut categories: Vec<String> = Vec::new();
    for part in input.split(',') {
        let category = part.trim().to_lowercase();
        if category != "cloud" && category != "code" {
            return Err(format!("'{}' is not an integration category; use cloud, code or cloud,code", part.trim()));
        }
        if !categories.contains(&category) {
            categories.push(category);
        }
    }
    Ok(categories.join(","))
}

/// Whether an `--all` loop has reached the last cursor page. Most list
/// endpoints send hasNextPage only on the first page, so a missing flag
/// falls back to the cursor and an empty page.
pub fn is_last_cursor_page(has_next_page: Option<bool>, cursor: Option<&str>, page_len: usize) -> bool {
    has_next_page == Some(false) || cursor.is_none() || page_len == 0
}

/// Whether an `--all` loop has reached the last page of a list the API
/// filters after it reads a page, such as audit logs and asset groups.
/// Such a page can be empty while more remains, so only a missing cursor,
/// or the same cursor sent back, ends the loop.
pub fn is_last_filtered_page(has_next_page: Option<bool>, cursor: Option<&str>, sent_cursor: Option<&str>) -> bool {
    has_next_page == Some(false) || cursor.is_none() || cursor == sent_cursor
}

/// One call to a list in scan mode: the rows it returned and its `meta.scan`.
pub struct ScanPage<T> {
    pub rows: Vec<T>,
    pub scan: Option<ScanMeta>,
}

/// Follows a scan-mode list's cursor until `want` matches are found, or until
/// the scan is done when `all` is set. A short or empty page only means keep
/// reading. `fetch` makes one call with the given perPage and cursor.
pub async fn scan_list<T, F, Fut>(want: u32, all: bool, mut fetch: F) -> anyhow::Result<Vec<T>>
where
    F: FnMut(u32, Option<String>) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<ScanPage<T>>>,
{
    let mut items = Vec::new();
    let mut cursor = None;
    loop {
        let remaining = if all { 1000 } else { want.saturating_sub(items.len() as u32) };
        let page = fetch(remaining.clamp(1, 1000), cursor.take()).await?;
        items.extend(page.rows);
        let next = page.scan.and_then(|s| if s.done { None } else { s.cursor });
        match next {
            Some(next) if all || (items.len() as u32) < want => cursor = Some(next),
            _ => break,
        }
    }
    Ok(items)
}

/// Normalize provider names so that common case variants are accepted.
/// The API requires exact casing: `AWS`, `Azure`, `GCP`, `CASM`, `Kubernetes`.
/// This allows users to type `azure`, `AZURE`, `gcp`, `kubernetes`, etc.
pub fn normalize_providers(input: Option<String>) -> Option<String> {
    input.map(|s| {
        s.split(',')
            .map(|p| match p.trim().to_lowercase().as_str() {
                "aws" => "AWS",
                "azure" => "Azure",
                "gcp" => "GCP",
                "casm" => "CASM",
                "kubernetes" => "Kubernetes",
                _ => return p.trim().to_string(),
            }
            .to_string())
            .collect::<Vec<_>>()
            .join(",")
    })
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Configure Plerion CLI credentials and settings
    Configure(configure::ConfigureArgs),
    /// Tenant operations
    Tenant(tenant::TenantArgs),
    /// List and filter security findings
    Findings(Box<findings::FindingsArgs>),
    /// Asset inventory operations
    Assets(assets::AssetsArgs),
    /// Asset group management
    AssetGroups(asset_groups::AssetGroupsArgs),
    /// Resource access grant inventory and review
    AccessGrants(access_grants::AccessGrantsArgs),
    /// Custom (rego) check management and dry runs
    CustomChecks(custom_checks::CustomChecksArgs),
    /// Custom dashboards
    CustomReports(custom_reports::CustomReportsArgs),
    /// Alert management
    Alerts(alerts::AlertsArgs),
    /// Audit log operations
    AuditLogs(audit_logs::AuditLogsArgs),
    /// Integration management
    Integrations(integrations::IntegrationsArgs),
    /// Detection profiles and their detection exemptions
    Profiles(profiles::ProfilesArgs),
    /// Risk management
    Risks(risks::RisksArgs),
    /// On-demand workload scans
    WorkloadScans(workload_scans::WorkloadScansArgs),
    /// Dashboard metric time series
    Metrics(metrics::MetricsArgs),
    /// Triage decisions on findings and vulnerabilities
    Triage(triage::TriageArgs),
    /// Vulnerability management
    Vulnerabilities(vulnerabilities::VulnerabilitiesArgs),
    /// Compliance framework operations
    ComplianceFrameworks(compliance::ComplianceArgs),
    /// Well-Architected Framework operations
    WellArchitectedFrameworks(well_architected::WellArchitectedArgs),
    /// Infrastructure as Code scanning
    Iac(iac::IacArgs),
    /// AWS integration helpers
    Aws(aws::AwsArgs),
}
