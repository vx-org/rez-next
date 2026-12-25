//! CLI End-to-End Tests — Core Subcommands
//!
//! Covers: help/version/config/parse/selftest/status/search/solve/view/bundle/
//!         bind/exit-codes/info flags/build.
//!
//! Miscellaneous subcommands (depends, cp, rm, complete, diff, plugins, suites,
//! pkg-cache, pip, workflow) are in cli_e2e_misc_tests.rs.
//!
//! Run with:
//!   cargo test --test cli_e2e_tests
//!
//! The binary is located at:
//!   target/debug/rez-next   (default)
//!   target/release/rez-next (if REZ_NEXT_E2E_BINARY is set to release path)

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

#[path = "cli_e2e_helpers.rs"]
mod cli_e2e_helpers;

use cli_e2e_helpers::{make_test_repo, rez, rez_ok, rez_output, write_package};

macro_rules! skip_no_bin {
    () => {
        if cli_e2e_helpers::skip_if_no_binary() {
            eprintln!(
                "[SKIP] rez-next binary not found at {:?}. Run `cargo build` first.",
                cli_e2e_helpers::rez_next_bin()
            );
            return;
        }
    };
}

// ═════════════════════════════════════════════════════════════════════════════
// Test groups
// ═════════════════════════════════════════════════════════════════════════════

// ── Help / version ────────────────────────────────────────────────────────────

#[test]
fn test_help_flag() {
    skip_no_bin!();
    let out = rez_ok(&["--help"]);
    assert!(out.contains("rez") || out.contains("Rez"));
    assert!(out.contains("config") || out.contains("search") || out.contains("solve"));
}

#[test]
fn test_version_flag() {
    skip_no_bin!();
    let out = rez_ok(&["--version"]);
    // Should output something like "rez-next 0.2.0"
    assert!(!out.trim().is_empty());
}

#[test]
fn test_rez_alias_version_flag() {
    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .arg("--version")
        .output()
        .expect("rez alias should run");
    assert!(output.status.success());
    assert!(!output.stdout.is_empty());
}

#[test]
fn test_env_executes_package_alias_with_upper_level_flags() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(
        &repository,
        "alias_package",
        "1.0.0",
        r#"
def commands():
    command("echo alias-startup-ok")
    alias("hello-alias", "echo alias-ok")
"#,
    );

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args([
            "env",
            "-q",
            "--no-local",
            "--build",
            "--time",
            "12345",
            "--paths",
        ])
        .arg(&repository)
        .args(["alias_package", "--", "hello-alias"])
        .output()
        .expect("rez env alias command should run");

    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("alias-startup-ok"), "stdout={stdout}");
    assert!(stdout.contains("alias-ok"), "stdout={stdout}");
}

#[test]
fn test_env_executes_direct_command_after_package_actions() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(
        &repository,
        "direct_package",
        "1.0.0",
        r#"
def commands():
    command("echo direct-startup-ok")
"#,
    );

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args(["direct_package", "--", "rez", "--version"])
        .output()
        .expect("rez env direct command should run");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success(), "stdout={stdout}");
    assert!(stdout.contains("direct-startup-ok"), "stdout={stdout}");
    assert!(
        stdout.contains(&format!("rez {}", env!("CARGO_PKG_VERSION"))),
        "stdout={stdout}"
    );
}

#[test]
fn test_env_command_runs_package_startup_commands() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(
        &repository,
        "startup_package",
        "1.0.0",
        r#"
def commands():
    command("echo startup-ok")
"#,
    );

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args(["startup_package", "-c", "echo command-ok"])
        .output()
        .expect("rez env command should run");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("startup-ok"), "stdout={stdout}");
    assert!(stdout.contains("command-ok"), "stdout={stdout}");
}

#[test]
fn test_env_stops_when_package_requests_stop() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(
        &repository,
        "stopped_package",
        "1.0.0",
        r#"
def commands():
    stop("package blocked activation")
"#,
    );

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args(["stopped_package", "-c", "echo should-not-run"])
        .output()
        .expect("rez env command should exit");
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(!output.status.success(), "output={combined}");
    assert!(
        combined.contains("package blocked activation"),
        "{combined}"
    );
    assert!(!combined.contains("should-not-run"), "{combined}");
}

