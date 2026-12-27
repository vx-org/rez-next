use super::{PackageData, PythonAstParser};
use crate::Package;
use rez_next_common::RezCoreError;
use rez_next_version::Version;
use rustpython_ast::{Stmt, Suite};
use rustpython_parser::Parse;

/// Read-only fields suitable for discovery. This type cannot be passed to
/// the solver or used as an executable package definition.
#[derive(Debug, Clone)]
pub struct PackageHeader {
    pub name: String,
    pub version: Option<Version>,
    pub description: Option<String>,
    /// Static requirements, or `None` when a Python function computes them.
    pub requires: Option<Vec<String>>,
    pub optional_requires: Vec<String>,
    pub provides: Vec<String>,
}

impl From<&Package> for PackageHeader {
    fn from(package: &Package) -> Self {
        Self {
            name: package.name.clone(),
            version: package.version.clone(),
            description: package.description.clone(),
            requires: Some(package.requires.clone()),
            optional_requires: package.optional_requires.clone(),
            provides: package.provides.clone(),
        }
    }
}

impl PackageHeader {
    /// Read declarations without interpreting activation hooks. Empty and
    /// comment-only files are placeholders. Invalid Python still fails.
    pub fn from_python(source: &str) -> Result<Option<Self>, RezCoreError> {
        let ast = Suite::parse(source, "package.py")
            .map_err(|error| RezCoreError::PackageParse(format!("Python syntax error: {error}")))?;
        if ast.is_empty() {
            return Ok(None);
        }
        let mut parser = PythonAstParser::new();
        let mut data = PackageData::new();
        let mut dynamic_requires = false;
        for statement in &ast {
            if let Stmt::FunctionDef(function) = statement {
                if function.name.as_str() == "requires" {
                    dynamic_requires = parser
                        .process_late_requires_function(function, &mut data)
                        .is_err();
                }
                continue;
            }
            parser.process_statement(statement, &mut data)?;
        }
        let package = PythonAstParser::build_package(data)?;
        let mut header = Self::from(&package);
        if dynamic_requires {
            header.requires = None;
        }
        Ok(Some(header))
    }
}
