//! High-level APIs for resolving and activating local Rez repositories.
//!
//! This crate is the supported embedding boundary for runtime managers. It
//! reuses rez-next's repository manager, strict dependency solver, materialized
//! packages and environment manager.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use thiserror::Error;

use rez_next_common::{RezCoreError, windows_process_environment};
use rez_next_context::{ContextConfig, ContextStatus, ResolvedContext};
use rez_next_package::{PackageRequirement, Requirement, VersionConstraint};
use rez_next_repository::RepositoryManager;
use rez_next_solver::{DependencyResolver, SolverConfig};
use rez_next_version::Version;

mod completion;
mod installation_plan;
mod repository;
mod session;
mod snapshot;

pub use completion::{CompletionIndex, PackageCompletion};
pub use installation_plan::{InstallationPlan, InstallationPlanError};
pub use session::RuntimeSession;
pub use snapshot::{
    ENVIRONMENT_PLAN_SCHEMA_VERSION, EnvironmentPlan, EnvironmentSnapshot, ResolvedPackage,
};

/// Structured failures returned by the runtime integration boundary.
#[derive(Debug, Error)]
pub enum RezRuntimeError {
    /// No local repository path was supplied.
    #[error("at least one Rez bundle directory is required")]
    NoRepositories,
    /// A local repository path is not a directory.
    #[error("invalid Rez bundle directory: {path}", path = .path.display())]
    InvalidBundle {
        /// Invalid local repository path.
        path: PathBuf,
    },
    /// The requested platform is unsupported.
    #[error("unsupported Rez target platform: {platform}")]
    UnsupportedPlatform {
        /// Unsupported platform value.
        platform: String,
    },
    /// The requested architecture is not a valid Rez version identifier.
    #[error("unsupported Rez target architecture: {architecture}")]
    UnsupportedArchitecture {
        /// Unsupported architecture value.
        architecture: String,
    },
    /// An explicit target request would weaken or contradict the target.
    #[error("Rez requirement {requirement:?} is incompatible with target {target}")]
    IncompatibleTargetRequirement {
        /// Original explicit requirement.
        requirement: String,
        /// Exact target requirement.
        target: String,
    },
    /// A requirement could not be parsed.
    #[error("invalid Rez requirement {requirement:?}: {source}")]
    InvalidRequirement {
        /// Original requirement text.
        requirement: String,
        /// Parser failure.
        #[source]
        source: RezCoreError,
    },
    /// No package family exists for a required request.
    #[error("required Rez package is missing: {requirement}")]
    MissingPackage {
        /// Requirement whose family could not be found.
        requirement: String,
    },
    /// Repository scanning failed.
    #[error("failed to read Rez bundle repositories: {0}")]
    Repository(#[source] RezCoreError),
    /// Strict dependency resolution failed.
    #[error("failed to resolve Rez requirements: {0}")]
    Resolve(#[source] RezCoreError),
    /// Environment generation failed.
    #[error("failed to generate Rez environment: {0}")]
    Environment(#[source] RezCoreError),
}

/// Explicit target used to constrain Rez's platform and architecture packages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeTarget {
    platform: String,
    architecture: String,
}

impl RuntimeTarget {
    fn new(platform: &str, architecture: &str) -> Result<Self, RezRuntimeError> {
        let original_platform = platform.trim();
        let platform = match original_platform.to_ascii_lowercase().as_str() {
            "windows" => "windows",
            "linux" => "linux",
            "osx" | "macos" | "darwin" => "osx",
            _ => {
                return Err(RezRuntimeError::UnsupportedPlatform {
                    platform: original_platform.to_string(),
                });
            }
        };
        let architecture = architecture.trim();
        if architecture.is_empty() || Version::parse(architecture).is_err() {
            return Err(RezRuntimeError::UnsupportedArchitecture {
                architecture: architecture.to_string(),
            });
        }
        Ok(Self {
            platform: platform.to_string(),
            architecture: architecture.to_string(),
        })
    }

    /// Rez platform version selected by this target.
    #[must_use]
    pub fn platform(&self) -> &str {
        &self.platform
    }

    /// Rez architecture version selected by this target.
    #[must_use]
    pub fn architecture(&self) -> &str {
        &self.architecture
    }
}

/// Resolver and environment generator for existing local Rez repositories.
#[derive(Debug, Clone)]
pub struct RezRuntime {
    package_paths: Vec<PathBuf>,
    solver_config: SolverConfig,
    context_config: ContextConfig,
    parent_environment: Option<HashMap<String, String>>,
    target: Option<RuntimeTarget>,
    follow_links: bool,
}

impl RezRuntime {
    /// Create a runtime backed by existing local repository directories.
    pub fn new<I, P>(package_paths: I) -> Result<Self, RezRuntimeError>
    where
        I: IntoIterator<Item = P>,
        P: Into<PathBuf>,
    {
        let package_paths: Vec<PathBuf> = package_paths
            .into_iter()
            .map(|path| {
                let path = path.into();
                std::path::absolute(&path).map_err(|_| RezRuntimeError::InvalidBundle { path })
            })
            .collect::<Result<_, _>>()?;
        if package_paths.is_empty() {
            return Err(RezRuntimeError::NoRepositories);
        }
        for path in &package_paths {
            if !path.is_dir() {
                return Err(RezRuntimeError::InvalidBundle { path: path.clone() });
            }
        }
        Ok(Self {
            package_paths,
            solver_config: SolverConfig {
                strict_mode: true,
                ..SolverConfig::default()
            },
            context_config: ContextConfig::default(),
            parent_environment: None,
            target: None,
            follow_links: false,
        })
    }

    /// Allow linked family and version directories in a trusted development
    /// repository. The default leaves links outside bundle discovery. A link
    /// may point outside the repository, so explicitly trust its target first.
    #[must_use]
    pub fn with_package_links(mut self, follow_links: bool) -> Self {
        self.follow_links = follow_links;
        self
    }

    /// Resolve for an explicit Rez platform and architecture.
    ///
    /// Platforms are `windows`, `linux` and `osx`; `macos` and `darwin`
    /// normalize to `osx`. Exact target constraints are always enforced.
    pub fn with_target(
        mut self,
        platform: &str,
        architecture: &str,
    ) -> Result<Self, RezRuntimeError> {
        self.target = Some(RuntimeTarget::new(platform, architecture)?);
        Ok(self)
    }

    /// Customize solver preferences while retaining strict resolution.
    ///
    /// `strict_mode` remains true: a runtime environment must satisfy every
    /// required dependency before it can be used to execute a child process.
    #[must_use]
    pub fn with_solver_config(mut self, mut solver_config: SolverConfig) -> Self {
        solver_config.strict_mode = true;
        self.solver_config = solver_config;
        self
    }

    /// Override environment generation behavior.
    #[must_use]
    pub fn with_context_config(mut self, mut context_config: ContextConfig) -> Self {
        if self.parent_environment.is_some() {
            context_config.inherit_parent_env = true;
        }
        self.context_config = context_config;
        self
    }

    /// Inject the complete parent environment before package actions.
    ///
    /// An empty map deliberately isolates the result from the ambient process.
    /// Windows environment keys are folded by the core environment manager.
    #[must_use]
    pub fn with_parent_environment(mut self, parent_environment: HashMap<String, String>) -> Self {
        self.context_config.inherit_parent_env = true;
        self.parent_environment = Some(parent_environment);
        self
    }

    /// Start a reusable, lazily populated view for editors and other long-lived clients.
    #[must_use]
    pub fn session(&self) -> RuntimeSession {
        RuntimeSession::new(self.clone())
    }

    /// Resolve requirements strictly against fresh repository contents.
    pub async fn resolve<I, S>(
        &self,
        requirements: I,
    ) -> Result<ResolvedEnvironment, RezRuntimeError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.resolve_in(Arc::new(self.repositories()), requirements)
            .await
    }

    fn repositories(&self) -> RepositoryManager {
        let mut repositories = RepositoryManager::new();
        repository::add_repositories(&mut repositories, &self.package_paths, self.follow_links);
        repositories
    }

    async fn resolve_in<I, S>(
        &self,
        repositories: Arc<RepositoryManager>,
        requirements: I,
    ) -> Result<ResolvedEnvironment, RezRuntimeError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let requirement_texts: Vec<String> = requirements
            .into_iter()
            .map(|requirement| requirement.as_ref().trim().to_string())
            .collect();
        let requested_solver_requirements = requirement_texts
            .iter()
            .map(|requirement| Self::parse_solver_requirement(requirement))
            .collect::<Result<Vec<_>, _>>()?;
        let requested = requirement_texts
            .iter()
            .zip(&requested_solver_requirements)
            .map(|(text, requirement)| {
                if requirement.name.starts_with('.') {
                    Ok(Self::package_requirement_from_solver(requirement))
                } else {
                    Self::parse_requirement(text)
                }
            })
            .collect::<Result<Vec<_>, RezRuntimeError>>()?;
        let mut package_requirements = Vec::new();
        let mut solver_requirements = Vec::new();
        if let Some(target) = &self.target {
            // Resolve target families first so the core variant selector sees
            // the selected platform/architecture before it considers payloads.
            for (family, value) in [
                ("platform", &target.platform),
                ("arch", &target.architecture),
            ] {
                let target_text = format!("{family}=={value}");
                let target_version = Version::parse(value).map_err(|source| {
                    RezRuntimeError::InvalidRequirement {
                        requirement: target_text.clone(),
                        source,
                    }
                })?;
                for (text, request) in requirement_texts.iter().zip(&requested_solver_requirements)
                {
                    if request.name == family
                        && (request.weak
                            || request.conflict
                            || !request.is_satisfied_by(&target_version))
                    {
                        return Err(RezRuntimeError::IncompatibleTargetRequirement {
                            requirement: text.clone(),
                            target: target_text,
                        });
                    }
                }
                package_requirements.push(Self::parse_requirement(&target_text)?);
                // Core Exact intentionally compares at prefix depth. A wildcard
                // constraint without '*' additionally fixes the token count.
                solver_requirements.push(Requirement::with_version(
                    family.to_string(),
                    VersionConstraint::Wildcard(value.to_string()),
                ));
            }
        }
        package_requirements.extend(requested);
        solver_requirements.extend(requested_solver_requirements);
        for requirement in &package_requirements {
            if requirement.conflict || requirement.weak || requirement.name.starts_with('.') {
                continue;
            }
            let candidates = repositories
                .find_candidates_with_provides(&requirement.name)
                .await
                .map_err(RezRuntimeError::Repository)?;
            if candidates.is_empty() {
                return Err(RezRuntimeError::MissingPackage {
                    requirement: requirement.to_string(),
                });
            }
            // Preserve the repository error for declaration-only families.
            // Mixed families must be filtered by the solver first.
            if let Err(error) =
                rez_next_package::deferred_commands::check_python_hooks(&candidates[0])
                && candidates[1..].iter().all(|package| {
                    rez_next_package::deferred_commands::check_python_hooks(package).is_err()
                })
            {
                return Err(RezRuntimeError::Repository(error));
            }
        }
        let resolution = DependencyResolver::new(repositories, self.solver_config.clone())
            .resolve_with_ephemerals(solver_requirements)
            .await
            .map_err(RezRuntimeError::Resolve)?;

        let mut context = ResolvedContext::from_requirements(package_requirements);
        context.config = self.context_config.clone();
        context.resolved_packages = resolution
            .result
            .resolved_packages
            .iter()
            .map(|package| package.try_materialized_package())
            .collect::<Result<Vec<_>, _>>()
            .map_err(RezRuntimeError::Resolve)?;
        context.set_resolved_ephemerals(
            resolution
                .resolved_ephemerals
                .iter()
                .map(rez_next_solver::ResolvedEphemeral::as_package_requirement)
                .collect(),
        );
        context.status = ContextStatus::Resolved;
        if let Some(target) = &self.target {
            for (family, expected) in [
                ("platform", &target.platform),
                ("arch", &target.architecture),
            ] {
                if context
                    .get_package(family)
                    .and_then(|package| package.version.as_ref())
                    .map(Version::as_str)
                    != Some(expected.as_str())
                {
                    return Err(RezRuntimeError::Resolve(RezCoreError::Solver(format!(
                        "Resolved {family} does not match exact target {expected}"
                    ))));
                }
            }
            context.set_platform(target.platform.clone());
            context.set_arch(target.architecture.clone());
        }
        let package_paths = std::env::join_paths(&self.package_paths)
            .map_err(|error| {
                RezRuntimeError::Environment(RezCoreError::ConfigError(format!(
                    "Package repository paths cannot be encoded for this platform: {error}"
                )))
            })?
            .to_string_lossy()
            .into_owned();
        context
            .metadata
            .insert("package_paths".to_string(), package_paths);
        // with_parent_environment enforces inherit_parent_env, including
        // for an explicitly empty map. Use the same Rex/ephemeral handling as
        // Python and the CLI; preserve the caller's original request spelling.
        let mut environment = context
            .get_environ(self.parent_environment.clone())
            .await
            .map_err(RezRuntimeError::Environment)?;
        environment.insert("REZ_USED_REQUEST".to_string(), requirement_texts.join(" "));
        context.environment_vars = environment;
        Ok(ResolvedEnvironment { context })
    }

