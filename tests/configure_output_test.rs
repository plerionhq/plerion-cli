#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use mockito::{Server, ServerGuard};
use tempfile::TempDir;

fn configure(home: &Path, output_answer: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_plerion"))
        .arg("configure")
        .env("HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to execute plerion binary");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("\ndummy-key\n\n{output_answer}\n").as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn home_with_config(config: &str) -> TempDir {
    let home = TempDir::new().unwrap();
    let dir = home.path().join(".plerion");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("credentials"), "[default]\napi_key = dummy-key\n").unwrap();
    fs::write(dir.join("config"), config).unwrap();
    home
}

async fn findings_server() -> ServerGuard {
    let mut server = Server::new_async().await;
    server
        .mock("GET", "/v1/tenant/findings")
        .match_query(mockito::Matcher::Any)
        .with_header("Content-Type", "application/json")
        .with_body(r#"{"data":[],"meta":{"perPage":50,"hasNextPage":false}}"#)
        .create_async()
        .await;
    server
}

fn list_findings(home: &Path, url: &str, extra: &[&str]) -> (String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_plerion"))
        .args(["findings", "list"])
        .args(extra)
        .env("HOME", home)
        .env("PLERION_ENDPOINT_URL", url)
        .env_remove("PLERION_API_KEY")
        .env_remove("PLERION_PROFILE")
        .output()
        .expect("failed to execute plerion binary");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    (String::from_utf8(output.stdout).unwrap(), stderr)
}

#[test]
fn test_configure_rejects_unknown_output_format() {
    let home = TempDir::new().unwrap();
    let result = configure(home.path(), "xml");
    assert!(!result.status.success());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(
        stderr.contains("Invalid output format 'xml'. Valid: table, json, yaml, text"),
        "{stderr}"
    );
    assert!(!home.path().join(".plerion").exists());
}

#[test]
fn test_configure_saves_valid_output_format() {
    for (answer, saved) in [("json", "json"), ("YAML", "yaml"), ("", "table")] {
        let home = TempDir::new().unwrap();
        assert!(configure(home.path(), answer).status.success());
        let config = fs::read_to_string(home.path().join(".plerion/config")).unwrap();
        assert!(config.contains(&format!("output={saved}")), "{config}");
    }
}

#[tokio::test]
async fn test_unknown_output_format_in_config_warns_and_uses_table() {
    let server = findings_server().await;
    let home = home_with_config("[default]\noutput = xml\n");
    let (stdout, stderr) = list_findings(home.path(), &server.url(), &[]);
    assert!(
        stderr.contains("Warning: Invalid output format 'xml' in profile 'default'"),
        "{stderr}"
    );
    assert!(!stdout.contains("Warning"), "{stdout}");
    assert_ne!(stdout.trim(), "[]");
}

#[tokio::test]
async fn test_no_output_format_warning_when_config_value_is_not_used() {
    let server = findings_server().await;
    let home = home_with_config("[default]\noutput = xml\n");
    let (stdout, stderr) = list_findings(home.path(), &server.url(), &["--output", "json"]);
    assert_eq!(stderr, "");
    assert_eq!(stdout.trim(), "[]");
}

#[tokio::test]
async fn test_no_output_format_warning_for_valid_or_empty_value() {
    let server = findings_server().await;
    for config in ["[default]\noutput = json\n", "[default]\noutput =\n", "[default]\n"] {
        let home = home_with_config(config);
        let (_, stderr) = list_findings(home.path(), &server.url(), &[]);
        assert_eq!(stderr, "", "{config}");
    }
}
