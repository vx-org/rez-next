use std::collections::HashMap;
use std::fs;
use std::path::Path;

use rez_next_runtime::{RezRuntime, RezRuntimeError};

#[cfg(any(unix, windows))]
#[tokio::test]
async fn linked_development_packages_require_explicit_trust() {
    let repo = tempfile::tempdir().unwrap();
    let sources = tempfile::tempdir().unwrap();
    write(sources.path(), "linked", "1.2", "Local build");
    let linked = repo.path().join("linked");
    let source = sources.path().join("linked");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&source, &linked).unwrap();
    #[cfg(windows)]
    if let Err(error) = std::os::windows::fs::symlink_dir(&source, &linked) {
        if error.raw_os_error() == Some(1314) {
            return; // Symlink creation needs developer mode or the symlink privilege.
        }
        panic!("{error}");
    }
    let runtime = RezRuntime::new([repo.path()]).unwrap();
    assert!(matches!(
        runtime.resolve(["linked"]).await,
        Err(RezRuntimeError::MissingPackage { .. })
    ));
    let session = runtime.with_package_links(true).session();
    assert_eq!(
        session
            .completions()
            .versions("linked", "", 10)
            .await
            .unwrap(),
        ["1.2"]
    );
    assert_eq!(
        session.resolve(["linked"]).await.unwrap().environment()["REZ_LINKED_VERSION"],
        "1.2"
    );
}

#[tokio::test]
async fn static_metadata_is_available_even_if_activation_requires_python() {
    let repo = tempfile::tempdir().unwrap();
    let dynamic = repo.path().join("paint/2.0");
    let placeholder = repo.path().join("placeholder/1.0");
    fs::create_dir_all(&dynamic).unwrap();
    fs::create_dir_all(&placeholder).unwrap();
    fs::write(placeholder.join("package.py"), "# no package here\n").unwrap();
    fs::write(
        dynamic.join("package.py"),
        r#"
name = "paint"
version = "2.0"
description = "Image editor"
def commands():
    try:
        env.PAINT_HOME = lookup_installation()
    except Exception:
        stop("installation missing")
"#,
    )
    .unwrap();
    let session = RezRuntime::new([repo.path()]).unwrap().session();
    let packages = session.completions().packages("p", 20).await.unwrap();
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].description.as_deref(), Some("Image editor"));
    assert_eq!(
        session.completions().requests("paint-2", 10).await.unwrap(),
        ["paint-2.0"]
    );
    for name in ["paint", "placeholder"] {
        assert!(matches!(
            session.resolve([name]).await,
            Err(RezRuntimeError::Repository(_))
        ));
    }
}

#[tokio::test]
async fn ignored_and_empty_families_never_produce_ghost_suggestions() {
    let repo = tempfile::tempdir().unwrap();
    write(repo.path(), "hidden", "1.0", "ignored");
    write(repo.path(), "visible", "1.0", "available");
    fs::write(repo.path().join("hidden/.ignore1.0"), "").unwrap();
    fs::create_dir_all(repo.path().join("empty/1.0")).unwrap();
    let session = RezRuntime::new([repo.path()]).unwrap().session();
    assert_eq!(
        session.completions().requests("", 1).await.unwrap(),
        ["visible"]
    );
    assert!(
        session
            .completions()
            .versions("hidden", "", 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        session.resolve(["empty"]).await,
        Err(RezRuntimeError::MissingPackage { .. })
    ));
}

