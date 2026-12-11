use mockito::Server;
use std::process::Command;

/// Helper: run the plerion CLI binary with the given args and env overrides.
fn run_plerion(args: &[&str], api_key: &str, endpoint_url: &str) -> std::process::Output {
    let binary = env!("CARGO_BIN_EXE_plerion");
    Command::new(binary)
        .args(args)
        .env("PLERION_API_KEY", api_key)
        .env("PLERION_ENDPOINT_URL", endpoint_url)
        .env("NO_COLOR", "1")
        .output()
        .expect("failed to execute plerion binary")
}

fn tenant_body() -> String {
    serde_json::json!({
        "data": {
            "tenantId": "t-123",
            "organizationId": "org-456",
            "name": "Test Org",
            "plan": "Enterprise"
        }
    })
    .to_string()
}

fn findings_body() -> String {
    serde_json::json!({
        "data": [{
            "id": "finding-1",
            "detectionId": "PLERION-AWS-16",
            "status": "FAILED",
            "severityLevel": "CRITICAL",
            "provider": "AWS"
        }],
        "meta": { "cursor": null, "perPage": 50, "hasNextPage": false }
    })
    .to_string()
}

// --- tenant ---

#[tokio::test]
async fn test_cli_tenant_get_json() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant")
        .with_status(200)
        .with_body(tenant_body())
        .create_async()
        .await;

    let output = run_plerion(&["tenant", "get", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("Test Org"));
    assert!(stdout.contains("t-123"));
}

#[tokio::test]
async fn test_cli_tenant_get_table() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant")
        .with_status(200)
        .with_body(tenant_body())
        .create_async()
        .await;

    let output = run_plerion(&["tenant", "get", "--output", "table", "--no-color"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("Test Org"));
}

#[tokio::test]
async fn test_cli_tenant_get_yaml() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant")
        .with_status(200)
        .with_body(tenant_body())
        .create_async()
        .await;

    let output = run_plerion(&["tenant", "get", "--output", "yaml"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("Test Org"));
}

#[tokio::test]
async fn test_cli_tenant_get_text() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant")
        .with_status(200)
        .with_body(tenant_body())
        .create_async()
        .await;

    let output = run_plerion(&["tenant", "get", "--output", "text"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("Test Org"));
}

#[tokio::test]
async fn test_cli_tenant_get_usage() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "assets": 5000, "integrations": 3 } });
    let _mock = server
        .mock("GET", "/v1/tenant/usage")
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["tenant", "get-usage", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("5000"));
}

#[tokio::test]
async fn test_cli_tenant_get_usage_table() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "assets": 5000, "integrations": 3 } });
    let _mock = server
        .mock("GET", "/v1/tenant/usage")
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["tenant", "get-usage", "--output", "table"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("ASSETS"), "Table should contain ASSETS header, got: {stdout}");
    assert!(stdout.contains("5000"), "Table should contain value 5000, got: {stdout}");
}

#[tokio::test]
async fn test_cli_tenant_get_usage_text() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "assets": 5000, "integrations": 3 } });
    let _mock = server
        .mock("GET", "/v1/tenant/usage")
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["tenant", "get-usage", "--output", "text"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("5000"), "Text should contain value 5000, got: {stdout}");
}

// --- findings ---

#[tokio::test]
async fn test_cli_findings_list_json() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant/findings")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(findings_body())
        .create_async()
        .await;

    let output = run_plerion(&["findings", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("PLERION-AWS-16"));
}

#[tokio::test]
async fn test_cli_findings_list_table() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant/findings")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(findings_body())
        .create_async()
        .await;

    let output = run_plerion(&["findings", "list", "--output", "table", "--no-color"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("PLERION-AWS-16"));
}

#[tokio::test]
async fn test_cli_findings_list_with_query() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant/findings")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(findings_body())
        .create_async()
        .await;

    let output = run_plerion(
        &["findings", "list", "--output", "json", "--query", "[0].detectionId"],
        "test-key", &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("PLERION-AWS-16"));
}

