//! An implementation of rez-lsp-server's public completion contract.

use std::collections::BTreeSet;

use async_trait::async_trait;
use rez_lsp_server::core::{CompletionItem, CompletionItemKind, CompletionProvider, Error, Result};
use rez_next_runtime::{EnvironmentSnapshot, RezRuntime, RuntimeSession};

/// Keep one provider per workspace. Tool suggestions only come from a
/// successful resolution of the current document's requests.
pub struct RezCompletions {
    session: RuntimeSession,
    limit: usize,
    tools: BTreeSet<String>,
}

impl RezCompletions {
    pub fn new(runtime: &RezRuntime, limit: usize) -> Self {
        Self {
            session: runtime.session(),
            limit,
            tools: BTreeSet::new(),
        }
    }

    /// Invalidate both definitions and environment-specific tools.
    pub fn refresh(&mut self) {
        self.session.refresh();
        self.tools.clear();
    }

    /// Report broken declarations without losing unrelated completion items.
    pub fn skipped_families(&self) -> Vec<String> {
        self.session.completions().skipped_families()
    }

    /// Resolve on explicit activation, never on every keystroke.
    pub async fn activate(&mut self, requests: &[String]) -> Result<EnvironmentSnapshot> {
        self.tools.clear();
        let snapshot = self
            .session
            .resolve(requests)
            .await
            .map_err(lsp_error)?
            .into_snapshot();
        self.tools.extend(
            snapshot
                .packages
                .iter()
                .flat_map(|p| p.tools.iter().cloned()),
        );
        Ok(snapshot)
    }
}

fn lsp_error(error: impl std::fmt::Display) -> Error {
    Error::Other(error.to_string())
}

fn suggestion(label: String, kind: CompletionItemKind, index: usize) -> CompletionItem {
    CompletionItem {
        insert_text: Some(label.clone()),
        label,
        kind,
        detail: None,
        documentation: None,
        // Lexicographic sorting in the editor must retain Rez version order.
        sort_text: Some(format!("{index:010}")),
    }
}

#[async_trait]
impl CompletionProvider for RezCompletions {
    async fn complete_package_names(&self, prefix: &str) -> Result<Vec<CompletionItem>> {
        let packages = self
            .session
            .completions()
            .packages(prefix, self.limit)
            .await
            .map_err(lsp_error)?;
        Ok(packages
            .into_iter()
            .enumerate()
            .map(|(i, p)| {
                let mut item = suggestion(p.name, CompletionItemKind::Package, i);
                item.detail = p.versions.first().map(|v| format!("Latest version {v}"));
                item.documentation = p.description;
                item
            })
            .collect())
    }

    async fn complete_versions(&self, name: &str, prefix: &str) -> Result<Vec<CompletionItem>> {
        let versions = self
            .session
            .completions()
            .versions(name, prefix, self.limit)
            .await
            .map_err(lsp_error)?;
        Ok(versions
            .into_iter()
            .enumerate()
            .map(|(i, version)| suggestion(version, CompletionItemKind::Version, i))
            .collect())
    }

    async fn complete_requirements(&self, prefix: &str) -> Result<Vec<CompletionItem>> {
        let requests = self
            .session
            .completions()
            .requests(prefix, self.limit)
            .await
            .map_err(lsp_error)?;
        Ok(requests
            .into_iter()
            .enumerate()
            .map(|(i, request)| suggestion(request, CompletionItemKind::Requirement, i))
            .collect())
    }

    async fn complete_tools(&self, prefix: &str) -> Result<Vec<CompletionItem>> {
        Ok(self
            .tools
            .iter()
            .filter(|name| name.starts_with(prefix))
            .take(self.limit)
            .enumerate()
            .map(|(i, tool)| suggestion(tool.clone(), CompletionItemKind::Tool, i))
            .collect())
    }
}
