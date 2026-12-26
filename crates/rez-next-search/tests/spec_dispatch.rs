//! Integration tests for `type@location` dispatch in `rez-next-search`.

use rez_next_search::{PackageSearcher, SearchOptions};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use tempfile::tempdir;

static PROCESS_STATE_LOCK: Mutex<()> = Mutex::new(());

struct CwdAndEnvGuard {
    _lock: MutexGuard<'static, ()>,
    prev_cwd: PathBuf,
    prev_packages_path: Option<OsString>,
}

impl CwdAndEnvGuard {
    fn enter(cwd: &Path, packages_path: Option<&str>) -> Self {
        let lock = PROCESS_STATE_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let prev_cwd = std::env::current_dir().unwrap();
        let prev_packages_path = std::env::var_os("REZ_PACKAGES_PATH");
        std::env::set_current_dir(cwd).unwrap();
        // SAFETY: serialized by PROCESS_STATE_LOCK within this integration test binary.
        unsafe {
            match packages_path {
                Some(value) => std::env::set_var("REZ_PACKAGES_PATH", value),
                None => std::env::remove_var("REZ_PACKAGES_PATH"),
            }
        }
        Self {
            _lock: lock,
            prev_cwd,
            prev_packages_path,
        }
    }
}

impl Drop for CwdAndEnvGuard {
    fn drop(&mut self) {
        let _ = std::env::set_current_dir(&self.prev_cwd);
        // SAFETY: serialized by PROCESS_STATE_LOCK within this integration test binary.
        unsafe {
            match self.prev_packages_path.as_ref() {
                Some(value) => std::env::set_var("REZ_PACKAGES_PATH", value),
                None => std::env::remove_var("REZ_PACKAGES_PATH"),
            }
        }
    }
}

fn write_demo_package(repo_root: &Path, name: &str, version: &str) {
    let pkg_dir = repo_root.join(name).join(version);
    fs::create_dir_all(&pkg_dir).unwrap();
    fs::write(
        pkg_dir.join("package.py"),
        format!("name = '{name}'\nversion = '{version}'\n"),
    )
    .unwrap();
}

#[test]
fn explicit_filesystem_prefix_strips_only_once_for_at_directories() {
    let root = tempdir().unwrap();
    for dir_name in ["memory@local", "filesystem@pkgs"] {
        write_demo_package(&root.path().join(dir_name), "demo", "1.0.0");
    }

    let _guard = CwdAndEnvGuard::enter(root.path(), None);

    for dir_name in ["memory@local", "filesystem@pkgs"] {
        let mut opts = SearchOptions::new("demo");
        opts.paths = Some(vec![PathBuf::from(format!("filesystem@{dir_name}"))]);
        let results = PackageSearcher::new(opts).try_search().unwrap();

        assert_eq!(results.total_scanned, 1, "dir_name={dir_name}");
        assert_eq!(results.results.len(), 1, "dir_name={dir_name}");
        assert_eq!(results.results[0].name, "demo");
        assert_eq!(results.results[0].repo_path, dir_name);
    }
}

#[test]
fn config_packages_path_routes_through_resolve_filesystem_paths() {
    let root = tempdir().unwrap();
    write_demo_package(&root.path().join("memory@local"), "demo", "1.0.0");

    // Valid explicit filesystem@ entry with embedded '@' in configured packages_path.
    {
        let _guard = CwdAndEnvGuard::enter(root.path(), Some("filesystem@memory@local"));
        let results = PackageSearcher::new(SearchOptions::new("demo"))
            .try_search()
            .unwrap();
        assert_eq!(results.results.len(), 1);
        assert_eq!(results.results[0].name, "demo");
        assert_eq!(results.results[0].repo_path, "memory@local");
    }

    // Unknown repository type in configured packages_path fails loudly.
    {
        let _guard = CwdAndEnvGuard::enter(root.path(), Some("server@host/path"));
        let err = PackageSearcher::new(SearchOptions::new("demo"))
            .try_search()
            .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("server"), "unexpected error: {msg}");
        assert!(msg.contains("server@host/path"), "unexpected error: {msg}");
    }

    // Unimplemented upstream repository type in configured packages_path fails loudly.
    {
        let _guard = CwdAndEnvGuard::enter(root.path(), Some("memory@local"));
        let err = PackageSearcher::new(SearchOptions::new("demo"))
            .try_search()
            .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("memory"), "unexpected error: {msg}");
        assert!(msg.contains("memory@local"), "unexpected error: {msg}");
    }
}
