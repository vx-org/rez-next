//! C++17 SDK. CXX owns the generated ABI and allocation boundaries.

use std::error::Error;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::runtime::{Builder, Runtime};

use rez_next_package::package_cache::{
    CacheEvent, CacheStatus, PackageCache as PayloadPackageCache, PackageCacheHook, VariantHandle,
};
use rez_next_runtime::{RezRuntime, RuntimeSession};

#[cxx::bridge(namespace = "rez_next")]
mod ffi {
    struct SessionOptions {
        platform: String,
        arch: String,
        follow_links: bool,
    }

    struct Variable {
        name: String,
        value: String,
    }

    struct PackageCompletion {
        name: String,
        versions: Vec<String>,
        description: String,
        has_description: bool,
    }

    struct ResolvedPackage {
        name: String,
        version: String,
        root: String,
        tools: Vec<String>,
        metadata: Vec<Variable>,
    }

    struct Resolution {
        packages: Vec<ResolvedPackage>,
        environment: Vec<Variable>,
    }

    struct EnvironmentPlan {
        schema_version: u32,
        packages: Vec<ResolvedPackage>,
        environment_keys: Vec<String>,
    }

    extern "Rust" {
        type Session;
        fn open_session(
            repositories: &[String],
            parent: &[Variable],
            options: &SessionOptions,
        ) -> Result<Box<Session>>;
        fn refresh(self: &mut Session);
        fn skipped_families(self: &Session) -> Vec<String>;
        fn packages(self: &Session, prefix: &str, limit: u32) -> Result<Vec<PackageCompletion>>;
        fn versions(self: &Session, name: &str, prefix: &str, limit: u32) -> Result<Vec<String>>;
        fn complete(self: &Session, prefix: &str, limit: u32) -> Result<Vec<String>>;
        fn resolve(self: &Session, requests: &[String]) -> Result<Resolution>;
        fn resolve_plan(self: &Session, requests: &[String]) -> Result<EnvironmentPlan>;

        type PackageCache;
        fn open_package_cache(path: &str, read_only: bool) -> Result<Box<PackageCache>>;
        fn get_cached_root(self: &PackageCache, handle_json: &str) -> Result<String>;
        fn add_variant(
            self: &PackageCache,
            handle_json: &str,
            source_root: &str,
            force: bool,
        ) -> Result<String>;
        fn remove_variant(self: &PackageCache, handle_json: &str) -> Result<String>;
        fn clean(self: &PackageCache, time_limit_secs: u64) -> Result<String>;
        fn poll_events(self: &PackageCache) -> Vec<String>;
    }
}

pub struct Session {
    executor: Runtime,
    inner: RuntimeSession,
}

fn open_session(
    repositories: &[String],
    parent: &[ffi::Variable],
    options: &ffi::SessionOptions,
) -> Result<Box<Session>, Box<dyn Error>> {
    let mut runtime = RezRuntime::new(repositories)?
        .with_package_links(options.follow_links)
        .with_parent_environment(
            parent
                .iter()
                .map(|v| (v.name.clone(), v.value.clone()))
                .collect(),
        );
    if !options.platform.is_empty() || !options.arch.is_empty() {
        runtime = runtime.with_target(&options.platform, &options.arch)?;
    }
    Ok(Box::new(Session {
        executor: Builder::new_current_thread().enable_all().build()?,
        inner: runtime.session(),
    }))
}

impl Session {
    fn refresh(&mut self) {
        self.inner.refresh();
    }

    fn skipped_families(&self) -> Vec<String> {
        self.inner.completions().skipped_families()
    }

    fn packages(
        &self,
        prefix: &str,
        limit: u32,
    ) -> Result<Vec<ffi::PackageCompletion>, Box<dyn Error>> {
        let packages = self
            .executor
            .block_on(self.inner.completions().packages(prefix, limit as usize))?;
        Ok(packages
            .into_iter()
            .map(|p| ffi::PackageCompletion {
                name: p.name,
                versions: p.versions,
                has_description: p.description.is_some(),
                description: p.description.unwrap_or_default(),
            })
            .collect())
    }

    fn versions(
        &self,
        name: &str,
        prefix: &str,
        limit: u32,
    ) -> Result<Vec<String>, Box<dyn Error>> {
        Ok(self.executor.block_on(self.inner.completions().versions(
            name,
            prefix,
            limit as usize,
        ))?)
    }

