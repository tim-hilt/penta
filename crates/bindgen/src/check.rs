//! Checker: declarations to the model. Finds unknown types, duplicates,
//! reserved words and what no backend generates yet, and reports all of them.

use std::collections::{HashMap, HashSet};

use crate::diagnostic::{Diagnostic, Pos};
use crate::model::{self, Interface, Scalar};
use crate::syntax::{self, Item, Name, TypeKind};

/// The declarations of one file.
pub struct File {
    pub name: String,
    pub items: Vec<Item>,
}

/// Words that cannot name a function, parameter, field or type: the format's
/// own keywords, and those of Rust, Swift and C that generated code would use
/// as they are.
const RESERVED: &[&str] = &[
    // The format.
    "fn",
    "record",
    "enum",
    "error",
    "object",
    "callback",
    "constructor",
    "get",
    "throws",
    "self",
    // Rust.
    "as",
    "async",
    "await",
    "box",
    "break",
    "const",
    "continue",
    "crate",
    "do",
    "dyn",
    "else",
    "extern",
    "false",
    "final",
    "for",
    "gen",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "macro",
    "match",
    "mod",
    "move",
    "mut",
    "override",
    "priv",
    "pub",
    "ref",
    "return",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "try",
    "type",
    "typeof",
    "unsafe",
    "unsized",
    "use",
    "virtual",
    "where",
    "while",
    "yield",
    "Self",
    // Swift.
    "Any",
    "Protocol",
    "Type",
    "actor",
    "associatedtype",
    "case",
    "catch",
    "class",
    "defer",
    "deinit",
    "default",
    "extension",
    "fallthrough",
    "fileprivate",
    "func",
    "guard",
    "import",
    "indirect",
    "init",
    "inout",
    "internal",
    "is",
    "nil",
    "open",
    "operator",
    "precedencegroup",
    "private",
    "protocol",
    "public",
    "repeat",
    "rethrows",
    "subscript",
    "switch",
    "throw",
    "typealias",
    "var",
    "where",
    "some",
    "any",
    // C.
    "auto",
    "char",
    "double",
    "float",
    "goto",
    "inline",
    "int",
    "long",
    "register",
    "restrict",
    "short",
    "signed",
    "sizeof",
    "typedef",
    "union",
    "unsigned",
    "void",
    "volatile",
];

/// The checked interface of all `files`, or every problem in them.
pub fn check(files: &[File]) -> Result<Interface, Vec<Diagnostic>> {
    let mut checker = Checker::default();
    for file in files {
        for item in &file.items {
            checker.declare(file, item);
        }
    }
    for file in files {
        for item in &file.items {
            checker.item(file, item);
        }
    }
    if checker.errors.is_empty() {
        Ok(checker.interface)
    } else {
        Err(checker.errors)
    }
}

#[derive(Default)]
struct Checker {
    errors: Vec<Diagnostic>,
    interface: Interface,
    /// Where each type, and each function, is declared first.
    types: HashMap<String, String>,
    functions: HashMap<String, String>,
    records: HashSet<String>,
}

impl Checker {
    fn error(&mut self, file: &File, pos: Pos, message: impl Into<String>) {
        self.errors.push(Diagnostic::new(&file.name, pos, message));
    }

    /// Enters the name of `item`, so that later references find it wherever it is declared.
    fn declare(&mut self, file: &File, item: &Item) {
        let name = item.name();
        if matches!(item, Item::Record(_)) {
            self.records.insert(name.text.clone());
        }
        let known = match item {
            Item::Function(_) => &mut self.functions,
            _ => &mut self.types,
        };
        let here = format!("{}:{}:{}", file.name, name.pos.line, name.pos.column);
        if let Some(first) = known.get(&name.text) {
            let message = format!("`{}` is already declared at {first}", name.text);
            self.error(file, name.pos, message);
        } else {
            known.insert(name.text.clone(), here);
        }
    }

