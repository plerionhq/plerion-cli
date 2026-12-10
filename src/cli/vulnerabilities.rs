use clap::{Args, Subcommand};
use crate::api::{client::PlerionClient, endpoints::vulnerabilities::*};

use crate::config::Config;
use crate::output;

#[derive(Args, Debug)]
pub struct VulnerabilitiesArgs {
    #[command(subcommand)]
    pub command: VulnerabilitiesCommands,
}

#[derive(Subcommand, Debug)]
pub enum VulnerabilitiesCommands {
    /// List vulnerabilities
    List(Box<ListVulnArgs>),
    /// Manage vulnerability exemptions
    Exemptions(ExemptionsArgs),
}

#[derive(Args, Debug)]
pub struct ListVulnArgs {
    #[arg(long)] pub severity: Option<String>,
    #[arg(long)] pub provider: Option<String>,
    #[arg(long)] pub has_kev: bool,
    /// Only vulnerabilities whose EPSS score is at least this probability, from 0 to 1
    /// (0.5 = 50% chance of exploitation in the next 30 days). Any bound, including 0 or 1, leaves out vulnerabilities with no score; use --has-epss-score false for unscored only.
    #[arg(long, value_parser = parse_epss_score, value_name = "0-1")]
    pub epss_score_gte: Option<f64>,
    /// Only vulnerabilities whose EPSS score is at most this probability, from 0 to 1
    /// (0.01 = 1% chance of exploitation in the next 30 days). Any bound, including 0 or 1, leaves out vulnerabilities with no score; use --has-epss-score false for unscored only.
    #[arg(long, value_parser = parse_epss_score, value_name = "0-1")]
    pub epss_score_lte: Option<f64>,
    /// Filter on whether the vulnerability has an EPSS score (true or false)
    #[arg(long)]
    pub has_epss_score: Option<bool>,
    #[arg(long)] pub has_exploit: bool,
    #[arg(long)] pub has_vendor_fix: bool,
    #[arg(long)] pub integration_id: Option<String>,
    /// Filter by integration category: cloud, code or cloud,code
    #[arg(long, value_parser = super::parse_integration_categories)]
    pub integration_category: Option<String>,
    #[arg(long)] pub asset_id: Option<String>,
    /// Filter by cloud regions, e.g. us-east-1 (comma-separated)
    #[arg(long)] pub cloud_region: Option<String>,
    /// Sort by field (epssScore puts unscored vulnerabilities last in either order)
    #[arg(long, value_parser = ["hasKev", "hasExploit", "lastObservedAt", "firstObservedAt", "severityLevelValue", "epssScore"])]
    pub sort_by: Option<String>,
    /// Sort order
    #[arg(long, value_parser = ["asc", "desc"])]
    pub sort_order: Option<String>,
    #[arg(long, default_value = "50")] pub per_page: u32,
    #[arg(long)] pub all: bool,
    /// Read the tenant in steps, for a --package-name or --target-name search
    /// that times out on a large tenant. Keeps reading until --per-page
    /// matches are found, or every match with --all. Lists in a fixed order.
    #[arg(long, conflicts_with_all = ["sort_by", "sort_order"])]
    pub scan: bool,
    #[arg(long)] pub vulnerability_id: Option<String>,
    #[arg(long)] pub asset_group_id: Option<String>,
    #[arg(long)] pub environment_id: Option<String>,
    #[arg(long)] pub package_name: Option<String>,
    #[arg(long)] pub is_exempted: Option<bool>,
    #[arg(long)] pub is_exploitable: bool,
    #[arg(long)] pub start: Option<String>,
    #[arg(long)] pub end: Option<String>,
    #[arg(long)] pub execution_id: Option<String>,
    #[arg(long)] pub target_name: Option<String>,
    #[arg(long)] pub target_type: Option<String>,
    #[arg(long)] pub target_class: Option<String>,
}

#[derive(Args, Debug)]
pub struct ExemptionsArgs {
    #[command(subcommand)]
    pub command: ExemptionsCommands,
}