    fn parse_requirement(requirement: &str) -> Result<PackageRequirement, RezRuntimeError> {
        PackageRequirement::parse(requirement).map_err(|source| {
            RezRuntimeError::InvalidRequirement {
                requirement: requirement.to_string(),
                source,
            }
        })
    }

    fn package_requirement_from_solver(requirement: &Requirement) -> PackageRequirement {
        PackageRequirement {
            name: requirement.name.clone(),
            version_spec: requirement
                .version_constraint
                .as_ref()
                .map(ToString::to_string)
                .filter(|spec| !spec.is_empty()),
            weak: requirement.weak,
            conflict: requirement.conflict,
        }
    }

    fn parse_solver_requirement(requirement: &str) -> Result<Requirement, RezRuntimeError> {
        let parsed: Requirement =
            requirement
                .parse()
                .map_err(|message| RezRuntimeError::InvalidRequirement {
                    requirement: requirement.to_string(),
                    source: RezCoreError::RequirementParse(message),
                })?;
        let is_ephemeral = parsed.name.starts_with('.');
        if parsed.name.is_empty()
            || (is_ephemeral && parsed.name.len() == 1)
            || !parsed
                .name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
        {
            return Err(RezRuntimeError::InvalidRequirement {
                requirement: requirement.to_string(),
                source: RezCoreError::RequirementParse("invalid package family name".to_string()),
            });
        }
        Ok(parsed)
    }
}

