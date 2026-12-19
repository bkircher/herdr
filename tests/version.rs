use std::process::Command;

#[test]
fn version_flag_reports_version_and_build_commit() {
    let result = Command::new(env!("CARGO_BIN_EXE_herdr"))
        .arg("--version")
        .env_remove("HERDR_ENV")
        .env_remove("HERDR_PANE_ID")
        .env_remove("HERDR_SESSION")
        .output()
        .expect("run herdr");

    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    let stdout = String::from_utf8(result.stdout).expect("utf8 stdout");
    let line = stdout.trim_end();
    assert!(
        line.starts_with("herdr "),
        "unexpected version output: {line}"
    );
    assert!(
        line.contains(env!("CARGO_PKG_VERSION")),
        "missing base version: {line}"
    );
    // Preview build ids already end with the short sha; other builds
    // append it in parentheses, matching pas-cli.
    assert!(
        line.ends_with(env!("GIT_COMMIT_SHA"))
            || line.ends_with(&format!("({})", env!("GIT_COMMIT_SHA"))),
        "missing commit sha: {line}"
    );
}
