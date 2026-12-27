//! Resolved context implementation

use crate::{EnvironmentManager, ShellType};
use rez_next_common::RezCoreError;
use rez_next_package::{Package, PackageRequirement};
use rez_next_rex::RexEnvironment;
use rez_next_version::Version;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use uuid::Uuid;

/// Resolved context representing a complete package environment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedContext {
    /// Unique context identifier
    pub id: String,

    /// Context name
    pub name: Option<String>,

    /// Original requirements that led to this context
    pub requirements: Vec<PackageRequirement>,

    /// Resolved packages in dependency order
    pub resolved_packages: Vec<Package>,

    /// Environment variables
    pub environment_vars: HashMap<String, String>,

    /// Context metadata
    pub metadata: HashMap<String, String>,

    /// Context creation timestamp
    pub created_at: i64,

    /// Context suite (if any)
    pub suite: Option<String>,

    /// Platform information
    pub platform: Option<String>,

    /// Architecture information
    pub arch: Option<String>,

    /// Context status
    pub status: ContextStatus,

    /// Context configuration
    pub config: ContextConfig,
}

/// Context status enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContextStatus {
    /// Context is being resolved
    Resolving,
    /// Context is resolved and ready
    Resolved,
    /// Context resolution failed
    Failed,
    /// Context is cached
    Cached,
}

/// Context configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ContextConfig {
    /// Whether to include parent environment variables
    pub inherit_parent_env: bool,
    /// Shell type for environment generation
    pub shell_type: ShellType,
    /// Working directory for the context
    pub working_directory: Option<PathBuf>,
    /// Additional environment variables to set
    pub additional_env_vars: HashMap<String, String>,
    /// Variables to unset
    pub unset_vars: Vec<String>,
    /// PATH modification strategy
    pub path_strategy: PathStrategy,
}

/// PATH modification strategy
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PathStrategy {
    /// Prepend to existing PATH
    Prepend,
    /// Append to existing PATH
    Append,
    /// Replace PATH entirely
    Replace,
    /// Don't modify PATH
    NoModify,
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            inherit_parent_env: false,
            shell_type: ShellType::Bash,
            working_directory: None,
            additional_env_vars: HashMap::new(),
            unset_vars: Vec::new(),
            path_strategy: PathStrategy::Prepend,
        }
    }
}

impl ResolvedContext {
    /// Create a new resolved context from requirements
    pub fn from_requirements(requirements: Vec<PackageRequirement>) -> Self {
        let id = Uuid::new_v4().to_string();
        let created_at = chrono::Utc::now().timestamp();

        Self {
            id,
            name: None,
            requirements,
            resolved_packages: Vec::new(),
            environment_vars: HashMap::new(),
            metadata: HashMap::new(),
            created_at,
            suite: None,
            platform: None,
            arch: None,
            status: ContextStatus::Resolving,
            config: ContextConfig::default(),
        }
    }

    /// Return requirements added by Rez configuration during resolution.
    pub fn implicit_packages(&self) -> Vec<PackageRequirement> {
        self.metadata
            .get(RESOLVED_CONTEXT_IMPLICIT_PACKAGES_KEY)
            .and_then(|value| serde_json::from_str(value).ok())
            .unwrap_or_default()
    }

    /// Store requirements added by Rez configuration during resolution.
    pub fn set_implicit_packages(&mut self, requirements: Vec<PackageRequirement>) {
        self.metadata.insert(
            RESOLVED_CONTEXT_IMPLICIT_PACKAGES_KEY.to_string(),
            serde_json::to_string(&requirements).unwrap_or_else(|_| "[]".to_string()),
        );
    }

    /// Return the ephemeral requirements selected during resolution.
    pub fn resolved_ephemerals(&self) -> Vec<PackageRequirement> {
        self.metadata
            .get(RESOLVED_CONTEXT_EPHEMERALS_KEY)
            .and_then(|value| serde_json::from_str(value).ok())
            .unwrap_or_default()
    }

