//! C++17 SDK. CXX owns the generated ABI and allocation boundaries.

use std::error::Error;
use tokio::runtime::{Builder, Runtime};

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
            packages: resolved
                .packages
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
                            value: serde_json::to_string(&value)
                                .unwrap_or_else(|_| "null".to_string()),
                        })
                        .collect(),
                })
                .collect(),
            environment: resolved
                .environment
                .into_iter()
                .map(|(name, value)| ffi::Variable { name, value })
                .collect(),
        })
    }
}