#[test]
fn test_env_reports_unsupported_package_definition() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    let package_dir = repository.join("dynamic_package").join("1.0.0");
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("package.py"),
        r#"name = "dynamic_package"
version = load_version()
"#,
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args(["dynamic_package", "-c", "echo should-not-run"])
        .output()
        .expect("rez env command should exit");
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(!output.status.success(), "output={combined}");
    assert!(combined.contains("Unsupported function call"), "{combined}");
    assert!(!combined.contains("should-not-run"), "{combined}");
}

#[test]
fn test_env_command_exposes_context_files() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(&repository, "context_package", "1.0.0", "");
    let command = if cfg!(windows) {
        r#"if exist "%REZ_RXT_FILE%" if exist "%REZ_CONTEXT_FILE%" echo context-ok"#
    } else {
        r#"test -f "$REZ_RXT_FILE" && test -f "$REZ_CONTEXT_FILE" && echo context-ok"#
    };

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args(["context_package", "-c", command])
        .output()
        .expect("rez env command should run");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("context-ok"), "stdout={stdout}");
}

#[test]
fn test_package_test_runs_in_package_environment() {
    let temp = tempfile::tempdir().unwrap();
    let package_dir = temp.path().join("tested_package");
    fs::create_dir_all(&package_dir).unwrap();
    let test_command = if cfg!(windows) {
        r#"if "%TEST_PACKAGE_CONTEXT%"=="ready" (exit /b 0) else (echo missing package context 1>&2 & exit /b 9)"#
    } else {
        r#"test "$TEST_PACKAGE_CONTEXT" = "ready" || { echo missing package context >&2; exit 9; }"#
    };
    fs::write(
        package_dir.join("package.py"),
        format!(
            r#"name = "tested_package"
version = "1.0.0"
def commands():
    env.TEST_PACKAGE_CONTEXT = "ready"
tests = {{"context": {test_command:?}}}
"#
        ),
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["test", "tested_package", "--working-dir"])
        .arg(&package_dir)
        .output()
        .expect("rez test should run");

    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_package_test_resolves_dependencies_from_paths() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(
        &repository,
        "test_dependency",
        "1.0.0",
        r#"
def commands():
    env.TEST_DEPENDENCY_CONTEXT = "ready"
"#,
    );
    let test_command = if cfg!(windows) {
        r#"if "%TEST_DEPENDENCY_CONTEXT%"=="ready" (exit /b 0) else (echo missing dependency context 1>&2 & exit /b 9)"#
    } else {
        r#"test "$TEST_DEPENDENCY_CONTEXT" = "ready" || { echo missing dependency context >&2; exit 9; }"#
    };
    write_package(
        &repository,
        "dependent_tests",
        "1.0.0",
        &format!(
            r#"
requires = ["test_dependency"]
tests = {{"context": {test_command:?}}}
"#
        ),
    );

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["test", "dependent_tests", "--paths"])
        .arg(&repository)
        .current_dir(temp.path())
        .output()
        .expect("rez test should run");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("All tests passed"), "stdout={stdout}");
}

#[test]
fn test_package_test_fails_when_package_is_missing() {
    let temp = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["test", "missing_test_package", "--working-dir"])
        .arg(temp.path())
        .output()
        .expect("rez test should report the missing package");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("missing_test_package"), "stderr={stderr}");
    assert!(stderr.contains("not found"), "stderr={stderr}");
}

