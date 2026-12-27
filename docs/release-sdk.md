# Release SDK (Rust)

`rez-next-build` exposes the package release workflow as a Rust API, so an
external crate can drive a release in-process — including with its own version
control implementation instead of the git/hg/svn detection built in.

This is the API to use when you want to embed releasing in another tool. If you
only need to run a release from the command line, use `rez-next release` or the
[vx extension](./vx-extension.md); both sit on top of the same workflow.

## Quick start

Use `manager.set_install_base(path)` to direct one release to an explicit
repository without changing the user's configuration. Integration tests
should pass their own temporary repository. A build with multiple variants
can reuse `BuildContextResolver` for repository lookups. Each solve still
receives its own requests and environment.

```rust
use rez_next_build::{ReleaseManager, ReleaseMode};

let manager = ReleaseManager::new(ReleaseMode::Local, false, true);
let result = manager.release(std::path::Path::new("."), Some("1.2.0"))?;
if !result.success {
    for e in &result.errors {
        eprintln!("release failed: {e}");
    }
}
```

`release()` detects the VCS by looking for `.git`, `.hg`, or `.svn` in the
source directory. Pass `vcs: None` explicitly through `release_with_vcs()` for
the same behaviour.

## Injecting your own VCS

Implement [`ReleaseVCS`] and hand it to `release_with_vcs()`:

```rust,no_run
use rez_next_build::{ReleaseManager, ReleaseMode, ReleaseVCS, VCSMetadata};
use rez_next_common::RezCoreError;
use std::path::PathBuf;
use std::sync::Arc;

struct MyVCS;

impl ReleaseVCS for MyVCS {
    fn get_type_name(&self) -> &str { "my-vcs" }
    fn get_repo_root(&self) -> Result<PathBuf, RezCoreError> { todo!() }
    fn is_clean(&self) -> Result<bool, RezCoreError> { todo!() }
    fn get_current_branch(&self) -> Result<String, RezCoreError> { todo!() }
    fn get_latest_commit(&self) -> Result<String, RezCoreError> { todo!() }
    fn tag_exists(&self, tag: &str) -> Result<bool, RezCoreError> { todo!() }
    fn create_tag(&self, tag: &str, message: &str) -> Result<(), RezCoreError> { todo!() }
    fn get_changelog(&self, previous_revision: Option<&str>, max_revisions: Option<usize>)
        -> Result<String, RezCoreError> { todo!() }
    fn get_metadata(&self) -> Result<VCSMetadata, RezCoreError> { todo!() }
}

let manager = ReleaseManager::new(ReleaseMode::Local, false, true);
let result = manager.release_with_vcs(
    std::path::Path::new("."),
    None,
    Some(Arc::new(MyVCS)),
)?;
# Ok::<(), RezCoreError>(())
```

The core Rust metadata and workflow methods remain required. `validate_repostate()`,
`create_release_tag()`, `is_releasable_branch()`, `get_current_revision()`, and
`export()` have compatibility defaults. `find_vcs_root()` preserves the `(root, levels_up)`
result used by Rez, and `find_executable()` provides the upstream executable
lookup hook. `export_revision()` is the class-level export hook for providers
whose revision contains all information needed to export without an instance.

Three behaviours the release flow relies on:

- **`create_tag` must not move an existing tag.** The flow never asks it to —
  see [Tag policy](#tag-policy).
- **Most failures are non-fatal.** `get_metadata()`, `get_changelog()` and
  `tag_exists()` may return `Err` and the release still succeeds, with the
  problem recorded as a warning. **`create_tag()` is the exception**: its `Err`
  is recorded as a release error and makes the release unsuccessful.
- **`validate_repo_state()` failing aborts the release**, but only while VCS
  validation is enabled.

An injected VCS is validated in step 2. `set_skip_repo_errors(true)` keeps that
validation enabled and downgrades only `RezCoreError::ReleaseVCSError` values
to warnings. `set_skip_vcs_validation(true)` remains available as a legacy
explicit validation bypass for embedders that need the older behavior.

The Rust trait keeps its instance `export()` method because a trait object owns
the repository backend. Providers ported from Rez can implement the additive
`export_revision()` hook for the upstream class-level shape.

VCS operations return `RezCoreError::ReleaseVCSError`, which lets callers
distinguish repository failures from build failures.

## Reading the result

`ReleaseResult` is returned as `Ok` even when the release was rejected. **Check
`success` before anything else** — `Ok` does not mean the release shipped.
Outside dry-run mode, `success` is equivalent to `errors.is_empty()`.

| Field | Meaning |
| --- | --- |
| `success` | `errors.is_empty()`, **except in dry-run mode**, which reports `true` regardless |
| `package_name`, `version` | From the package definition |
| `install_path` | Where the package was installed; prefixed `[dry-run] ` in dry-run mode |
| `vcs_metadata` | VCS metadata; also written to `vcs_metadata.json` in `install_path` |
| `changelog` | From the VCS, when one was available |
| `errors` | Human-readable failures; non-empty implies `success == false`, **except in dry-run mode** |
| `warnings` | Non-fatal notes. A release can succeed with warnings. |

`errors` and `warnings` are diagnostic text for logs. Match on `success` and
treat the strings as display-only — their wording is not a stable contract.

`Err(RezCoreError)` means the workflow itself could not run, not that the
release was rejected.

### Dry run breaks the `success` / `errors` equivalence

A dry run reports `success == true` unconditionally, so it can come back
successful **with a non-empty `errors`** — for example when repository
validation rejects the working tree:

```text
success = true
errors  = ["VCS validation failed: Repository is not clean"]
```

This is reachable through the `vcs: None` path, where a failed
`validate_repo_state()` is recorded but does not stop the run. (With an injected
VCS the same failure returns immediately with `success == false`.)

Since the point of a dry run is to surface problems before committing to a
release, **check `errors` as well as `success`** when running one.

## Release modes

| Mode | Behaviour |
| --- | --- |
| `Release` | Install into `release_packages_path`; falls back to `local_packages_path` when unset or still the default |
| `Local` | Install into `local_packages_path` |
| `DryRun` | Validate only — no build, no install, no VCS writes |

A dry run writes nothing, but it still *reads* the VCS: it calls
`validate_repo_state()` and `get_metadata()` before returning, which is how
repository problems reach `errors`.

## Tag policy

The release tag is named `{name}-{version}`. The workflow checks it **before**
building (step 3) and creates it **last**, after the package is installed
(step 9). Where a VCS is in play, that ordering maintains the invariant:

> **tag exists ⟺ release succeeded**

A build or test failure therefore leaves no tag behind, and the same version can
be retried without an override. With no VCS there is no tag at all, and the
release can still succeed.

`set_ignore_existing_tag()` selects how an existing tag is treated:

| Value | When the tag already exists |
| --- | --- |
| `Some(false)` | **Hard failure** — errors before anything is built or installed |
| `Some(true)` | Warn, install, report success. The existing tag is **kept** — never re-created, never moved |
| `None` *(default)* | Legacy: warn and continue, same as `Some(true)` |

What this means for a caller:

- A successful release guarantees the tag exists, but **not that this run
  created it**. Check `warnings` for `Tag '<name>' already exists` to tell the
  two apart.
- Under `Some(false)`, a successful release always created the tag itself.
- When a release does go through over an existing tag, the tag stays on its
  original commit. Re-creating it would detach a released version from its
  provenance, which is exactly what strict mode prevents.

## Stability

`rez-next-build` is not in the [API stability contract](./api-stability.md)
crate list, so it is not covered by `cargo-semver-checks` in CI. Pin a released
version and read the changelog before upgrading.

[`ReleaseVCS`]: https://docs.rs/rez-next-build/latest/rez_next_build/vcs/trait.ReleaseVCS.html