    /// Store the ephemeral requirements selected during resolution.
    pub fn set_resolved_ephemerals(&mut self, requirements: Vec<PackageRequirement>) {
        self.metadata.insert(
            RESOLVED_CONTEXT_EPHEMERALS_KEY.to_string(),
            serde_json::to_string(&requirements).unwrap_or_else(|_| "[]".to_string()),
        );
    }

    /// Get a package by name
    pub fn get_package(&self, name: &str) -> Option<&Package> {
        self.resolved_packages.iter().find(|p| p.name == name)
    }

    /// Get the number of resolved packages
    pub fn package_count(&self) -> usize {
        self.resolved_packages.len()
    }

    /// Get all package names
    pub fn get_package_names(&self) -> Vec<String> {
        self.resolved_packages
            .iter()
            .map(|p| p.name.clone())
            .collect()
    }

    /// Check if a package is included in the context
    pub fn contains_package(&self, name: &str) -> bool {
        self.resolved_packages.iter().any(|p| p.name == name)
    }

    /// Get environment variable by name
    pub fn get_env_var(&self, name: &str) -> Option<String> {
        self.environment_vars.get(name).cloned()
    }

    /// Set an environment variable
    pub fn set_env_var(&mut self, name: String, value: String) {
        self.environment_vars.insert(name, value);
    }

