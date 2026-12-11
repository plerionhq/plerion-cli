use clap::{Args, Subcommand};
use crate::api::{client::PlerionClient, endpoints::findings::{list_findings, ListFindingsParams}};
use crate::config::Config;
use crate::output;

#[derive(Args, Debug)]
pub struct FindingsArgs {
    #[command(subcommand)]
    pub command: FindingsCommands,
}

#[derive(Subcommand, Debug)]
pub enum FindingsCommands {
    /// List findings
    List(ListFindingsArgs),
}

#[derive(Args, Debug)]
pub struct ListFindingsArgs {
    /// Filter by finding IDs (comma-separated)
    #[arg(long)]
    pub ids: Option<String>,

    /// Filter by asset IDs (comma-separated)
    #[arg(long)]
    pub asset_id: Option<String>,

    /// Filter by severity: CRITICAL,HIGH,MEDIUM,LOW
    #[arg(long)]
    pub severity: Option<String>,

    /// Filter by status: PASSED,FAILED
    #[arg(long)]
    pub status: Option<String>,

    /// Filter by provider: AWS,Azure,GCP,Kubernetes
    #[arg(long)]
    pub provider: Option<String>,

    /// Filter by cloud regions, e.g. us-east-1 (comma-separated)
    #[arg(long)]
    pub cloud_region: Option<String>,

    /// Filter by resource types (comma-separated)
    #[arg(long)]
    pub resource_type: Option<String>,

    /// Filter by detection IDs (comma-separated)
    #[arg(long)]
    pub detection_id: Option<String>,

    /// Filter by integration IDs (comma-separated)
    #[arg(long)]
    pub integration_id: Option<String>,

    /// Filter by integration category: cloud, code or cloud,code (default: cloud only)
    #[arg(long, value_parser = super::parse_integration_categories)]
    pub integration_category: Option<String>,

    /// Filter by asset group IDs (comma-separated)
    #[arg(long)]
    pub asset_group_id: Option<String>,

    /// Filter by environment IDs or names (comma-separated)
    #[arg(long)]
    pub environment_id: Option<String>,

    /// Filter by services (comma-separated)
    #[arg(long)]
    pub service: Option<String>,

    /// Filter exempted findings only
    #[arg(long)]
    pub is_exempted: bool,

    /// First observed at start date (ISO 8601)
    #[arg(long)]
    pub start: Option<String>,

    /// First observed at end date (ISO 8601)
    #[arg(long)]
    pub end: Option<String>,

    /// Sort by field
    #[arg(long, value_parser = ["status", "provider", "resourceType", "service", "detectionId",
        "firstObservedAt", "lastObservedAt", "severityLevel", "resourceFullName", "assetId",
        "region", "integrationId"])]
    pub sort_by: Option<String>,

    /// Sort order
    #[arg(long, value_parser = ["asc", "desc"])]
    pub sort_order: Option<String>,

    /// Number of results per page (max 1000; default 50, or 1000 with --all)
    #[arg(long)]
    pub per_page: Option<u32>,

    /// Fetch all pages automatically
    #[arg(long)]
    pub all: bool,

    /// Read the tenant's findings in batches until --per-page of them match, or
    /// all of them have been read. With --all, read every finding and return
    /// every match. Required by --tag-key, --tag-operator and --tag-value.
    /// Lists newest first
    #[arg(long, conflicts_with_all = ["sort_by", "sort_order"])]
    pub scan: bool,

    /// Filter by the key of a tag on the finding's asset (case-sensitive). Needs --scan
    #[arg(long, requires = "scan")]
    pub tag_key: Option<String>,

    /// How the tag matches (default: equals with --tag-value, any without). Needs --scan
    #[arg(long, requires = "scan", value_parser = ["equals", "startsWith", "endsWith",
        "contains", "any", "doesNotExist"])]
    pub tag_operator: Option<String>,

    /// Tag value to match (case-sensitive). Needs --scan
    #[arg(long, requires = "scan")]
    pub tag_value: Option<String>,
}

