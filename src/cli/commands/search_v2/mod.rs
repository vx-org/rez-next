//! Advanced search command implementation
//!
//! ## Module Layout
//!
//! - `types`   — `SearchArgs`, `SearchResult`
//! - `matcher` — package match scoring (`evaluate_package_match`, `get_package_timestamp`)
//! - `filter`  — result filtering, sorting, deduplication, and the search pipeline
//! - `display` — output formatting (table, JSON, detailed)

mod display;
mod filter;
mod matcher;
mod types;

pub use types::{SearchArgs, SearchResult};

use rez_next_common::{config::RezCoreConfig, error::RezCoreResult};
use rez_next_repository::package_repository::spec::resolve_filesystem_paths;
use rez_next_repository::simple_repository::RepositoryManager;

/// Execute the search command
pub fn execute(args: SearchArgs) -> RezCoreResult<()> {
    // Use tokio runtime for async operations
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async { search_async(args).await })
}

/// Async search implementation
async fn search_async(args: SearchArgs) -> RezCoreResult<()> {
    // Determine if we're in machine-readable (JSON) mode
    let is_json_mode = args.format.eq_ignore_ascii_case("json");

    if !is_json_mode {
        println!("🔍 Searching for: '{}'", args.query);
    }

    // Set up repository manager
    let mut repo_manager = RepositoryManager::new();

    // Add repositories
    if args.repository.is_empty() {
        // Use default repositories from RezCoreConfig.
        add_default_repositories(&mut repo_manager).await?;
    } else {
        let raw_entries: Vec<String> = args
            .repository
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        let repository_paths = resolve_filesystem_paths(&raw_entries)?;
        for path in &repository_paths {
            if !path.is_dir() {
                return Err(rez_next_common::error::RezCoreError::Repository(format!(
                    "Repository path does not exist: {}",
                    path.display()
                )));
            }
        }
        repo_manager = RepositoryManager::from_package_paths(raw_entries)?;
    }

    if !is_json_mode {
        println!(
            "📚 Searching {} repositories...",
            repo_manager.repository_count()
        );
    }

    // Perform search
    let results = filter::perform_search(&repo_manager, &args).await?;

    // Display results
    display::display_search_results(&results, &args)?;

    Ok(())
}

/// Add default repositories from rez config
async fn add_default_repositories(repo_manager: &mut RepositoryManager) -> RezCoreResult<()> {
    let config = RezCoreConfig::load();
    *repo_manager = RepositoryManager::from_package_paths(config.package_search_paths())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_args_parsing() {
        // Test basic search args
        let args = SearchArgs {
            query: "python".to_string(),
            repository: vec![],
            description: false,
            tools: false,
            requirements: false,
            case_sensitive: false,
            regex: false,
            latest_only: false,
            limit: 50,
            format: "table".to_string(),
            sort: "name".to_string(),
            verbose: false,
            newer_than: None,
            older_than: None,
            search_type: "package".to_string(),
            has_variant: None,
        };

        assert_eq!(args.query, "python");
        assert_eq!(args.limit, 50);
    }

    #[test]
    fn test_search_type_variant_field() {
        let args = SearchArgs {
            query: "".to_string(),
            repository: vec![],
            description: false,
            tools: false,
            requirements: false,
            case_sensitive: false,
            regex: false,
            latest_only: false,
            limit: 10,
            format: "table".to_string(),
            sort: "name".to_string(),
            verbose: false,
            newer_than: None,
            older_than: None,
            search_type: "variant".to_string(),
            has_variant: Some("python-3.9".to_string()),
        };
        assert_eq!(args.search_type, "variant");
        assert_eq!(args.has_variant.as_deref(), Some("python-3.9"));
    }

    #[test]
    fn test_search_type_family_field() {
        let args = SearchArgs {
            query: "py".to_string(),
            repository: vec![],
            description: false,
            tools: false,
            requirements: false,
            case_sensitive: false,
            regex: false,
            latest_only: false,
            limit: 10,
            format: "table".to_string(),
            sort: "name".to_string(),
            verbose: false,
            newer_than: None,
            older_than: None,
            search_type: "family".to_string(),
            has_variant: None,
        };
        assert_eq!(args.search_type, "family");
    }

    fn base_search_args(repository: Vec<std::path::PathBuf>) -> SearchArgs {
        SearchArgs {
            query: "demo".to_string(),
            repository,
            description: false,
            tools: false,
            requirements: false,
            case_sensitive: false,
            regex: false,
            latest_only: false,
            limit: 50,
            format: "json".to_string(),
            sort: "name".to_string(),
            verbose: false,
            newer_than: None,
            older_than: None,
            search_type: "package".to_string(),
            has_variant: None,
        }
    }

    #[test]
    fn test_search_accepts_filesystem_repository_spec() {
        let tmp = tempfile::TempDir::new().unwrap();
        let pkg_dir = tmp.path().join("demo").join("1.0.0");
        std::fs::create_dir_all(&pkg_dir).unwrap();
        std::fs::write(
            pkg_dir.join("package.py"),
            "name = \"demo\"\nversion = \"1.0.0\"\n",
        )
        .unwrap();

        let args = base_search_args(vec![std::path::PathBuf::from(format!(
            "filesystem@{}",
            tmp.path().to_string_lossy()
        ))]);
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(search_async(args)).unwrap();
    }

    #[test]
    fn test_search_rejects_unknown_repository_type() {
        let args = base_search_args(vec![std::path::PathBuf::from("server@host/path")]);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(search_async(args)).unwrap_err();
        let message = err.to_string();
        assert!(message.contains("server"), "message: {message}");
        assert!(message.contains("server@host/path"), "message: {message}");
    }

    #[test]
    fn test_search_rejects_unimplemented_repository_type() {
        let args = base_search_args(vec![std::path::PathBuf::from("memory@local")]);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(search_async(args)).unwrap_err();
        let message = err.to_string();
        assert!(message.contains("memory"), "message: {message}");
        assert!(message.contains("memory@local"), "message: {message}");
    }

    #[test]
    fn test_search_missing_explicit_filesystem_at_entry_reports_missing_path() {
        let args = base_search_args(vec![std::path::PathBuf::from("filesystem@missing@v1")]);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(search_async(args)).unwrap_err();
        let message = err.to_string();
        assert!(
            message.contains("Repository path does not exist: missing@v1"),
            "message: {message}"
        );
    }
}