#[tokio::test]
async fn test_cli_findings_list_with_integration_category() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/tenant/findings")
        .match_query(mockito::Matcher::UrlEncoded(
            "integrationCategories".to_string(),
            "code,cloud".to_string(),
        ))
        .with_status(200)
        .with_body(findings_body())
        .create_async()
        .await;

    let output = run_plerion(
        &["findings", "list", "--integration-category", "Code, cloud", "--output", "json"],
        "test-key", &server.url(),
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_cli_findings_list_rejects_an_unknown_integration_category() {
    let output = run_plerion(
        &["findings", "list", "--integration-category", "saas"],
        "test-key", "http://127.0.0.1:9",
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not an integration category"));
}

#[tokio::test]
async fn test_cli_findings_tag_search_follows_the_scan_cursor_until_the_page_fills() {
    use mockito::Matcher;
    let mut server = Server::new_async().await;
    let tag_params = || vec![
        Matcher::UrlEncoded("scan".into(), "true".into()),
        Matcher::UrlEncoded("tagKey".into(), "accessibility".into()),
        Matcher::UrlEncoded("tagOperator".into(), "startsWith".into()),
        Matcher::UrlEncoded("tagValue".into(), "prop".into()),
        Matcher::UrlEncoded("perPage".into(), "2".into()),
    ];
    // First call: no matches yet, a cursor to carry on. With no cursor, scan
    // follows perPage directly.
    let first = server
        .mock("GET", "/v1/tenant/findings")
        .match_query(Matcher::AllOf([tag_params(), vec![Matcher::Regex("perPage=2&scan=true".into())]].concat()))
        .with_status(200)
        .with_body(serde_json::json!({
            "data": [],
            "meta": { "perPage": 2, "scan": { "cursor": "c1", "scanned": 2000, "total": 4000, "done": false } }
        }).to_string())
        .expect(1)
        .create_async()
        .await;
    let second = server
        .mock("GET", "/v1/tenant/findings")
        .match_query(Matcher::AllOf([tag_params(), vec![Matcher::UrlEncoded("cursor".into(), "c1".into())]].concat()))
        .with_status(200)
        .with_body(serde_json::json!({
            "data": [
                { "id": "prn:findings:one", "detectionId": "PLERION-AWS-788", "status": "FAILED" },
                { "id": "prn:findings:two", "detectionId": "PLERION-AWS-16", "status": "FAILED" }
            ],
            "meta": { "perPage": 2, "scan": { "cursor": "c2", "scanned": 900, "done": false } }
        }).to_string())
        .expect(1)
        .create_async()
        .await;

    let output = run_plerion(
        &["findings", "list", "--scan", "--tag-key", "accessibility", "--tag-operator", "startsWith",
            "--tag-value", "prop", "--per-page", "2", "--output", "json"],
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("prn:findings:one") && stdout.contains("prn:findings:two"));
    first.assert_async().await;
    second.assert_async().await;
}

#[test]
fn test_cli_findings_tag_filters_need_scan() {
    let output = run_plerion(
        &["findings", "list", "--tag-key", "accessibility"],
        "test-key",
        "http://127.0.0.1:9",
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--scan"), "stderr: {stderr}");
}

#[test]
fn test_cli_findings_scan_conflicts_with_sort() {
    let output = run_plerion(
        &["findings", "list", "--scan", "--sort-by", "status"],
        "test-key",
        "http://127.0.0.1:9",
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--sort-by"), "stderr: {stderr}");
}

#[tokio::test]
async fn test_cli_vulnerabilities_list_with_integration_category() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/tenant/vulnerabilities")
        .match_query(mockito::Matcher::UrlEncoded(
            "integrationCategories".to_string(),
            "code".to_string(),
        ))
        .with_status(200)
        .with_body(serde_json::json!({
            "data": [],
            "meta": { "cursor": null, "perPage": 50, "total": 0, "hasNextPage": false }
        }).to_string())
        .create_async()
        .await;

    let output = run_plerion(
        &["vulnerabilities", "list", "--integration-category", "code", "--output", "json"],
        "test-key", &server.url(),
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

// --- alerts ---

#[tokio::test]
async fn test_cli_alerts_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "id": "alert-1", "status": "OPEN", "title": "Alert Title", "alertType": "FINDING" }],
        "meta": { "cursor": null, "perPage": 50, "hasNextPage": false }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/alerts")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["alerts", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("Alert Title"));
}

// --- risks ---

#[tokio::test]
async fn test_cli_risks_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "id": "risk-1", "riskTypeId": "S3_PUBLIC_ACCESS", "severityLevel": "CRITICAL", "score": 9.8 }],
        "meta": { "cursor": null, "perPage": 50, "hasNextPage": false }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/risks")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["risks", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("S3_PUBLIC_ACCESS"));
}

// --- assets ---

#[tokio::test]
async fn test_cli_assets_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "id": "asset-1", "name": "my-bucket", "provider": "AWS", "resourceType": "AWS::S3::Bucket" }],
        "meta": { "page": 1, "perPage": 50, "total": 1 }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/assets")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["assets", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("my-bucket"));
}

#[tokio::test]
async fn test_cli_assets_get() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "id": "asset-1", "name": "my-instance" } });
    let _mock = server
        .mock("GET", "/v1/tenant/assets/asset-1")
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["assets", "get", "--asset-id", "asset-1", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("my-instance"));
}

#[tokio::test]
async fn test_cli_assets_get_sbom() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "packages": [{"name": "openssl"}] } });
    let _mock = server
        .mock("GET", "/v1/tenant/assets/asset-1/sbom")
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["assets", "get-sbom", "--asset-id", "asset-1", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("openssl"));
}

// --- integrations ---

#[tokio::test]
async fn test_cli_integrations_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "integrationId": "int-1", "name": "AWS Prod", "provider": "AWS", "status": "Active" }],
        "meta": { "perPage": 50 }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/integrations")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["integrations", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("AWS Prod"));
}

// --- audit-logs ---

#[tokio::test]
async fn test_cli_audit_logs_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "id": "log-1", "operation": "UserLogin", "operationTime": "2025-01-01T00:00:00Z" }],
        "meta": { "cursor": null, "perPage": 50 }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/audit-logs")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["audit-logs", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("UserLogin"));
}

// --- vulnerabilities ---

#[tokio::test]
async fn test_cli_vulnerabilities_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "vulnerabilityId": "CVE-2024-1234", "title": "Test Vuln", "severityLevel": "HIGH" }],
        "meta": { "page": 1, "perPage": 50, "total": 1 }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/vulnerabilities")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["vulnerabilities", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("CVE-2024-1234"));
}

