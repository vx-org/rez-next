//! Opt-in execution of a selected package function in a fresh Python process.
//! The worker returns typed Rex actions. Its output is never evaluated as Rex.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use rez_next_common::RezCoreError;
use rez_next_package::deferred_commands::{PythonHook, TRUSTED_PYTHON, check_python_hooks};
use rez_next_package::{Package, Requirement};
use rez_next_repository::RepositoryManager;
use rez_next_rex::{RexAction, RexActionType};
use rez_next_solver::{DependencyResolver, SolverConfig};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, Command};

const WORKER: &str = include_str!("python_hook.py");
const RESPONSE_LIMIT: u64 = 4 * 1024 * 1024;
const MAX_NESTED_RESOLVES: usize = 16;

pub(crate) struct HookContext<'a> {
    pub packages: &'a [Package],
    pub ephemerals: &'a HashSet<String>,
    pub parent: &'a HashMap<String, String>,
    pub paths: Option<&'a str>,
    pub building: bool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Reply {
    Actions { actions: Vec<RexActionType> },
    Resolve { resolve: Vec<String> },
    Failure { error: String },
}

fn binding(package: &Package) -> Value {
    let root = package.root();
    json!({
        "name": package.name,
        "version": package.version.as_ref().map_or("", |v| v.as_str()),
        "root": root,
        "base": package.base.as_ref().or(root.as_ref()),
        "tools": package.tools,
    })
}

async fn send(input: &mut ChildStdin, payload: &Value) -> Result<(), RezCoreError> {
    let mut bytes = serde_json::to_vec(payload)?;
    bytes.push(b'\n');
    input.write_all(&bytes).await?;
    Ok(())
}

impl HookContext<'_> {
    /// Nested queries share the outer repository paths. They never run
    /// activation hooks, so a query cannot recursively launch a Python worker.
    async fn resolve(&self, requests: Vec<String>) -> Result<Vec<Value>, RezCoreError> {
        let paths = self.paths.ok_or_else(|| {
            RezCoreError::Solver("No repository paths for a nested resolve".into())
        })?;
        let repositories = RepositoryManager::from_filesystem_paths(std::env::split_paths(paths));
        let requirements = requests
            .iter()
            .map(|text| {
                text.parse::<Requirement>()
                    .map_err(RezCoreError::RequirementParse)
            })
            .collect::<Result<_, _>>()?;
        let config = SolverConfig {
            strict_mode: true,
            ..Default::default()
        };
        DependencyResolver::new(Arc::new(repositories), config)
            .resolve(requirements)
            .await?
            .resolved_packages
            .iter()
            .map(|info| {
                info.try_materialized_package()
                    .map(|package| binding(&package))
            })
            .collect()
    }

    pub async fn run(
        &self,
        package: &Package,
        hook: PythonHook<'_>,
        variables: &HashMap<String, String>,
    ) -> Result<Vec<RexAction>, RezCoreError> {
        check_python_hooks(package)?;
        let python = PathBuf::from(std::env::var_os(TRUSTED_PYTHON).unwrap_or_default());
        if !python.is_absolute() || !python.is_file() {
            return Err(RezCoreError::ConfigError(format!(
                "{TRUSTED_PYTHON} must be an absolute path to a Python interpreter"
            )));
        }
        let base = package
            .base
            .clone()
            .or_else(|| package.root())
            .ok_or_else(|| {
                RezCoreError::ExecutionError(
                    "Python activation requires a package directory".into(),
                )
            })?;
        let source = tokio::fs::read_to_string(Path::new(&base).join("package.py")).await?;
        if !hook.matches(&source) {
            return Err(RezCoreError::ExecutionError(format!(
                "Definition of {} changed after resolution. Refresh the session and resolve again",
                package.name
            )));
        }
        let payload = json!({
            "name": package.name,
            "phase": hook.phase,
            "source": source,
            "environment": variables,
            "building": self.building,
            "ephemerals": self.ephemerals,
            "packages": self.packages.iter().map(binding).collect::<Vec<_>>(),
        });
        let actions = tokio::time::timeout(Duration::from_secs(15), self.execute(python, payload))
            .await
            .map_err(|_| RezCoreError::ExecutionError("Python hook timed out".into()))?
            .map_err(|error| {
                RezCoreError::ExecutionError(format!(
                    "{} in {}: {error}",
                    hook.phase,
                    package.qualified_name()
                ))
            })?;
        Ok(actions
            .into_iter()
            .map(|action_type| RexAction {
                action_type,
                source_package: Some(package.name.clone()),
            })
            .collect())
    }

    async fn execute(
        &self,
        python: PathBuf,
        payload: Value,
    ) -> Result<Vec<RexActionType>, RezCoreError> {
        let mut command = Command::new(python);
        command
            .args(["-I", "-S", "-B", "-X", "utf8", "-c", WORKER])
            .env_clear()
            // CPython 3.9 and 3.10 need the Windows system directory during
            // interpreter startup, even for a caller with an empty parent.
            .envs(rez_next_common::windows_process_environment())
            .envs(self.parent)
            .env_remove(TRUSTED_PYTHON)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        let mut child = command.spawn()?;
        let mut input = child.stdin.take().expect("piped stdin");
        let mut output = BufReader::new(
            child
                .stdout
                .take()
                .expect("piped stdout")
                .take(RESPONSE_LIMIT),
        );
        send(&mut input, &payload).await?;
        for _ in 0..=MAX_NESTED_RESOLVES {
            let mut line = String::new();
            output.read_line(&mut line).await?;
            if !line.ends_with('\n') {
                return Err(RezCoreError::ExecutionError(
                    "Missing or oversized Python response".into(),
                ));
            }
            match serde_json::from_str::<Reply>(&line)? {
                Reply::Actions { actions } => {
                    drop(input);
                    if !child.wait().await?.success() {
                        return Err(RezCoreError::ExecutionError(
                            "Python hook exited abnormally".into(),
                        ));
                    }
                    return Ok(actions);
                }
                Reply::Failure { error } => return Err(RezCoreError::ExecutionError(error)),
                Reply::Resolve { resolve } => {
                    let reply = match self.resolve(resolve).await {
                        Ok(packages) => json!({ "packages": packages }),
                        Err(error) => json!({ "error": error.to_string() }),
                    };
                    send(&mut input, &reply).await?;
                }
            }
        }
        Err(RezCoreError::ExecutionError(
            "Too many nested Python requests".into(),
        ))
    }
}
