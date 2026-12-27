//! Shared completion queries for the CLI, language servers and native bindings.

use std::collections::{BTreeSet, HashSet};
use std::sync::{Arc, Mutex};

use rez_next_common::RezCoreError;
use rez_next_package::PackageHeader;
use rez_next_repository::RepositoryManager;
use serde::Serialize;
use tokio::sync::OnceCell;

/// A package family in the version 1 completion contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PackageCompletion {
    /// Family name, without a request operator or version suffix.
    pub name: String,
    /// Unique version spellings in descending Rez version order.
    pub versions: Vec<String>,
    /// First available description, starting at the newest version.
    pub description: Option<String>,
}

/// A reusable view of repository names and package metadata.
///
/// Names are read on the first prefix query. Version lookups only load the
/// requested family. Replace the index when repositories change.
pub struct CompletionIndex {
    pub(crate) repositories: Arc<RepositoryManager>,
    names: OnceCell<Vec<String>>,
    skipped: Mutex<BTreeSet<String>>,
}

impl CompletionIndex {
    /// Use an existing repository manager, including its ordering and caches.
    pub fn new(repositories: RepositoryManager) -> Self {
        Self {
            repositories: Arc::new(repositories),
            names: OnceCell::new(),
            skipped: Mutex::new(BTreeSet::new()),
        }
    }

    async fn names(&self) -> Result<&[String], RezCoreError> {
        self.names
            .get_or_try_init(|| self.repositories.list_packages())
            .await
            .map(Vec::as_slice)
    }

    /// Families omitted from prefix results since the last refresh. Use
    /// `versions` on a specific family to retrieve its diagnostic.
    #[must_use]
    pub fn skipped_families(&self) -> Vec<String> {
        self.skipped
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .cloned()
            .collect()
    }

    // One malformed definition must not make all other editor suggestions
    // disappear. Listing the repository itself and exact queries stay strict.
    async fn listed_headers(&self, name: &str) -> Vec<PackageHeader> {
        match self.repositories.find_headers(name).await {
            Ok(headers) => headers,
            Err(_) => {
                self.skipped
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(name.to_owned());
                Vec::new()
            }
        }
    }

    /// Look up at most `limit` matching families. Only matching definitions
    /// are parsed. A zero limit performs no I/O.
    pub async fn packages(
        &self,
        prefix: &str,
        limit: usize,
    ) -> Result<Vec<PackageCompletion>, RezCoreError> {
        let mut results = Vec::new();
        if limit == 0 {
            return Ok(results);
        }
        for name in matching_names(self.names().await?, prefix) {
            let packages = self.listed_headers(name).await;
            if packages.is_empty() {
                continue;
            }
            results.push(PackageCompletion {
                name: name.clone(),
                description: packages.iter().find_map(|p| p.description.clone()),
                versions: versions(&packages, "", usize::MAX),
            });
            if results.len() == limit {
                break;
            }
        }
        Ok(results)
    }

    /// Complete a version fragment, newest first, without listing the repository.
    pub async fn versions(
        &self,
        name: &str,
        prefix: &str,
        limit: usize,
    ) -> Result<Vec<String>, RezCoreError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let packages = self.repositories.find_headers(name).await?;
        Ok(versions(&packages, prefix, limit))
    }

    /// Complete a Rez request in a dependency list. Preserve weak and conflict
    /// prefixes, comparison operators, and hyphenated family names.
    pub async fn requests(&self, prefix: &str, limit: usize) -> Result<Vec<String>, RezCoreError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let request = prefix.strip_prefix(['!', '~']).unwrap_or(prefix);
        let marker = &prefix[..prefix.len() - request.len()];
        let names = self.names().await?;
        let mut candidates = Vec::new();
        for name in matching_names(names, request) {
            // An empty directory or a family with every version ignored
            // cannot produce a usable request.
            if !self.listed_headers(name).await.is_empty() {
                candidates.push(format!("{marker}{name}"));
                if candidates.len() == limit {
                    return Ok(candidates);
                }
            }
        }
        let family_count = candidates.len();
        // Search separators from right to left so foo-bar-1 means version
        // 1 of foo-bar even when a separate family called foo exists.
        for (offset, _) in request.rmatch_indices(['-', '=', '>', '<']) {
            let (name, suffix) = request.split_at(offset);
            if names
                .binary_search_by(|entry| entry.as_str().cmp(name))
                .is_err()
            {
                continue;
            }
            let Some(operator) = ["==", ">=", "<=", ">", "<", "-"]
                .into_iter()
                .find(|op| suffix.starts_with(op))
            else {
                continue;
            };
            let fragment = &suffix[operator.len()..];
            for version in self.versions(name, fragment, limit).await? {
                let value = format!("{marker}{name}{operator}{version}");
                if candidates[..family_count].binary_search(&value).is_err() {
                    candidates.push(value);
                    if candidates.len() == limit {
                        break;
                    }
                }
            }
            break;
        }
        Ok(candidates)
    }
}

fn matching_names<'a>(names: &'a [String], prefix: &'a str) -> impl Iterator<Item = &'a String> {
    let start = names.partition_point(|name| name.as_str() < prefix);
    names[start..]
        .iter()
        .take_while(move |name| name.starts_with(prefix))
}

fn versions(packages: &[PackageHeader], prefix: &str, limit: usize) -> Vec<String> {
    let mut seen = HashSet::new();
    packages
        .iter()
        .filter_map(|package| package.version.as_ref())
        .map(|version| version.as_str())
        .filter(|version| version.starts_with(prefix) && seen.insert(*version))
        .take(limit)
        .map(str::to_owned)
        .collect()
}
