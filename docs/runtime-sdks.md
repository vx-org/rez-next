# Runtime SDKs for editors and pipeline tools

An editor needs fast suggestions while a user types. A launcher needs the
selected packages and a complete child environment. Use one session per
workspace and repository set for both jobs. The Rust runtime owns discovery,
version ordering, strict solving, variant selection and environment generation.

| Host | Entry point | Distribution |
| --- | --- | --- |
| Rust | `RezRuntime::new(paths)?.session()` | [rez-next-runtime](../crates/rez-next-runtime/) |
| Python | `from rez_next.runtime import Session` | rez-next wheel, CPython 3.9+ |
| Node.js / TypeScript | `const { Session } = require('@vx-org/rez-next')` | [Host-specific npm tarball](../sdk/node/), Node 18+ |
| C++17 | `rez_next::open_session` | [CMake package](../sdk/cpp/) with headers and static library |

Use matching builds from this checkout. The Node and C++ packages are local
release candidates. The release workflow builds and tests both packages
before including their archives and checksums with the CLI assets.
The examples do not require a public npm registry entry.
The native binaries must match the host OS and CPU. The C++ package also
requires a matching compiler ABI, including MSVC on Windows.

## Multiple local and release repositories

The compatibility fields `local_packages_path` and `release_packages_path`
remain supported as single paths. The additive fields `local_packages_paths`
and `release_packages_paths` accept ordered lists. The first entry is the
release destination used by build and release commands. All entries are added
to package discovery in the declared order, with duplicates removed.

```yaml
local_packages_paths:
  - ~/studio/packages/local
  - ~/studio/packages/local-secondary
release_packages_paths:
  - ~/studio/packages/release
  - ~/studio/packages/archive
```

An empty plural field falls back to its singular compatibility field. This
keeps existing `rezconfig.py` and Python callers working while allowing a
studio to separate writable, shared and archived repositories.

## Optional dependencies and virtual packages

Package definitions may use `optional_requires` for weak requirements. Missing
optional packages do not fail a strict resolve. If a package is already part
of the solve, its optional requirement still constrains the selected version.

```python
name = "maya_tools"
version = "1.0"
optional_requires = ["arnold-7"]
```

Use `provides` for a virtual family backed by the package's real payload.
Virtual names are resolved through the same Rust solver and are available from
the Python, Node.js and C++ sessions.

```python
name = "studio_python"
version = "3.11.8"
provides = ["python_runtime"]
```

## Extensible resolved metadata

Resolved SDK packages expose a `metadata` object or map. It contains custom
package attributes and built-in compatibility lists such as
`optional_requires` and `provides`. New package attributes can travel through
the same interface without adding a new field to every language binding.

```python
name = "studio_python"
version = "3.11.8"
studio_channel = "stable"
```

Python and Node.js preserve JSON value types. The C++17 ABI exposes metadata
entries as UTF-8 JSON strings so the ABI remains small and additive.

## Extensible package-cache events

The Rust package core exposes a serializable `CacheEvent` contract for payload
cache integrations. Events identify `lookup`, `add`, `remove`, or `clean`
operations and carry the variant handle, status, paths, force flag, and clean
statistics where they apply. Python file-backed `PackageCache` exposes this
contract through `add_hook(callback)` and returns the same fields as a
dictionary. Hook failures are isolated from cache results.

Node.js exposes `PackageCache` with `addHook`, `removeHook`, and `clearHooks`.
C++ exposes `PackageCacheClient` in `rez_next/package_cache.hpp`, with
`add_hook`, `clear_hooks`, and `flush_events`. Both adapters preserve the Rust
event shape and keep callback failures outside cache results. C++ receives the
event as UTF-8 JSON to keep its ABI additive.

## Start with a local repository

The paths passed to the SDK are existing filesystem directories in priority
order. Each version normally has a file such as
`packages/python/3.11.0/package.py`. A definition directly under a family owns
its payload. Discovery stops there. A sibling `.ignore3.11.0` marker hides
the corresponding version. Python, YAML, YML and JSON definitions are read
in that order. Earlier repositories win ties.

```python
from rez_next.runtime import Session

session = Session(["./packages"], parent={})
families = session.packages("py", limit=20)
suggestions = session.complete("~python-3.", limit=10)
context = session.resolve(["python-3"])
for package in context["packages"]:
    print(package["name"], package["version"], package["root"])
```

```js
const { Session } = require('@vx-org/rez-next')

async function selectEnvironment(repo) {
  const session = new Session([repo])
  const candidates = await session.complete('python>=3.', 10)
  if (!candidates.length) return
  return session.resolve([candidates[0]])
}
```

Node queries return promises. Python releases the GIL during native queries.
C++ calls block the calling thread. Use a worker thread for synchronous
queries in a graphical application. See the [C++ consumer](../sdk/cpp/test/consumer.cpp)
and [Rust integration guide](rust-integration.md).

## Query and refresh