#[tokio::test]
async fn test_cli_vulnerabilities_scan_follows_the_cursor_until_the_page_fills() {
    use mockito::Matcher;
    let mut server = Server::new_async().await;
    // First call: no matches yet, a cursor to carry on.
    let first = server
        .mock("GET", "/v1/tenant/vulnerabilities")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("scan".into(), "true".into()),
            Matcher::UrlEncoded("packageName".into(), "php".into()),
            Matcher::UrlEncoded("perPage".into(), "2".into()),
            // No cursor on the first call: scan is the last query parameter.
            Matcher::Regex("scan=true$".into()),
        ]))
        .with_status(200)
        .with_body(serde_json::json!({
            "data": [],
            "meta": { "perPage": 2, "scan": { "cursor": "c1", "scanned": 2000, "total": 4000, "done": false } }
        }).to_string())
        .expect(1)
        .create_async()
        .await;
    let second = server
        .mock("GET", "/v1/tenant/vulnerabilities")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("scan".into(), "true".into()),
            Matcher::UrlEncoded("cursor".into(), "c1".into()),
        ]))
        .with_status(200)
        .with_body(serde_json::json!({
            "data": [
                { "vulnerabilityId": "CVE-2024-0001", "title": "A", "severityLevel": "HIGH" },
                { "vulnerabilityId": "CVE-2024-0002", "title": "B", "severityLevel": "LOW" }
            ],
            "meta": { "perPage": 2, "scan": { "cursor": "c2", "scanned": 900, "done": false } }
        }).to_string())
        .expect(1)
        .create_async()
        .await;

    let output = run_plerion(
        &["vulnerabilities", "list", "--package-name", "php", "--scan", "--per-page", "2", "--output", "json"],
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("CVE-2024-0001") && stdout.contains("CVE-2024-0002"));
    first.assert_async().await;
    second.assert_async().await;
}

#[tokio::test]
async fn test_cli_vulnerabilities_scan_all_stops_when_done() {
    use mockito::Matcher;
    let mut server = Server::new_async().await;
    let first = server
        .mock("GET", "/v1/tenant/vulnerabilities")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("perPage".into(), "1000".into()),
            // No cursor on the first call: scan is the last query parameter.
            Matcher::Regex("scan=true$".into()),
        ]))
        .with_status(200)
        .with_body(serde_json::json!({
            "data": [{ "vulnerabilityId": "CVE-2024-0001", "title": "A", "severityLevel": "HIGH" }],
            "meta": { "perPage": 1000, "scan": { "cursor": "c1", "scanned": 2000, "done": false } }
        }).to_string())
        .expect(1)
        .create_async()
        .await;
    let last = server
        .mock("GET", "/v1/tenant/vulnerabilities")
        .match_query(Matcher::UrlEncoded("cursor".into(), "c1".into()))
        .with_status(200)
        .with_body(serde_json::json!({
            "data": [{ "vulnerabilityId": "CVE-2024-0002", "title": "B", "severityLevel": "LOW" }],
            "meta": { "perPage": 1000, "scan": { "scanned": 10, "done": true } }
        }).to_string())
        .expect(1)
        .create_async()
        .await;

    let output = run_plerion(
        &["vulnerabilities", "list", "--target-name", "nginx", "--scan", "--all", "--output", "json"],
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("CVE-2024-0001") && stdout.contains("CVE-2024-0002"));
    first.assert_async().await;
    last.assert_async().await;
}

#[test]
fn test_cli_vulnerabilities_scan_conflicts_with_sort() {
    let output = run_plerion(
        &["vulnerabilities", "list", "--scan", "--sort-by", "epssScore"],
        "test-key",
        "http://127.0.0.1:9",
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--sort-by"), "stderr: {stderr}");
}

// --- compliance-frameworks ---

#[tokio::test]
async fn test_cli_compliance_frameworks_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": {
            "frameworks": [{ "id": "CIS-1", "name": "CIS AWS", "version": "v1.4", "posture": 85.0 }],
            "totalPosture": 85.0
        }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/compliance-frameworks")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["compliance-frameworks", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("CIS AWS"));
}

// --- well-architected-frameworks ---

#[tokio::test]
async fn test_cli_well_architected_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": {
            "frameworks": [{ "id": "WAF-1", "name": "Well-Architected" }],
            "totalPosture": 90.0
        }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/well-architected-frameworks")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["well-architected-frameworks", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("Well-Architected"));
}

// --- aws ---

#[tokio::test]
async fn test_cli_aws_get_external_id() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "externalId": "ext-123" } });
    let _mock = server
        .mock("GET", "/v1/tenant/external-id")
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["aws", "get-external-id", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("ext-123"));
}

#[tokio::test]
async fn test_cli_aws_get_cloudformation_template() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "template": "AWSTemplate" } });
    let _mock = server
        .mock("GET", "/v1/tenant/cloudformation-templates")
        .match_query(mockito::Matcher::UrlEncoded("type".to_string(), "AWSAccount".to_string()))
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["aws", "get-cloudformation-template", "--type", "AWSAccount", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("AWSTemplate"));
}

#[tokio::test]
async fn test_cli_aws_generate_token() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "token": "tok-xyz" } });
    let _mock = server
        .mock("POST", "/v1/tenant/integrations/token")
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(
        &["aws", "generate-token", "--integration-id", "int-1", "--output", "json"],
        "test-key", &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("tok-xyz"));
}

// --- asset-groups ---

