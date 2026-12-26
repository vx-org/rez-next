//! Requirement string parser.

use regex::Regex;
use rez_next_version::Version;
use std::sync::LazyLock;

use super::types::{EnvCondition, PlatformCondition, Requirement, VersionConstraint};

/// Advanced requirement parser
pub struct RequirementParser {
    patterns: &'static RequirementPatterns,
}

/// Compiled regex patterns for requirement parsing
struct RequirementPatterns {
    basic_version: Regex,
    namespace: Regex,
    wildcard: Regex,
    single_constraint: Regex,
}

impl RequirementParser {
    /// Create a new requirement parser
    pub fn new() -> Self {
        // Every FromStr call constructs a parser. Compile immutable patterns
        // once for the process, including for compound version constraints.
        static PATTERNS: LazyLock<RequirementPatterns> = LazyLock::new(RequirementPatterns::new);
        Self {
            patterns: &PATTERNS,
        }
    }

    /// Parse a requirement string
    pub fn parse(&self, s: &str) -> Result<Requirement, String> {
        let s = s.trim();

        let (s, conflict) = if let Some(stripped) = s.strip_prefix('!') {
            (stripped, true)
        } else {
            (s, false)
        };

        let (s, weak) = if !conflict && let Some(stripped) = s.strip_prefix('~') {
            (stripped, true)
        } else {
            (s, false)
        };

        let (s, namespace) = if let Some(captures) = self.patterns.namespace.captures(s) {
            let namespace = captures.get(1).unwrap().as_str().to_string();
            let rest = captures.get(2).unwrap().as_str();
            (rest, Some(namespace))
        } else {
            (s, None)
        };

        let (remaining_str, platform_conditions, env_conditions) = self.parse_conditions(s)?;
        let (name, version_constraint) = self.parse_name_and_version(&remaining_str)?;

        Ok(Requirement {
            name,
            version_constraint,
            weak,
            conflict,
            platform_conditions,
            env_conditions,
            conditional_expression: None,
            namespace,
        })
    }

    /// Parse platform and environment conditions from brackets
    fn parse_conditions(
        &self,
        s: &str,
    ) -> Result<(String, Vec<PlatformCondition>, Vec<EnvCondition>), String> {
        let mut platform_conditions = Vec::new();
        let mut env_conditions = Vec::new();
        let mut remaining = s.to_string();

        while let Some(start) = remaining.find('[') {
            if let Some(end) = remaining[start..].find(']') {
                let condition_str = &remaining[start + 1..start + end];
                let before = &remaining[..start];
                let after = &remaining[start + end + 1..];

                if condition_str.starts_with("platform") {
                    platform_conditions.push(self.parse_platform_condition(condition_str)?);
                } else if condition_str.starts_with("env.") {
                    env_conditions.push(self.parse_env_condition(condition_str)?);
                } else {
                    return Err(format!("Unknown condition type: {}", condition_str));
                }

                remaining = format!("{}{}", before, after);
            } else {
                return Err("Unclosed bracket in requirement".to_string());
            }
        }

        Ok((remaining, platform_conditions, env_conditions))
    }

