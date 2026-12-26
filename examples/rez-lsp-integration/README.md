# rez-lsp-server integration

This crate implements `rez_lsp_server::core::CompletionProvider` from version
0.1.4. It is an opt-in consumer of the runtime in this checkout. The published
language server and VS Code extension keep their own provider until they
explicitly wire in this adapter.

```rust
use rez_lsp_server::core::CompletionProvider;
use rez_next_lsp_integration::RezCompletions;
use rez_next_runtime::RezRuntime;

async fn example() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = RezRuntime::new(["packages"])?
        .with_parent_environment(Default::default());
    let mut provider = RezCompletions::new(&runtime, 50);
    let suggestions = provider.complete_requirements("~python-3.").await?;
    let environment = provider.activate(&["python-3".to_string()]).await?;
    let tools = provider.complete_tools("py").await?;
    Ok(())
}
```

Keep a provider per workspace. Use the dependency string up to the caret as
the request prefix. The insertion text includes any operator already typed.
Apply its sort key when converting to protocol completion items. Activate
only when a user selects an environment. A failed activation or refresh clears
the previous tool set. Keep environment values local to the process launcher.

Run the consumer contract from the rez-next repository root.

```sh
vx cargo test --manifest-path examples/rez-lsp-integration/Cargo.toml --locked
```