    fn item(&mut self, file: &File, item: &Item) {
        match item {
            Item::Function(function) => self.function(file, function),
            Item::Record(record) => self.record(file, record),
            _ => {
                let name = item.name();
                let message = format!(
                    "`{}`: {} declarations are not generated yet",
                    name.text,
                    item.keyword()
                );
                self.error(file, name.pos, message);
            }
        }
    }

    fn record(&mut self, file: &File, record: &syntax::Record) {
        self.type_name(file, &record.name);
        let fields = self.fields(file, &record.fields, false);
        self.interface.records.push(model::Record {
            docs: record.docs.clone(),
            name: record.name.text.clone(),
            rust: record.rust.text.clone(),
            fields,
        });
    }

    fn function(&mut self, file: &File, function: &syntax::Function) {
        let signature = &function.signature;
        self.lower_name(file, &signature.name);
        let params = self.fields(file, &signature.params, true);
        let returns = signature
            .returns
            .as_ref()
            .and_then(|ty| self.ty(file, ty, true));
        if let Some(error) = &signature.throws {
            let message = "functions that throw are not generated yet";
            self.error(file, error.pos, message);
        }
        self.interface.functions.push(model::Function {
            docs: function.docs.clone(),
            name: signature.name.text.clone(),
            rust: function.rust.text.clone(),
            params,
            returns,
        });
    }

    fn fields(
        &mut self,
        file: &File,
        fields: &[syntax::Field],
        records_allowed: bool,
    ) -> Vec<model::Field> {
        let mut seen: Vec<&str> = Vec::new();
        let mut checked = Vec::new();
        for field in fields {
            self.lower_name(file, &field.name);
            if seen.contains(&field.name.text.as_str()) {
                let message = format!("`{}` is declared twice", field.name.text);
                self.error(file, field.name.pos, message);
            }
            seen.push(&field.name.text);
            if let Some(ty) = self.ty(file, &field.ty, records_allowed) {
                checked.push(model::Field {
                    docs: field.docs.clone(),
                    name: field.name.text.clone(),
                    ty,
                });
            }
        }
        checked
    }

    /// The type, or `None` after reporting why it cannot be used here. Records
    /// are not generated inside records yet.
    fn ty(&mut self, file: &File, ty: &syntax::Type, records_allowed: bool) -> Option<model::Type> {
        let TypeKind::Named(name) = &ty.kind else {
            let message = "optional and list types are not generated yet";
            self.error(file, ty.pos, message);
            return None;
        };
        if let Some(scalar) = Scalar::named(name) {
            return Some(model::Type::Scalar(scalar));
        }
        if name == "string" || name == "bytes" {
            self.error(file, ty.pos, format!("type `{name}` is not generated yet"));
            return None;
        }
        if !self.types.contains_key(name) {
            self.error(file, ty.pos, format!("unknown type `{name}`"));
            return None;
        }
        if !records_allowed || !self.records.contains(name) {
            let message = format!("type `{name}` is not generated here yet");
            self.error(file, ty.pos, message);
            return None;
        }
        Some(model::Type::Record(name.clone()))
    }

    /// A name of a function, parameter or field: lower snake case, and not reserved.
    fn lower_name(&mut self, file: &File, name: &Name) {
        let mut chars = name.text.chars();
        let valid = chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && name
                .text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && !name.text.contains("__")
            && !name.text.ends_with('_');
        if !valid {
            let message = format!("`{}` must be lower snake case, like `some_name`", name.text);
            self.error(file, name.pos, message);
        }
        self.not_reserved(file, name);
    }

