use std::fs;

use rez_next_build::{BuildContextResolver, collect_build_context_requirements};
use rez_next_package::Package;
use rez_next_repository::RepositoryManager;

#[test]
fn preserves_the_order_and_intersection_of_build_requirements() {
    let mut package = Package::new("app".into());
    package.requires = vec!["tool".into(), "base".into()];
    package.build_requires = vec!["base".into(), "tool>=1".into()];
    package.private_build_requires = vec!["compiler".into()];
    let variant = vec!["tool<3".into(), "compiler".into()];
    assert_eq!(
        collect_build_context_requirements(&package, Some(&variant)),
        ["tool", "base", "tool>=1", "compiler", "tool<3"]
    );
}

#[tokio::test]
async fn variants_share_definitions_but_never_share_environment_or_solver_state() {
    let repo = tempfile::tempdir().unwrap();
    for v in ["1", "2"] {
        let root = repo.path().join("compiler").join(v);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("package.py"),
            format!(
                "name='compiler'\nversion='{v}'\ndef commands():\n    env.COMPILER_ID = '{v}'\n"
            ),
        )
        .unwrap();
    }
    let open =
        || BuildContextResolver::new(RepositoryManager::from_filesystem_paths([repo.path()]));
    let mut build = open();
    assert!(build.resolve(&[]).await.unwrap().is_none());
    let first = build
        .resolve(&["compiler-1".into()])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(first.environment_vars["COMPILER_ID"], "1");
    // Changing the descriptor demonstrates that only per-build metadata is reused.
    fs::write(repo.path().join("compiler/2/package.py"), "name = [").unwrap();
    let second = build
        .resolve(&["compiler-2".into()])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(second.environment_vars["COMPILER_ID"], "2");
    assert_eq!(first.environment_vars["COMPILER_ID"], "1");
    assert!(build.resolve(&["compiler-9".into()]).await.is_err());
    assert!(open().resolve(&["compiler-2".into()]).await.is_err());
}
