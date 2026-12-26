//! Configuration management for Rez package manager.
//!
//! This crate provides configuration loading, validation, and querying
//! for the Rez package manager. It supports multiple configuration
//! sources (system, user, project) and environment variable overrides.

use serde_json::Value as JsonValue;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use thiserror::Error;

pub mod keys;
pub mod project;
pub mod schema;
pub mod validate;

pub use keys::{KeyDef, KeyType, Origin};
pub use project::{
    PROJECT_CONFIG_NAMES, find_project_config_file, paths_equal, project_config_in, sourced_paths,
};
pub use schema::json_schema;
pub use validate::{ValidationIssue, validate_all, validate_file};

// -----------------------------------------------------------------------------
// Error types
// -----------------------------------------------------------------------------

/// Errors that can occur during configuration operations.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// Configuration file not found.
    #[error("Configuration file not found: {0}")]
    FileNotFound(String),

    /// Failed to parse configuration file.
    #[error("Failed to parse configuration file '{file}': {error}")]
    ParseError {
        /// Configuration file path.
        file: String,
        /// Parse error message.
        error: String,
    },

    /// Configuration validation error.
    #[error("Configuration validation error: {0}")]
    ValidationError(String),

    /// Unsupported configuration format.
    #[error("Unsupported configuration format: {0}")]
    UnsupportedFormat(String),

    /// Environment variable error.
    #[error("Environment variable error: {0}")]
    EnvVarError(String),
}

// -----------------------------------------------------------------------------
// Configuration source types
// -----------------------------------------------------------------------------

/// Configuration source priority (lower number = higher priority).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConfigSource {
    /// Environment variable override (highest priority).
    Environment = 0,
    /// Project-level configuration.
    Project = 1,
    /// User-level configuration.
    User = 2,
    /// Files named by `REZ_CONFIG_FILE`.
    ConfigFileEnv = 3,
    /// System-level configuration (lowest priority).
    System = 4,
}

// -----------------------------------------------------------------------------
// Main Config struct
// -----------------------------------------------------------------------------

/// Main configuration manager for Rez.
///
/// Supports loading configuration from multiple sources:
/// - System config (`/etc/rezconfig.toml` or similar)
/// - User config (`~/.rez/rezconfig.toml`)
/// - Project config (`<project>/.rez/rezconfig.toml`)
/// - Environment variables (`REZ_*` prefix)
#[derive(Debug, Clone)]
pub struct Config {
    /// Merged configuration data.
    data: JsonValue,
    /// Configuration sources that were loaded.
    sources: Vec<ConfigSource>,
    /// Whether configuration is locked (no env var overrides).
    locked: bool,
}

impl Config {
    /// Create a new empty configuration.
    pub fn new() -> Self {
        Self {
            data: JsonValue::Object(serde_json::Map::new()),
            sources: Vec::new(),
            locked: false,
        }
    }

    /// Load configuration from all standard sources.
    pub fn load() -> Result<Self, ConfigError> {
        let mut config = Self::new();

        // `sourced_paths` is shared with validation and follows the same
        // logical-file preference as the Rust binary. Loading the complete
        // list in order makes every config layer visible to this registry.
        for path in sourced_paths() {
            config.merge_file(&path, source_for_path(&path))?;
        }

        // Apply environment variable overrides (unless locked)
        if !config.locked {
            config.apply_env_overrides()?;
        }

        Ok(config)
    }

    /// Get a configuration value by key (dot-separated path).
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let config = Config::load()?;
    /// let value = config.get("packages.path");
    /// ```
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        let parts: Vec<&str> = key.split('.').collect();
        let mut current = &self.data;

        for part in parts {
            let value = current.get(part)?;
            current = value;
        }

