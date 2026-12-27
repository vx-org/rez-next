//! Node-API boundary. All filesystem and solver work runs off the JS thread.

use std::collections::HashMap;

use napi::{Error, Result, Status};
use napi_derive::napi;
use rez_next_runtime::{RezRuntime, RuntimeSession};
use serde_json::Value;

fn invalid_argument(error: impl std::fmt::Display) -> Error {
    Error::new(Status::InvalidArg, error.to_string())
}

fn failure(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}

/// The JS wrapper replaces the instance on refresh. Pending promises retain
/// their own session, so refresh never races with an in-flight query.
#[napi]
pub struct NativeSession {
    session: RuntimeSession,
}

#[napi]
impl NativeSession {
    #[napi(constructor)]
    pub fn new(
        repositories: Vec<String>,
        parent: HashMap<String, String>,
        follow_links: bool,
        platform: Option<String>,
        arch: Option<String>,
    ) -> Result<Self> {
        let mut runtime = RezRuntime::new(repositories)
            .map_err(invalid_argument)?
            .with_package_links(follow_links)
            .with_parent_environment(parent);
        match (platform, arch) {
            (Some(platform), Some(arch)) => {
                runtime = runtime
                    .with_target(&platform, &arch)
                    .map_err(invalid_argument)?;
            }
            (None, None) => {}
            _ => {
                return Err(invalid_argument(
                    "platform and arch must be supplied together",
                ));
            }
        }
        Ok(Self {
            session: runtime.session(),
        })
    }

    #[napi]
    pub fn skipped_families(&self) -> Vec<String> {
        self.session.completions().skipped_families()
    }

    #[napi]
    pub async fn packages(&self, prefix: String, limit: u32) -> Result<Value> {
        let packages = self
            .session
            .completions()
            .packages(&prefix, limit as usize)
            .await
            .map_err(failure)?;
        serde_json::to_value(packages).map_err(failure)
    }

    #[napi]
    pub async fn versions(&self, name: String, prefix: String, limit: u32) -> Result<Vec<String>> {
        self.session
            .completions()
            .versions(&name, &prefix, limit as usize)
            .await
            .map_err(failure)
    }

    #[napi]
    pub async fn complete(&self, prefix: String, limit: u32) -> Result<Vec<String>> {
        self.session
            .completions()
            .requests(&prefix, limit as usize)
            .await
            .map_err(failure)
    }

    #[napi]
    pub async fn resolve(&self, requests: Vec<String>) -> Result<Value> {
        let resolved = self.session.resolve(requests).await.map_err(failure)?;
        serde_json::to_value(resolved.into_snapshot()).map_err(failure)
    }
}