#[derive(Subcommand, Debug)]
pub enum ExemptionsCommands {
    List {
        #[arg(long)] profile_id: String,
        /// Number of results per page (max 1000)
        #[arg(long, default_value = "100")]
        per_page: u32,
        /// Fetch all pages automatically
        #[arg(long)]
        all: bool,
    },
    Get {
        #[arg(long)] profile_id: String,
        /// Exemption ID
        #[arg(long)] id: String,
    },
    Create {
        #[arg(long)] profile_id: String,
        #[arg(long)] name: String,
        #[arg(long, value_parser = ["ACCEPTED_RISK", "COMPENSATING_CONTROL", "NO_VENDOR_FIX", "NOT_IN_USE", "OTHER_REASONS"])]
        reason: String,
        /// Conditions JSON (must include at least one of: vulnerabilityIds, assetGroupIds, assetIds, assetRegions, assetTags).
        /// EPSS conditions (hasEpssScore, epssScoreGte, epssScoreLte from 0 to 1) can also be used on their own.
        #[arg(long)] conditions: String,
        #[arg(long)] audit_note: String,
    },
    Update {
        #[arg(long)] profile_id: String,
        /// Exemption ID
        #[arg(long)] id: String,
        #[arg(long)] name: Option<String>,
        #[arg(long)] reason: Option<String>,
        #[arg(long)] audit_note: Option<String>,
        /// Conditions JSON. Replaces the existing conditions; same rules as create.
        #[arg(long)] conditions: Option<String>,
    },
    Delete {
        #[arg(long)] profile_id: String,
        /// Exemption ID
        #[arg(long)] id: String,
    },
}

fn parse_epss_score(s: &str) -> Result<f64, String> {
    match s.parse::<f64>() {
        Ok(v) if (0.0..=1.0).contains(&v) => Ok(v),
        _ => Err(format!("'{s}' is not a probability from 0 to 1 (0.5 = 50%)")),
    }
}

/// Rejects an EPSS range that could never match. Bounds are sent as typed.
pub fn check_epss_range(
    gte: Option<f64>,
    lte: Option<f64>,
    has_score: Option<bool>,
) -> anyhow::Result<()> {
    if let (Some(g), Some(l)) = (gte, lte) {
        if g > l {
            anyhow::bail!("--epss-score-gte ({g}) must not be greater than --epss-score-lte ({l})");
        }
    }
    if has_score == Some(false) && (gte.is_some() || lte.is_some()) {
        anyhow::bail!("--has-epss-score false can't be combined with an EPSS score range: unscored vulnerabilities never match one");
    }
    Ok(())
}

/// Follows the scan cursor until `want` matches are found, or until the scan
/// is done when `all` is set. A short or empty page only means keep reading.
async fn scan_vulnerabilities(
    client: &PlerionClient,
    mut params: ListVulnerabilitiesParams,
    want: u32,
    all: bool,
) -> anyhow::Result<Vec<crate::api::models::vulnerabilities::Vulnerability>> {
    let mut items = Vec::new();
    params.scan = Some(true);
    loop {
        let remaining = if all { 1000 } else { want.saturating_sub(items.len() as u32) };
        params.per_page = Some(remaining.clamp(1, 1000));
        let resp = list_vulnerabilities(client, &params).await?;
        items.extend(resp.data);
        let next = resp.meta.scan.and_then(|s| if s.done { None } else { s.cursor });
        match next {
            Some(cursor) if all || (items.len() as u32) < want => params.cursor = Some(cursor),
            _ => break,
        }
    }
    Ok(items)
}

