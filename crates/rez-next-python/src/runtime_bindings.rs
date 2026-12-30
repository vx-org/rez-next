//! Python conversions for the shared Rust editor session.

use std::collections::HashMap;
use std::path::PathBuf;

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyModule};
use rez_next_runtime::{RezRuntime, RuntimeSession};

use crate::runtime::get_runtime;

fn invalid_argument(error: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn runtime_error(error: impl std::fmt::Display) -> PyErr {
    PyRuntimeError::new_err(error.to_string())
}

/// A reusable strict resolver with lazily cached family definitions.
#[pyclass(name = "Session", module = "rez_next.runtime")]
pub struct PyRuntimeSession(RuntimeSession);

fn packages_to_py(
    py: Python<'_>,
    packages: Vec<rez_next_runtime::ResolvedPackage>,
) -> PyResult<Vec<Py<PyDict>>> {
    let json = PyModule::import(py, "json")?;
    let mut out = Vec::with_capacity(packages.len());
    for package in packages {
        let entry = PyDict::new(py);
        entry.set_item("name", package.name)?;
        entry.set_item("version", package.version)?;
        entry.set_item("root", package.root)?;
        entry.set_item("tools", package.tools)?;
        let metadata = PyDict::new(py);
        for (key, value) in package.metadata {
            let encoded = serde_json::to_string(&value).map_err(runtime_error)?;
            let value = json.getattr("loads")?.call1((encoded,))?;
            metadata.set_item(key, value)?;
        }
        entry.set_item("metadata", metadata)?;
        out.push(entry.unbind());
    }
    Ok(out)
}

#[pymethods]
impl PyRuntimeSession {
    #[new]
    #[pyo3(signature = (repositories, *, parent=None, platform=None, arch=None, follow_links=false))]
    fn new(
        repositories: Vec<PathBuf>,
        parent: Option<HashMap<String, String>>,
        platform: Option<&str>,
        arch: Option<&str>,
        follow_links: bool,
    ) -> PyResult<Self> {
        let mut runtime = RezRuntime::new(repositories)
            .map_err(invalid_argument)?
            .with_package_links(follow_links)
            .with_parent_environment(parent.unwrap_or_default());
        match (platform, arch) {
            (Some(platform), Some(arch)) => {
                runtime = runtime
                    .with_target(platform, arch)
                    .map_err(invalid_argument)?;
            }
            (None, None) => {}
            _ => {
                return Err(invalid_argument(
                    "platform and arch must be supplied together",
                ));
            }
        }
        Ok(Self(runtime.session()))
    }

    /// Drop the session's family and definition caches.
    fn refresh(&mut self) {
        self.0.refresh();
    }

    /// List unreadable families skipped during prefix queries.
    fn skipped_families(&self) -> Vec<String> {
        self.0.completions().skipped_families()
    }

    /// Return matching families, versions and descriptions.
    #[pyo3(signature = (prefix="", limit=100))]
    fn packages(&self, py: Python<'_>, prefix: &str, limit: usize) -> PyResult<Vec<Py<PyDict>>> {
        let packages = py
            .detach(|| get_runtime().block_on(self.0.completions().packages(prefix, limit)))
            .map_err(runtime_error)?;
        packages
            .into_iter()
            .map(|item| {
                let dict = PyDict::new(py);
                dict.set_item("name", item.name)?;
                dict.set_item("versions", item.versions)?;
                dict.set_item("description", item.description)?;
                Ok(dict.unbind())
            })
            .collect()
    }

    /// List matching version strings in descending Rez order.
    #[pyo3(signature = (name, prefix="", limit=100))]
    fn versions(
        &self,
        py: Python<'_>,
        name: &str,
        prefix: &str,
        limit: usize,
    ) -> PyResult<Vec<String>> {
        py.detach(|| get_runtime().block_on(self.0.completions().versions(name, prefix, limit)))
            .map_err(runtime_error)
    }

    /// Complete a whole request, preserving any weak or conflict marker.
    #[pyo3(signature = (prefix, limit=100))]
    fn complete(&self, py: Python<'_>, prefix: &str, limit: usize) -> PyResult<Vec<String>> {
        py.detach(|| get_runtime().block_on(self.0.completions().requests(prefix, limit)))
            .map_err(runtime_error)
    }

    /// Resolve strictly without mutating the Python process environment.
    fn resolve(&self, py: Python<'_>, requests: Vec<String>) -> PyResult<Py<PyDict>> {
        let resolved = py
            .detach(|| get_runtime().block_on(self.0.resolve(requests)))
            .map_err(runtime_error)?
            .into_snapshot();
        let result = PyDict::new(py);
        result.set_item("packages", packages_to_py(py, resolved.packages)?)?;
        result.set_item("environment", resolved.environment)?;
        Ok(result.unbind())
    }

    /// Resolve strictly into a redacted plan without plaintext environment values.
    fn resolve_plan(&self, py: Python<'_>, requests: Vec<String>) -> PyResult<Py<PyDict>> {
        let plan = py
            .detach(|| get_runtime().block_on(self.0.resolve(requests)))
            .map_err(runtime_error)?
            .redacted_plan();
        let result = PyDict::new(py);
        result.set_item("schema_version", plan.schema_version)?;
        result.set_item("packages", packages_to_py(py, plan.packages)?)?;
        result.set_item("environment_keys", plan.environment_keys)?;
        Ok(result.unbind())
    }
}
