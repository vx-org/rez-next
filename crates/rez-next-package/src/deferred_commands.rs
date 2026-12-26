//! Internal encoding for package-command conditions that depend on a resolved context.

use rez_next_common::RezCoreError;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

const DEFERRED_PREFIX: &str = "__rez_next_deferred__\t";

const DIRECTORY_PREFIX: &str = "__rez_next_append_entries__\t";

const PYTHON_PREFIX: &str = "__rez_next_python_hook__\t";

/// Explicit host opt-in. Never infer permission from a package, a parent
/// environment passed to a solve, or the contents of a saved context.
pub const TRUSTED_PYTHON: &str = "REZ_NEXT_TRUSTED_PYTHON";

/// A reference to a function in the package definition. The command stream
/// contains no executable Python source, including after context serialization.
pub struct PythonHook<'a> {
    pub phase: &'a str,
    fingerprint: &'a str,
}

impl<'a> PythonHook<'a> {
    pub(crate) fn encode(phase: &str, source: &str) -> String {
        format!("{PYTHON_PREFIX}{phase}\t{}", Self::fingerprint(source))
    }

    fn fingerprint(source: &str) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(source.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// A change to the definition invalidates both the metadata and its hooks.
    pub fn matches(&self, source: &str) -> bool {
        self.fingerprint == Self::fingerprint(source)
    }

    pub fn decode(commands: &'a str) -> Result<Option<Self>, RezCoreError> {
        let Some(reference) = commands.strip_prefix(PYTHON_PREFIX) else {
            return Ok(None);
        };
        if let Some((phase @ ("pre_commands" | "commands" | "post_commands"), fingerprint)) =
            reference.split_once('\t')
            && fingerprint.len() == 64
            && fingerprint.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Ok(Some(Self { phase, fingerprint }));
        }
        Err(RezCoreError::PackageParse(
            "Invalid Python hook reference".into(),
        ))
    }
}

/// Full-package queries must not return a declaration as a native Rex program.
pub fn check_python_hooks(package: &crate::Package) -> Result<(), RezCoreError> {
    for commands in [
        &package.pre_commands,
        &package.commands,
        &package.post_commands,
    ]
    .into_iter()
    .flatten()
    {
        if let Some(hook) = PythonHook::decode(commands)?
            && std::env::var_os(TRUSTED_PYTHON).is_none_or(|path| path.is_empty())
        {
            return Err(RezCoreError::Repository(format!(
                "Unsupported Python {} in {}. For trusted repositories only, set {TRUSTED_PYTHON} to an absolute Python interpreter path",
                hook.phase,
                package.qualified_name()
            )));
        }
    }
    Ok(())
}

/// A path-list append that needs the selected variant's actual install root.
/// The encoded command contains data only. No Python code is evaluated.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct DirectoryAppend {
    variable: String,
    components: Vec<String>,
}

impl DirectoryAppend {
    pub(crate) fn new(variable: &str, template: &str) -> Option<Self> {
        let directory = Path::new(template);
        let relative = directory
            .strip_prefix("{this.root}")
            .or_else(|_| directory.strip_prefix("{root}"))
            .ok()?;
        let components = relative
            .components()
            .map(|component| {
                if let Component::Normal(name) = component {
                    name.to_str().map(str::to_owned)
                } else {
                    None
                }
            })
            .collect::<Option<_>>()?;
        Some(Self {
            variable: variable.to_owned(),
            components,
        })
    }

    pub(crate) fn encode(&self) -> Result<String, RezCoreError> {
        Ok(format!(
            "{DIRECTORY_PREFIX}{}",
            serde_json::to_string(self)?
        ))
    }

    /// Split at a complete deferred instruction, retaining ordinary Rex blocks.
    pub fn split_next(commands: &str) -> Result<Option<(&str, Self, &str)>, RezCoreError> {
        if !commands.contains(DIRECTORY_PREFIX) {
            return Ok(None);
        }
        let mut offset = 0;
        for line in commands.split_inclusive('\n') {
            if let Some(json) = line.strip_prefix(DIRECTORY_PREFIX) {
                let append: Self = serde_json::from_str(json)?;
                return Ok(Some((
                    &commands[..offset],
                    append,
                    &commands[offset + line.len()..],
                )));
            }
            offset += line.len();
        }
        Ok(None)
    }