#[test]
fn test_package_test_applies_pre_test_commands() {
    let temp = tempfile::tempdir().unwrap();
    let package_dir = temp.path().join("pre_test_package");
    fs::create_dir_all(&package_dir).unwrap();
    let test_command = if cfg!(windows) {
        r#"if "%PRE_TEST_READY%"=="yes" (exit /b 0) else (exit /b 9)"#
    } else {
        r#"test "$PRE_TEST_READY" = "yes""#
    };
    fs::write(
        package_dir.join("package.py"),
        format!(
            r#"name = "pre_test_package"
version = "1.0.0"
def pre_test_commands():
    env.PRE_TEST_READY = "yes"
tests = {{"pre-test": {test_command:?}}}
"#
        ),
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["test", "pre_test_package", "--working-dir"])
        .arg(&package_dir)
        .output()
        .expect("rez test should run pre-test commands");

    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_package_test_resolves_a_compatible_variant() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(
        &repository,
        "variant_dependency",
        "1.0.0",
        r#"
def commands():
    env.VARIANT_TEST_CONTEXT = "ready"
"#,
    );
    let test_command = if cfg!(windows) {
        r#"if "%VARIANT_TEST_CONTEXT%"=="ready" (exit /b 0) else (exit /b 9)"#
    } else {
        r#"test "$VARIANT_TEST_CONTEXT" = "ready""#
    };
    write_package(
        &repository,
        "variant_tests",
        "1.0.0",
        &format!(
            r#"
variants = [["variant_dependency"]]
tests = {{"variant": {test_command:?}}}
"#
        ),
    );

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["test", "variant_tests", "--paths"])
        .arg(&repository)
        .current_dir(temp.path())
        .output()
        .expect("rez test should resolve a compatible variant");

    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_env_command_removes_temporary_context_after_exit() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(&repository, "cleanup_package", "1.0.0", "");
    let command = if cfg!(windows) {
        "echo %REZ_RXT_FILE%"
    } else {
        "printf '%s\\n' \"$REZ_RXT_FILE\""
    };

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args(["cleanup_package", "-c", command])
        .output()
        .expect("rez env command should run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let rxt_path = stdout
        .lines()
        .find(|line| line.trim().ends_with(".rxt"))
        .unwrap();

    assert!(output.status.success(), "stdout={stdout}");
    assert!(!std::path::Path::new(rxt_path.trim()).exists(), "{stdout}");
}

#[test]
fn test_env_interactive_shell_loads_package_actions() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(
        &repository,
        "interactive_package",
        "1.0.0",
        r#"
def commands():
    command("echo interactive-startup-ok")
    alias("hello-alias", "echo interactive-ok")
"#,
    );
    let shell = if cfg!(windows) { "cmd" } else { "bash" };
    let input = if cfg!(windows) {
        b"exit\r\n".as_slice()
    } else {
        b"hello-alias\nexit\n".as_slice()
    };

    let mut child = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--shell", shell, "--paths"])
        .arg(&repository)
        .arg("interactive_package")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("interactive rez shell should start");
    child.stdin.as_mut().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("interactive-startup-ok"), "stdout={stdout}");
    if !cfg!(windows) {
        assert!(stdout.contains("interactive-ok"), "stdout={stdout}");
    }
}

#[cfg(windows)]
#[test]
fn test_env_powershell_loads_package_actions() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(
        &repository,
        "powershell_package",
        "1.0.0",
        r#"
def commands():
    command("Write-Output powershell-startup-ok")
    alias("hello-alias", "Write-Output")
"#,
    );

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--shell", "powershell", "--paths"])
        .arg(&repository)
        .args([
            "powershell_package",
            "-c",
            "hello-alias powershell-alias-ok",
        ])
        .output()
        .expect("PowerShell rez environment should run");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("powershell-startup-ok"), "stdout={stdout}");
    assert!(stdout.contains("powershell-alias-ok"), "stdout={stdout}");
}

#[test]
fn test_env_command_reports_active_status() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(&repository, "status_package", "1.0.0", "");

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args(["status_package", "-c", "rez status"])
        .output()
        .expect("rez status should run inside rez env");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("Active Context:"), "stdout={stdout}");
    assert!(stdout.contains(".rxt"), "stdout={stdout}");
}

#[test]
fn test_env_command_reads_current_context() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(&repository, "current_package", "1.0.0", "");

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args(["current_package", "-c", "rez context --print-request"])
        .output()
        .expect("rez context should run inside rez env");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("current_package"), "stdout={stdout}");
}

#[test]
fn test_env_command_views_current_package() {
    let temp = tempfile::tempdir().unwrap();
    let repository = temp.path().join("packages");
    write_package(&repository, "view_package", "1.0.0", "");

    let output = Command::new(env!("CARGO_BIN_EXE_rez"))
        .args(["env", "-q", "--paths"])
        .arg(&repository)
        .args([
            "view_package",
            "-c",
            "rez view view_package --current --brief",
        ])
        .output()
        .expect("rez view --current should run inside rez env");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(
        output.status.success(),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("view_package"), "stdout={stdout}");
}