    /// Set context name
    pub fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }

    /// Set context suite
    pub fn set_suite(&mut self, suite: String) {
        self.suite = Some(suite);
    }

    /// Set platform information
    pub fn set_platform(&mut self, platform: String) {
        self.platform = Some(platform);
    }

    /// Set architecture information
    pub fn set_arch(&mut self, arch: String) {
        self.arch = Some(arch);
    }

    /// Add metadata
    pub fn add_metadata(&mut self, key: String, value: String) {
        self.metadata.insert(key, value);
    }

    /// Set context configuration
    pub fn set_config(&mut self, config: ContextConfig) {
        self.config = config;
    }

    /// Generate environment variables for this context
    pub async fn generate_environment(&mut self) -> Result<(), RezCoreError> {
        self.environment_vars = self.get_environ(None).await?;
        Ok(())
    }

    /// Generate the environment produced by this context.
    ///
    /// An explicit parent environment is interpreted according to this
    /// context's inheritance policy. Context-level `REZ_USED_*` metadata is
    /// added after package actions.
    pub async fn get_environ(
        &self,
        parent_environment: Option<HashMap<String, String>>,
    ) -> Result<HashMap<String, String>, RezCoreError> {
        Ok(self.get_rex_environment(parent_environment).await?.vars)
    }

    /// Generate the complete Rex activation state for this context.
    pub async fn get_rex_environment(
        &self,
        parent_environment: Option<HashMap<String, String>>,
    ) -> Result<RexEnvironment, RezCoreError> {
        let environment_manager = match parent_environment {
            Some(environment) => {
                EnvironmentManager::with_parent_environment(self.config.clone(), environment)
            }
            None => EnvironmentManager::new(self.config.clone()),
        };
        let resolved_ephemeral_names = self
            .resolved_ephemerals()
            .iter()
            .map(|requirement| requirement.name.trim_start_matches('.').to_string())
            .collect::<HashSet<_>>();
        let mut environment = environment_manager
            .generate_rex_environment_with_ephemerals(
                &self.resolved_packages,
                &resolved_ephemeral_names,
                self.metadata.get("package_paths").map(String::as_str),
            )
            .await?;
        self.add_context_environment_metadata(&mut environment.vars);
        Ok(environment)
    }

    fn add_context_environment_metadata(&self, environment: &mut HashMap<String, String>) {
        let request = self
            .requirements
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        let resolved_packages = self
            .resolved_packages
            .iter()
            .map(|package| match &package.version {
                Some(version) => format!("{}-{}", package.name, version.as_str()),
                None => package.name.clone(),
            })
            .collect::<Vec<_>>();
        let resolve = resolved_packages.join(" ");

        environment.insert("REZ_USED_REQUEST".to_string(), request);
        environment.insert("REZ_USED_RESOLVE".to_string(), resolve.clone());
        environment.insert("REZ_USED_PACKAGES_NAMES".to_string(), resolve);
        environment.insert(
            "REZ_USED_IMPLICIT_PACKAGES".to_string(),
            self.implicit_packages()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" "),
        );
        let resolved_ephemerals = self.resolved_ephemerals();
        if !resolved_ephemerals.is_empty() {
            environment.insert(
                "REZ_USED_EPH_RESOLVE".to_string(),
                resolved_ephemerals
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        environment.insert(
            "REZ_USED_VERSION".to_string(),
            env!("CARGO_PKG_VERSION").to_string(),
        );
        environment.insert(
            "REZ_USED_TIMESTAMP".to_string(),
            self.created_at.to_string(),
        );
        environment.insert("REZ_USED_REQUESTED_TIMESTAMP".into(), "0".into());
        if let Some(package_paths) = self.metadata.get("package_paths") {
            environment.insert("REZ_USED_PACKAGES_PATH".to_string(), package_paths.clone());
        }
    }

    /// Get all tools from resolved packages
    pub fn get_all_tools(&self) -> Vec<String> {
        let mut all_tools = Vec::new();
        for package in &self.resolved_packages {
            all_tools.extend(package.tools.iter().cloned());
        }
        all_tools.sort();
        all_tools.dedup();
        all_tools
    }

    /// Get package by name and version
    pub fn get_package_by_version(&self, name: &str, version: &Version) -> Option<&Package> {
        self.resolved_packages
            .iter()
            .find(|p| p.name == name && p.version.as_ref() == Some(version))
    }

    /// Check if context satisfies a requirement
    pub fn satisfies_requirement(&self, requirement: &PackageRequirement) -> bool {
        for package in &self.resolved_packages {
            if package.name == requirement.name {
                if let Some(ref version) = package.version {
                    return requirement.satisfied_by(version);
                } else {
                    // Package without version satisfies any requirement for that package
                    return true;
                }
            }
        }
        false
    }

    /// Get context summary
    pub fn get_summary(&self) -> ContextSummary {
        let mut package_versions = HashMap::new();
        let mut total_tools = 0;

        for package in &self.resolved_packages {
            if let Some(ref version) = package.version {
                package_versions.insert(package.name.clone(), version.as_str().to_string());
            } else {
                package_versions.insert(package.name.clone(), "latest".to_string());
            }
            total_tools += package.tools.len();
        }

        ContextSummary {
            id: self.id.clone(),
            name: self.name.clone(),
            package_count: self.resolved_packages.len(),
            tool_count: total_tools,
            env_var_count: self.environment_vars.len(),
            status: self.status.clone(),
            created_at: self.created_at,
            package_versions,
        }
    }

    /// Validate the context
    pub fn validate(&self) -> Result<(), RezCoreError> {
        // Check that all requirements are satisfied
        for requirement in &self.requirements {
            if !self.satisfies_requirement(requirement) {
                return Err(RezCoreError::ContextError(format!(
                    "Requirement not satisfied: {}",
                    requirement.requirement_string()
                )));
            }
        }

        // Validate all packages
        for package in &self.resolved_packages {
            package.validate().map_err(|e| {
                RezCoreError::ContextError(format!("Invalid package {}: {}", package.name, e))
            })?;
        }

        Ok(())
    }

    /// Clone the context with a new ID
    pub fn clone_with_new_id(&self) -> Self {
        let mut cloned = self.clone();
        cloned.id = Uuid::new_v4().to_string();
        cloned.created_at = chrono::Utc::now().timestamp();
        cloned
    }

    /// Get context fingerprint (for caching)
    pub fn get_fingerprint(&self) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();

        // Hash requirements
        for req in &self.requirements {
            req.requirement_string().hash(&mut hasher);
        }

        // Hash platform and arch
        self.platform.hash(&mut hasher);
        self.arch.hash(&mut hasher);

        // Hash configuration
        self.config.inherit_parent_env.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }
}