#[tokio::test]
async fn redacted_plan_omits_plaintext_values_and_matches_two_profile_metadata() {
    let repo = tempfile::tempdir().unwrap();
    write(repo.path(), "sdk_python", "3.9.0", "older");
    write(repo.path(), "sdk_python", "3.11.0", "newer");
    let app = repo.path().join("sdk_app/1.0");
    fs::create_dir_all(&app).unwrap();
    fs::write(
        app.join("package.py"),
        r#"
name = "sdk_app"
version = "1.0"
requires = ["sdk_python-3"]
optional_requires = ["sdk_optional_tool-1"]
tools = ["sdk_tool"]
studio_channel = "stable"
studio_priority = 42
studio_enabled = True
studio_tags = ["dcc", "agent"]
studio_limits = {"max_workers": 4}
def commands():
    env.SDK_ROOT = "{root}"
"#,
    )
    .unwrap();
    let mut parent = HashMap::new();
    parent.insert("SDK_SECRET_VALUE".to_string(), "never-print-me".to_string());
    let session = RezRuntime::new([repo.path()])
        .unwrap()
        .with_parent_environment(parent)
        .session();

    let resolved_a = session
        .resolve(["sdk_app", "sdk_python<3.10"])
        .await
        .unwrap();
    let plan_a = resolved_a.redacted_plan();
    let snapshot_a = resolved_a.into_snapshot();
    assert_eq!(plan_a.schema_version, 1);
    assert_eq!(plan_a.packages, snapshot_a.packages);
    assert_eq!(
        plan_a.environment_keys,
        snapshot_a.environment.keys().cloned().collect::<Vec<_>>()
    );
    let plan_json = serde_json::to_string(&plan_a).unwrap();
    assert!(!plan_json.contains("never-print-me"));

    let app_pkg = plan_a
        .packages
        .iter()
        .find(|package| package.name == "sdk_app")
        .unwrap();
    assert_eq!(
        app_pkg.metadata.get("studio_priority"),
        Some(&serde_json::json!(42))
    );
    assert_eq!(
        app_pkg.metadata.get("studio_enabled"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(
        app_pkg.metadata.get("studio_tags"),
        Some(&serde_json::json!(["dcc", "agent"]))
    );
    assert_eq!(
        app_pkg.metadata.get("studio_limits"),
        Some(&serde_json::json!({"max_workers": 4}))
    );

    let resolved_b = session
        .resolve(["sdk_app", "sdk_python>=3.11"])
        .await
        .unwrap();
    assert_eq!(resolved_b.environment()["REZ_SDK_PYTHON_VERSION"], "3.11.0");
    assert_eq!(resolved_b.redacted_plan().schema_version, 1);
    assert!(matches!(
        session
            .resolve(["sdk_python>=3.11", "sdk_python<3.10"])
            .await,
        Err(RezRuntimeError::Resolve(_))
    ));
}

#[tokio::test]
async fn context_and_host_snapshot_export_the_same_ephemerals() {
    let repo = tempfile::tempdir().unwrap();
    let runtime = RezRuntime::new([repo.path()])
        .unwrap()
        .with_parent_environment(HashMap::new());
    let resolved = runtime
        .resolve([".feature>=1", ".feature<3"])
        .await
        .unwrap();
    let expected = resolved.context().resolved_ephemerals()[0].to_string();
    assert_eq!(resolved.environment()["REZ_USED_EPH_RESOLVE"], expected);
    assert_eq!(
        resolved.into_snapshot().environment["REZ_USED_EPH_RESOLVE"],
        expected
    );
    assert!(
        runtime
            .resolve([".feature>=3", ".feature<3"])
            .await
            .is_err()
    );
}

fn write(repo: &Path, name: &str, version: &str, description: &str) {
    let dir = repo.join(name).join(version);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("package.py"),
        format!("name = '{name}'\nversion = '{version}'\ndescription = '{description}'\n"),
    )
    .unwrap();
}

#[tokio::test]
async fn editor_queries_and_resolution_share_metadata_until_refresh() {
    let repo = tempfile::tempdir().unwrap();
    write(repo.path(), "python", "3.9.0", "older");
    write(repo.path(), "python", "3.11.0", "newer");
    let runtime = RezRuntime::new([repo.path()])
        .unwrap()
        .with_parent_environment(HashMap::new());
    let mut session = runtime.session();
    let packages = session.completions().packages("py", 1).await.unwrap();
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].description.as_deref(), Some("newer"));
    assert_eq!(packages[0].versions, ["3.11.0", "3.9.0"]);

    write(repo.path(), "python", "3.12.0", "installed");
    write(repo.path(), "pyside", "6.7", "new family");
    let before = session.resolve(["python"]).await.unwrap();
    assert_eq!(before.environment()["REZ_PYTHON_VERSION"], "3.11.0");
    assert_eq!(
        session.completions().requests("py", 10).await.unwrap(),
        ["python"]
    );
    let fresh = runtime.resolve(["python"]).await.unwrap();
    assert_eq!(fresh.environment()["REZ_PYTHON_VERSION"], "3.12.0");

    session.refresh();
    assert_eq!(
        session.completions().requests("py", 10).await.unwrap(),
        ["pyside", "python"]
    );
    assert_eq!(
        session.resolve(["python"]).await.unwrap().environment()["REZ_PYTHON_VERSION"],
        "3.12.0"
    );
}