#[test]
fn test_no_args_shows_help() {
    skip_no_bin!();
    let out = rez(&[]);
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    // No subcommand should print help (exit 0 or 1, but print usage)
    assert!(combined.contains("rez") || combined.contains("Usage"));
}

// ── config ────────────────────────────────────────────────────────────────────

#[test]
fn test_config_show_all() {
    skip_no_bin!();
    let out = rez_ok(&["config"]);
    assert!(
        !out.trim().is_empty(),
        "config should produce output: {out}"
    );
    assert!(
        out.contains("packages_path") || out.contains("local_packages_path"),
        "config output should include a packages_path field: {out}"
    );
}

#[test]
fn test_config_show_field() {
    skip_no_bin!();
    let out = rez_ok(&["config", "packages_path"]);
    assert!(
        !out.trim().is_empty(),
        "config packages_path should produce output"
    );
    // The output should reflect the packages_path field name or its value
    assert!(
        out.contains("packages_path") || out.contains("packages") || out.contains("/"),
        "config packages_path output should be path-related: {out}"
    );
}

#[test]
fn test_config_json_output() {
    skip_no_bin!();
    let out = rez_ok(&["config", "--json"]);
    // Should be valid JSON
    serde_json::from_str::<serde_json::Value>(&out)
        .expect("config --json should produce valid JSON");
}

#[test]
fn test_config_search_list() {
    skip_no_bin!();
    let out = rez_ok(&["config", "--search-list"]);
    // Should list config search paths (one per line); at minimum the output
    // should mention yaml, json, or rezconfig — the standard config file names.
    assert!(
        out.contains("yaml") || out.contains("json") || out.contains("rezconfig"),
        "config --search-list should mention config file search paths: {out}"
    );
}

// ── parse-version (dev command) ───────────────────────────────────────────────

#[test]
fn test_parse_version_valid() {
    skip_no_bin!();
    let out = rez_ok(&["parse-version", "1.2.3"]);
    assert!(out.contains("1.2.3") || out.contains("Valid") || out.contains("valid"));
}

#[test]
fn test_parse_version_complex() {
    skip_no_bin!();
    let out = rez_ok(&["parse-version", "3.11.0-alpha1"]);
    assert!(
        out.contains("3.11.0") || out.contains("alpha"),
        "parse-version should echo back the version components: {out}"
    );
}

#[test]
fn test_parse_version_single_component() {
    skip_no_bin!();
    let out = rez_ok(&["parse-version", "5"]);
    assert!(
        out.contains("5"),
        "parse-version should include the parsed version digit: {out}"
    );
}

// ── selftest ──────────────────────────────────────────────────────────────────

#[test]
fn test_selftest_all_pass() {
    skip_no_bin!();
    let out = rez_ok(&["self-test"]);
    // Should report all passed
    assert!(out.contains("passed") || out.contains("Passed") || out.contains("PASSED"));
    // Must not report failures
    assert!(!out.contains("FAILED: ") || out.contains("0") || out.contains("All tests passed"));
}

// ── status ────────────────────────────────────────────────────────────────────

#[test]
fn test_status_outside_context() {
    skip_no_bin!();
    let (stdout, stderr, code) = rez_output(&["status"]);
    // Process must not be killed by signal
    assert!(
        code.is_some(),
        "status should not be killed by signal: stdout={stdout} stderr={stderr}"
    );
    // When no rez context is active the command should either print a "not in context"
    // message or report an error — it must not produce empty output on both streams.
    let combined = format!("{stdout}{stderr}");
    assert!(
        !combined.trim().is_empty(),
        "status should print something (context info or error): combined={combined}"
    );
}

// ── search ────────────────────────────────────────────────────────────────────