pub(crate) const CONTEXT_PARENT_VARIABLES_KEY: &str = "__rez_next_parent_variables";
pub(crate) const CONTEXT_ALL_PARENT_VARIABLES_KEY: &str = "__rez_next_all_parent_variables";
const RESOLVED_CONTEXT_IMPLICIT_PACKAGES_KEY: &str = "__rez_next_implicit_packages";
const RESOLVED_CONTEXT_EPHEMERALS_KEY: &str = "__rez_next_resolved_ephemerals";

impl ContextConfig {
    /// Return parent variables whose original values may be inherited.
    pub fn parent_variables(&self) -> Vec<String> {
        self.additional_env_vars
            .get(CONTEXT_PARENT_VARIABLES_KEY)
            .and_then(|value| serde_json::from_str(value).ok())
            .unwrap_or_default()
    }

    /// Configure parent variables whose original values may be inherited.
    pub fn set_parent_variables(&mut self, variables: Vec<String>) {
        self.additional_env_vars.insert(
            CONTEXT_PARENT_VARIABLES_KEY.to_string(),
            serde_json::to_string(&variables).unwrap_or_else(|_| "[]".to_string()),
        );
    }

    /// Return whether all touched variables inherit their parent value.
    pub fn all_parent_variables(&self) -> bool {
        self.additional_env_vars
            .get(CONTEXT_ALL_PARENT_VARIABLES_KEY)
            .and_then(|value| value.parse().ok())
            .unwrap_or(false)
    }

    /// Configure whether all touched variables inherit their parent value.
    pub fn set_all_parent_variables(&mut self, enabled: bool) {
        self.additional_env_vars.insert(
            CONTEXT_ALL_PARENT_VARIABLES_KEY.to_string(),
            enabled.to_string(),
        );
    }
}

/// Context summary for display and caching
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextSummary {
    /// Context ID
    pub id: String,
    /// Context name
    pub name: Option<String>,
    /// Number of packages
    pub package_count: usize,
    /// Number of tools
    pub tool_count: usize,
    /// Number of environment variables
    pub env_var_count: usize,
    /// Context status
    pub status: ContextStatus,
    /// Creation timestamp
    pub created_at: i64,
    /// Package versions
    pub package_versions: HashMap<String, String>,
}

/// Context builder for creating contexts with fluent API
#[derive(Debug)]
pub struct ContextBuilder {
    requirements: Vec<PackageRequirement>,
    name: Option<String>,
    suite: Option<String>,
    platform: Option<String>,
    arch: Option<String>,
    config: ContextConfig,
    metadata: HashMap<String, String>,
}

impl ContextBuilder {
    /// Create a new context builder
    pub fn new() -> Self {
        Self {
            requirements: Vec::new(),
            name: None,
            suite: None,
            platform: None,
            arch: None,
            config: ContextConfig::default(),
            metadata: HashMap::new(),
        }
    }

    /// Add a requirement
    pub fn with_requirement(mut self, requirement: PackageRequirement) -> Self {
        self.requirements.push(requirement);
        self
    }

    /// Add multiple requirements
    pub fn with_requirements(mut self, requirements: Vec<PackageRequirement>) -> Self {
        self.requirements.extend(requirements);
        self
    }

    /// Set context name
    pub fn with_name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    /// Set suite
    pub fn with_suite(mut self, suite: String) -> Self {
        self.suite = Some(suite);
        self
    }

    /// Set platform
    pub fn with_platform(mut self, platform: String) -> Self {
        self.platform = Some(platform);
        self
    }

    /// Set architecture
    pub fn with_arch(mut self, arch: String) -> Self {
        self.arch = Some(arch);
        self
    }

    /// Set configuration
    pub fn with_config(mut self, config: ContextConfig) -> Self {
        self.config = config;
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }

