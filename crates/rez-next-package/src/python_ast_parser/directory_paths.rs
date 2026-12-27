//! Static path expressions used by Rez's Python bind module.
//! Never enumerate directories while indexing a package.

use std::path::PathBuf;

use rustpython_ast::{Expr, ExprCall, Stmt, StmtFor};

use super::PythonAstParser;
use crate::deferred_commands::DirectoryAppend;

fn is_os_attribute(expr: &Expr, attribute: &str) -> bool {
    matches!(expr, Expr::Attribute(attr)
        if attr.attr.as_str() == attribute
        && matches!(&*attr.value, Expr::Name(owner) if owner.id.as_str() == "os"))
}

fn join_arguments(call: &ExprCall) -> Option<&[Expr]> {
    let Expr::Attribute(method) = &*call.func else {
        return None;
    };
    (method.attr.as_str() == "join"
        && is_os_attribute(&method.value, "path")
        && call.keywords.is_empty()
        && !call.args.is_empty())
    .then_some(&call.args)
}

impl PythonAstParser {
    pub(super) fn joined_path(&self, call: &ExprCall) -> Option<String> {
        let mut path = PathBuf::new();
        for arg in join_arguments(call)? {
            path.push(self.extract_string_value(arg).ok()?);
        }
        path.into_os_string().into_string().ok()
    }

    /// Recognize a single append of each entry joined to the directory being
    /// listed, with an optional local assignment between the join and append.
    pub(super) fn directory_append(&self, statement: &StmtFor) -> Option<DirectoryAppend> {
        let Expr::Name(item) = &*statement.target else {
            return None;
        };
        let Expr::Call(iter) = &*statement.iter else {
            return None;
        };
        let [source] = iter.args.as_slice() else {
            return None;
        };
        if !statement.orelse.is_empty()
            || !iter.keywords.is_empty()
            || !is_os_attribute(&iter.func, "listdir")
        {
            return None;
        }
        let directory = self.extract_string_value(source).ok()?;
        let (assignment, append) = match statement.body.as_slice() {
            [Stmt::Expr(append)] => (None, append),
            [Stmt::Assign(assignment), Stmt::Expr(append)] => (Some(assignment), append),
            _ => return None,
        };
        let Expr::Call(call) = &*append.value else {
            return None;
        };
        let Expr::Attribute(method) = &*call.func else {
            return None;
        };
        let Expr::Attribute(variable) = &*method.value else {
            return None;
        };
        let [value] = call.args.as_slice() else {
            return None;
        };
        if method.attr.as_str() != "append"
            || !call.keywords.is_empty()
            || !matches!(&*variable.value, Expr::Name(owner) if owner.id.as_str() == "env")
        {
            return None;
        }
        let expression = if let Some(assignment) = assignment {
            let [Expr::Name(local)] = assignment.targets.as_slice() else {
                return None;
            };
            if !matches!(value, Expr::Name(name) if name.id == local.id) {
                return None;
            }
            &*assignment.value
        } else {
            value
        };
        let Expr::Call(join) = expression else {
            return None;
        };
        let [base, Expr::Name(child)] = join_arguments(join)? else {
            return None;
        };
        if child.id != item.id || self.extract_string_value(base).ok()? != directory {
            return None;
        }
        DirectoryAppend::new(variable.attr.as_str(), &directory)
    }
}