#[tokio::test]
async fn test_cli_asset_groups_list() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "assetGroupId": "ag-1", "name": "Production", "status": "Active" }],
        "meta": { "cursor": null, "perPage": 50 }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/asset-groups")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["asset-groups", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("Production"));
}

#[tokio::test]
async fn test_cli_asset_groups_get() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({ "data": { "assetGroupId": "ag-1", "name": "Staging" } });
    let _mock = server
        .mock("GET", "/v1/tenant/asset-groups/ag-1")
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["asset-groups", "get", "--id", "ag-1", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("Staging"));
}

// --- iac ---

#[tokio::test]
async fn test_cli_iac_list_scans() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "id": "scan-1", "artifactName": "test.zip", "status": "COMPLETED", "types": [] }],
        "meta": { "page": 1, "perPage": 50, "total": 1, "hasNextPage": false, "hasPreviousPage": false }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/shiftleft/iac/scans")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["iac", "list-scans", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("scan-1"));
}

#[tokio::test]
async fn test_cli_iac_get_findings() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "id": "f-1", "severityLevel": "HIGH", "detectionTitle": "Insecure" }],
        "meta": { "page": 1, "perPage": 50, "total": 1, "hasNextPage": false, "hasPreviousPage": false }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/shiftleft/iac/scans/scan-1/findings")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(&["iac", "get-findings", "--scan-id", "scan-1", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("Insecure"));
}

// --- provider normalization ---

#[tokio::test]
async fn test_cli_findings_normalizes_provider() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/tenant/findings")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("providers".to_string(), "Azure".to_string()),
        ]))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(serde_json::json!({
            "data": [],
            "meta": { "cursor": null, "perPage": 50, "hasNextPage": false }
        }).to_string())
        .create_async()
        .await;

    let output = run_plerion(
        &["findings", "list", "--provider", "azure", "--output", "json"],
        "test-key",
        &server.url(),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_cli_alerts_normalizes_provider() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/tenant/alerts")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("providers".to_string(), "GCP".to_string()),
        ]))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(serde_json::json!({
            "data": [],
            "meta": { "cursor": null, "perPage": 50, "hasNextPage": false }
        }).to_string())
        .create_async()
        .await;

    let output = run_plerion(
        &["alerts", "list", "--provider", "gcp", "--output", "json"],
        "test-key",
        &server.url(),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_cli_alerts_risk_score_string() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{
            "id": "alert-str",
            "status": "OPEN",
            "title": "String score alert",
            "riskScore": "7.7700"
        }],
        "meta": { "cursor": null, "perPage": 50, "hasNextPage": false }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/alerts")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let output = run_plerion(
        &["alerts", "list", "--output", "json"],
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("7.77") || stdout.contains("7.7700"));
}

// --- error handling ---

#[tokio::test]
async fn test_cli_api_error_propagates() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant")
        .with_status(401)
        .with_body(r#"{"message":"Unauthorized"}"#)
        .create_async()
        .await;

    let output = run_plerion(&["tenant", "get", "--output", "json"], "bad-key", &server.url());
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("401") || stderr.contains("Unauthorized"));
}

// --- configure list ---

#[test]
fn test_cli_configure_list() {
    let binary = env!("CARGO_BIN_EXE_plerion");
    let output = Command::new(binary)
        .args(["configure", "list"])
        .output()
        .expect("failed to execute plerion binary");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("profile") || stdout.contains("No profiles"));
}

// --- access grants ---

#[tokio::test]
async fn test_cli_access_grants_stats() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant/aws/access-grants/stats")
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(
            serde_json::json!({
                "data": { "total": 531, "external": 337, "untrustedExternal": 0, "crossOrg": 298 }
            })
            .to_string(),
        )
        .create_async()
        .await;

    let output = run_plerion(&["access-grants", "stats"], "k", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("531"));
    assert!(stdout.contains("CROSS ORG"));
}

#[tokio::test]
async fn test_cli_access_grants_list_renders_renamed_columns() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant/aws/access-grants")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(
            serde_json::json!({
                "data": [{
                    "id": "g-1",
                    "resourceType": "AWS::S3::Bucket",
                    "awsAccountId": "111122223333",
                    "assetName": "acme-prod-exports",
                    "grantOrigin": "external",
                    "grantee": "platform-team"
                }],
                "meta": { "perPage": 50, "total": 1, "cursor": null }
            })
            .to_string(),
        )
        .create_async()
        .await;

    let output = run_plerion(&["access-grants", "list", "--per-page", "1"], "k", &server.url());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("RESOURCE TYPE"));
    assert!(stdout.contains("AWS ACCOUNT ID"));
    assert!(stdout.contains("acme-prod-exports"));
    assert!(stdout.contains("GRANTEE") && stdout.contains("platform-team"), "{stdout}");
}

const GRANT_ID: &str = "0f9a1c3e-5b7d-4c21-9e8f-2a6b4d10c7f3";

fn empty_grants_page() -> String {
    serde_json::json!({ "data": [], "meta": { "perPage": 50, "total": 0, "cursor": null } }).to_string()
}

fn updated_grant() -> String {
    serde_json::json!({ "data": { "id": GRANT_ID, "grantee": "platform-team" } }).to_string()
}

