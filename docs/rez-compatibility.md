# Rez compatibility baseline

rez-next tracks the public workflow contracts of
[AcademySoftwareFoundation/rez](https://github.com/AcademySoftwareFoundation/rez),
not Rez's private Python module layout. The comparison baseline for this work is
Rez 3.4.0 (`f19dad25ec9cbb6b0e9f53ff2ec5c964b077912a`) plus upstream `main`
(`73a094ddd1628630e96663b7a8de2b66d3edf27f`). The public
`ResolvedContext` method set is unchanged between those two revisions.

## Supported workflow contracts

The following surfaces are intended for production use and are covered by
behavioral tests:

- Local package repositories, requirement solving, and materialized variant
  roots. Explicit development labels work in requests and dependencies.
  Strict solves reconsider parent versions and other variants when a pinned
  transitive dependency conflicts or has no available installation.
- Rex `setenv`, `setenv_if_empty`, `unsetenv`, `resetenv`, prepend, append,
  parent expansion, aliases, and shell activation generation.
- Rez parent environment policies: full inheritance, `parent_variables`, and
  `all_parent_variables`.
- Official `REZ_<PACKAGE>_{ROOT,BASE,VERSION,MAJOR_VERSION,MINOR_VERSION,
  PATCH_VERSION}` metadata and `REZ_USED_*` context metadata. The package
  base stays at the definition directory while the root follows the selected
  variant. Dependencies activate before their consumers in every Rex phase.
- Rez-compatible host identifiers, configured weak implicit requests,
  `add_implicit_packages` / `--no-implicit`, and repository-free ephemeral
  range intersection and exclusion.
- Python `ResolvedContext.package_paths`, `get_environ`, `apply`,
  `get_shell_code`, `requested_packages`, `get_resolve_diff`, `get_tools`,
  `get_tool_variants`, `get_conflicting_tools`, and direct `execute_command`
  returning `subprocess.Popen`.
- The standalone `rez-next-runtime` crate used by vx for unpacked bundles: explicit
  target platform/architecture, structured errors, environment export, actual
  roots, and no-shell command spawning.

Paths are handled with `PathBuf`, `std::env::join_paths`, and
`std::env::split_paths`; shell rendering remains platform-specific. Every
behavioral change must retain Windows tests and compile cleanly for the full
workspace so Linux and macOS CI can exercise their native path and shell
branches.

## Python context checks

The same [context contract](../crates/rez-next-python/tests/test_upstream_context_contract.py)
runs against the isolated Rez 3.4.0 distribution and the installed rez-next
wheel. The original 12 cases also passed against Rez 3.1.0 on CPython 3.11
under Linux. `vx just upstream-contract` checks the 3.4.0 reference implementation.
Install the two wheels into different environments because both supply `rez`.

- `ResolvedContext` accepts `package_requests=` and `package_paths=`, plus
  rez-next's original `packages=` and `paths=`. The original positional order
  is preserved. Supplying both spellings of the same argument is an error.
- Requests can be iterators of strings and native requirements, including
  values returned by `requested_packages()`. `get_patched_request` supports
  additions, type-aware replacements, subtractions, strict mode and rank
  bounds for dotted versions. An edited request can be resolved again.
- `which(cmd, parent_environ=...)` applies package actions to that parent.
  The ambient path is only searched as a fallback when explicitly requested.
- Resolved variants expose `root`, `base`, `index` and
  `qualified_package_name`. Standalone package descriptors keep `root()`.
- Windows x64 host detection uses `AMD64` to match Rez's implicit requests.
  Explicit SDK targets retain their supplied spelling. When migrating a
  repository that uses `x86_64`, specify that target or disable the implicit
  host requests. Python contexts append configured system paths, defaulting
  on Windows to the machine and user search paths. Set
  `context.append_sys_path = False` to omit those entries. The separate
  runtime session API uses only its configured parent and package actions.
- On Linux, host detection uses distributor and release fields from
  `lsb-release` or `os-release` to avoid invalid package requests from display
  names. It does not execute an external `lsb_release` program.
- `Version("3.9.1") in VersionRange("3.9|3.11")` supports prefix alternatives.
  A closed interval such as `3.7..3.14` includes `3.14` and excludes `3.14.1`.
  Rust clients can opt into this predicate with `VersionRange::contains_rez`.
  The legacy Rust `contains` API keeps its half-open interval behaviour.
- The path loop emitted by `rez-bind python` is evaluated against the selected
  variant at activation. The supported form appends `os.path.join(directory, entry)`
  for each entry of `os.listdir(directory)` under the package root. Arbitrary
  loop bodies, registry access, filesystem mutation and general exception
  handling remain outside the native Rex subset.

To check the real binding, install the wheel in one environment and upstream
Rez in a second one using the same base interpreter. Run
`python scripts/check_bound_python.py /path/to/upstream/rez-bind` with the
wheel environment's Python. The script binds the base interpreter, not a
virtual-environment redirector. It passes the base DLL directories on Windows,
checks package paths, launches the selected interpreter, then removes its
temporary repository.

The [native session API](runtime-sdks.md) supports explicit targets and parent
maps. A declaration-only Python family exposes `is_metadata_only` and its
versions. Search, completion and dependency selection never execute package
hooks. Unsupported hooks in unselected versions do not prevent a solve.

## Trusted Python activation

Native Rex handles ordinary packages without a Python process. When a trusted
repository needs Python control flow in `pre_commands`, `commands` or
`post_commands`, set `REZ_NEXT_TRUSTED_PYTHON` in the **host process** to
the absolute path of a CPython 3.9+ interpreter before opening a session.
The CLI and the Rust, Python, Node.js and C++ runtime clients share this policy.

```python
import os
import sys
from rez_next.resolved_context import ResolvedContext

os.environ["REZ_NEXT_TRUSTED_PYTHON"] = sys.executable
context = ResolvedContext(["viewer"], package_paths=["/opt/packages"])
environment = context.get_environ(parent_environ={})
```

**Only enable this for repositories and includes you trust.** A selected
hook runs real Python under the caller's account. An isolated process and a
Python audit hook limit accidental side effects. They provide no security
boundary against malicious code. Supplying the setting in a child environment
map does not enable execution. Remove it from the host to disable execution.

The worker loads the selected function and any declared `@include` modules
from `.rez/include`. It supports read-only installation probes, helper
functions, exception handlers, version and resolve bindings, environment
edits, aliases and explicit stops. Nested `ResolvedContext` queries use
the native solver and the outer repository paths without activating the
nested packages. A changed definition requires a fresh resolution.

The worker disables site packages and blocks common file and registry writes,
process launches and network operations. A hook can handle a denied operation
with `PermissionError`. Unhandled errors and timeouts abort activation.
Install prerequisites separately. Arbitrary top-level Python, third-party
imports, full nested context APIs and dynamic metadata beyond the native
`@late()` evaluator remain unsupported.

## Console-script compatibility

The official installers place the upstream `rez-*` entry-point names beside
the `rez-next` and `rez` binaries. Implemented names dispatch to the matching
Clap command, `rez-python` starts the host Python interpreter, and `rezolve`
invokes the root `rez` interface. `rez-yaml2py` and `rez-selftest` retain the
upstream spellings while dispatching to `yaml2py` and `self-test`.

`rez-interpret`, `rez-memcache`, `rez-benchmark`, and `rez-pkg-ignore` fail
with an explicit status message because their native implementations are not
available. This keeps scripts from silently selecting an incompatible
operation.

## Known parity gaps

These official Rez surfaces are not yet claimed as fully compatible:

| Surface | Current boundary |
|---|---|
| `ResolvedContext` constructor options | The common packages/paths and `add_implicit_packages` workflows are supported; filters, caching controls, timestamps, and callback options remain to be added. |
| `get_shell_code(..., style=...)` | The argument is accepted; non-default `OutputStyle` rendering is not implemented. |
| `get_actions`, `execute_rex_code`, `execute_shell` | Package activation works, but these public action/subshell APIs remain a later batch. |
| `retargeted`, patching | Context retargeting and arbitrary custom request objects remain unsupported. |
| `write_to_buffer`, `read_from_buffer`, `from_dict` | File save/load exists; exact official buffer and dictionary schemas remain a later batch. |
| Bundling and package-cache callbacks | CLI bundle/cache workflows exist. Package payload caches support explicit read-only mode and stable observational hooks for lookup, add, remove, and clean events. Private `ResolvedContext` callback seams remain outside the curated API. |
| Windows Git Bash package paths | Windows path lists accept both native drive paths and Git Bash/Cygwin forms such as `/c/packages:/d/archive`; drive-letter colons remain intact. |
| `rez solve` default exit status | `rez-next solve` defaults to non-strict mode (exit `0` with conflict summary); use `--strict` for CI failure gating. |
| `rez release` target path & tag push | `--process local` (default) currently targets `local_packages_path`, and `GitVCS::create_tag` creates a local tag without pushing to a remote. |

Compatibility claims should cite the exact upstream baseline and the exercised
workflow. A matching attribute name, mock, or successful serialization alone
is not sufficient evidence.