pub async fn run(args: &VulnerabilitiesArgs, config: &Config) -> anyhow::Result<()> {
    let client = PlerionClient::new(config)?;
    match &args.command {
        VulnerabilitiesCommands::List(a) => {
            check_epss_range(a.epss_score_gte, a.epss_score_lte, a.has_epss_score)?;
            let params = ListVulnerabilitiesParams {
                severity_levels: a.severity.clone(),
                providers: super::normalize_providers(a.provider.clone()),
                has_kev: if a.has_kev { Some(true) } else { None },
                epss_score_gte: a.epss_score_gte,
                epss_score_lte: a.epss_score_lte,
                has_epss_score: a.has_epss_score,
                has_exploit: if a.has_exploit { Some(true) } else { None },
                has_vendor_fix: if a.has_vendor_fix { Some(true) } else { None },
                integration_ids: a.integration_id.clone(),
                integration_categories: a.integration_category.clone(),
                asset_ids: a.asset_id.clone(),
                regions: a.cloud_region.clone(),
                sort_by: a.sort_by.clone(),
                sort_order: a.sort_order.clone(),
                per_page: Some(a.per_page),
                vulnerability_ids: a.vulnerability_id.clone(),
                asset_group_ids: a.asset_group_id.clone(),
                environment_ids: a.environment_id.clone(),
                package_name: a.package_name.clone(),
                is_exempted: a.is_exempted,
                is_exploitable: if a.is_exploitable { Some(true) } else { None },
                first_observed_at_start: a.start.clone(),
                first_observed_at_end: a.end.clone(),
                execution_ids: a.execution_id.clone(),
                target_name: a.target_name.clone(),
                target_type: a.target_type.clone(),
                target_class: a.target_class.clone(),
                ..Default::default()
            };
            if a.scan {
                let items = scan_vulnerabilities(&client, params, a.per_page, a.all).await?;
                output::render_list(&items, config.output, config.query.as_deref(), config.no_color)?;
            } else if a.all {
                let mut all_items = Vec::new();
                let mut page = 1u32;
                loop {
                    let p = ListVulnerabilitiesParams {
                        page: Some(page),
                        per_page: Some(1000),
                        severity_levels: params.severity_levels.clone(),
                        providers: params.providers.clone(),
                        has_kev: params.has_kev,
                        epss_score_gte: params.epss_score_gte,
                        epss_score_lte: params.epss_score_lte,
                        has_epss_score: params.has_epss_score,
                        has_exploit: params.has_exploit,
                        has_vendor_fix: params.has_vendor_fix,
                        integration_ids: params.integration_ids.clone(),
                        integration_categories: params.integration_categories.clone(),
                        asset_ids: params.asset_ids.clone(),
                        regions: params.regions.clone(),
                        sort_by: params.sort_by.clone(),
                        sort_order: params.sort_order.clone(),
                        vulnerability_ids: params.vulnerability_ids.clone(),
                        asset_group_ids: params.asset_group_ids.clone(),
                        environment_ids: params.environment_ids.clone(),
                        package_name: params.package_name.clone(),
                        is_exempted: params.is_exempted,
                        is_exploitable: params.is_exploitable,
                        first_observed_at_start: params.first_observed_at_start.clone(),
                        first_observed_at_end: params.first_observed_at_end.clone(),
                        execution_ids: params.execution_ids.clone(),
                        target_name: params.target_name.clone(),
                        target_type: params.target_type.clone(),
                        target_class: params.target_class.clone(),
                        scan: None,
                        cursor: None,
                    };
                    let resp = list_vulnerabilities(&client, &p).await?;
                    let has_next = resp.meta.has_next_page.unwrap_or(false);
                    all_items.extend(resp.data);
                    if !has_next { break; }
                    page += 1;
                }
                output::render_list(&all_items, config.output, config.query.as_deref(), config.no_color)?;
            } else {
                let resp = list_vulnerabilities(&client, &params).await?;
                output::render_list(&resp.data, config.output, config.query.as_deref(), config.no_color)?;
            }
        }
        VulnerabilitiesCommands::Exemptions(e) => match &e.command {
            ExemptionsCommands::List { profile_id, per_page, all } => {
                if *all {
                    let mut all_items = Vec::new();
                    let mut cursor: Option<String> = None;
                    loop {
                        let resp = list_exemptions(&client, profile_id, Some(1000), cursor.as_deref()).await?;
                        let has_next = resp.meta.has_next.unwrap_or(false);
                        cursor = resp.meta.next_cursor.clone();
                        all_items.extend(resp.data);
                        if !has_next { break; }
                    }
                    output::render_list(&all_items, config.output, config.query.as_deref(), config.no_color)?;
                } else {
                    let resp = list_exemptions(&client, profile_id, Some(*per_page), None).await?;
                    output::render_list(&resp.data, config.output, config.query.as_deref(), config.no_color)?;
                }
            }
            ExemptionsCommands::Get { profile_id, id } => {
                let resp = get_exemption(&client, profile_id, id).await?;
                output::render_json_value(&resp, config.output, config.query.as_deref())?;
            }
            ExemptionsCommands::Create { profile_id, name, reason, conditions, audit_note } => {
                let conditions_val: serde_json::Value = serde_json::from_str(conditions)
                    .map_err(|e| anyhow::anyhow!("Invalid JSON for --conditions: {e}"))?;
                let body = serde_json::json!({
                    "name": name,
                    "reason": reason,
                    "conditions": conditions_val,
                    "auditNote": audit_note
                });
                let resp = create_exemption(&client, profile_id, body).await?;
                output::render_json_value(&resp, config.output, config.query.as_deref())?;
            }
            ExemptionsCommands::Update { profile_id, id, name, reason, audit_note, conditions } => {
                let mut body = serde_json::Map::new();
                if let Some(n) = name { body.insert("name".to_string(), serde_json::json!(n)); }
                if let Some(r) = reason { body.insert("reason".to_string(), serde_json::json!(r)); }
                if let Some(a) = audit_note { body.insert("auditNote".to_string(), serde_json::json!(a)); }
                if let Some(c) = conditions {
                    let cond_val: serde_json::Value = serde_json::from_str(c)
                        .map_err(|e| anyhow::anyhow!("Invalid JSON for --conditions: {e}"))?;
                    body.insert("conditions".to_string(), cond_val);
                }
                let resp = update_exemption(&client, profile_id, id, serde_json::Value::Object(body)).await?;
                output::render_json_value(&resp, config.output, config.query.as_deref())?;
            }
            ExemptionsCommands::Delete { profile_id, id } => {
                delete_exemption(&client, profile_id, id).await?;
                println!("Exemption '{id}' deleted.");
            }
        },
    }
    Ok(())
}