/// `--grantee` and its hidden `--grant-owner` alias both send `grantee`.
#[tokio::test]
async fn test_cli_access_grants_list_sends_grantee_filter() {
    for flag in ["--grantee", "--grant-owner"] {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("GET", "/v1/tenant/aws/access-grants")
            .match_query(mockito::Matcher::Exact("grantee=platform-team&perPage=50".into()))
            .with_status(200)
            .with_body(empty_grants_page())
            .create_async()
            .await;
        let output = run_plerion(&["access-grants", "list", flag, "platform-team"], "k", &server.url());
        assert!(output.status.success(), "{flag}: {}", String::from_utf8_lossy(&output.stderr));
        mock.assert_async().await;
    }
}

#[tokio::test]
async fn test_cli_access_grants_list_accepts_every_review_decision() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/tenant/aws/access-grants")
        .match_query(mockito::Matcher::UrlEncoded(
            "reviewDecisions".into(),
            "keep,remove,review_later,trust_until_review".into(),
        ))
        .with_status(200)
        .with_body(empty_grants_page())
        .create_async()
        .await;
    let output = run_plerion(
        &["access-grants", "list", "--review-decisions", "keep,remove,review_later,trust_until_review"],
        "k", &server.url(),
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

#[test]
fn test_cli_access_grants_list_rejects_unknown_review_decision() {
    let output = run_plerion_offline(&["access-grants", "list", "--review-decisions", "keep,maybe"]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(stderr.contains("'maybe' is not a review decision"), "{stderr}");
}

#[test]
fn test_cli_access_grants_list_per_page_range() {
    for value in ["0", "1001"] {
        let output = run_plerion_offline(&["access-grants", "list", "--per-page", value]);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "--per-page {value} should fail");
        assert!(stderr.contains("1..=1000"), "{stderr}");
    }
}

#[tokio::test]
async fn test_cli_access_grants_update_sends_trust_until_review_and_grantee() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("PATCH", format!("/v1/tenant/aws/access-grants/{GRANT_ID}").as_str())
        .match_body(mockito::Matcher::Json(serde_json::json!({
            "reviewDecision": "trust_until_review",
            "nextReviewAt": "2027-01-31T00:00:00.000Z",
            "grantee": "platform-team"
        })))
        .with_status(200)
        .with_body(updated_grant())
        .create_async()
        .await;
    let output = run_plerion(
        &[
            "access-grants", "update", GRANT_ID,
            "--review-decision", "trust_until_review",
            "--next-review-at", "2027-01-31T00:00:00.000Z",
            "--grantee", "platform-team",
        ],
        "k", &server.url(),
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

/// The old flag names still work, so existing scripts keep running.
#[tokio::test]
async fn test_cli_access_grants_update_keeps_old_flag_names() {
    for (args, body) in [
        (vec!["--grant-owner", "platform-team"], serde_json::json!({ "grantee": "platform-team" })),
        (vec!["--clear-grant-owner"], serde_json::json!({ "grantee": null })),
        (vec!["--clear-grantee"], serde_json::json!({ "grantee": null })),
    ] {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("PATCH", format!("/v1/tenant/aws/access-grants/{GRANT_ID}").as_str())
            .match_body(mockito::Matcher::Json(body))
            .with_status(200)
            .with_body(updated_grant())
            .create_async()
            .await;
        let mut full = vec!["access-grants", "update", GRANT_ID];
        full.extend(&args);
        let output = run_plerion(&full, "k", &server.url());
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        mock.assert_async().await;
    }
}

#[test]
fn test_cli_access_grants_update_rejects_grantee_with_clear() {
    for args in [
        ["--grantee", "x", "--clear-grantee"],
        ["--grant-owner", "x", "--clear-grantee"],
    ] {
        let mut full = vec!["access-grants", "update", GRANT_ID];
        full.extend(args);
        let output = run_plerion_offline(&full);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(stderr.contains("cannot be used with"), "{stderr}");
    }
}

#[test]
fn test_cli_access_grants_help_hides_old_flag_names() {
    let output = run_plerion_offline(&["access-grants", "update", "--help"]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("--grantee") && stdout.contains("--clear-grantee"));
    assert!(!stdout.contains("grant-owner"), "{stdout}");
}

/// A body with no review fields is rejected locally, before any HTTP call.
#[test]
fn test_cli_access_grants_update_requires_a_field() {
    let binary = env!("CARGO_BIN_EXE_plerion");
    let output = Command::new(binary)
        .args(["access-grants", "update", "0f9a1c3e-5b7d-4c21-9e8f-2a6b4d10c7f3"])
        .env("PLERION_API_KEY", "k")
        .env("PLERION_ENDPOINT_URL", "http://127.0.0.1:1")
        .output()
        .expect("failed to execute plerion binary");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(stderr.contains("Nothing to update"));
}

/// Setting and clearing the same field is a clap-level conflict.
#[test]
fn test_cli_access_grants_update_rejects_set_and_clear_together() {
    let binary = env!("CARGO_BIN_EXE_plerion");
    let output = Command::new(binary)
        .args([
            "access-grants", "update", "0f9a1c3e-5b7d-4c21-9e8f-2a6b4d10c7f3",
            "--review-decision", "keep", "--clear-review-decision",
        ])
        .env("PLERION_API_KEY", "k")
        .output()
        .expect("failed to execute plerion binary");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(stderr.contains("cannot be used with"), "stderr was: {stderr}");
}

/// A non-UUID id is caught locally, so it never reaches the API as a path
/// segment where it could resolve to a sibling route.
#[test]
fn test_cli_access_grants_rejects_a_non_uuid_id() {
    let binary = env!("CARGO_BIN_EXE_plerion");
    for args in [
        vec!["access-grants", "get", "stats"],
        vec!["access-grants", "get", "external-principals"],
        vec!["access-grants", "update", "stats", "--review-decision", "keep"],
    ] {
        let output = Command::new(binary)
            .args(&args)
            .env("PLERION_API_KEY", "k")
            .env("PLERION_ENDPOINT_URL", "http://127.0.0.1:1")
            .output()
            .expect("failed to execute plerion binary");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "expected failure for {args:?}");
        assert!(
            stderr.contains("is not a valid grant ID"),
            "for {args:?} stderr was: {stderr}"
        );
    }
}

#[tokio::test]
async fn test_cli_vulnerabilities_epss_filters_send_bounds_at_scale_end() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/tenant/vulnerabilities")
        .match_query(mockito::Matcher::Exact("epssScoreGte=0.0&epssScoreLte=1.0&perPage=50".to_string()))
        .with_status(200)
        .with_body(serde_json::json!({ "data": [], "meta": { "page": 1, "perPage": 50, "total": 0 } }).to_string())
        .create_async()
        .await;

    let output = run_plerion(
        &["vulnerabilities", "list", "--epss-score-gte", "0", "--epss-score-lte", "1", "--output", "json"],
        "test-key",
        &server.url(),
    );
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_cli_vulnerabilities_table_shows_epss_percent() {
    let mut server = Server::new_async().await;
    let body = serde_json::json!({
        "data": [{ "vulnerabilityId": "CVE-2021-44228", "epssScore": 0.943, "epssScoreDate": "2026-10-04" }],
        "meta": { "page": 1, "perPage": 50, "total": 1 }
    });
    let _mock = server
        .mock("GET", "/v1/tenant/vulnerabilities")
        .match_query(mockito::Matcher::Any)
        .with_status(200)
        .with_body(body.to_string())
        .create_async()
        .await;

    let table = run_plerion(&["vulnerabilities", "list", "--output", "table"], "test-key", &server.url());
    assert!(table.status.success(), "stderr: {}", String::from_utf8_lossy(&table.stderr));
    assert!(String::from_utf8(table.stdout).unwrap().contains("94.3%"));

    let json = run_plerion(&["vulnerabilities", "list", "--output", "json"], "test-key", &server.url());
    let stdout = String::from_utf8(json.stdout).unwrap();
    assert!(stdout.contains("\"epssScore\": 0.943"), "{stdout}");
    assert!(stdout.contains("\"epssScoreDate\": \"2026-10-04\""), "{stdout}");
}

#[test]
fn test_cli_vulnerabilities_rejects_bad_epss_input() {
    let cases: [&[&str]; 4] = [
        &["--epss-score-gte", "1.5"],
        &["--epss-score-lte", "abc"],
        &["--epss-score-gte", "0.6", "--epss-score-lte", "0.5"],
        &["--epss-score-gte", "0.1", "--has-epss-score", "false"],
    ];
    for extra in cases {
        let mut args = vec!["vulnerabilities", "list"];
        args.extend_from_slice(extra);
        // The endpoint is unreachable, so a request would also fail; check the message names the problem.
        let output = run_plerion(&args, "test-key", "http://127.0.0.1:1");
        assert!(!output.status.success(), "{extra:?} should fail");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("epss") || stderr.contains("probability"), "{extra:?}: {stderr}");
    }
}