| Task | Rust | Python / Node / C++ |
| --- | --- | --- |
| List family metadata | `session.completions().packages(prefix, limit).await` | `packages(prefix, limit)` |
| List newest versions first | `session.completions().versions(name, prefix, limit).await` | `versions(name, prefix, limit)` |
| Complete a typed dependency | `session.completions().requests(prefix, limit).await` | `complete(prefix, limit)` |
| Select packages, metadata and environment | `session.resolve(requests).await?.into_snapshot()` | `resolve(requests)` |
| Project redacted plan (no env values) | `session.resolve(requests).await?.redacted_plan()` | Python/C++ `resolve_plan(requests)`, Node `resolvePlan(requests)` |
| Invalidate cached lookups | `session.refresh()` | `refresh()` |

Python and Node default to 100 results. Zero returns no results. The family
limit counts families, each with its own complete version list. Request
suggestions preserve `!`, `~`, `-`, `==`, `<`, `<=`, `>` and `>=`. Replace the
typed dependency string as a whole. No-match queries return an empty array.

Sessions remember the first lookup of each family, including misses and
errors. Directory names are cached on the first prefix query. Different
families may be read at different times. Call `refresh()` after
installs, removals, edits or ignore changes. Create a new session when the
repositories, parent environment or target change. Rust's one-shot
`RezRuntime::resolve` always opens a fresh view.

Use the [language server integration](../examples/rez-lsp-integration/) to
adapt suggestions to `rez-lsp-server` 0.1.4. A process-based integration can
use the [versioned CLI completion protocol](completion-api.md).

## Activation boundaries

- `resolve` either returns all required dependencies or fails. A snapshot has
  `packages` (name, version, selected root, tools) and `environment` (the
  complete child environment). It does not modify the calling process.
- Python, Node and C++ sessions start with an empty parent unless one is
  supplied. For Rust, use `with_parent_environment(Default::default())` for
  explicit isolation. Pass the full desired base environment for inheritance.
  Treat values as sensitive. Use an absolute executable and literal arguments.
- For a cross-target selection, supply both platform and architecture, using
  the exact spelling in the repository. The corresponding platform and arch
  packages must exist. Selecting another target does not emulate it.
- A Python package can declare metadata but use unsupported runtime code.
  A static header can still provide suggestions. Activation continues to
  report the failing definition. Comment-only files supply no suggestions.
  Prefix queries report unreadable families through `skipped_families()` on
  the Rust completion index and Python/C++ sessions, or `skippedFamilies()` on
  the Node session. Refresh clears this list. Exact version queries surface
  the error. Legacy Python family enumeration marks
  such a declaration-only family with `is_metadata_only`.
- For [trusted Python activation](rez-compatibility.md#trusted-python-activation),
  set `REZ_NEXT_TRUSTED_PYTHON` in the host process to an absolute CPython
  executable. This enables real Python for selected dynamic hooks in all four
  SDKs. Keep it unset when opening untrusted workspaces. Suggestions and
  dependency selection do not run package hooks.
- Bundle sessions skip linked family and version directories by default.
  When a development repository and its link targets are trusted, opt in
  with Rust `with_package_links(true)`, Python `follow_links=True`, Node
  `followLinks: true` or C++ `SessionOptions::follow_links`. A link may point
  outside the repository. Package definitions and executables require trust.

## Build and verify

See [runtime and build measurements](runtime-benchmarks.md) for benchmarks,
reproduction commands and the limits of the fixtures.

Run from the repository root with the pinned Rust toolchain, vx and a
C++17 compiler with CMake. Node 22 is acquired through vx for testing.

```sh
vx just runtime-test
vx just sdk-test
vx just sdk-package
vx just upstream-contract
vx just py-ci
```

`sdk-package` writes archives to `dist/portable-sdk`. Use
`scripts/package_sdks.py --out DIRECTORY --check` to choose another destination.
Verification installs the tarball into an empty npm
project, extracts the ZIP and builds a separate CMake project against it.
Keep both SDK lockfiles current when bumping core crate versions.

To exercise a local vx adapter revision, run
`vx uv run --no-project python scripts/check_vx_adapter.py ../vx-rez-adapter --rev origin/main`.
It archives that revision to a temporary directory, replaces its runtime
dependency with the local checkout in the temporary manifest and runs the
adapter's own tests. It leaves the adapter checkout and registry unchanged.

## CMake and Maya plug-in builds

The repository includes a small C++17 Maya plug-in example in
[`examples/maya-plugin-cmake`](../examples/maya-plugin-cmake/). Its
`package.py` requires CMake and can optionally select a Maya package. A real
Maya installation is supplied through `MAYA_LOCATION`.

```powershell
rez-next env --paths $env:REZ_PACKAGES_PATH cmake-3 maya-2024 -- `
  python examples/maya-plugin-cmake/build.py --maya-location $env:MAYA_LOCATION
```

The same CMake project has a fake header-only Maya SDK for CI smoke tests.
Run `vx just maya-plugin-test` to validate configure, compile and platform
plug-in naming without Autodesk Maya. Replace the example source with the
Aura View implementation when that source is available, while keeping the
package and CMake boundary unchanged.
