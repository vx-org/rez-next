//! Share the repository bridge's per-family cache between solving and completion.

use std::path::PathBuf;

use rez_next_repository::RepositoryManager;
use rez_next_repository::package_repository::FilesystemPackageRepository;
use rez_next_repository::package_repository::bridge::AsyncRepositoryAdapter;

pub(crate) fn add_repositories(
    manager: &mut RepositoryManager,
    paths: &[PathBuf],
    follow_links: bool,
) {
    for (index, path) in paths.iter().enumerate() {
        let repository =
            FilesystemPackageRepository::with_name(path, format!("repository_{index}"))
                .with_required_definitions()
                .with_package_links(follow_links);
        manager.add_repository(Box::new(AsyncRepositoryAdapter::new(repository)));
    }
}