// --- workload scans ---

/// Runs the binary against an unreachable endpoint, for checks that must fail
/// before any HTTP call.
fn run_plerion_offline(args: &[&str]) -> std::process::Output {
    run_plerion(args, "k", "http://127.0.0.1:1")
}

#[tokio::test]
async fn test_cli_workload_scans_request_by_asset_id() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("POST", "/v1/tenant/workload/scans")
        .match_body(mockito::Matcher::Json(serde_json::json!({
            "integrationId": "0f9a1c3e-5b7d-4c21-9e8f-2a6b4d10c7f3",
            "assetId": "prn:assets:x"
        })))
        .with_status(200)
        .with_body(r#"{"scanId":"scan-1","status":"PENDING","executionId":"exec-1"}"#)
        .create_async()
        .await;

    let output = run_plerion(
        &[
            "workload-scans",
            "request",
            "--integration-id",
            "0f9a1c3e-5b7d-4c21-9e8f-2a6b4d10c7f3",
            "--asset-id",
            "prn:assets:x",
        ],
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("SCAN ID"), "{stdout}");
    assert!(stdout.contains("scan-1"));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_cli_workload_scans_request_by_resource() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("POST", "/v1/tenant/workload/scans")
        .match_body(mockito::Matcher::Json(serde_json::json!({
            "integrationId": "i-1",
            "resourceType": "ec2:image",
            "resourceRegion": "us-east-1",
            "resourceId": "ami-1"
        })))
        .with_status(200)
        .with_body(r#"{"scanId":"scan-2","status":"PENDING"}"#)
        .create_async()
        .await;

    let output = run_plerion(
        &[
            "workload-scans",
            "request",
            "--integration-id",
            "i-1",
            "--resource-type",
            "ec2:image",
            "--resource-region",
            "us-east-1",
            "--resource-id",
            "ami-1",
            "--output",
            "json",
        ],
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("\"scanId\": \"scan-2\""), "{stdout}");
    mock.assert_async().await;
}

/// An incomplete or mixed workload is rejected locally, before any HTTP call.
#[test]
fn test_cli_workload_scans_request_rejects_an_incomplete_target() {
    for (args, expected) in [
        (
            vec!["workload-scans", "request", "--integration-id", "i-1"],
            "Name the workload to scan",
        ),
        (
            vec![
                "workload-scans",
                "request",
                "--integration-id",
                "i-1",
                "--resource-id",
                "i-0",
            ],
            "all of --resource-type",
        ),
        (
            vec![
                "workload-scans",
                "request",
                "--integration-id",
                "i-1",
                "--asset-id",
                "a",
                "--resource-region",
                "us-east-1",
            ],
            "not both",
        ),
        (
            vec![
                "workload-scans",
                "request",
                "--integration-id",
                " ",
                "--asset-id",
                "a",
            ],
            "--integration-id must not be empty",
        ),
    ] {
        let output = run_plerion_offline(&args);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "expected failure for {args:?}");
        assert!(
            stderr.contains(expected),
            "for {args:?} stderr was: {stderr}"
        );
        assert!(
            !stderr.contains("Connection failed"),
            "for {args:?} an HTTP call was made"
        );
    }
}

