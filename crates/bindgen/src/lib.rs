//! The bindings generator (ADR-0049): interface files in, glue out.
//!
//! The stages are apart: [`lexer`] makes tokens, [`parser`] declarations
//! ([`syntax`]), [`check`] the [`model`] that a backend such as [`apple`]
//! reads. Every stage reports problems as [`Diagnostic`]s that name file, line
//! and column, and goes on to find the next ones.

pub mod apple;
pub mod check;
pub mod codec;
pub mod diagnostic;
pub mod lexer;
pub mod model;
pub mod naming;
pub mod parser;
pub mod syntax;
pub mod web;

use std::path::Path;
use std::process::exit;
use std::{fmt, fs};

pub use diagnostic::Diagnostic;
pub use model::Interface;

/// The extension of interface files.
const EXTENSION: &str = "bind";

/// Reads, parses and checks every interface file in `dirs`, in the order of the directories and
/// of the names in each. A declaration may use one from another file or directory.
pub fn load(dirs: &[&Path]) -> Result<Interface, Vec<Diagnostic>> {
    let unreadable = |path: &dyn fmt::Display, error: std::io::Error| {
        vec![Diagnostic::new(
            &path.to_string(),
            Default::default(),
            error.to_string(),
        )]
    };
    let mut files = Vec::new();
    let mut errors = Vec::new();
    for dir in dirs {
        let mut paths: Vec<_> = fs::read_dir(dir)
            .map_err(|e| unreadable(&dir.display(), e))?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
            .collect();
        paths.sort();
        for path in paths {
            let name = path.display().to_string();
            let source = fs::read_to_string(&path).map_err(|e| unreadable(&name, e))?;
            let (items, found) = parser::parse(&name, &source);
            errors.extend(found);
            files.push(check::File { name, items });
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    check::check(&files)
}

/// [`load`], and where it fails, every problem on stderr and exit code 1: the
/// way both of the generator's callers, the builds of the crates and the
/// command, want to end.
pub fn load_or_exit(dirs: &[&Path]) -> Interface {
    load(dirs).unwrap_or_else(|errors| exit_with(errors))
}

/// Every problem on stderr and exit code 1.
pub fn exit_with(problems: impl IntoIterator<Item = impl fmt::Display>) -> ! {
    for problem in problems {
        eprintln!("error: {problem}");
    }
    exit(1)
}
