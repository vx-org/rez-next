use std::sync::Arc;

use crate::{CompletionIndex, ResolvedEnvironment, RezRuntime, RezRuntimeError};

/// A per-client cache for editing and repeated resolution. No process-global
/// state or file watcher is installed. Each first lookup (including a failure)
/// is retained until refresh. Resolved environments are always regenerated.
pub struct RuntimeSession {
    runtime: RezRuntime,
    index: CompletionIndex,
}

impl RuntimeSession {
    pub(crate) fn new(runtime: RezRuntime) -> Self {
        let manager = runtime.repositories();
        Self {
            runtime,
            index: CompletionIndex::new(manager),
        }
    }

    /// Access the completion queries backed by this session's repositories.
    #[must_use]
    pub fn completions(&self) -> &CompletionIndex {
        &self.index
    }

    /// Discard all cached data after a package install, edit or removal.
    pub fn refresh(&mut self) {
        *self = self.runtime.session();
    }

    /// Resolve with the same target, strictness and parent environment as the
    /// originating runtime, reusing package definitions across calls.
    pub async fn resolve<I, S>(
        &self,
        requirements: I,
    ) -> Result<ResolvedEnvironment, RezRuntimeError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.runtime
            .resolve_in(Arc::clone(&self.index.repositories), requirements)
            .await
    }
}
