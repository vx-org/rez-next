use std::fs;

use rez_lsp_server::core::{CompletionItemKind, CompletionProvider};
use rez_next_lsp_integration::RezCompletions;
use rez_next_runtime::RezRuntime;

#[tokio::test]
async fn lsp_uses_real_package_order_and_only_active_tools() {
    let repo = tempfile::tempdir().unwrap();
    for (name, version, body) in [
        ("python", "3.9", ""),
        ("python", "3.11", "description = 'Interpreter'"),
        (
            "paint",
            "1",
            "requires = ['python-3']\ntools = ['brush', 'bucket']",
        ),
    ] {
        let dir = repo.path().join(name).join(version);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("package.py"),
            format!("name='{name}'\nversion='{version}'\n{body}\n"),
        )
        .unwrap();
    }
    let runtime = RezRuntime::new([repo.path()])
        .unwrap()
        .with_parent_environment(Default::default());
    let mut provider = RezCompletions::new(&runtime, 10);
    let api: &dyn CompletionProvider = &provider;
    let families = api.complete_package_names("py").await.unwrap();
    assert_eq!(families.len(), 1);
    assert!(matches!(families[0].kind, CompletionItemKind::Package));
    assert_eq!(families[0].documentation.as_deref(), Some("Interpreter"));
    let versions = api.complete_versions("python", "3").await.unwrap();
    assert_eq!(versions[0].label, "3.11");
    assert!(versions[0].sort_text < versions[1].sort_text);
    let requests = api.complete_requirements("~python-3.").await.unwrap();
    assert_eq!(requests[0].insert_text.as_deref(), Some("~python-3.11"));
    assert!(api.complete_tools("b").await.unwrap().is_empty());
    let context = provider.activate(&["paint".to_owned()]).await.unwrap();
    assert_eq!(context.environment["REZ_PYTHON_VERSION"], "3.11");
    assert_eq!(
        provider.complete_tools("bru").await.unwrap()[0].label,
        "brush"
    );
    assert!(provider.activate(&["missing".to_owned()]).await.is_err());
    assert!(provider.complete_tools("b").await.unwrap().is_empty());
    fs::write(repo.path().join("python/.ignore3.11"), "").unwrap();
    provider.refresh();
    assert_eq!(
        provider.complete_versions("python", "").await.unwrap()[0].label,
        "3.9"
    );
}
