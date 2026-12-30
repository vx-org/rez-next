//! Node-API boundary. All filesystem and solver work runs off the JS thread.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use napi::{Error, Result, Status};
use napi_derive::napi;
use rez_next_package::package_cache::{
    CacheEvent, CacheStatus, PackageCache, PackageCacheHook, VariantHandle,
};
use rez_next_runtime::{RezRuntime, RuntimeSession};
use serde_json::Value;

fn invalid_argument(error: impl std::fmt::Display) -> Error {
    Error::new(Status::InvalidArg, error.to_string())
}

fn failure(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}

fn status_code(status: CacheStatus) -> i32 {
    match status {
        CacheStatus::NotFound => 0,
        CacheStatus::Found => 1,
        CacheStatus::Created => 2,
        CacheStatus::Copying => 3,
        CacheStatus::CopyStalled => 4,
        CacheStatus::Pending => 5,
        CacheStatus::Removed => 6,
        CacheStatus::Skipped => 7,
    }
}

fn status_name(status: CacheStatus) -> &'static str {
    match status {
        CacheStatus::NotFound => "not_found",
        CacheStatus::Found => "found",
        CacheStatus::Created => "created",
        CacheStatus::Copying => "copying",
        CacheStatus::CopyStalled => "copy_stalled",
        CacheStatus::Pending => "pending",
        CacheStatus::Removed => "removed",
        CacheStatus::Skipped => "skipped",
    }
}

fn parse_handle(value: Value) -> Result<VariantHandle> {
    serde_json::from_value(value).map_err(invalid_argument)
}

fn operation_result(status: CacheStatus, path: Option<std::path::PathBuf>) -> Value {
    serde_json::json!({
        "status": status_code(status),
        "statusName": status_name(status),
        "path": path.map(|value| value.display().to_string()),
    })
}

struct EventQueue {
    events: Arc<Mutex<Vec<CacheEvent>>>,
}

impl PackageCacheHook for EventQueue {
    fn on_event(&self, event: &CacheEvent) {
        if let Ok(mut events) = self.events.lock() {
            events.push(event.clone());
        }
    }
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

    #[napi]
    pub async fn resolve_plan(&self, requests: Vec<String>) -> Result<Value> {
        let resolved = self.session.resolve(requests).await.map_err(failure)?;
        serde_json::to_value(resolved.redacted_plan()).map_err(failure)
    }
}

/// Native payload-cache operations for the Node SDK.
///
/// JavaScript owns callback registration. Rust records the same serializable
/// events as the Rust and Python cache APIs, and the JS wrapper drains them
/// after each operation before invoking user callbacks.
#[napi]
pub struct NativePackageCache {
    inner: PackageCache,
    events: Arc<Mutex<Vec<CacheEvent>>>,
}

#[napi]
impl NativePackageCache {
    #[napi(constructor)]
    pub fn new(path: String, read_only: bool) -> Result<Self> {
        let inner = if read_only {
            PackageCache::new_read_only(Path::new(&path))
        } else {
            PackageCache::new(Path::new(&path))
        }
        .map_err(invalid_argument)?;
        let events = Arc::new(Mutex::new(Vec::new()));
        inner.add_hook(Arc::new(EventQueue {
            events: Arc::clone(&events),
        }));
        Ok(Self { inner, events })
    }

    #[napi]
    pub fn read_only(&self) -> bool {
        self.inner.is_read_only()
    }

    #[napi]
    pub fn get_cached_root(&self, handle: Value) -> Result<Value> {
        let handle = parse_handle(handle)?;
        let (status, path) = self.inner.get_cached_root(&handle);
        Ok(operation_result(status, path))
    }

    #[napi]
    pub fn add_variant(&self, handle: Value, source_root: String, force: bool) -> Result<Value> {
        let handle = parse_handle(handle)?;
        let (status, path) = self
            .inner
            .add_variant(&handle, Path::new(&source_root), force)
            .map_err(failure)?;
        Ok(operation_result(status, Some(path)))
    }

    #[napi]
    pub fn remove_variant(&self, handle: Value) -> Result<Value> {
        let handle = parse_handle(handle)?;
        let (status, path) = self.inner.remove_variant(&handle);
        Ok(operation_result(status, path))
    }

    #[napi]
    pub fn clean(&self, time_limit_secs: Option<u32>) -> Result<Value> {
        let stats = self.inner.clean(time_limit_secs.map(u64::from));
        Ok(serde_json::json!({
            "entriesDeleted": stats.entries_deleted,
            "bytesDeleted": stats.deleted_bytes,
        }))
    }

    #[napi]
    pub fn poll_events(&self) -> Result<Value> {
        let events = self
            .events
            .lock()
            .map_err(|_| failure("package cache event queue lock poisoned"))?
            .drain(..)
            .collect::<Vec<_>>();
        serde_json::to_value(events).map_err(failure)
    }
}