#[test]
fn test_cli_workload_scans_request_rejects_an_unsupported_resource_type() {
    let output = run_plerion_offline(&[
        "workload-scans",
        "request",
        "--integration-id",
        "i-1",
        "--resource-type",
        "lambda:function",
        "--resource-region",
        "r",
        "--resource-id",
        "x",
    ]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(stderr.contains("invalid value"), "stderr was: {stderr}");
}

#[tokio::test]
async fn test_cli_workload_scans_get() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/tenant/workload/scans/scan-1")
        .with_status(200)
        .with_body(
            r#"{"id":"scan-1","type":"WORKLOAD","status":"STARTED","assetId":"prn:assets:x"}"#,
        )
        .create_async()
        .await;

    let output = run_plerion(
        &["workload-scans", "get", "scan-1"],
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("STARTED"), "{stdout}");
    assert!(stdout.contains("WORKLOAD"));
    mock.assert_async().await;
}

// --- risks get ---

#[tokio::test]
async fn test_cli_risks_get() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/v1/tenant/risks/risk-1")
        .match_query(mockito::Matcher::UrlEncoded(
            "fields".into(),
            "severityLevel".into(),
        ))
        .with_status(200)
        .with_body(r#"{"data":{"id":"risk-1","severityLevel":"CRITICAL"}}"#)
        .create_async()
        .await;

    let output = run_plerion(
        &[
            "risks",
            "get",
            "risk-1",
            "--fields",
            "severityLevel",
            "--output",
            "json",
        ],
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("CRITICAL"), "{stdout}");
    mock.assert_async().await;
}

/// The API answers an unknown ID with an empty object; the CLI says so.
#[tokio::test]
async fn test_cli_risks_get_unknown_id() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("GET", "/v1/tenant/risks/nope")
        .with_status(200)
        .with_body(r#"{"data":{}}"#)
        .create_async()
        .await;

    let output = run_plerion(&["risks", "get", "nope"], "test-key", &server.url());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(
        stderr.contains("Risk 'nope' not found"),
        "stderr was: {stderr}"
    );
}

// --- metrics query ---

const METRICS_BODY: &str = r#"{
    "data": [
        { "timestamp": "2026-08-01T00:00:00.000Z", "metrics": { "open_count": 3, "open_count_by_asset_group": 1.5 } }
    ],
    "meta": { "namespace": "risk", "metricNames": ["open_count", "open_count_by_asset_group"] }
}"#;

fn metrics_args<'a>(extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "metrics",
        "query",
        "--namespace",
        "risk",
        "--metric-names",
        "open_count, open_count_by_asset_group",
        "--interval",
        "86400",
        "--start",
        "2026-08-01T00:00:00Z",
        "--end",
        "2026-08-02T00:00:00Z",
        "--stat",
        "max",
    ];
    args.extend_from_slice(extra);
    args
}

#[tokio::test]
async fn test_cli_metrics_query_table_has_one_row_per_value() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("POST", "/v1/tenant/metrics")
        .match_body(mockito::Matcher::Json(serde_json::json!({
            "metric": { "namespace": "risk", "metricNames": ["open_count", "open_count_by_asset_group"] },
            "period": { "interval": 86400, "start": "2026-08-01T00:00:00Z", "end": "2026-08-02T00:00:00Z", "stat": "max" },
            "assetGroupIds": ["ag-1", "ag-2"]
        })))
        .with_status(200)
        .with_body(METRICS_BODY)
        .create_async()
        .await;

    let output = run_plerion(
        &metrics_args(&["--asset-group-ids", "ag-1,ag-2"]),
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("TIMESTAMP"), "{stdout}");
    assert!(stdout.contains("open_count_by_asset_group"));
    assert!(stdout.contains("1.5"));
    mock.assert_async().await;
}