    /// Parse platform condition
    fn parse_platform_condition(&self, condition: &str) -> Result<PlatformCondition, String> {
        let negate = condition.contains("!=");

        if let Some(platform_start) = condition.find('\'')
            && let Some(platform_end) = condition[platform_start + 1..].find('\'')
        {
            let platform =
                condition[platform_start + 1..platform_start + 1 + platform_end].to_string();

            let arch = if condition.contains("arch") {
                if let Some(arch_start) = condition.rfind('\'') {
                    if arch_start > platform_start + 1 + platform_end {
                        condition[arch_start + 1..].find('\'').map(|arch_end| {
                            condition[arch_start + 1..arch_start + 1 + arch_end].to_string()
                        })
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            return Ok(PlatformCondition {
                platform,
                arch,
                negate,
            });
        }

        Err(format!("Invalid platform condition: {}", condition))
    }

    /// Parse environment condition
    fn parse_env_condition(&self, condition: &str) -> Result<EnvCondition, String> {
        let negate = condition.contains("!=");

        if let Some(var_start) = condition.find("env.") {
            let var_part = &condition[var_start + 4..];

            if let Some(op_pos) = var_part.find("==").or_else(|| var_part.find("!=")) {
                let var_name = var_part[..op_pos].to_string();
                let value_part = &var_part[op_pos + 2..];

                let expected_value = if value_part.trim() == "None" {
                    None
                } else if let Some(quote_start) = value_part.find('\'') {
                    if let Some(quote_end) = value_part[quote_start + 1..].find('\'') {
                        Some(value_part[quote_start + 1..quote_start + 1 + quote_end].to_string())
                    } else {
                        return Err("Unclosed quote in environment condition".to_string());
                    }
                } else {
                    Some(value_part.trim().to_string())
                };

                return Ok(EnvCondition {
                    var_name,
                    expected_value,
                    negate,
                });
            } else {
                return Ok(EnvCondition {
                    var_name: var_part.to_string(),
                    expected_value: None,
                    negate,
                });
            }
        }

        Err(format!("Invalid environment condition: {}", condition))
    }

    /// Parse package name and version constraint
    fn parse_name_and_version(
        &self,
        s: &str,
    ) -> Result<(String, Option<VersionConstraint>), String> {
        if let Some((name, spec)) = s.split_once('-')
            && spec.contains('|')
        {
            let alternatives = spec
                .split('|')
                .map(|part| {
                    if part.starts_with(['<', '>', '=']) {
                        return self.parse_single_constraint(part);
                    }
                    if part.is_empty() {
                        return Err("Empty alternative in package request".to_owned());
                    }
                    Self::parse_rez_version_spec(part)
                        .ok_or_else(|| format!("Invalid version alternative: {part}"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            return Ok((
                name.to_owned(),
                Some(VersionConstraint::Alternative(alternatives)),
            ));
        }
        if let Some(captures) = self.patterns.wildcard.captures(s) {
            let name = captures.get(1).unwrap().as_str().to_string();
            let pattern = captures.get(2).unwrap().as_str().to_string();
            return Ok((name, Some(VersionConstraint::Wildcard(pattern))));
        }

        if s.contains(',')
            && let Some(captures) = self.patterns.basic_version.captures(s)
        {
            let name = captures.get(1).unwrap().as_str().to_string();
            let constraints_str = &s[name.len()..];
            let constraint = self.parse_version_constraints(constraints_str)?;
            return Ok((name, Some(constraint)));
        }

        if let Some(captures) = self.patterns.basic_version.captures(s) {
            let name = captures.get(1).unwrap().as_str().to_string();
            let op = captures.get(2).unwrap().as_str();
            let version_str = captures.get(3).unwrap().as_str();
            let constraint = Self::parse_comparison(op, version_str)?;
            return Ok((name, Some(constraint)));
        }

        // Handle "package-1.0+" syntax
        if let Some(without_plus) = s.strip_suffix('+')
            && let Some(dash_pos) = without_plus.rfind('-')
        {
            let name = without_plus[..dash_pos].to_string();
            let version_str = &without_plus[dash_pos + 1..];
            if Version::parse(version_str).is_ok() {
                let version = Version::parse(version_str)
                    .map_err(|e| format!("Invalid version {}: {}", version_str, e))?;
                return Ok((name, Some(VersionConstraint::GreaterThanOrEqual(version))));
            }
        }

        // Handle rez combined format: "package-ver+<max", "package-ver+", "package-ver"
        {
            if let Some(pos) = s.find('-') {
                let name = s[..pos].to_string();
                let ver_spec = &s[pos + 1..];

                if let Some(constraint) = Self::parse_rez_version_spec(ver_spec) {
                    return Ok((name, Some(constraint)));
                }
            }
        }

        Ok((s.to_string(), None))
    }

    /// Parse complex version constraints (e.g., ">=1.0,<2.0")
    fn parse_version_constraints(
        &self,
        constraints_str: &str,
    ) -> Result<VersionConstraint, String> {
        let parts: Vec<&str> = constraints_str.split(',').collect();
        if parts.len() == 1 {
            return self.parse_single_constraint(parts[0]);
        }

        let mut constraints = Vec::new();
        for part in parts {
            constraints.push(self.parse_single_constraint(part.trim())?);
        }

        Ok(VersionConstraint::Multiple(constraints))
    }

    /// Parse rez-native version spec attached after the '-' separator.
    fn parse_rez_version_spec(spec: &str) -> Option<VersionConstraint> {
        if let Some(dot_pos) = spec.find("..") {
            let min_str = &spec[..dot_pos];
            let max_str = &spec[dot_pos + 2..];
            if !min_str.is_empty()
                && !max_str.is_empty()
                && let (Ok(min), Ok(max)) = (Version::parse(min_str), Version::parse(max_str))
            {
                return Some(VersionConstraint::Multiple(vec![
                    VersionConstraint::GreaterThanOrEqual(min),
                    VersionConstraint::LessThanOrEqual(max),
                ]));
            }
            return None;
        }

        let (base_spec, upper_spec) = if let Some(lt_pos) = spec.find('<') {
            let base = spec[..lt_pos].trim_end_matches('+');
            let upper = &spec[lt_pos..];
            (base, Some(upper))
        } else {
            (spec.trim_end_matches('+'), None)
        };

        let min_ver = Version::parse(base_spec).ok()?;

        if let Some(upper) = upper_spec {
            let (op, ver_str) = if let Some(s) = upper.strip_prefix("<=") {
                ("<=", s.trim())
            } else {
                ("<", upper[1..].trim())
            };
            let max_constraint = Self::parse_comparison(op, ver_str).ok()?;
            Some(VersionConstraint::Multiple(vec![
                VersionConstraint::GreaterThanOrEqual(min_ver),
                max_constraint,
            ]))
        } else if spec.ends_with('+') {
            Some(VersionConstraint::GreaterThanOrEqual(min_ver))
        } else {
            Some(VersionConstraint::Prefix(min_ver))
        }
    }

    fn parse_comparison(op: &str, text: &str) -> Result<VersionConstraint, String> {
        // Rez's next(prefix) uses a trailing underscore. The solver already
        // compares at the constraint's token depth, so <3.9_ is <=3.9 at
        // that depth. Keep ordinary package version validation unchanged.
        let (op, text) = match (op, text.strip_suffix('_')) {
            ("<", Some(prefix)) if !prefix.is_empty() => ("<=", prefix),
            _ => (op, text),
        };
        let version =
            Version::parse(text).map_err(|error| format!("Invalid version {text}: {error}"))?;
        match op {
            "==" => Ok(VersionConstraint::Exact(version)),
            ">" => Ok(VersionConstraint::GreaterThan(version)),
            ">=" => Ok(VersionConstraint::GreaterThanOrEqual(version)),
            "<" => Ok(VersionConstraint::LessThan(version)),
            "<=" => Ok(VersionConstraint::LessThanOrEqual(version)),
            "~=" => Ok(VersionConstraint::Compatible(version)),
            _ => Err(format!("Unknown version operator: {op}")),
        }
    }

    /// Parse a single version constraint
    fn parse_single_constraint(&self, constraint_str: &str) -> Result<VersionConstraint, String> {
        let constraint_str = constraint_str.trim();
        if let Some(captures) = self.patterns.single_constraint.captures(constraint_str) {
            let op = captures.get(1).unwrap().as_str();
            let version_str = captures.get(2).unwrap().as_str();
            Self::parse_comparison(op, version_str)
        } else {
            Err(format!("Invalid version constraint: {}", constraint_str))
        }
    }
}

impl RequirementPatterns {
    fn new() -> Self {
        Self {
            basic_version: Regex::new(r"^([a-zA-Z0-9_\-\.]+)(==|>=|<=|>|<|~=)(.+)$").unwrap(),
            namespace: Regex::new(r"^([a-zA-Z0-9_\-\.]+)::([a-zA-Z0-9_\-\.]+.*)$").unwrap(),
            wildcard: Regex::new(r"^([a-zA-Z0-9_\-\.]+)==(.+\*.*)$").unwrap(),
            single_constraint: Regex::new(r"^(==|>=|<=|>|<|~=)(.+)$").unwrap(),
        }
    }
}

impl Default for RequirementParser {
    fn default() -> Self {
        Self::new()
    }
}