#[tokio::test]
async fn requests_preserve_operators_order_and_repo_priority() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    write(first.path(), "pkg", "1.0", "base");
    write(first.path(), "pkg-tools", "3.9", "older");
    write(first.path(), "pkg-tools", "3.11", "first");
    write(second.path(), "pkg-tools", "3.11", "second");
    write(second.path(), "pkg-tools", "4.0", "ignored");
    fs::write(second.path().join("pkg-tools/.ignore4.0"), "").unwrap();
    let runtime = RezRuntime::new([first.path(), second.path()]).unwrap();
    let session = runtime.session();
    let index = session.completions();
    assert_eq!(
        index.packages("pkg-t", 1).await.unwrap()[0]
            .description
            .as_deref(),
        Some("first")
    );
    assert_eq!(
        index.versions("pkg-tools", "3", 10).await.unwrap(),
        ["3.11", "3.9"]
    );
    assert_eq!(
        index.requests("~pkg-tools-3", 1).await.unwrap(),
        ["~pkg-tools-3.11"]
    );
    assert_eq!(
        index.requests("!pkg-tools==3.", 3).await.unwrap(),
        ["!pkg-tools==3.11", "!pkg-tools==3.9"]
    );
    assert_eq!(
        index.requests("pkg-tools>=3.9", 2).await.unwrap(),
        ["pkg-tools>=3.9"]
    );
    assert_eq!(index.requests("!pk", 1).await.unwrap(), ["!pkg"]);
    assert!(index.requests("pkg", 0).await.unwrap().is_empty());
    assert!(index.versions("absent", "", 2).await.unwrap().is_empty());
}

#[tokio::test]
async fn broken_unrelated_packages_do_not_block_queries_or_activation() {
    let repo = tempfile::tempdir().unwrap();
    write(repo.path(), "alpha", "1", "good");
    write(repo.path(), "bad", "1", "bad");
    fs::write(repo.path().join("bad/1/package.py"), "name = [").unwrap();
    let mut session = RezRuntime::new([repo.path()]).unwrap().session();
    assert_eq!(
        session.completions().packages("", 1).await.unwrap()[0].name,
        "alpha"
    );
    assert!(session.completions().skipped_families().is_empty());
    assert_eq!(
        session.completions().requests("", 8).await.unwrap(),
        ["alpha"]
    );
    assert_eq!(session.completions().skipped_families(), ["bad"]);
    assert!(
        session
            .completions()
            .versions("bad", "", 0)
            .await
            .unwrap()
            .is_empty()
    );
    session.resolve(["alpha"]).await.unwrap();
    assert!(matches!(
        session.resolve(["bad"]).await,
        Err(RezRuntimeError::Repository(_))
    ));
    write(repo.path(), "bad", "1", "fixed");
    assert!(session.completions().versions("bad", "", 1).await.is_err());
    session.refresh();
    assert!(session.completions().skipped_families().is_empty());
    session.resolve(["bad"]).await.unwrap();
    for name in ["..", "../outside", "/root", "a/b", r"a\b"] {
        assert!(session.completions().versions(name, "", 1).await.is_err());
    }
}