    /// A name of a type: upper camel case, and not reserved.
    fn type_name(&mut self, file: &File, name: &Name) {
        let valid = name
            .text
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_uppercase())
            && name.text.chars().all(|c| c.is_ascii_alphanumeric());
        if !valid {
            let message = format!("`{}` must be upper camel case, like `SomeName`", name.text);
            self.error(file, name.pos, message);
        }
        self.not_reserved(file, name);
    }

    fn not_reserved(&mut self, file: &File, name: &Name) {
        if RESERVED.contains(&name.text.as_str()) {
            let message = format!("`{}` is a reserved word", name.text);
            self.error(file, name.pos, message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn checked(sources: &[(&str, &str)]) -> Result<Interface, Vec<String>> {
        let files: Vec<File> = sources
            .iter()
            .map(|(name, source)| {
                let (items, errors) = parse(name, source);
                assert!(errors.is_empty(), "{errors:?}");
                File {
                    name: name.to_string(),
                    items,
                }
            })
            .collect();
        check(&files).map_err(|e| e.iter().map(|e| e.to_string()).collect())
    }

    fn problems(source: &str) -> Vec<String> {
        checked(&[("t.bind", source)]).expect_err("expected problems")
    }

    const SHADES: &str = "record Shades = c::Shades { a: u32, b: bool }
                          fn shades(a: u32, dark: bool) -> Shades = c::shades";

    #[test]
    fn scalars_and_records_of_them_are_resolved() {
        let interface = checked(&[("t.bind", SHADES)]).unwrap();
        assert_eq!(interface.records[0].fields.len(), 2);
        assert_eq!(
            interface.functions[0].returns,
            Some(model::Type::Record("Shades".into()))
        );
    }

    #[test]
    fn a_type_may_be_used_before_it_is_declared_and_in_another_file() {
        let interface = checked(&[
            ("a.bind", "fn f(s: Shades) = c::f"),
            ("b.bind", "record Shades = c::Shades { a: u8 }"),
        ])
        .unwrap();
        assert_eq!(interface.functions[0].params.len(), 1);
    }

    #[test]
    fn unknown_types_are_errors() {
        assert_eq!(
            problems("fn f(a: Nope) = c::f"),
            ["t.bind:1:9: unknown type `Nope`"]
        );
    }

    #[test]
    fn duplicates_are_errors_and_name_the_first() {
        let found = problems(&format!(
            "{SHADES}\nfn shades() = c::s\nrecord Shades = c::S {{ }}"
        ));
        assert_eq!(
            found,
            [
                "t.bind:3:4: `shades` is already declared at t.bind:2:30",
                "t.bind:4:8: `Shades` is already declared at t.bind:1:8",
            ]
        );
    }

    #[test]
    fn a_field_declared_twice_is_an_error() {
        assert_eq!(
            problems("record R = c::R { a: u8, a: u8 }"),
            ["t.bind:1:26: `a` is declared twice"]
        );
    }

    #[test]
    fn reserved_words_are_errors() {
        assert_eq!(
            problems("fn f(class: u8, type: u8) = c::f"),
            [
                "t.bind:1:6: `class` is a reserved word",
                "t.bind:1:17: `type` is a reserved word"
            ]
        );
    }

    #[test]
    fn names_have_a_case() {
        assert_eq!(problems("fn Run() = c::run").len(), 1);
        assert_eq!(problems("record shades = c::S { }").len(), 1);
    }

    #[test]
    fn what_is_not_generated_yet_is_refused_with_a_message() {
        let found = problems(
            "enum E = c::E { A }
             fn f(s: string, l: [u8], o: u8?, e: E) throws E = c::f",
        );
        assert_eq!(
            found,
            [
                "t.bind:1:6: `E`: enum declarations are not generated yet",
                "t.bind:2:22: type `string` is not generated yet",
                "t.bind:2:33: optional and list types are not generated yet",
                "t.bind:2:42: optional and list types are not generated yet",
                "t.bind:2:50: type `E` is not generated here yet",
                "t.bind:2:60: functions that throw are not generated yet",
            ]
        );
    }

    #[test]
    fn every_problem_of_every_file_is_reported() {
        let found = checked(&[
            ("a.bind", "fn f(x: Nope) = c::f"),
            ("b.bind", "fn g(x: Nada) = c::g"),
        ])
        .expect_err("problems");
        assert_eq!(found.len(), 2);
    }
}
