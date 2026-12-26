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
  roots.
- Rex `setenv`, `setenv_if_empty`, `unsetenv`, `resetenv`, prepend, append,
  parent expansion, aliases, and shell activation generation.
- Rez parent environment policies: full inheritance, `parent_variables`, and
  `all_parent_variables`.
- Official `REZ_<PACKAGE>_{ROOT,BASE,VERSION,MAJOR_VERSION,MINOR_VERSION,
  PATCH_VERSION}` metadata and `REZ_USED_*` context metadata.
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
wheel. The same 12 cases also passed against Rez 3.1.0 on CPython 3.11 under
Linux. `vx just upstream-contract` checks the 3.4.0 reference implementation.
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

The [native session API](runtime-sdks.md) is a rez-next extension. It supports
explicit targets and parent maps. A declaration-only Python family exposes
`is_metadata_only` and its versions. Full package access and activation still
raise if an unsupported Python hook prevents execution.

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
| Bundling and package-cache callbacks | CLI bundle/cache workflows exist, but the private `ResolvedContext` callback seams are intentionally not mirrored. |
| Windows `system.arch` default | Upstream Rez 3.4 reports `platform.machine()` (`AMD64` on Windows x64), while `rez-next` currently reports Rust's `std::env::consts::ARCH` (`x86_64`). Existing Windows Rez corpora using `arch-AMD64` variants require `--no-implicit` or explicit `arch-x86_64` variants until aligned in a breaking minor release. |
| `rez solve` default exit status | `rez-next solve` defaults to non-strict mode (exit `0` with conflict summary); use `--strict` for CI failure gating. |
| `rez release` target path & tag push | `--process local` (default) currently targets `local_packages_path`, and `GitVCS::create_tag` creates a local tag without pushing to a remote. |

Compatibility claims should cite the exact upstream baseline and the exercised
workflow. A matching attribute name, mock, or successful serialization alone
is not sufficient evidence.