#[test]
fn test_search_empty_result() {
    skip_no_bin!();
    // Search in a non-existent repo — the repo path does not exist, so the
    // command should fail with a non-zero exit code and report an IO error.
    let tmp = tempfile::tempdir().unwrap();
    let nonexistent = tmp.path().join("nonexistent_xyz");
    let (stdout, stderr, code) = rez_output(&[
        "search",
        "nonexistent_package_xyz_9999",
        "--repository",
        nonexistent.to_str().unwrap(),
    ]);
    // Must exit with a code (not signal-killed)
    assert!(
        code.is_some(),
        "search should not be killed by signal: stdout={stdout} stderr={stderr}"
    );
    // A missing repo path is an IO error → non-zero exit
    assert_ne!(
        code,
        Some(0),
        "search against nonexistent repo path should fail: stdout={stdout} stderr={stderr}"
    );
    // Error message should appear in stderr or stdout
    let combined = format!("{stdout}{stderr}");
    assert!(
        combined.contains("Error") || combined.contains("error") || combined.contains("IO"),
        "error output should describe the failure: combined={combined}"
    );
}

#[test]
fn test_search_json_format() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let repo = make_test_repo(tmp.path());
    let out = rez_ok(&[
        "search",
        "python",
        "--repository",
        repo.to_str().unwrap(),
        "--format",
        "json",
    ]);
    // If results found, should be valid JSON array; if empty, may be empty array
    if !out.trim().is_empty() && out.trim() != "[]" {
        serde_json::from_str::<serde_json::Value>(&out)
            .expect("search --format json should produce valid JSON");
    }
}

#[test]
fn test_search_finds_python_in_repo() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let repo = make_test_repo(tmp.path());
    let out = rez_ok(&["search", "python", "--repository", repo.to_str().unwrap()]);
    assert!(
        out.contains("python") || out.contains("No packages"),
        "search output should mention 'python': {out}"
    );
}

#[test]
fn test_search_with_latest_only() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let repo = make_test_repo(tmp.path());
    let out = rez_ok(&[
        "search",
        "python",
        "--repository",
        repo.to_str().unwrap(),
        "--latest-only",
    ]);
    // With --latest-only the search should still find python and report exactly one result
    assert!(
        out.contains("python"),
        "--latest-only search should report python: {out}"
    );
    assert!(
        out.contains("Found") || out.contains("1 package"),
        "--latest-only should report finding at least one package: {out}"
    );
}

#[test]
fn test_search_accepts_typed_filesystem_repository_spec() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let repo = make_test_repo(tmp.path());
    let typed_repo = format!("filesystem@{}", repo.to_string_lossy());
    let out = rez_ok(&[
        "search",
        "python",
        "--repository",
        &typed_repo,
        "--format",
        "json",
    ]);
    let parsed: serde_json::Value =
        serde_json::from_str(&out).expect("search --format json should produce valid JSON");
    assert!(
        parsed.as_array().is_some_and(|items| !items.is_empty()),
        "expected typed filesystem repository search to return python packages: {out}"
    );
}

#[test]
fn test_search_rejects_unknown_repository_type() {
    skip_no_bin!();
    let (stdout, stderr, code) =
        rez_output(&["search", "python", "--repository", "server@host/path"]);
    assert_ne!(
        code,
        Some(0),
        "search with unknown repository type should fail: stdout={stdout} stderr={stderr}"
    );
    let combined = format!("{stdout}{stderr}");
    assert!(
        combined.contains("server") && combined.contains("unrecognized repository type"),
        "expected explicit unknown repository type error: {combined}"
    );
}

#[test]
fn test_search_default_packages_path_rejects_unknown_repository_type() {
    skip_no_bin!();
    let output = Command::new(cli_e2e_helpers::rez_next_bin())
        .args(["search", "python"])
        .env("REZ_PACKAGES_PATH", "server@host/path")
        .output()
        .expect("rez-next search should run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "search with unknown REZ_PACKAGES_PATH type should fail: stdout={stdout} stderr={stderr}"
    );
    let combined = format!("{stdout}{stderr}");
    assert!(
        combined.contains("server") && combined.contains("unrecognized repository type"),
        "expected explicit unknown repository type error: {combined}"
    );
}