        Some(current)
    }

    /// Get a string value by key.
    pub fn get_string(&self, key: &str) -> Option<String> {
        self.get(key).and_then(|v| v.as_str()).map(String::from)
    }

    /// Get a boolean value by key.
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(|v| v.as_bool())
    }

    /// Get an integer value by key.
    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(|v| v.as_i64())
    }

    /// Get a float value by key.
    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(|v| v.as_f64())
    }

    /// Get an array value by key.
    pub fn get_array(&self, key: &str) -> Option<&Vec<JsonValue>> {
        self.get(key).and_then(|v| v.as_array())
    }

    /// Get an object value by key.
    pub fn get_object(&self, key: &str) -> Option<&serde_json::Map<String, JsonValue>> {
        self.get(key).and_then(|v| v.as_object())
    }

    /// Check if a configuration key exists.
    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Merge configuration from a file.
    fn merge_file<P: AsRef<Path>>(
        &mut self,
        path: P,
        source: ConfigSource,
    ) -> Result<(), ConfigError> {
        let path = path.as_ref();
        let path_str = path.display().to_string();
        let content =
            fs::read_to_string(path).map_err(|_| ConfigError::FileNotFound(path_str.clone()))?;

        let extension = path
            .extension()
            .map(|extension| extension.to_string_lossy().to_ascii_lowercase());
        let value: JsonValue = if extension.as_deref() == Some("py") {
            load_python_config(path)?
        } else if extension.as_deref() == Some("json") {
            serde_json::from_str(&content).map_err(|e| ConfigError::ParseError {
                file: path_str.clone(),
                error: e.to_string(),
            })?
        } else if matches!(extension.as_deref(), Some("yaml") | Some("yml") | None) {
            serde_yaml::from_str(&content).map_err(|e| ConfigError::ParseError {
                file: path_str.clone(),
                error: e.to_string(),
            })?
        } else if extension.as_deref() == Some("toml") {
            parse_toml_to_json(&content).map_err(|error| ConfigError::ParseError {
                file: path_str,
                error,
            })?
        } else {
            return Err(ConfigError::UnsupportedFormat(
                path.extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
            ));
        };

        self.merge_value(value);
        if !self.sources.contains(&source) {
            self.sources.push(source);
        }

        Ok(())
    }

    /// Merge a JSON value into the configuration.
    fn merge_value(&mut self, new_value: JsonValue) {
        if self.data.is_null() {
            self.data = new_value;
            return;
        }

        if let (Some(obj), Some(new_obj)) = (self.data.as_object(), new_value.as_object()) {
            let mut merged = obj.clone();
            for (key, value) in new_obj {
                if let Some(existing) = merged.get(key) {
                    if existing.is_object() && value.is_object() {
                        let mut config = Self::new();
                        config.data = existing.clone();
                        config.merge_value(value.clone());
                        merged.insert(key.clone(), config.data);
                    } else {
                        merged.insert(key.clone(), value.clone());
                    }
                } else {
                    merged.insert(key.clone(), value.clone());
                }
            }
            self.data = JsonValue::Object(merged);
        } else {
            self.data = new_value;
        }
    }

    /// Apply environment variable overrides (`REZ_*`).
    ///
    /// Keys are **flat snake_case**, matching rez (`src/rez/config.py`): the
    /// underscores in `REZ_PACKAGES_PATH` are part of the key name, not nesting,
    /// so it maps to `packages_path`. Mapping underscores to dots made
    /// nearly every real key resolve to a path that no config reads.
    ///
    /// A present `REZ_<KEY>` takes precedence, including an empty value.
    /// `REZ_<KEY>_JSON` supplies a structured fallback only when the plain
    /// spelling is absent. Plain values keep their JSON-or-string conversion.
    fn apply_env_overrides(&mut self) -> Result<(), ConfigError> {
        let mut count = 0usize;

        let vars: Vec<(String, String)> = env::vars()
            .filter_map(|(key, value)| {
                key.strip_prefix("REZ_")
                    .map(|suffix| (suffix.to_ascii_lowercase(), value))
            })
            .filter(|(suffix, _)| !suffix.is_empty())
            .collect();

        for (suffix, raw) in &vars {
            let Some(field) = suffix.strip_suffix("_json").filter(|f| !f.is_empty()) else {
                continue;
            };
            // Presence, not truthiness: do not even parse a masked JSON value.
            if vars.iter().any(|(name, _)| name == field) {
                continue;
            }
            match serde_json::from_str::<JsonValue>(raw) {
                Ok(parsed) => {
                    tracing::debug!("REZ override (json): {}={}", field, parsed);
                    set_flat_value(&mut self.data, field, parsed);
                    count += 1;
                }
                Err(e) => {
                    return Err(ConfigError::EnvVarError(format!(
                        "REZ_{}: invalid JSON ({e})",
                        suffix.to_ascii_uppercase()
                    )));
                }
            }
        }

        for (suffix, raw) in &vars {
            if suffix.ends_with("_json") {
                continue;
            }
            let parsed: JsonValue =
                serde_json::from_str(raw).unwrap_or_else(|_| JsonValue::String(raw.clone()));
            tracing::debug!("REZ override: {}={}", suffix, parsed);
            // `plugins.*` is the one family rez addresses by dotted path; every
            // other key is flat snake_case.
            if suffix.starts_with("plugins.") {
                set_nested_value(&mut self.data, suffix, parsed);
            } else {
                set_flat_value(&mut self.data, suffix, parsed);
            }
            count += 1;
        }

        if count > 0 {
            tracing::info!("Applied {} REZ_* environment override(s)", count);
        }
        Ok(())
    }

    /// Get all loaded configuration sources.
    pub fn sources(&self) -> &[ConfigSource] {
        &self.sources
    }

    /// Check if configuration is locked.
    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Set locked state (disables environment variable overrides).
    pub fn set_locked(&mut self, locked: bool) {
        self.locked = locked;
    }

    /// Get the internal data as JSON value (for Python bindings).
    pub fn data(&self) -> &JsonValue {
        &self.data
    }
}

