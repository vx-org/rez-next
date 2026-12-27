# Configuration

`rez-next` aligns its configuration model with upstream
[Rez 3.4.0](https://github.com/AcademySoftwareFoundation/rez) (`rezconfig`) and
adds explicit, opt-out-friendly extensions for layered project configuration,
TOML files, Rust runtime controls, and machine-readable inspection.

Because `rez-next` exposes three configuration entry points, this guide calls
out where their behavior matches and where they differ:

- **CLI / `RezCoreConfig`** (`crates/rez-next-common/src/config.rs`) — used by
  the `rez-next` / `rez` binary and native Rust subsystems.
- **`rez-next-config` crate** (`crates/rez-next-config`) — shared key
  registry, project lookup, TOML parser, JSON Schema export, static validator,
  and generic `Config` loader.
- **Python facade** (`crates/rez-next-python/python/rez_next/config.py`) —
  Rez-compatible `rez_next.config` module.

## Lookup Order

Layers are loaded from **lowest to highest precedence**. Each layer is
deep-merged onto the previous one: nested objects merge key by key, while
scalars and arrays replace the earlier value wholesale.

| Precedence | Layer (`LayerSource`) | Default locations | Origin |
| --- | --- | --- | --- |
| 1 (lowest) | `builtin` | Next to executable: `rezconfig.py`, `rezconfig.yaml`, `rezconfig.json` (Rust); bundled `rez_next/rezconfig.py` (Python) | Rez-aligned |
| 2 | `env-file` | Paths listed in `REZ_CONFIG_FILE` (split on `:` on Unix, `;` on Windows) | Rez-aligned |
| 3 | `system` | Unix: `/etc/rez/config.yaml`, `/usr/local/etc/rez/config.yaml`; Windows: `%PROGRAMDATA%\rez\config.yaml` | **rez-next extension** (CLI / Rust only) |
| 4 | `user` | CLI / Rust: `~/.rezconfig`, `~/.rezconfig.yaml`, `~/.rez/config.yaml`; Python: `~/.rezconfig`. Disabled when `REZ_DISABLE_HOME_CONFIG` is set | Rez-aligned (`~/.rezconfig.yaml` and `~/.rez/config.yaml` are Rust extensions) |
| 5 | `project` | Nearest `.rez/rezconfig.{py,toml,yaml,yml,json}` found by walking up from the current working directory | **rez-next extension** (CLI / Rust only) |
| 6 (highest) | `environment` | `REZ_*` environment variable overrides (skipped when `locked` is true) | Rez-aligned |

> **Notes on layer differences**
>
> - **Python facade scope**: `rez_next.config.Config._create_main_config()`
>   reads bundled defaults, `REZ_CONFIG_FILE`, `~/.rezconfig`, and `REZ_*`
>   overrides only. It does **not** read system paths or walk up for project
>   configs.
> - **`REZ_DISABLE_HOME_CONFIG`**: Rust checks exact `"1"`; Python accepts
>   `"1"`, `"t"`, or `"true"` (case-insensitive).
> - **`ConfigSource` vs `LayerSource`**: In `rez-next-config`'s `ConfigSource`
>   enum, lower numeric values represent higher priority
>   (`Environment = 0`, `Project = 1`, `User = 2`, `ConfigFileEnv = 3`,
>   `System = 4`), and builtin paths are classified as `System`. In
>   `RezCoreConfig`'s `LayerSource` enum (used by `rez-next config where`),
>   variants are ordered lowest to highest precedence and `Builtin` is distinct.

### Project Config Upward Walk

When running the CLI or using `RezCoreConfig` / `rez-next-config`,
`find_project_config_file(cwd)` walks parent directories nearest-first and
checks `.rez/` in each directory for the first existing file in this order:

1. `rezconfig.py`
2. `rezconfig.toml`
3. `rezconfig.yaml`
4. `rezconfig.yml`
5. `rezconfig.json`

The upward walk stops at the first of:

1. A directory containing one of the project config files above (selected).
2. A git repository root (directory containing `.git`) — checked once, then stop.
3. `$REZ_PROJECT_ROOT` — checked once, then stop.
4. The filesystem root.

If `$REZ_PROJECT_ROOT` is set and the current working directory is not inside
it, `$REZ_PROJECT_ROOT/.rez/` is still checked once as a fallback.

### Per-Location Format Preference

For logical config locations (such as entries in `REZ_CONFIG_FILE`, system
paths, and user paths), `rez-next` checks a `.py` sibling before the literal
path and picks **at most one** file per logical group:

- For example, if both `~/.rezconfig.py` and `~/.rezconfig` exist, only
  `~/.rezconfig.py` is loaded so a stale fallback file cannot override it.
- In `builtin`, Rust probes `rezconfig.py`, then `rezconfig.yaml`, then
  `rezconfig.json` beside the executable.
- In `project`, `.rez/` probes the five names listed above in order and picks
  the first match.

## Supported File Formats

**JSON5 is not supported.** Use `.py`, `.toml`, `.yaml`, `.yml`, or `.json`.

| Format | `RezCoreConfig` (CLI) | `rez-next-config` (`Config`) | Python (`rez_next.config`) | Notes |
| --- | --- | --- | --- | --- |
| `.py` | Supported (case-insensitive) | Supported (case-insensitive) | Supported | Executed Python config; see below |
| `.toml` | Supported (case-insensitive) | Supported (case-insensitive) | Not supported | **rez-next extension**; shared direct TOML parser |
| `.yaml` / `.yml` | Supported | Supported | Supported (fallback loader) | Empty/null YAML contributes an empty mapping |
| `.json` | Supported (via YAML parser) | Supported (`serde_json`) | Supported only as valid YAML via fallback | Top-level value must be a mapping |
| No extension | Parsed as YAML | Parsed as YAML | Parsed as YAML | Matches upstream `~/.rezconfig` |
| Other extensions | Parsed as YAML | `ConfigError::UnsupportedFormat` | Parsed as YAML | Prefer standard extensions |
| `.json5` | Not supported | Not supported | Not supported | Not implemented |

### Python Config Files (`.py`)

- **CLI / Rust loaders** execute `.py` files in a Python subprocess so the Rust
  binary stays decoupled from a specific Python ABI. The interpreter is chosen
  from `REZ_PYTHON` (when set and non-empty), then `python` / `py` on Windows or
  `python3` / `python` on Unix.
- The script runs via `compile(..., "exec")` + `exec` with `__file__` and
  `__name__ = "__rezconfig__"` (in `RezCoreConfig`, `__package__ = "rez_next"`
  is also set when the parent directory is named `rez_next`). The Python loader
  in `rez_next/config.py` sets `__name__` to the filename stem and `__file__`.
- Top-level globals that do not start with `_` and are not modules are exported
  as JSON (`None`, `bool`, `int`, `float`, `str`, `dict`, `list`, `tuple`,
  `set`). Non-JSON-serializable values such as functions, classes, and imported
  modules are omitted because native Rust consumers cannot invoke them.
- Upstream helpers such as `rez_version`, `ModifyList`, and `DelayLoad` are not
  automatically injected into the Rust subprocess namespace.
- If no Python interpreter is found, execution exits non-zero, or stdout is not
  valid JSON, loading fails explicitly with an error rather than falling back to
  defaults.

### TOML Config Files (`.toml`)

- Both `rez-next-config` and `RezCoreConfig` share
  `rez_next_config::parse_toml_to_json`.
- Extensions are matched case-insensitively (`rezconfig.toml`,
  `rezconfig.TOML`).
- TOML values are converted directly from `toml::Value` into
  `serde_json::Value` with no intermediate serialization round-trip. Syntax
  errors preserve the underlying TOML parse error message.
- Non-finite floats (`nan`, `inf`, `-inf`) fail explicitly because they cannot
  be represented in JSON.
- TOML datetimes and dates are converted to strings.
- In `RezCoreConfig`, a non-object top-level value fails with a config error.

### Merge and Error Semantics

- Deep merge: nested objects merge recursively; scalars and arrays replace the
  previous value completely (for example, overriding `packages_path` replaces the
  list instead of appending).
- Empty YAML files evaluate to `null` and contribute no keys.
- Non-mapping top-level YAML/JSON values return a config error in
  `RezCoreConfig`.
- Malformed config files fail hard in `RezCoreConfig::try_load()` (used by
  `rez-next config`), returning a non-zero exit code instead of silently
  reporting defaults.

## Environment Variable Overrides

Environment overrides apply with the highest precedence unless configuration
is locked (`Config::set_locked(true)` in Rust or `locked=True` in Python).

### `REZ_<KEY>` and `REZ_<KEY>_JSON`

- **Flat `snake_case` mapping**: underscores are part of the key name, not
  nesting. For example, `REZ_PACKAGES_PATH` sets `packages_path` (not
  `packages.path`).
- **Plugin dotted paths**: in `rez-next-config`, keys starting with `plugins.`
  (such as `REZ_PLUGINS.SHELL.DEFAULT`) are written as nested objects under
  `plugins`.
- **Presence beats JSON fallback**: if `REZ_<KEY>` is present in the
  environment — **even when set to `""`, `0`, `false`, or `[]`** — it wins and
  `REZ_<KEY>_JSON` is not even parsed. `REZ_<KEY>_JSON` is only used when
  `REZ_<KEY>` is absent.

### Plain Value Coercion (`RezCoreConfig`)

When `REZ_<KEY>` is supplied as a plain string:

| Field category | Keys | Parsing rule |
| --- | --- | --- |
| `PathList` | `packages_path`, `plugin_path`, `package_cache_path` | Split on platform path separator (`:` on Unix, `;` on Windows), trimmed, empty entries dropped |
| `StrList` | `implicit_packages`, `parent_variables`, `resetting_variables` | Split on `,`, whitespace, and ASCII C0 separators (`\x1c`–`\x1f`); keeps `:` and `;` intact inside package requests |
| Booleans | `all_parent_variables`, `default_relocatable`, `use_rust_version`, `use_rust_solver`, `use_rust_repository`, `rust_fallback` | Case-insensitive `1`/`true`/`yes`/`on`/`t` → `true`; `0`/`false`/`no`/`off`/`f` → `false` |
| Integer | `thread_count` | Parsed as `usize`; unparsable text stays a string so assignment rejects it instead of silently clearing the file value |
| Other keys | Everything else | Passed as string (use `REZ_<KEY>_JSON` for arrays, objects, booleans, or numbers) |

### Multiple local and release repositories

`local_packages_path` and `release_packages_path` remain the compatibility
fields for one repository. The rez-next extension fields
`local_packages_paths` and `release_packages_paths` accept ordered path lists.
They are merged into package discovery with duplicate paths removed. The first
entry remains the destination selected by build and release commands.

```yaml
local_packages_paths:
  - ~/packages/local
  - ~/packages/local-secondary
release_packages_paths:
  - ~/.rez/packages/int
  - /mnt/archive/rez-packages
```

An empty list falls back to the corresponding singular field.

When `REZ_CACHE_JSON` provides a partial object (for example,
`{"memory_cache_size": 500}`), `RezCoreConfig` merges it into the existing
`cache` object so sibling keys from config files are preserved. Unknown keys
inside `cache` are rejected.

### Invalid Overrides

- **`RezCoreConfig` (CLI)**: reports invalid overrides (including malformed
  `REZ_<KEY>_JSON` or mismatched field types) to `stderr` and keeps the
  previous value from config files/defaults. Note that this differs from
  upstream Rez, which raises `ConfigurationError`.
- **`rez-next-config` (`Config`)**: returns `ConfigError::EnvVarError` for
  invalid unmasked `REZ_<KEY>_JSON`. Plain values attempt `serde_json::from_str`
  and fall back to strings.
- **Python (`rez_next.config`)**: raises `ConfigurationError` for invalid
  `REZ_<KEY>_JSON` or schema violations.

### Control Environment Variables

| Variable | Effect |
| --- | --- |
| `REZ_CONFIG_FILE` | One or more config files (`:` on Unix, `;` on Windows) loaded in the `env-file` layer |
| `REZ_DISABLE_HOME_CONFIG` | Disables loading user home config (`"1"` in Rust; `"1"`/`"t"`/`"true"` case-insensitive in Python) |
| `REZ_PROJECT_ROOT` | Bounds the upward `.rez/` project config search and acts as an explicit fallback root (**rez-next extension**) |
| `REZ_PYTHON` | Python interpreter path used by Rust loaders to execute `.py` config files |
| `REZ_NEXT_BUILD_PYTHON` | Python interpreter path used by `rez-next-build` when running `rezbuild.py` |
| `REZ_LOG_DEPRECATION_WARNINGS` | When set in Python, eagerly evaluates config data so deprecation warnings emit on import |

## Extensions and Compatibility

`crates/rez-next-config/src/keys.rs` is the single source of truth for the
key registry (**162 registered keys**: 144 marked `Origin::Rez`, 18 marked
`Origin::RezNext`). `config schema` exports each key's origin as `"x-origin":
"rez"` or `"x-origin": "rez-next"`.

### Structural and Behavioral Extensions

- **System & project config layers** (CLI / Rust): system paths and upward
  `.rez/rezconfig.*` lookup.
- **TOML config support** (CLI / Rust): `.toml` parsing via
  `rez_next_config::parse_toml_to_json`.
- **Machine-readable CLI subcommands**: `rez-next config where`, `schema`, and
  `validate`.
- **`rezbuild.py` build detection** (`crates/rez-next-build`): if `rezbuild.py`
  exists in a package source directory (and neither `build_command` nor an
  explicit `build_system` overrides it), `rez-next` selects
  `Custom("rezbuild.py")` **before** scanning `build_script_names`. Upstream Rez
  removed the `bez`/`rezbuild.py` convention in Rez 2.70.0, so this is retained
  as a `rez-next` compatibility extension.

### `Origin::RezNext` Keys (18)

| Group | Key | Type | Default | Description |
| --- | --- | --- | --- | --- |
| Debug | `debug_build` | `bool` | `false` | Emit package build diagnostics |
| Debug | `debug_resolve` | `bool` | `false` | Emit dependency resolve diagnostics |
| Debug | `debug_resolve_package_order` | `bool` | `false` | Log the order packages are resolved in |
| Debug | `debug_resolve_package_selection` | `bool` | `false` | Log why each package version was selected |
| Debug | `debug_rex_print_all` | `bool` | `false` | Print every Rex command as it is interpreted |
| Debug | `debug_rex_print_all_external` | `bool` | `false` | Print external commands spawned by Rex |
| Build | `build_script_names` | `list[str]` | `["build.sh", "build.bat", "build.py", "build"]` | Custom build script detection order (after `build_command`, explicit `build_system`, and `rezbuild.py`) |
| Runtime | `use_rust_version` | `bool` | `true` | Use the Rust version implementation |
| Runtime | `use_rust_solver` | `bool` | `true` | Use the Rust dependency solver |
| Runtime | `use_rust_repository` | `bool` | `true` | Use the Rust repository implementation |
| Runtime | `rust_fallback` | `bool` | `true` | Fall back to Python when Rust paths fail |
| Runtime | `thread_count` | `int \| null` | `null` | Threads for parallel work (`null` = auto) |
| Cache | `cache` | `object` | — | Nested cache settings object |
| Cache | `cache.enable_memory_cache` | `bool` | `true` | Cache resolved contexts in memory |
| Cache | `cache.enable_disk_cache` | `bool` | `true` | Cache resolved contexts on disk |
| Cache | `cache.memory_cache_size` | `int` | `1000` | Maximum entries held in memory |
| Cache | `cache.cache_ttl_seconds` | `int` | `3600` | Cache entry time-to-live in seconds |
| Format | `version` | `str` | — | Config format version |

> **Common misconceptions**
>
> - `warn_unrelocatable` (`bool`, default `false`) and `debug_memcache` (`bool`,
>   default `false`) are **upstream Rez keys** (`Origin::Rez`), not `rez-next`
>   extensions.
> - `debug_memcached` is a deprecated misspelling alias of `debug_memcache`.

### Deprecated and Unsupported Keys

- **Deprecated in key registry**:
  - `debug_memcached` — use `debug_memcache`.
  - `disable_rez_1_compatibility` — Rez 1 compatibility is always disabled.
- **Retained but unsupported Memcached keys**:
  `memcached_uri`, `memcached_package_file_min_compress_len`,
  `memcached_context_file_min_compress_len`,
  `memcached_listdir_min_compress_len`, and
  `memcached_resolve_min_compress_len`. They remain readable in config maps, but
  native cache operations do not connect to Memcached and emit a warning when
  configured.
- **Plugin settings (`plugins`)**: `plugins` is registered in the key registry
  (`Origin::Rez`, `dict`) and stored in `RezCoreConfig.plugins`, so nested
  `plugins:` blocks do not enter `extra` or emit an unknown-key notice.
- **Unknown keys**: unregistered top-level file keys are preserved in
  `RezCoreConfig.extra` with a `stderr` notice rather than failing load.
  Unknown `REZ_*` environment variables (absent from the key registry) are
  ignored with a `stderr` notice. The exported JSON Schema sets
  `"additionalProperties": true`.

## CLI Reference and Agent Usage

### Common Commands

```bash
# Inspect all effective settings (walks the full key registry)
rez-next config --json

# Read a single key (flat or dotted, e.g. cache.memory_cache_size)
rez-next config packages_path --json
rez-next config cache.memory_cache_size --json

# Inspect search paths and active sourced files
rez-next config --search-list
rez-next config --source-list

# Trace where a key's effective value came from (rez-next extension)
# Note: --json must appear before `where`
rez-next config --json where packages_path

# Export the JSON Schema (draft 2020-12) (rez-next extension)
rez-next config schema --json

# Validate all sourced files, or one explicit file (rez-next extension)
rez-next config validate
rez-next config validate --file .rez/rezconfig.yaml
```

### `config --json where` Output

`--json` must be placed **before** the `where` subcommand because
`ConfigArgs.json` is not marked `global` and `where` does not declare its own
`--json` flag (passing `--json` after `where` fails argument parsing with exit
code `1`).

```json
{
  "key": "packages_path",
  "value": ["~/packages", "~/.rez/packages/int", "~/.rez/packages/ext"],
  "source": "builtin",
  "file": null
}
```

When a file supplies the value, `source` is one of `builtin`, `env-file`,
`system`, `user`, `project`, or `environment`, and `file` is the originating
path (`null` for `environment` overrides and registry defaults). In text mode,
`config where` also lists shadowed lower-priority definitions.

### `config schema --json` Contract

- Dialect: `https://json-schema.org/draft/2020-12/schema`.
- Every registered key appears under `properties` with type constraints,
  `description`, `x-origin` (`"rez"` or `"rez-next"`), and optional `default`
  and `deprecated: true`.
- `additionalProperties` is `true` so plugin namespaces under `plugins.*` are
  accepted.

### `config validate` Scope

`config validate` prints every detected issue to `stderr` in the format:

```text
<file>:<line>: <key>: expected <expected-type>, got <actual-type>
```

When there are no issues, it prints `ok: no configuration problems found` and
exits `0`.

> **Current scanner limitation**: `crates/rez-next-config/src/validate.rs`
> scans files line by line using YAML block-mapping and JSON object syntax
> (`key: value` / `"key": value`). It does not currently parse TOML `=`
> assignments or execute `.py` config files beyond checking readability. For
> `.toml` and `.py` files, also run `rez-next config --json` to verify full
> parsing and loading.

### Recommended Agent Workflow

1. **Read structured output**: prefer `rez-next config --json` and
   `rez-next config --json where <key>` over scraping plain text.
2. **Discover valid keys and origin**: query `rez-next config schema --json` and
   check `x-origin` before emitting config keys intended for upstream Rez.
3. **Debug unexpected values**: run `rez-next config --source-list` and
   `rez-next config --json where <key>` to see which layer (for instance, a
   project `.rez/rezconfig.*` or a `REZ_*` variable) shadowed the expected
   setting.
4. **Verify edits**: run `rez-next config validate --file <path>` for YAML/JSON
   files, and `rez-next config --json` to catch parse errors in `.toml` or `.py`
   configs.
5. **Branch on exit codes** rather than matching error prose.

## Exit Codes

Defined by `RezCoreError::exit_code()` in `crates/rez-next-common/src/error.rs`
and CLI dispatch in `src/bin/rez-next.rs`:

| Exit code | Meaning | Config-related triggers |
| --- | --- | --- |
| `0` | Success | Command succeeded (including `config validate` with no issues, `--help`, and `--version`) |
| `1` | General / runtime error | Malformed config file during `config` load, Python subprocess execution error, I/O or serialization failure, or CLI flag parsing errors reported to `stderr` |
| `2` | Usage error (`UsageError`) | Unknown key in `rez-next config <key>` or `rez-next config where <key>`, missing file passed to `rez-next config validate --file <path>`, or unsupported legacy entrypoints (`rez-interpret`, `rez-memcache`, `rez-benchmark`, `rez-pkg-ignore`) |
| `3` | Validation error (`ValidationError`) | `rez-next config validate` reported one or more type/format issues (all issues are written to `stderr` before exiting `3`) |
