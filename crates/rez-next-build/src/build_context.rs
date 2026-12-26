//! Resolve variant environments while sharing only immutable repository data.

use std::collections::HashSet;
use std::sync::Arc;

use rez_next_common::{RezCoreConfig, RezCoreError};
use rez_next_context::{ContextConfig, ContextStatus, EnvironmentManager, ResolvedContext};
use rez_next_package::{Package, PackageRequirement, Requirement};
use rez_next_repository::RepositoryManager;
use rez_next_solver::{DependencyResolver, SolverConfig};

/// Combine runtime, build, private build and variant requests in declaration
/// order. Only identical requests are redundant: two constraints on one
/// family can have a stricter intersection.
pub fn collect_build_context_requirements(
    package: &Package,
    variant_requires: Option<&[String]>,
) -> Vec<String> {
    let mut seen = HashSet::new();
    package
        .requires
        .iter()
        .chain(&package.build_requires)
        .chain(&package.private_build_requires)
        .chain(variant_requires.unwrap_or_default())
        .filter(|requirement| seen.insert(requirement.as_str()))
        .cloned()
        .collect()
}

/// A build-scoped cache of repository lookups. Create a fresh resolver for
/// each build or release, and call `resolve` separately for each variant.
/// Every solve starts with a new solver, context and environment.
#[derive(Default)]
pub struct BuildContextResolver {
    repositories: Option<Arc<RepositoryManager>>,
}

impl BuildContextResolver {
    /// Use a caller-supplied manager in place of the configured repositories.
    pub fn new(repositories: RepositoryManager) -> Self {
        Self {
            repositories: Some(Arc::new(repositories)),
        }
    }

    fn repositories(&mut self) -> Result<Arc<RepositoryManager>, RezCoreError> {
        if let Some(repositories) = &self.repositories {
            return Ok(Arc::clone(repositories));
        }
        let config = RezCoreConfig::load();
        let repositories = Arc::new(RepositoryManager::from_package_paths(
            config.packages_path.iter().map(|path| expand_home(path)),
        )?);
        self.repositories = Some(Arc::clone(&repositories));
        Ok(repositories)
    }

    /// Resolve an ordered request list. Builds without dependencies do not
    /// need a configured repository or an environment.
    pub async fn resolve(
        &mut self,
        requests: &[String],
    ) -> Result<Option<ResolvedContext>, RezCoreError> {
        if requests.is_empty() {
            return Ok(None);
        }
        let mut requirements = Vec::with_capacity(requests.len());
        let mut context_requests = Vec::with_capacity(requests.len());
        for request in requests {
            requirements.push(request.parse::<Requirement>().map_err(|error| {
                RezCoreError::RequirementParse(format!(
                    "Failed to parse build requirement '{request}': {error}"
                ))
            })?);
            context_requests.push(PackageRequirement::parse(request).map_err(|error| {
                RezCoreError::RequirementParse(format!(
                    "Failed to parse build context requirement '{request}': {error}"
                ))
            })?);
        }
        let mut resolver = DependencyResolver::new(
            self.repositories()?,
            SolverConfig {
                strict_mode: true,
                ..SolverConfig::default()
            },
        );
        let resolution = resolver.resolve_build(requirements).await?;
        let mut context = ResolvedContext::from_requirements(context_requests);
        context.resolved_packages = resolution
            .resolved_packages
            .into_iter()
            .map(|info| info.try_materialized_package())
            .collect::<Result<Vec<_>, _>>()?;
        context.status = ContextStatus::Resolved;
        let manager = EnvironmentManager::new(ContextConfig {
            inherit_parent_env: false,
            ..ContextConfig::default()
        });
        context.environment_vars = manager
            .generate_environment(&context.resolved_packages)
            .await?;
        Ok(Some(context))
    }
}

pub(crate) fn expand_home(path: &str) -> String {
    if path == "~" || path.starts_with("~/") || path.starts_with("~\\") {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_default();
        if !home.is_empty() {
            return path.replacen('~', &home, 1);
        }
    }
    path.to_owned()
}