    /// Expand against the selected installation. Directory names remain path
    /// data and are never interpolated into executable Rex source.
    pub fn entries(self, root: &Path) -> Result<(String, Vec<PathBuf>), RezCoreError> {
        if self.variable.is_empty()
            || !self
                .variable
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err(RezCoreError::PackageParse(
                "Invalid environment variable in directory append".into(),
            ));
        }
        let mut directory = root.to_path_buf();
        for part in self.components {
            if !matches!(
                Path::new(&part).components().collect::<Vec<_>>().as_slice(),
                [Component::Normal(_)]
            ) || part.contains(['/', '\\'])
            {
                return Err(RezCoreError::PackageParse(
                    "Invalid package directory component".into(),
                ));
            }
            directory.push(part);
        }
        let invalid = |error: std::io::Error| {
            RezCoreError::ExecutionError(format!(
                "Cannot list package directory {}: {error}",
                directory.display()
            ))
        };
        if !directory
            .canonicalize()
            .map_err(invalid)?
            .starts_with(root.canonicalize().map_err(invalid)?)
        {
            return Err(RezCoreError::ExecutionError(
                "Directory append must stay under the package root".into(),
            ));
        }
        let entries = std::fs::read_dir(&directory)
            .map_err(invalid)?
            .map(|entry| entry.map(|entry| entry.path()).map_err(invalid))
            .collect::<Result<_, _>>()?;
        Ok((self.variable, entries))
    }
}

pub fn defer_resolve_membership(
    commands: &str,
    package_name: &str,
    expected_present: bool,
) -> String {
    defer(commands, "resolve", expected_present, package_name)
}

pub fn defer_build_mode(commands: &str, expected: bool) -> String {
    defer(commands, "building", expected, "")
}

pub fn defer_unsupported_build_mode() -> String {
    defer(
        "dynamic package command block",
        "unsupported-building",
        true,
        "",
    )
}

pub fn defer_unsupported_build_or_ephemeral(ephemeral_name: &str) -> String {
    defer(
        "dynamic package command block",
        "unsupported-build-or-ephemeral",
        true,
        ephemeral_name,
    )
}

pub fn materialize_deferred_commands(
    commands: &str,
    resolved_package_names: &HashSet<String>,
    resolved_ephemeral_names: &HashSet<String>,
    building: bool,
) -> Result<String, RezCoreError> {
    commands
        .lines()
        .filter_map(|line| {
            materialize_line(
                line,
                resolved_package_names,
                resolved_ephemeral_names,
                building,
            )
            .transpose()
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|lines| lines.join("\n"))
}

fn defer(commands: &str, kind: &str, expected: bool, argument: &str) -> String {
    commands
        .lines()
        .map(|command| {
            format!(
                "{DEFERRED_PREFIX}{kind}\t{}\t{argument}\t{command}",
                u8::from(expected)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn materialize_line(
    line: &str,
    resolved_package_names: &HashSet<String>,
    resolved_ephemeral_names: &HashSet<String>,
    building: bool,
) -> Result<Option<String>, RezCoreError> {
    let Some(encoded) = line.strip_prefix(DEFERRED_PREFIX) else {
        return Ok(Some(line.to_string()));
    };
    let mut fields = encoded.splitn(4, '\t');
    let kind = fields.next();
    let expected = fields.next();
    let argument = fields.next();
    let command = fields.next();
    let (Some(kind), Some(expected), Some(argument), Some(command)) =
        (kind, expected, argument, command)
    else {
        return Err(RezCoreError::PackageParse(
            "Malformed deferred package command".to_string(),
        ));
    };
    let expected = match expected {
        "1" => true,
        "0" => false,
        _ => {
            return Err(RezCoreError::PackageParse(
                "Malformed deferred package command condition".to_string(),
            ));
        }
    };
    if kind == "unsupported-build-or-ephemeral" {
        if building || resolved_ephemeral_names.contains(argument) {
            return Err(RezCoreError::ExecutionError(format!(
                "Dynamic package command block is not supported for build or '.{argument}' contexts"
            )));
        }
        return Ok(None);
    }
    if kind == "unsupported-building" {
        if building {
            return Err(RezCoreError::ExecutionError(
                "Dynamic package command block is not supported in build contexts".to_string(),
            ));
        }
        return Ok(None);
    }
    let actual = match kind {
        "resolve" => resolved_package_names.contains(argument),
        "building" => building,
        _ => {
            return Err(RezCoreError::PackageParse(format!(
                "Unknown deferred package command condition: {kind}"
            )));
        }
    };
    if actual == expected {
        materialize_line(
            command,
            resolved_package_names,
            resolved_ephemeral_names,
            building,
        )
    } else {
        Ok(None)
    }
}
