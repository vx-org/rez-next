//! The small, owned subset of a resolution that host SDKs can use directly.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::ResolvedEnvironment;

/// Schema version for the redacted [`EnvironmentPlan`] projection.
pub const ENVIRONMENT_PLAN_SCHEMA_VERSION: u32 = 1;

/// A package selected by strict resolution, with its materialized variant root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResolvedPackage {
    /// Unqualified family name.
    pub name: String,
    /// Original version spelling. Absent for unversioned installations.
    pub version: Option<String>,
    /// Selected package or variant directory.
    pub root: Option<String>,
    /// Tools exported by the selected package.
    pub tools: Vec<String>,
    /// Extensible package metadata exposed to SDK consumers.
    ///
    /// Built-in metadata such as `optional_requires` and `provides` uses the
    /// same map as future package attributes. Unknown values stay JSON typed
    /// across the Node and Python bindings.
    pub metadata: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Redacted environment-plan projection safe for agent-facing receipts.
///
/// Contains resolved packages, provenance, typed metadata and sorted
/// environment variable names without exposing plaintext environment values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnvironmentPlan {
    /// Versioned projection schema identifier.
    pub schema_version: u32,
    /// Resolved dependencies and requested packages, in activation order.
    pub packages: Vec<ResolvedPackage>,
    /// Sorted environment variable names exported into the child environment.
    pub environment_keys: Vec<String>,
}

/// A host-owned environment, without solver internals or process side effects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnvironmentSnapshot {
    /// Resolved dependencies and requested packages, in activation order.
    pub packages: Vec<ResolvedPackage>,
    /// Complete child environment. Treat values as potentially sensitive.
    pub environment: BTreeMap<String, String>,
}

impl EnvironmentSnapshot {
    /// Project this snapshot into a redacted plan without plaintext env values.
    #[must_use]
    pub fn redacted_plan(&self) -> EnvironmentPlan {
        EnvironmentPlan {
            schema_version: ENVIRONMENT_PLAN_SCHEMA_VERSION,
            packages: self.packages.clone(),
            environment_keys: self.environment.keys().cloned().collect(),
        }
    }
}

impl ResolvedEnvironment {
    /// Project this resolution into a redacted plan without copying plaintext env values.
    #[must_use]
    pub fn redacted_plan(&self) -> EnvironmentPlan {
        let mut environment_keys: Vec<String> =
            self.context.environment_vars.keys().cloned().collect();
        environment_keys.sort();
        EnvironmentPlan {
            schema_version: ENVIRONMENT_PLAN_SCHEMA_VERSION,
            packages: self
                .context
                .resolved_packages
                .iter()
                .map(|package| ResolvedPackage {
                    root: package.root(),
                    name: package.name.clone(),
                    version: package.version.as_ref().map(|v| v.as_str().to_owned()),
                    tools: package.tools.clone(),
                    metadata: package.metadata_fields().into_iter().collect(),
                })
                .collect(),
            environment_keys,
        }
    }

    /// Consume the result for use by an editor or foreign-language host.
    #[must_use]
    pub fn into_snapshot(self) -> EnvironmentSnapshot {
        let context = self.context;
        EnvironmentSnapshot {
            packages: context
                .resolved_packages
                .into_iter()
                .map(|package| {
                    let metadata = package.metadata_fields().into_iter().collect();
                    ResolvedPackage {
                        root: package.root(),
                        name: package.name,
                        version: package.version.map(|v| v.as_str().to_owned()),
                        tools: package.tools,
                        metadata,
                    }
                })
                .collect(),
            environment: context.environment_vars.into_iter().collect(),
        }
    }
}
