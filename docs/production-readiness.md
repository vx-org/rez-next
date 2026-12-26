# Production readiness

rez-next is production-ready for the supported workflows below when consumers
pin a released version and validate their own package corpus. It is a pre-1.0,
curated Rez-compatible implementation, not a drop-in replacement for Rez's
internal Python modules.

## Supported production surface

- CLI package discovery, search, view, dependency solving, context creation,
  and environment activation.
- `rez env` activation through generated scripts for POSIX shells, PowerShell,
  and Windows `cmd.exe`.
- Source and released builds, variant selection, build/private-build
  requirements, package tests, and post-install tests.
- Git-backed releases with repository-state validation, dependency resolution,
  pre-release test gating, and local tag creation. Remote tag push verification
  and rollback on push failure are not yet implemented in `GitVCS::create_tag`.
- Filesystem package ignore, unignore, remove, family removal, ignored-package
  cleanup, payload paths, and parent-resource lookup.
- Curated top-level Python APIs for versions, package queries, solving, and
  resolved contexts.
- Checksum-verified self-update against `vx-org/rez-next`: release assets are
  installed only after an exact SHA-256 entry is found and verified. On Windows,
  `self-update` still requires an external `unzip` executable and updates only
  `rez-next.exe` (leaving a sibling `rez.exe` unchanged).
- Configuration loading via `REZ_CONFIG_FILE` supports `.py` (requires a host
  Python interpreter), `.yaml`/`.yml`, `.json`, and `.toml` (case-insensitive).
- Shell activation scripts (`cmd.exe`, PowerShell, POSIX) skip invalid Windows
  pseudo-variables whose names contain `=` (such as `=C:` and `=EXITCODE`).

The rez-next extension key `build_script_names` controls the filename probe
order for packages that use filename-based custom build detection. Its default
is `build.sh`, `build.bat`, `build.py`, then `build`. Upstream rez has no
equivalent setting because its custom build contract is `build_command`.

## Explicit exclusions

Unsupported operations fail with an error instead of reporting success or a
repository miss:

- Rez internal implementation namespaces are not mirrored.
- In-process Python CLI dispatch is not supported; invoke `rez` or `rez-next`.
- The pure-Python `Resolver` does not provide a solve cache until safe
  repository invalidation is implemented.
- CLI build script generation (`--scripts`) is not yet supported. The command
  fails before loading sources, executing a builder, or installing files.
- Advanced copy options such as variant selection, destination renaming,
  timestamp preservation, and dry-run are rejected until implemented.
- `rez-next solve` defaults to non-strict mode (exiting `0` even when conflicts
  or missing packages occur). Pass `--strict` in CI/CD pipelines so unsatisfied
  requirements return a non-zero exit code.
- `rez-next release` currently maps `--process local` (its default) to
  `ReleaseMode::Local`, installing into `local_packages_path` rather than
  `release_packages_path`. Verify destination paths before automating releases.
- `rez-next release` runs `pre_release` package tests with the host `PATH`
  rather than activating the package's resolved `requires`, and `GitVCS::create_tag`
  only creates a local tag without pushing to a remote.
- `rez-next test` accepts a package family name (e.g. `my_pkg`) rather than a
  requirement expression (e.g. `my_pkg==1.0.0`).
- `alias(...)` statements whose serialized single-quoted body contains nested
  single quotes fail Rex parsing with `Unsupported Rex statement`.

Rez `package.py` files are executable Python by design. Treat package
repositories as trusted code sources.

## Release gates

The [host SDKs](runtime-sdks.md) are an additional opt-in surface. Before
distributing host artifacts run `vx just sdk-package` on each target platform
and verify the resulting archive in its actual host. Node packages contain a
native module and the C++ archives target the local compiler ABI. Passing
tests on one host does not establish compatibility with another host.

Every production change must pass:

```bash
vx just ci
vx just py-ci
vx just upstream-contract
vx just sdk-test
```

CI runs Rust checks on Linux, macOS, and Windows; exercises PowerShell and
`cmd.exe` activation; verifies release-version consistency; builds Python
wheels on all three platforms; and tests the abi3 wheels across supported
Python versions. Release assets include SHA-256 checksums consumed by
`self-update`.

## Adoption checklist

1. Pin an exact rez-next release; do not deploy from `main`.
2. Run representative resolves, builds, package tests, and environment
   activation against a copy of the studio package repository.
3. Compare resolved package sets and critical environment variables with Rez.
4. Canary the release with a small user group and retain the previous binary
   and package-path configuration for rollback.
5. Promote only after the canary corpus and DCC launch checks pass.

## Upgrade and rollback guidance

1. Pin an exact release tag and verify its SHA-256 entry from
   `checksums-sha256.txt` before deployment.
2. Keep the previous release directory intact (note that Windows release zip
   archives currently nest binaries under
   `target/<triple>/release/{rez-next,rez}.exe`).
3. When upgrading from `v0.4.4` to a release containing the Windows activation
   and TOML fixes, re-test `rez env` under both `cmd.exe` and PowerShell and
   validate any `REZ_CONFIG_FILE` referencing `.toml`.
4. To roll back, restore the previous `rez-next` and `rez` binaries together and
   re-run a canary resolve against a read-only copy of the package repository.
5. Pre-1.0 releases may intentionally change unsupported or newly curated APIs.
   Read the changelog before upgrading.
