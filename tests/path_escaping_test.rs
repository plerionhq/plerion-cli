//! Every id a command puts in the request path is percent-encoded, so an id
//! holding `/`, `?` or `#` stays one path segment.

use mockito::Server;
use plerion::api::{
    client::PlerionClient,
    endpoints::{asset_groups, assets, compliance, iac, vulnerabilities, well_architected},
    models::asset_groups::UpdateAssetGroupRequest,
};

/// Holds the characters that split a path, start a query or start a fragment.
const ID: &str = "prn:a/b?c#d";
const ESCAPED: &str = "prn%3Aa%2Fb%3Fc%23d";

async fn expect(server: &mut Server, method: &str, path: &str, body: &str) -> mockito::Mock {
    server
        .mock(method, path)
        .with_status(200)
        .with_body(body)
        .create_async()
        .await
}

#[tokio::test]
async fn test_assets_escape_the_asset_id() {
    let mut server = Server::new_async().await;
    let get = expect(&mut server, "GET", &format!("/v1/tenant/assets/{ESCAPED}"), r#"{"data":{}}"#).await;
    let sbom = expect(&mut server, "GET", &format!("/v1/tenant/assets/{ESCAPED}/sbom"), r#"{"data":{}}"#).await;
    let client = PlerionClient::with_base_url(&server.url(), "k").unwrap();

    assets::get_asset(&client, ID, None).await.unwrap();
    assets::get_asset_sbom(&client, ID).await.unwrap();
    get.assert_async().await;
    sbom.assert_async().await;
}

#[tokio::test]
async fn test_asset_groups_escape_the_group_id() {
    let mut server = Server::new_async().await;
    let path = format!("/v1/tenant/asset-groups/{ESCAPED}");
    let group = r#"{"data":{"assetGroupId":"x","name":"n"}}"#;
    let get = expect(&mut server, "GET", &path, group).await;
    let patch = expect(&mut server, "PATCH", &path, group).await;
    let delete = expect(&mut server, "DELETE", &path, "").await;
    let client = PlerionClient::with_base_url(&server.url(), "k").unwrap();

    asset_groups::get_asset_group(&client, ID).await.unwrap();
    let body = UpdateAssetGroupRequest { name: Some("n".into()), rules: None };
    asset_groups::update_asset_group(&client, ID, body).await.unwrap();
    asset_groups::delete_asset_group(&client, ID).await.unwrap();
    get.assert_async().await;
    patch.assert_async().await;
    delete.assert_async().await;
}

/// `..` would resolve to the parent route and act on a different resource.
#[tokio::test]
async fn test_asset_group_delete_refuses_a_dot_segment() {
    let mut server = Server::new_async().await;
    let any = server.mock("DELETE", mockito::Matcher::Any).expect(0).create_async().await;
    let client = PlerionClient::with_base_url(&server.url(), "k").unwrap();

    assert!(asset_groups::delete_asset_group(&client, "..").await.is_err());
    any.assert_async().await;
}

#[tokio::test]
async fn test_exemptions_escape_both_ids() {
    let mut server = Server::new_async().await;
    let list = format!("/v1/tenant/profiles/{ESCAPED}/vulnerability/exemptions");
    let one = format!("{list}/{ESCAPED}");
    let mocks = [
        expect(&mut server, "GET", &list, r#"{"data":[]}"#).await,
        expect(&mut server, "POST", &list, "{}").await,
        expect(&mut server, "GET", &one, "{}").await,
        expect(&mut server, "PATCH", &one, "{}").await,
        expect(&mut server, "DELETE", &one, "").await,
    ];
    let client = PlerionClient::with_base_url(&server.url(), "k").unwrap();

    vulnerabilities::list_exemptions(&client, ID, None, None).await.unwrap();
    vulnerabilities::create_exemption(&client, ID, serde_json::json!({})).await.unwrap();
    vulnerabilities::get_exemption(&client, ID, ID).await.unwrap();
    vulnerabilities::update_exemption(&client, ID, ID, serde_json::json!({})).await.unwrap();
    vulnerabilities::delete_exemption(&client, ID, ID).await.unwrap();
    for m in mocks {
        m.assert_async().await;
    }
}

#[tokio::test]
async fn test_framework_reports_escape_both_ids() {
    let mut server = Server::new_async().await;
    let base = format!("/v1/tenant/integrations/{ESCAPED}");
    // Compliance and well-architected share the request route.
    let reports = server
        .mock("POST", format!("{base}/frameworks/{ESCAPED}/reports").as_str())
        .with_status(200)
        .with_body("{}")
        .expect(2)
        .create_async()
        .await;
    let mocks = [
        expect(&mut server, "GET", &format!("{base}/compliance-frameworks/{ESCAPED}/download"), "x").await,
        expect(&mut server, "GET", &format!("{base}/well-architected-frameworks/{ESCAPED}/download"), "x").await,
    ];
    let client = PlerionClient::with_base_url(&server.url(), "k").unwrap();

    compliance::request_compliance_report(&client, ID, ID).await.unwrap();
    compliance::download_compliance_report(&client, ID, ID).await.unwrap();
    well_architected::request_well_architected_report(&client, ID, ID).await.unwrap();
    well_architected::download_well_architected_report(&client, ID, ID).await.unwrap();
    reports.assert_async().await;
    for m in mocks {
        m.assert_async().await;
    }
}

#[tokio::test]
async fn test_iac_scan_results_escape_the_scan_id() {
    let mut server = Server::new_async().await;
    let base = format!("/v1/tenant/shiftleft/iac/scans/{ESCAPED}");
    let page = r#"{"data":[],"meta":{"page":1,"perPage":50,"total":0,"hasNextPage":false,"hasPreviousPage":false}}"#;
    let findings = expect(&mut server, "GET", &format!("{base}/findings"), page).await;
    let vulns = expect(&mut server, "GET", &format!("{base}/vulnerabilities"), page).await;
    let client = PlerionClient::with_base_url(&server.url(), "k").unwrap();

    iac::get_iac_findings(&client, ID, &Default::default()).await.unwrap();
    iac::get_iac_vulnerabilities(&client, ID, &Default::default()).await.unwrap();
    findings.assert_async().await;
    vulns.assert_async().await;
}