/// A resolved context together with its exported environment.
#[derive(Debug, Clone)]
pub struct ResolvedEnvironment {
    context: ResolvedContext,
}

impl ResolvedEnvironment {
    /// The resolved context, including materialized package roots.
    #[must_use]
    pub fn context(&self) -> &ResolvedContext {
        &self.context
    }

    /// Environment variables generated by the resolved packages.
    #[must_use]
    pub fn environment(&self) -> &HashMap<String, String> {
        &self.context.environment_vars
    }

    /// Create a direct child process with exactly the resolved environment.
    ///
    /// Add arguments and a working directory through [`Command`]. No shell is
    /// involved. Executing a different target requires a compatible host.
    #[must_use]
    pub fn command<S: AsRef<OsStr>>(&self, program: S) -> Command {
        let mut command = Command::new(program);
        command.env_clear().envs(self.environment());
        for (name, value) in windows_process_environment() {
            if !self
                .environment()
                .keys()
                .any(|existing| existing.eq_ignore_ascii_case(&name))
            {
                command.env(name, value);
            }
        }
        command
    }

    /// Consume the result into its context and environment components.
    #[must_use]
    pub fn into_parts(self) -> (ResolvedContext, HashMap<String, String>) {
        let environment = self.context.environment_vars.clone();
        (self.context, environment)
    }
}