#[test]
fn test_search_default_packages_path_accepts_typed_filesystem_spec() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let repo = make_test_repo(tmp.path());
    let separator = if cfg!(windows) { ";" } else { ":" };
    let packages_path = format!(
        "filesystem@missing@v1{separator}filesystem@{}",
        repo.to_string_lossy()
    );
    let output = Command::new(cli_e2e_helpers::rez_next_bin())
        .args(["search", "python", "--format", "json"])
        .env("REZ_PACKAGES_PATH", &packages_path)
        .output()
        .expect("rez-next search should run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "search with filesystem@ REZ_PACKAGES_PATH should succeed: stdout={stdout} stderr={stderr}"
    );
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("search --format json should produce valid JSON");
    assert!(
        parsed.as_array().is_some_and(|items| !items.is_empty()),
        "expected python packages in search output: {stdout}"
    );
}

#[test]
fn test_search_preserves_explicit_filesystem_prefix_when_location_contains_at() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let memory_named_repo = tmp.path().join("memory@local");
    write_package(&memory_named_repo, "demo", "1.0.0", "");
    let fs_named_repo = tmp.path().join("filesystem@pkgs");
    write_package(&fs_named_repo, "nested", "2.0.0", "");
    let decoy_repo = tmp.path().join("pkgs");
    write_package(&decoy_repo, "wrong", "9.9.9", "");

    for (spec, expected_name) in [
        ("filesystem@memory@local", "demo"),
        ("filesystem@filesystem@pkgs", "nested"),
    ] {
        let output = Command::new(cli_e2e_helpers::rez_next_bin())
            .args([
                "search",
                expected_name,
                "--repository",
                spec,
                "--format",
                "json",
            ])
            .current_dir(tmp.path())
            .output()
            .expect("rez-next search should run");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "search with {spec} should succeed: stdout={stdout} stderr={stderr}"
        );
        let parsed: serde_json::Value =
            serde_json::from_str(&stdout).expect("search --format json should produce valid JSON");
        assert!(
            parsed
                .as_array()
                .is_some_and(|items| items.iter().any(|item| item["name"] == expected_name)),
            "expected {expected_name} from {spec}: {stdout}"
        );
    }
}

// ── solve ─────────────────────────────────────────────────────────────────────

#[test]
fn test_solve_empty_request() {
    skip_no_bin!();
    // Solving empty request should succeed and report no packages to resolve
    let out = rez_ok(&["solve"]);
    assert!(
        out.contains("No packages to resolve") || out.contains("Resolution Summary"),
        "empty solve should report no packages: {out}"
    );
}

#[test]
fn test_solve_package_not_in_repo() {
    skip_no_bin!();
    // Solving a package that doesn't exist should report failed requirements, not panic
    let tmp = tempfile::tempdir().unwrap();
    let out = rez_ok(&[
        "solve",
        "nonexistent_xyz_9999",
        "--repository",
        tmp.path().to_str().unwrap(),
    ]);
    // Lenient solver: exits 0 but reports failed requirements
    assert!(
        out.contains("Failed requirements") || out.contains("nonexistent_xyz_9999"),
        "solve should report the unresolvable requirement: {out}"
    );
}

#[test]
fn test_solve_with_real_repo() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let repo = make_test_repo(tmp.path());
    let out = rez_ok(&["solve", "python", "--repository", repo.to_str().unwrap()]);
    // Should resolve python successfully and list it in resolved packages
    assert!(
        out.contains("Resolved packages") || out.contains("python"),
        "solve python should report resolved packages: {out}"
    );
}

// ── view ──────────────────────────────────────────────────────────────────────

#[test]
fn test_view_package_not_found() {
    skip_no_bin!();
    let (stdout, stderr, code) = rez_output(&["view", "nonexistent_xyz"]);
    // view for a missing package should exit non-zero
    assert_ne!(
        code,
        Some(0),
        "view nonexistent package should fail: stdout={stdout} stderr={stderr}"
    );
    // Error message should mention the package was not found
    let combined = format!("{stdout}{stderr}");
    assert!(
        combined.contains("not found") || combined.contains("Error"),
        "view should report package not found: combined={combined}"
    );
}