pub async fn run(args: &FindingsArgs, config: &Config) -> anyhow::Result<()> {
    let client = PlerionClient::new(config)?;
    match &args.command {
        FindingsCommands::List(list_args) => {
            let params = ListFindingsParams {
                ids: list_args.ids.clone(),
                asset_ids: list_args.asset_id.clone(),
                severity_levels: list_args.severity.clone(),
                statuses: list_args.status.clone(),
                providers: super::normalize_providers(list_args.provider.clone()),
                regions: list_args.cloud_region.clone(),
                resource_types: list_args.resource_type.clone(),
                detection_ids: list_args.detection_id.clone(),
                integration_ids: list_args.integration_id.clone(),
                integration_categories: list_args.integration_category.clone(),
                asset_group_ids: list_args.asset_group_id.clone(),
                environment_ids: list_args.environment_id.clone(),
                services: list_args.service.clone(),
                is_exempted: if list_args.is_exempted { Some(true) } else { None },
                first_observed_at_start: list_args.start.clone(),
                first_observed_at_end: list_args.end.clone(),
                sort_by: list_args.sort_by.clone(),
                sort_order: list_args.sort_order.clone(),
                per_page: Some(list_args.per_page.unwrap_or(50)),
                tag_key: list_args.tag_key.clone(),
                tag_operator: list_args.tag_operator.clone(),
                tag_value: list_args.tag_value.clone(),
                ..Default::default()
            };

            if list_args.scan {
                let client = &client;
                let want = list_args.per_page.unwrap_or(50);
                let items = super::scan_list(want, list_args.all, move |per_page, cursor| {
                    let p = ListFindingsParams {
                        scan: Some(true),
                        per_page: Some(per_page),
                        cursor,
                        ..params.clone()
                    };
                    async move {
                        let resp = list_findings(client, &p).await?;
                        Ok::<_, anyhow::Error>(super::ScanPage { rows: resp.data, scan: resp.meta.scan })
                    }
                })
                .await?;
                output::render_list(&items, config.output, config.query.as_deref(), config.no_color)?;
            } else if list_args.all {
                let mut all_findings = Vec::new();
                let mut cursor: Option<String> = None;
                loop {
                    let p = ListFindingsParams {
                        cursor: cursor.clone(),
                        ..ListFindingsParams {
                            ids: params.ids.clone(),
                            asset_ids: params.asset_ids.clone(),
                            severity_levels: params.severity_levels.clone(),
                            statuses: params.statuses.clone(),
                            providers: params.providers.clone(),
                            regions: params.regions.clone(),
                            resource_types: params.resource_types.clone(),
                            detection_ids: params.detection_ids.clone(),
                            integration_ids: params.integration_ids.clone(),
                            integration_categories: params.integration_categories.clone(),
                            asset_group_ids: params.asset_group_ids.clone(),
                            environment_ids: params.environment_ids.clone(),
                            services: params.services.clone(),
                            is_exempted: params.is_exempted,
                            first_observed_at_start: params.first_observed_at_start.clone(),
                            first_observed_at_end: params.first_observed_at_end.clone(),
                            sort_by: params.sort_by.clone(),
                            sort_order: params.sort_order.clone(),
                            per_page: Some(list_args.per_page.unwrap_or(1000)),
                            ..Default::default()
                        }
                    };
                    let resp = list_findings(&client, &p).await?;
                    let done = super::is_last_cursor_page(resp.meta.has_next_page, resp.meta.cursor.as_deref(), resp.data.len());
                    cursor = resp.meta.cursor.clone();
                    all_findings.extend(resp.data);
                    if done { break; }
                }
                output::render_list(&all_findings, config.output, config.query.as_deref(), config.no_color)?;
            } else {
                let resp = list_findings(&client, &params).await?;
                output::render_list(&resp.data, config.output, config.query.as_deref(), config.no_color)?;
            }
        }
    }
    Ok(())
}
