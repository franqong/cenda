use std::process::{Command, Output};

// Ejecuta el binario compilado por Cargo y captura stdout, stderr y código.
fn run_cenda(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cenda"))
        .args(args)
        .output()
        .expect("cenda should start")
}

#[test]
fn help_option_shows_usage_and_supported_flags() {
    let output = run_cenda(&["--help"]);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains("Usage: cenda"));
    assert!(stdout.contains("--json"));
    assert!(stdout.contains("--verbose"));
}

#[test]
fn version_option_shows_package_version() {
    let output = run_cenda(&["--version"]);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn default_run_renders_all_categories_and_summary() {
    let output = run_cenda(&[]);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("[USERS]"));
    assert!(stdout.contains("[PERMISSIONS]"));
    assert!(stdout.contains("[SSH]"));
    assert!(stdout.contains("Summary"));
    assert!(output.status.code().is_some_and(|code| code <= 1));
}

#[test]
fn json_run_emits_parseable_report_with_matching_exit_code() {
    let output = run_cenda(&["--json"]);
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout should contain valid JSON");
    let warnings = report["summary"]["warn"]
        .as_u64()
        .expect("report should include a warning count");
    let expected_code = if warnings > 0 { 1 } else { 0 };

    assert_eq!(report["tool"], "cenda");
    assert_eq!(report["schema_version"], 1);
    assert_eq!(output.status.code(), Some(expected_code));
}

#[test]
fn verbose_run_includes_check_ids_and_progress() {
    let output = run_cenda(&["--verbose"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stdout.contains("(passwd_entry_count)"));
    assert!(stderr.contains("Running read-only checks"));
    assert!(stderr.contains("Completed "));
}