/// JSON keeps the API's shape: one entry per interval with a metrics map.
#[tokio::test]
async fn test_cli_metrics_query_json_keeps_api_shape() {
    let mut server = Server::new_async().await;
    let _mock = server
        .mock("POST", "/v1/tenant/metrics")
        .with_status(200)
        .with_body(METRICS_BODY)
        .create_async()
        .await;

    let output = run_plerion(
        &metrics_args(&["--output", "json"]),
        "test-key",
        &server.url(),
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(value[0]["metrics"]["open_count"], 3);
}

#[test]
fn test_cli_metrics_query_rejects_bad_input_locally() {
    let bad_start = {
        let mut a = metrics_args(&[]);
        let i = a.iter().position(|x| *x == "2026-08-01T00:00:00Z").unwrap();
        a[i] = "yesterday";
        a
    };
    let reversed = {
        let mut a = metrics_args(&[]);
        let i = a.iter().position(|x| *x == "2026-08-01T00:00:00Z").unwrap();
        a[i] = "2026-08-03T00:00:00Z";
        a
    };
    let no_names = {
        let mut a = metrics_args(&[]);
        let i = a
            .iter()
            .position(|x| *x == "open_count, open_count_by_asset_group")
            .unwrap();
        a[i] = " , ";
        a
    };
    for (args, expected) in [
        (bad_start, "--start must be an ISO 8601 date-time"),
        (reversed, "--start must be before --end"),
        (no_names, "--metric-names must list at least one"),
        (
            metrics_args(&["--integration-ids", ","]),
            "--integration-ids must list at least one ID",
        ),
    ] {
        let output = run_plerion_offline(&args);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "expected failure for {args:?}");
        assert!(
            stderr.contains(expected),
            "for {args:?} stderr was: {stderr}"
        );
    }
}

#[test]
fn test_cli_metrics_query_rejects_an_out_of_range_interval() {
    let mut args = metrics_args(&[]);
    let i = args.iter().position(|x| *x == "86400").unwrap();
    args[i] = "60";
    let output = run_plerion_offline(&args);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(stderr.contains("--interval"), "stderr was: {stderr}");
}

#[test]
fn test_help_does_not_print_the_api_key() {
    let output = Command::new(env!("CARGO_BIN_EXE_plerion"))
        .arg("--help")
        .env("PLERION_API_KEY", "plerion_tak_secret_value")
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("PLERION_API_KEY"), "{stdout}");
    assert!(!stdout.contains("plerion_tak_secret_value"), "{stdout}");
}

// --- API region and cloud region filter are separate flags ---

/// Runs a list command with `--region sg1` and checks the request carries no
/// `regions` filter.
async fn assert_api_region_sends_no_filter(path: &str, args: &[&str]) {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", path)
        .match_query(mockito::Matcher::Exact("perPage=50".to_string()))
        .with_status(200)
        .with_body(findings_body())
        .create_async()
        .await;

    let output = run_plerion(args, "test-key", &server.url());
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

/// Runs a list command with `--cloud-region` and checks the request filters
/// by that cloud region.
async fn assert_cloud_region_filters(path: &str, args: &[&str]) {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", path)
        .match_query(mockito::Matcher::UrlEncoded(
            "regions".to_string(),
            "us-east-1,ap-southeast-2".to_string(),
        ))
        .with_status(200)
        .with_body(findings_body())
        .create_async()
        .await;

    let output = run_plerion(args, "test-key", &server.url());
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    mock.assert_async().await;
}

#[tokio::test]
async fn test_cli_api_region_does_not_filter_findings() {
    assert_api_region_sends_no_filter(
        "/v1/tenant/findings",
        &["--region", "sg1", "findings", "list", "--output", "json"],
    ).await;
}

#[tokio::test]
async fn test_cli_api_region_does_not_filter_assets() {
    assert_api_region_sends_no_filter(
        "/v1/tenant/assets",
        &["--region", "sg1", "assets", "list", "--output", "json"],
    ).await;
}

#[tokio::test]
async fn test_cli_api_region_does_not_filter_vulnerabilities() {
    assert_api_region_sends_no_filter(
        "/v1/tenant/vulnerabilities",
        &["--region", "sg1", "vulnerabilities", "list", "--output", "json"],
    ).await;
}

#[tokio::test]
async fn test_cli_findings_list_cloud_region_filter() {
    assert_cloud_region_filters(
        "/v1/tenant/findings",
        &["findings", "list", "--cloud-region", "us-east-1,ap-southeast-2", "--output", "json"],
    ).await;
}

#[tokio::test]
async fn test_cli_assets_list_cloud_region_filter() {
    assert_cloud_region_filters(
        "/v1/tenant/assets",
        &["assets", "list", "--cloud-region", "us-east-1,ap-southeast-2", "--output", "json"],
    ).await;
}

#[tokio::test]
async fn test_cli_vulnerabilities_list_cloud_region_filter() {
    assert_cloud_region_filters(
        "/v1/tenant/vulnerabilities",
        &["vulnerabilities", "list", "--cloud-region", "us-east-1,ap-southeast-2", "--output", "json"],
    ).await;
}

#[tokio::test]
async fn test_cli_cloud_region_filter_keeps_the_api_region() {
    // A cloud region must not be read as the API region, which is validated
    // when no endpoint URL is set.
    let binary = env!("CARGO_BIN_EXE_plerion");
    let home = tempfile::tempdir().unwrap();
    let output = Command::new(binary)
        .args(["findings", "list", "--cloud-region", "us-east-1"])
        .env("HOME", home.path())
        .env("PLERION_API_KEY", "test-key")
        .env("PLERION_REGION", "au")
        .env_remove("PLERION_ENDPOINT_URL")
        .env("NO_COLOR", "1")
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env("HTTP_PROXY", "http://127.0.0.1:9")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("Invalid region"), "{stderr}");
    assert!(!stderr.contains("unexpected argument"), "{stderr}");
}