    /// Build the context (without resolving)
    pub fn build(self) -> ResolvedContext {
        let mut context = ResolvedContext::from_requirements(self.requirements);
        context.name = self.name;
        context.suite = self.suite;
        context.platform = self.platform;
        context.arch = self.arch;
        context.config = self.config;
        context.metadata = self.metadata;
        context
    }
}

impl Default for ContextBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rez_next_package::PackageRequirement;

    #[test]
    fn test_context_config_default() {
        let config = ContextConfig::default();

        assert!(!config.inherit_parent_env);
        assert!(config.additional_env_vars.is_empty());
        assert!(config.unset_vars.is_empty());
        assert_eq!(config.path_strategy, crate::PathStrategy::Prepend);
    }

    #[test]
    fn test_context_builder_new() {
        let builder = ContextBuilder::new();

        assert!(builder.requirements.is_empty());
        assert!(builder.name.is_none());
        assert!(builder.suite.is_none());
        assert!(builder.platform.is_none());
        assert!(builder.arch.is_none());
        assert_eq!(builder.metadata.len(), 0);
    }

    #[test]
    fn test_context_builder_with_requirement() {
        let req = PackageRequirement::new("python".to_string());
        let builder = ContextBuilder::new().with_requirement(req);

        assert_eq!(builder.requirements.len(), 1);
    }

    #[test]
    fn test_context_builder_with_requirements() {
        let reqs = vec![
            PackageRequirement::new("python".to_string()),
            PackageRequirement::new("maya".to_string()),
        ];
        let builder = ContextBuilder::new().with_requirements(reqs);

        assert_eq!(builder.requirements.len(), 2);
    }

    #[test]
    fn test_context_builder_with_name() {
        let builder = ContextBuilder::new().with_name("my_context".to_string());

        assert_eq!(builder.name, Some("my_context".to_string()));
    }

    #[test]
    fn test_context_builder_with_suite() {
        let builder = ContextBuilder::new().with_suite("my_suite".to_string());

        assert_eq!(builder.suite, Some("my_suite".to_string()));
    }

    #[test]
    fn test_context_builder_with_platform() {
        let builder = ContextBuilder::new().with_platform("linux".to_string());

        assert_eq!(builder.platform, Some("linux".to_string()));
    }

    #[test]
    fn test_context_builder_with_arch() {
        let builder = ContextBuilder::new().with_arch("x86_64".to_string());

        assert_eq!(builder.arch, Some("x86_64".to_string()));
    }

    #[test]
    fn test_context_builder_with_metadata() {
        let builder =
            ContextBuilder::new().with_metadata("project".to_string(), "my_project".to_string());

        assert_eq!(builder.metadata.len(), 1);
        assert_eq!(
            builder.metadata.get("project"),
            Some(&"my_project".to_string())
        );
    }

    #[test]
    fn test_context_builder_fluent_api() {
        let req1 = PackageRequirement::new("python".to_string());
        let req2 = PackageRequirement::new("maya".to_string());

        let builder = ContextBuilder::new()
            .with_requirement(req1)
            .with_requirement(req2)
            .with_name("test_context".to_string())
            .with_platform("windows".to_string())
            .with_arch("ARM64".to_string())
            .with_metadata("env".to_string(), "prod".to_string());

        assert_eq!(builder.requirements.len(), 2);
        assert_eq!(builder.name, Some("test_context".to_string()));
        assert_eq!(builder.platform, Some("windows".to_string()));
        assert_eq!(builder.arch, Some("ARM64".to_string()));
        assert_eq!(builder.metadata.len(), 1);
    }

    #[test]
    fn test_context_builder_build() {
        let req = PackageRequirement::new("python".to_string());
        let context = ContextBuilder::new()
            .with_requirement(req)
            .with_name("test".to_string())
            .build();

        // Verify the context was created successfully
        // Note: we can't access private fields, but we can verify it doesn't panic
        let _ = context;
    }
}