    fn complete(&self, prefix: &str, limit: u32) -> Result<Vec<String>, Box<dyn Error>> {
        Ok(self
            .executor
            .block_on(self.inner.completions().requests(prefix, limit as usize))?)
    }

    fn resolve(&self, requests: &[String]) -> Result<ffi::Resolution, Box<dyn Error>> {
        let resolved = self
            .executor
            .block_on(self.inner.resolve(requests))?
            .into_snapshot();
        Ok(ffi::Resolution {
            packages: convert_packages(resolved.packages),
            environment: resolved
                .environment
                .into_iter()
                .map(|(name, value)| ffi::Variable { name, value })
                .collect(),
        })
    }

    fn resolve_plan(&self, requests: &[String]) -> Result<ffi::EnvironmentPlan, Box<dyn Error>> {
        let plan = self
            .executor
            .block_on(self.inner.resolve(requests))?
            .redacted_plan();
        Ok(ffi::EnvironmentPlan {
            schema_version: plan.schema_version,
            packages: convert_packages(plan.packages),
            environment_keys: plan.environment_keys,
        })
    }
}

fn convert_packages(packages: Vec<rez_next_runtime::ResolvedPackage>) -> Vec<ffi::ResolvedPackage> {
    packages
        .into_iter()
        .map(|p| ffi::ResolvedPackage {
            name: p.name,
            version: p.version.unwrap_or_default(),
            root: p.root.unwrap_or_default(),
            tools: p.tools,
            metadata: p
                .metadata
                .into_iter()
                .map(|(name, value)| ffi::Variable {
                    name,
                    value: serde_json::to_string(&value).unwrap_or_else(|_| "null".to_string()),
                })
                .collect(),
        })
        .collect()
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

fn cache_result(status: CacheStatus, path: Option<std::path::PathBuf>) -> String {
    serde_json::json!({
        "status": status_code(status),
        "statusName": status_name(status),
        "path": path.map(|value| value.display().to_string()),
    })
    .to_string()
}

fn parse_handle(handle_json: &str) -> Result<VariantHandle, Box<dyn Error>> {
    Ok(serde_json::from_str(handle_json)?)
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

/// C++ package-cache bridge. Events are exposed as JSON strings so the CXX ABI
/// stays additive and a C++ wrapper can dispatch them to `std::function` hooks.
pub struct PackageCache {
    inner: PayloadPackageCache,
    events: Arc<Mutex<Vec<CacheEvent>>>,
}

fn open_package_cache(path: &str, read_only: bool) -> Result<Box<PackageCache>, Box<dyn Error>> {
    let inner = if read_only {
        PayloadPackageCache::new_read_only(Path::new(path))
    } else {
        PayloadPackageCache::new(Path::new(path))
    }?;
    let events = Arc::new(Mutex::new(Vec::new()));
    inner.add_hook(Arc::new(EventQueue {
        events: Arc::clone(&events),
    }));
    Ok(Box::new(PackageCache { inner, events }))
}

impl PackageCache {
    fn get_cached_root(&self, handle_json: &str) -> Result<String, Box<dyn Error>> {
        let handle = parse_handle(handle_json)?;
        let (status, path) = self.inner.get_cached_root(&handle);
        Ok(cache_result(status, path))
    }

    fn add_variant(
        &self,
        handle_json: &str,
        source_root: &str,
        force: bool,
    ) -> Result<String, Box<dyn Error>> {
        let handle = parse_handle(handle_json)?;
        let (status, path) = self
            .inner
            .add_variant(&handle, Path::new(source_root), force)?;
        Ok(cache_result(status, Some(path)))
    }

    fn remove_variant(&self, handle_json: &str) -> Result<String, Box<dyn Error>> {
        let handle = parse_handle(handle_json)?;
        let (status, path) = self.inner.remove_variant(&handle);
        Ok(cache_result(status, path))
    }

    fn clean(&self, time_limit_secs: u64) -> Result<String, Box<dyn Error>> {
        let stats = self
            .inner
            .clean((time_limit_secs != 0).then_some(time_limit_secs));
        Ok(serde_json::json!({
            "entriesDeleted": stats.entries_deleted,
            "bytesDeleted": stats.deleted_bytes,
        })
        .to_string())
    }

    fn poll_events(&self) -> Vec<String> {
        let Ok(mut events) = self.events.lock() else {
            return Vec::new();
        };
        events
            .drain(..)
            .filter_map(|event| serde_json::to_string(&event).ok())
            .collect()
    }
}
