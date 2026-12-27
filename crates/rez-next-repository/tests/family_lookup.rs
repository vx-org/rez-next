use std::fs;
use std::sync::Arc;

use rez_next_repository::RepositoryManager;

#[tokio::test]
async fn concurrent_cold_queries_share_one_parsed_definition() {
    let repo = tempfile::tempdir().unwrap();
    let directory = repo.path().join("compiler/1");
    fs::create_dir_all(&directory).unwrap();
    fs::write(
        directory.join("package.py"),
        "name='compiler'\nversion='1'\n",
    )
    .unwrap();
    let manager = RepositoryManager::from_filesystem_paths([repo.path()]);
    let (first, second) = tokio::join!(
        manager.find_packages("compiler"),
        manager.find_packages("compiler")
    );
    assert!(Arc::ptr_eq(&first.unwrap()[0], &second.unwrap()[0]));
}

#[tokio::test]
async fn an_unversioned_family_owns_all_of_its_payload() {
    let repo = tempfile::tempdir().unwrap();
    let family = repo.path().join("standalone");
    fs::create_dir_all(family.join("payload")).unwrap();
    fs::write(family.join("package.py"), "name='standalone'\n").unwrap();
    fs::write(
        family.join("payload/package.py"),
        "name='standalone'\nversion='99'\n",
    )
    .unwrap();
    let manager = RepositoryManager::from_filesystem_paths([repo.path()]);
    let found = manager.find_packages("standalone").await.unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].version.is_none());
    assert_eq!(found[0].root().as_deref(), family.to_str());
}