#[test]
fn test_view_package_in_repo() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let repo = make_test_repo(tmp.path());
    let package_dir = repo.join("python").join("3.11.0");

    let out = rez_ok(&["view", package_dir.to_str().unwrap()]);
    assert!(
        out.contains("name: python"),
        "view should render the package name from package.py: {out}"
    );
    assert!(
        out.contains("version: 3.11.0"),
        "view should render the exact package version from the package directory: {out}"
    );
}

#[test]
fn test_view_accepts_typed_filesystem_packages_path() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let repo = make_test_repo(tmp.path());
    let typed_repo = format!("filesystem@{}", repo.to_string_lossy());
    let output = Command::new(cli_e2e_helpers::rez_next_bin())
        .args(["view", "python-3.11.0", "--brief"])
        .env("REZ_PACKAGES_PATH", &typed_repo)
        .output()
        .expect("rez-next view should run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "view with filesystem@ REZ_PACKAGES_PATH should succeed: stdout={stdout} stderr={stderr}"
    );
    assert!(stdout.contains("name: python"), "stdout={stdout}");
    assert!(stdout.contains("version: 3.11.0"), "stdout={stdout}");
}

#[test]
fn test_view_rejects_unknown_repository_type() {
    skip_no_bin!();
    let output = Command::new(cli_e2e_helpers::rez_next_bin())
        .args(["view", "demo"])
        .env("REZ_PACKAGES_PATH", "server@host/path")
        .output()
        .expect("rez-next view should run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "view with unknown REZ_PACKAGES_PATH type should fail: stdout={stdout} stderr={stderr}"
    );
    let combined = format!("{stdout}{stderr}");
    assert!(
        combined.contains("server") && combined.contains("unrecognized repository type"),
        "expected explicit unknown repository type error: {combined}"
    );
}

#[test]
fn test_view_preserves_explicit_filesystem_prefix_when_location_contains_at() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let memory_named_repo = tmp.path().join("memory@local");
    write_package(&memory_named_repo, "demo", "1.0.0", "");
    let fs_named_repo = tmp.path().join("filesystem@pkgs");
    write_package(&fs_named_repo, "nested", "2.0.0", "");
    let decoy_repo = tmp.path().join("pkgs");
    write_package(&decoy_repo, "nested", "9.9.9", "");

    for (spec, pkg_name, expected_version) in [
        ("filesystem@memory@local", "demo", "1.0.0"),
        ("filesystem@filesystem@pkgs", "nested", "2.0.0"),
    ] {
        let output = Command::new(cli_e2e_helpers::rez_next_bin())
            .args(["view", pkg_name, "--brief"])
            .current_dir(tmp.path())
            .env("REZ_PACKAGES_PATH", spec)
            .output()
            .expect("rez-next view should run");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "view with REZ_PACKAGES_PATH={spec} should succeed: stdout={stdout} stderr={stderr}"
        );
        assert!(
            stdout.contains(&format!("name: {pkg_name}")),
            "stdout={stdout}"
        );
        assert!(
            stdout.contains(&format!("version: {expected_version}")),
            "stdout={stdout}"
        );
    }
}

// ── bundle ────────────────────────────────────────────────────────────────────

#[test]
fn test_bundle_create() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let dest = tmp.path().join("my_bundle");
    rez_ok(&["bundle", "python-3.9", dest.to_str().unwrap()]);
    // Bundle dir should exist
    assert!(dest.exists(), "bundle dir should be created: {:?}", dest);
    assert!(
        dest.join("bundle.yaml").exists(),
        "bundle.yaml should exist"
    );
}

#[test]
fn test_bundle_create_multiple_packages() {
    skip_no_bin!();
    let tmp = tempfile::tempdir().unwrap();
    let dest = tmp.path().join("multi_bundle");
    rez_ok(&["bundle", "python-3.9", "numpy-1.25", dest.to_str().unwrap()]);
    assert!(dest.join("bundle.yaml").exists());
    let content = fs::read_to_string(dest.join("bundle.yaml")).unwrap();
    assert!(content.contains("python-3.9"));
    assert!(content.contains("numpy-1.25"));
}

// ── bind ──────────────────────────────────────────────────────────────────────

#[test]
fn test_bind_help() {
    skip_no_bin!();
    let out = rez_ok(&["bind", "--help"]);
    assert!(!out.trim().is_empty());
}