fn source_for_path(path: &Path) -> ConfigSource {
    if let Ok(config_file) = env::var("REZ_CONFIG_FILE") {
        let separator = if cfg!(windows) { ';' } else { ':' };
        if config_file.split(separator).any(|entry| {
            paths_equal(path, Path::new(entry))
                || paths_equal(
                    &path.with_extension(""),
                    &Path::new(entry).with_extension(""),
                )
        }) {
            return ConfigSource::ConfigFileEnv;
        }
    }

    if let Some(project) = find_project_config_file(&env::current_dir().unwrap_or_default())
        && paths_equal(path, &project)
    {
        return ConfigSource::Project;
    }

    if let Some(home) = dirs::home_dir()
        && path.starts_with(home)
    {
        return ConfigSource::User;
    }

    ConfigSource::System
}

fn load_python_config(path: &Path) -> Result<JsonValue, ConfigError> {
    const LOADER: &str = r#"
import json
import os
import sys
import types

path = os.path.abspath(sys.argv[1])
sys.path.insert(0, os.path.dirname(path))
namespace = {"__file__": path, "__name__": "__rezconfig__"}
with open(path, encoding="utf-8") as stream:
    exec(compile(stream.read(), path, "exec"), namespace)

def json_value(value):
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    if isinstance(value, dict):
        return {str(key): json_value(item) for key, item in value.items()}
    if isinstance(value, (list, tuple, set)):
        return [json_value(item) for item in value]
    raise TypeError(type(value).__name__)

result = {}
for key, value in namespace.items():
    if key.startswith("_") or isinstance(value, types.ModuleType):
        continue
    try:
        result[key] = json_value(value)
    except TypeError:
        pass
print(json.dumps(result, separators=(",", ":"), sort_keys=True))
"#;

    let mut candidates = Vec::new();
    if let Ok(python) = env::var("REZ_PYTHON")
        && !python.trim().is_empty()
    {
        candidates.push(python);
    }
    if cfg!(windows) {
        candidates.extend(["python".to_string(), "py".to_string()]);
    } else {
        candidates.extend(["python3".to_string(), "python".to_string()]);
    }

    for executable in candidates {
        let output = match Command::new(&executable)
            .arg("-c")
            .arg(LOADER)
            .arg(path)
            .output()
        {
            Ok(output) => output,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(ConfigError::ParseError {
                    file: path.display().to_string(),
                    error: format!("failed to start Python: {error}"),
                });
            }
        };

        if !output.status.success() {
            return Err(ConfigError::ParseError {
                file: path.display().to_string(),
                error: format!(
                    "Python execution failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            });
        }

        return serde_json::from_slice(&output.stdout).map_err(|error| ConfigError::ParseError {
            file: path.display().to_string(),
            error: format!("Python config did not produce JSON: {error}"),
        });
    }

    Err(ConfigError::ParseError {
        file: path.display().to_string(),
        error: "no Python interpreter found".to_string(),
    })
}

/// Parse a TOML configuration document directly into a JSON value.
///
/// Shared by `rez-next-config` and `rez-next-common` so both configuration
/// loaders accept `.toml` files consistently without falling back to YAML.
pub fn parse_toml_to_json(content: &str) -> Result<JsonValue, String> {
    let toml_value: toml::Value = toml::from_str(content).map_err(|e| e.to_string())?;
    toml_to_json(toml_value)
}

/// Convert a parsed TOML value directly into a JSON value without an
/// intermediate serialization round-trip.
fn toml_to_json(value: toml::Value) -> Result<JsonValue, String> {
    match value {
        toml::Value::String(s) => Ok(JsonValue::String(s)),
        toml::Value::Integer(i) => Ok(JsonValue::Number(i.into())),
        toml::Value::Float(f) => serde_json::Number::from_f64(f)
            .map(JsonValue::Number)
            .ok_or_else(|| format!("non-finite float value in TOML config: {f}")),
        toml::Value::Boolean(b) => Ok(JsonValue::Bool(b)),
        toml::Value::Datetime(dt) => Ok(JsonValue::String(dt.to_string())),
        toml::Value::Array(items) => items
            .into_iter()
            .map(toml_to_json)
            .collect::<Result<Vec<_>, _>>()
            .map(JsonValue::Array),
        toml::Value::Table(table) => table
            .into_iter()
            .map(|(k, v)| toml_to_json(v).map(|v| (k, v)))
            .collect::<Result<serde_json::Map<String, JsonValue>, _>>()
            .map(JsonValue::Object),
    }
}

/// Set a flat, `snake_case` key on a JSON object (e.g. `packages_path`).
///
/// Underscores are part of the key name; only an explicit `.` in a key such as
/// the `plugins.*` family denotes nesting.
fn set_flat_value(root: &mut JsonValue, key: &str, value: JsonValue) {
    if !root.is_object() {
        *root = JsonValue::Object(serde_json::Map::new());
    }
    if let Some(obj) = root.as_object_mut() {
        obj.insert(key.to_string(), value);
    }
}

/// Set a nested JSON value given a dotted key path (e.g. "plugins.release_vcs.git").
fn set_nested_value(root: &mut JsonValue, dotted_key: &str, value: JsonValue) {
    let segments: Vec<&str> = dotted_key.split('.').collect();
    if segments.is_empty() {
        return;
    }
    let target = get_or_create_nested(root, &segments[..segments.len() - 1]);
    if let Some(obj) = target.as_object_mut() {
        obj.insert(segments.last().unwrap().to_string(), value);
    }
}

/// Drill into a JSON object, creating intermediate objects as needed.
fn get_or_create_nested<'v>(root: &'v mut JsonValue, segments: &[&str]) -> &'v mut JsonValue {
    let mut current = root;
    for seg in segments {
        // Ensure current is an object
        if current.is_null() || !current.is_object() {
            *current = JsonValue::Object(serde_json::Map::new());
        }
        let obj = current.as_object_mut().expect("just set to object");
        current = obj
            .entry(seg.to_string())
            .or_insert(JsonValue::Object(serde_json::Map::new()));
    }
    current
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Mutex;

    /// Guards every test that mutates `REZ_*` environment variables: they are
    /// process-global, so such tests must not run concurrently.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn env_lock() -> std::sync::MutexGuard<'static, ()> {
        ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Exercise the public loader while restoring the caller's environment.
    fn load_with_env_override(
        key: &str,
        plain: Option<&str>,
        json_value: &str,
    ) -> Result<Config, ConfigError> {
        let _guard = env_lock();
        let variable = format!("REZ_{}", key.to_ascii_uppercase());
        let json_variable = format!("{variable}_JSON");
        let originals = [
            (variable.clone(), env::var_os(&variable)),
            (json_variable.clone(), env::var_os(&json_variable)),
        ];
        // SAFETY: all tests mutating these variables hold ENV_LOCK.
        unsafe {
            if let Some(value) = plain {
                env::set_var(&variable, value);
            } else {
                env::remove_var(&variable);
            }
            env::set_var(&json_variable, json_value);
        }
        let result = Config::load();
        for (name, value) in originals {
            // SAFETY: ENV_LOCK is still held while restoring both variables.
            unsafe {
                if let Some(value) = value {
                    env::set_var(name, value);
                } else {
                    env::remove_var(name);
                }
            }
        }
        result
    }

    #[test]
    fn test_config_new() {
        let config = Config::new();
        assert!(!config.is_locked());
        assert!(config.sources().is_empty());
    }

    #[test]
    fn test_config_get_string() {
        let mut config = Config::new();
        config.data = json!({
            "packages": {
                "path": "/usr/local/packages"
            },
            "resolution": {
                "warn_on_lib_conflict": true
            }
        });

        assert_eq!(
            config.get_string("packages.path"),
            Some("/usr/local/packages".to_string())
        );
        assert_eq!(
            config.get_bool("resolution.warn_on_lib_conflict"),
            Some(true)
        );
        assert_eq!(config.get("nonexistent"), None);
    }

    #[test]
    fn test_config_merge_value() {
        let mut config = Config::new();
        config.data = json!({
            "a": 1,
            "b": {
                "c": 2,
                "d": 3
            }
        });

        config.merge_value(json!({
            "b": {
                "c": 4,
                "e": 5
            },
            "f": 6
        }));

        assert_eq!(config.get("a"), Some(&json!(1)));
        assert_eq!(config.get("b.c"), Some(&json!(4)));
        assert_eq!(config.get("b.d"), Some(&json!(3)));
        assert_eq!(config.get("b.e"), Some(&json!(5)));
        assert_eq!(config.get("f"), Some(&json!(6)));
    }

    #[test]
    fn test_toml_config_file_is_loaded_case_insensitive() {
        let dir = tempfile::tempdir().expect("tempdir");
        let content = r#"
default_shell = "bash"
warn_on_lib_conflict = true
build_thread_count = 8
timeout_seconds = 1.5
packages_path = ["/pkgs/a", "/pkgs/b"]
updated_at = 2026-01-02T03:04:05Z
release_date = 2026-01-02

[plugins.release_vcs]
tag_name = "v{version}"
verify_clean = false
"#;

        for filename in ["rezconfig.toml", "rezconfig.TOML"] {
            let path = dir.path().join(filename);
            std::fs::write(&path, content).expect("write TOML config");

            let mut config = Config::new();
            config
                .merge_file(&path, ConfigSource::Project)
                .expect("TOML config must load");

            assert_eq!(
                config.get_string("default_shell"),
                Some("bash".to_string()),
                "{filename}"
            );
            assert_eq!(
                config.get_bool("warn_on_lib_conflict"),
                Some(true),
                "{filename}"
            );
            assert_eq!(config.get_i64("build_thread_count"), Some(8), "{filename}");
            assert_eq!(config.get_f64("timeout_seconds"), Some(1.5), "{filename}");
            assert_eq!(
                config.get("packages_path"),
                Some(&json!(["/pkgs/a", "/pkgs/b"])),
                "{filename}"
            );
            assert_eq!(
                config.get_string("updated_at"),
                Some("2026-01-02T03:04:05Z".to_string()),
                "{filename}"
            );
            assert_eq!(
                config.get_string("release_date"),
                Some("2026-01-02".to_string()),
                "{filename}"
            );
            assert_eq!(
                config.get_string("plugins.release_vcs.tag_name"),
                Some("v{version}".to_string()),
                "{filename}"
            );
            assert_eq!(
                config.get_bool("plugins.release_vcs.verify_clean"),
                Some(false),
                "{filename}"
            );
        }
    }

    #[test]
    fn test_invalid_toml_preserves_toml_parse_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("rezconfig.toml");
        std::fs::write(&path, "packages_path = [\"unclosed\"\n").expect("write invalid TOML");

        let mut config = Config::new();
        let err = config
            .merge_file(&path, ConfigSource::Project)
            .expect_err("invalid TOML must fail");

        match &err {
            ConfigError::ParseError { file, error } => {
                assert_eq!(file, &path.display().to_string());
                assert!(
                    error.contains("TOML parse error"),
                    "expected raw TOML parse error, got: {error}"
                );
                assert!(
                    !error.to_ascii_lowercase().contains("json5"),
                    "error must not mention JSON5, got: {error}"
                );
            }
            other => panic!("expected ParseError, got: {other:?}"),
        }
    }

    #[test]
    fn test_toml_non_finite_float_returns_parse_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        for raw in ["timeout = nan\n", "timeout = inf\n", "timeout = -inf\n"] {
            let path = dir.path().join("rezconfig.toml");
            std::fs::write(&path, raw).expect("write TOML");

            let mut config = Config::new();
            let err = config
                .merge_file(&path, ConfigSource::Project)
                .expect_err("non-finite float must fail conversion to JSON");

            match &err {
                ConfigError::ParseError { error, .. } => {
                    assert!(
                        error.contains("non-finite float"),
                        "unexpected error for {raw:?}: {error}"
                    );
                    assert!(
                        !error.to_ascii_lowercase().contains("json5"),
                        "error must not mention JSON5, got: {error}"
                    );
                }
                other => panic!("expected ParseError for {raw:?}, got: {other:?}"),
            }
        }
    }

    #[test]
    fn test_python_config_file_is_loaded() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("rezconfig.py");
        std::fs::write(
            &path,
            "build_directory = '_build'\nplugins = {'release_vcs': {'tag_name': 'v'}}\n",
        )
        .expect("write config");

        let mut config = Config::new();
        config
            .merge_file(&path, ConfigSource::Project)
            .expect("Python config must load");

        assert_eq!(
            config.get_string("build_directory"),
            Some("_build".to_string())
        );
        assert_eq!(
            config.get_string("plugins.release_vcs.tag_name"),
            Some("v".to_string())
        );
    }

    #[test]
    fn test_env_override_uses_flat_snake_case_key() {
        let _guard = env_lock();
        // Regression: underscores were rewritten to dots, so REZ_PACKAGES_PATH
        // landed at packages.path and no reader ever saw it.
        let mut config = Config::new();
        config.data = json!({});
        // SAFETY: single-threaded test, value restored immediately after.
        unsafe { env::set_var("REZ_PACKAGES_PATH", "/env/pkgs") };
        let result = config.apply_env_overrides();
        unsafe { env::remove_var("REZ_PACKAGES_PATH") };

        assert!(result.is_ok());
        assert_eq!(config.get_string("packages_path"), Some("/env/pkgs".into()));
        // The old dotted form must not be produced.
        assert!(config.get("packages").is_none());
    }

    #[test]
    fn test_env_plain_override_wins_over_json_form() {
        let config = load_with_env_override("implicit_packages", Some("plain"), r#"["a", "b"]"#)
            .expect("plain override must load");
        assert_eq!(
            config.get_string("implicit_packages"),
            Some("plain".to_string())
        );
    }

    #[test]
    fn test_env_plain_override_preserves_empty_false_and_zero() {
        for (key, plain, json_value, expected) in [
            ("default_shell", "", r#""json""#, json!("")),
            ("use_rust_solver", "false", "true", json!(false)),
            ("thread_count", "0", "4", json!(0)),
            ("packages_path", "[]", r#"["/json"]"#, json!([])),
        ] {
            let config = load_with_env_override(key, Some(plain), json_value)
                .expect("present plain override must load");
            assert_eq!(config.get(key), Some(&expected), "{key}");
        }
    }

    #[test]
    fn test_env_masked_invalid_json_is_not_parsed() {
        for plain in ["plain", ""] {
            let config = load_with_env_override("default_shell", Some(plain), "not-json")
                .expect("masked JSON must not be parsed");
            assert_eq!(config.get_string("default_shell"), Some(plain.to_string()));
        }
    }

    #[test]
    fn test_env_json_override_is_used_when_plain_is_absent() {
        for (key, json_value, expected) in [
            ("default_shell", r#""json""#, json!("json")),
            ("use_rust_solver", "false", json!(false)),
            ("thread_count", "0", json!(0)),
            ("packages_path", r#"["/json"]"#, json!(["/json"])),
        ] {
            let config = load_with_env_override(key, None, json_value)
                .expect("JSON-only override must load");
            assert_eq!(config.get(key), Some(&expected), "{key}");
        }
    }

    #[test]
    fn test_env_plain_plugin_override_keeps_nested_path() {
        let config = load_with_env_override("plugins.shell.default", Some("plain"), "not-json")
            .expect("plain plugin override must mask JSON");
        assert_eq!(
            config.get_string("plugins.shell.default"),
            Some("plain".to_string())
        );
        assert!(config.data.get("plugins.shell.default").is_none());
    }

    #[test]
    fn test_env_json_override_invalid_json_errors() {
        let error = load_with_env_override("packages_path", None, "[not json")
            .expect_err("unmasked invalid JSON must not be silently ignored");
        assert!(error.to_string().contains("REZ_PACKAGES_PATH_JSON"));
    }

    #[test]
    fn test_config_contains_key() {
        let mut config = Config::new();
        config.data = json!({
            "packages": {
                "path": "/packages"
            }
        });

        assert!(config.contains_key("packages.path"));
        assert!(!config.contains_key("nonexistent"));
    }
}
