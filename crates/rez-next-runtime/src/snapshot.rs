//! The small, owned subset of a resolution that host SDKs can use directly.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::ResolvedEnvironment;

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

/// A host-owned environment, without solver internals or process side effects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnvironmentSnapshot {
    /// Resolved dependencies and requested packages, in activation order.
    pub packages: Vec<ResolvedPackage>,
    /// Complete child environment. Treat values as potentially sensitive.
    pub environment: BTreeMap<String, String>,
}

impl ResolvedEnvironment {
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
