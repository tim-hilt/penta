//! Checker: declarations to the model. Finds unknown types, duplicates,
//! reserved words and what no backend generates yet, and reports all of them.

use std::collections::HashMap;

use crate::diagnostic::{Diagnostic, Pos};
use crate::model::{self, Interface, Scalar};
use crate::syntax::{self, Item, Name, TypeKind};

/// The declarations of one file.
pub struct File {
    pub name: String,
    pub items: Vec<Item>,
}

/// Words that only the format reserves, where a declaration starts: a field or parameter may be
/// called so, as `error` of a Filter is.
const FORMAT_ONLY: &[&str] = &[
    "record",
    "error",
    "object",
    "callback",
    "constructor",
    "get",
    "throws",
];

/// Words that the format reserves, and `self`.
const FORMAT: &[&str] = &[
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
];

/// Words that Rust reserves, which generated Rust would use as they are.
const RUST: &[&str] = &[
    "as", "async", "await", "box", "break", "const", "continue", "crate", "do", "dyn", "else",
    "extern", "false", "final", "for", "gen", "if", "impl", "in", "let", "loop", "macro", "match",
    "mod", "move", "mut", "override", "priv", "pub", "ref", "return", "static", "struct", "super",
    "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use", "virtual", "where",
    "while", "yield", "Self",
];

/// Words that Swift reserves; also those that a variant cannot be, written with a lower case first
/// letter.
const SWIFT: &[&str] = &[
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
];

/// The types that generated Swift names.
const SWIFT_TYPES: &[&str] = &[
    "Array", "Bool", "Data", "Double", "Error", "Float", "Int8", "Int16", "Int32", "Int64",
    "Optional", "Result", "String", "UInt8", "UInt16", "UInt32", "UInt64", "Wire",
];

/// Words that C reserves, which the generated header would use as they are.
const C: &[&str] = &[
    "auto", "char", "double", "float", "goto", "inline", "int", "long", "register", "restrict",
    "short", "signed", "sizeof", "typedef", "union", "unsigned", "void", "volatile",
];

/// Whether `word` cannot name a function, parameter, field or type: the format's own keywords,
/// and those of Rust, Swift and C that generated code would use as they are.
fn is_reserved(word: &str) -> bool {
    [FORMAT, RUST, SWIFT, SWIFT_TYPES, C]
        .iter()
        .any(|words| words.contains(&word))
}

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

/// What a declared name stands for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Record,
    Enum,
    /// An enum without fields.
    Plain,
    Error,
    Object,
    Callback,
}

#[derive(Default)]
struct Checker {
    errors: Vec<Diagnostic>,
    interface: Interface,
    /// Where each type, and each function, is declared first.
    types: HashMap<String, String>,
    functions: HashMap<String, String>,
    kinds: HashMap<String, Kind>,
}

impl Checker {
    fn error(&mut self, file: &File, pos: Pos, message: impl Into<String>) {
        self.errors.push(Diagnostic::new(&file.name, pos, message));
    }

    /// Enters the name of `item`, so that later references find it wherever it is declared.
    fn declare(&mut self, file: &File, item: &Item) {
        if matches!(item, Item::Start(_)) {
            return;
        }
        let name = item.name();
        let known = match item {
            Item::Function(_) | Item::Import(_) => &mut self.functions,
            _ => &mut self.types,
        };
        let here = format!("{}:{}:{}", file.name, name.pos.line, name.pos.column);
        if let Some(first) = known.get(&name.text) {
            let message = format!("`{}` is already declared at {first}", name.text);
            self.error(file, name.pos, message);
        } else {
            known.insert(name.text.clone(), here);
            let kind = match item {
                Item::Record(_) => Kind::Record,
                Item::Enum(e) if e.variants.iter().all(|v| v.fields.is_empty()) => Kind::Plain,
                Item::Enum(_) => Kind::Enum,
                Item::Error(_) => Kind::Error,
                Item::Object(_) => Kind::Object,
                Item::Callback(_) => Kind::Callback,
                Item::Function(_) | Item::Import(_) | Item::Start(_) => return,
            };
            self.kinds.insert(name.text.clone(), kind);
        }
    }

    fn item(&mut self, file: &File, item: &Item) {
        match item {
            Item::Function(function) => self.function(file, function),
            Item::Import(import) => self.import(file, import),
            Item::Start(rust) => self.interface.starts.push(rust.text.clone()),
            Item::Record(record) => self.record(file, record),
            Item::Enum(enumeration) => {
                let checked = self.enumeration(file, enumeration);
                self.interface.enums.push(checked);
            }
            Item::Error(enumeration) => {
                let checked = self.enumeration(file, enumeration);
                self.interface.errors.push(checked);
            }
            Item::Object(object) => self.object(file, object),
            Item::Callback(callback) => self.callback(file, callback),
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

    fn enumeration(
        &mut self,
        file: &File,
        enumeration: &syntax::Enumeration,
    ) -> model::Enumeration {
        self.type_name(file, &enumeration.name);
        let mut seen: Vec<&str> = Vec::new();
        let mut variants = Vec::new();
        for variant in &enumeration.variants {
            self.type_name(file, &variant.name);
            // Swift writes a variant with a lower case first letter.
            let swift = syntax::Name {
                text: lower_first(&variant.name.text),
                pos: variant.name.pos,
            };
            let taken = [FORMAT, SWIFT]
                .iter()
                .any(|w| w.contains(&swift.text.as_str()));
            // The name itself, if reserved, is reported already.
            if taken && !is_reserved(&variant.name.text) {
                let message = format!("`{}` is a reserved word", swift.text);
                self.error(file, swift.pos, message);
            }
            if seen.contains(&variant.name.text.as_str()) {
                let message = format!("`{}` is declared twice", variant.name.text);
                self.error(file, variant.name.pos, message);
            }
            seen.push(&variant.name.text);
            variants.push(model::Variant {
                docs: variant.docs.clone(),
                name: variant.name.text.clone(),
                fields: self.fields(file, &variant.fields, false),
                tuple: variant.tuple,
            });
        }
        model::Enumeration {
            docs: enumeration.docs.clone(),
            name: enumeration.name.text.clone(),
            rust: enumeration.rust.text.clone(),
            variants,
        }
    }

    fn function(&mut self, file: &File, function: &syntax::Function) {
        let checked = self.signature(
            file,
            &function.docs,
            &function.signature,
            &function.rust.text,
            true,
        );
        self.interface.functions.push(checked);
    }

    /// A function of the client: its parameters and result are checked like a callback's method's.
    fn import(&mut self, file: &File, import: &syntax::Function) {
        let checked = self.signature(
            file,
            &import.docs,
            &import.signature,
            &import.rust.text,
            false,
        );
        self.interface.imports.push(checked);
    }

    /// A function, a member of an object or a method of a callback, whose core
    /// function is `rust`. Its parameters may be callbacks if `callbacks`.
    fn signature(
        &mut self,
        file: &File,
        docs: &str,
        signature: &syntax::Signature,
        rust: &str,
        callbacks: bool,
    ) -> model::Function {
        self.lower_name(file, &signature.name, &[]);
        let params = self.fields(file, &signature.params, callbacks);
        let returns =
            (signature.returns.as_ref()).and_then(|ty| self.ty_without_callback(file, ty));
        let throws =
            signature
                .throws
                .as_ref()
                .and_then(|error| match self.kinds.get(&error.text) {
                    Some(Kind::Error) => Some(error.text.clone()),
                    Some(_) => {
                        let message = format!("`{}` is not an error", error.text);
                        self.error(file, error.pos, message);
                        None
                    }
                    None => {
                        let message = format!("unknown error `{}`", error.text);
                        self.error(file, error.pos, message);
                        None
                    }
                });
        model::Function {
            docs: docs.to_owned(),
            name: signature.name.text.clone(),
            rust: rust.to_owned(),
            params,
            returns,
            throws,
        }
    }

    fn object(&mut self, file: &File, object: &syntax::Object) {
        self.type_name(file, &object.name);
        let mut seen: Vec<&str> = Vec::new();
        let mut members = Vec::new();
        for member in &object.members {
            let (name, kind, function) = match member {
                syntax::Member::Constructor {
                    docs,
                    signature,
                    rust,
                } => {
                    let rust = rust.as_ref().unwrap_or(&signature.name);
                    let mut function = self.signature(file, docs, signature, &rust.text, true);
                    if signature.returns.is_some() {
                        let message = "a constructor gives its object, nothing else";
                        self.error(file, signature.name.pos, message);
                    }
                    function.returns = Some(model::Type::Object(object.name.text.clone()));
                    (&signature.name, model::MemberKind::Constructor, function)
                }
                syntax::Member::Method {
                    docs,
                    signature,
                    rust,
                } => {
                    let rust = rust.as_ref().unwrap_or(&signature.name);
                    let function = self.signature(file, docs, signature, &rust.text, true);
                    (&signature.name, model::MemberKind::Method, function)
                }
                syntax::Member::Getter {
                    docs,
                    name,
                    ty,
                    rust,
                } => {
                    self.lower_name(file, name, &[]);
                    let rust = rust.as_ref().unwrap_or(name);
                    let function = model::Function {
                        docs: docs.clone(),
                        name: name.text.clone(),
                        rust: rust.text.clone(),
                        params: Vec::new(),
                        returns: self.ty_without_callback(file, ty),
                        throws: None,
                    };
                    (name, model::MemberKind::Getter, function)
                }
            };
            // The Swift class has this property of its own.
            if name.text == "handle" {
                let message = "`handle` is the name of the object's own property";
                self.error(file, name.pos, message);
            }
            if seen.contains(&name.text.as_str()) {
                let message = format!("`{}` is declared twice", name.text);
                self.error(file, name.pos, message);
            }
            seen.push(&name.text);
            members.push(model::Member { kind, function });
        }
        self.interface.objects.push(model::Object {
            docs: object.docs.clone(),
            name: object.name.text.clone(),
            rust: object.rust.text.clone(),
            members,
        });
    }

    /// A callback gets the checks of a method of an object too, and its methods are
    /// what the core calls: a trait's methods, which the client implements.
    fn callback(&mut self, file: &File, callback: &syntax::Callback) {
        self.type_name(file, &callback.name);
        let mut seen: Vec<&str> = Vec::new();
        let mut methods = Vec::new();
        for (docs, signature) in &callback.methods {
            let name = &signature.name;
            methods.push(self.signature(file, docs, signature, &name.text, false));
            // The vtable of the callback has this field of its own.
            if name.text == "release" {
                let message = "`release` is the name of the callback's own function";
                self.error(file, name.pos, message);
            }
            if seen.contains(&name.text.as_str()) {
                let message = format!("`{}` is declared twice", name.text);
                self.error(file, name.pos, message);
            }
            seen.push(&name.text);
        }
        self.interface.callbacks.push(model::Callback {
            docs: callback.docs.clone(),
            name: callback.name.text.clone(),
            rust: callback.rust.text.clone(),
            methods,
        });
    }

    /// Fields of a record or variant, or parameters; these may be callbacks if `callbacks`,
    /// directly and not inside an optional or a list.
    fn fields(
        &mut self,
        file: &File,
        fields: &[syntax::Field],
        callbacks: bool,
    ) -> Vec<model::Field> {
        let mut seen: Vec<&str> = Vec::new();
        let mut checked = Vec::new();
        for field in fields {
            self.lower_name(file, &field.name, FORMAT_ONLY);
            if seen.contains(&field.name.text.as_str()) {
                let message = format!("`{}` is declared twice", field.name.text);
                self.error(file, field.name.pos, message);
            }
            seen.push(&field.name.text);
            let ty = match callbacks {
                true => self.ty(file, &field.ty).filter(|ty| {
                    let direct = matches!(ty, model::Type::Callback(_));
                    direct || self.reject_callback(file, &field.ty, ty)
                }),
                false => self.ty_without_callback(file, &field.ty),
            };
            if let Some(ty) = ty {
                checked.push(model::Field {
                    docs: field.docs.clone(),
                    name: field.name.text.clone(),
                    ty,
                });
            }
        }
        checked
    }

    /// The type where a callback cannot be, or `None` after reporting why not.
    fn ty_without_callback(&mut self, file: &File, ty: &syntax::Type) -> Option<model::Type> {
        self.ty(file, ty)
            .filter(|checked| self.reject_callback(file, ty, checked))
    }

    /// Whether `checked` holds no callback; if one does, it is reported.
    fn reject_callback(&mut self, file: &File, ty: &syntax::Type, checked: &model::Type) -> bool {
        if checked.contains_callback() {
            let message = "a callback can only be a parameter of a function or method";
            self.error(file, ty.pos, message);
        }
        !checked.contains_callback()
    }

    /// The type, or `None` after reporting why it cannot be used here.
    fn ty(&mut self, file: &File, ty: &syntax::Type) -> Option<model::Type> {
        let name = match &ty.kind {
            TypeKind::Optional(inner) => {
                return Some(model::Type::Optional(Box::new(self.ty(file, inner)?)));
            }
            TypeKind::List(inner) => {
                return Some(model::Type::List(Box::new(self.ty(file, inner)?)));
            }
            TypeKind::Named(name) => name,
        };
        if let Some(scalar) = Scalar::named(name) {
            return Some(model::Type::Scalar(scalar));
        }
        match (name.as_str(), self.kinds.get(name)) {
            ("string", _) => Some(model::Type::String),
            ("bytes", _) => Some(model::Type::Bytes),
            (_, Some(Kind::Record)) => Some(model::Type::Record(name.clone())),
            (_, Some(Kind::Enum)) => Some(model::Type::Enum(name.clone())),
            (_, Some(Kind::Plain)) => Some(model::Type::Plain(name.clone())),
            (_, Some(Kind::Object)) => Some(model::Type::Object(name.clone())),
            (_, Some(Kind::Callback)) => Some(model::Type::Callback(name.clone())),
            (_, Some(Kind::Error)) => {
                let message = format!("`{name}` is an error: it can only be thrown");
                self.error(file, ty.pos, message);
                None
            }
            (_, None) => {
                self.error(file, ty.pos, format!("unknown type `{name}`"));
                None
            }
        }
    }

    /// A name of a function, parameter or field: lower snake case, and not reserved, but for the
    /// words of `allowed`.
    fn lower_name(&mut self, file: &File, name: &Name, allowed: &[&str]) {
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
        if !allowed.contains(&name.text.as_str()) {
            self.not_reserved(file, name);
        }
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
        if is_reserved(&name.text) {
            let message = format!("`{}` is a reserved word", name.text);
            self.error(file, name.pos, message);
        }
    }
}

/// `Name` as `name`.
pub fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or(String::new(), |c| {
        c.to_ascii_lowercase().to_string() + chars.as_str()
    })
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
    fn a_field_may_be_called_like_a_keyword_of_the_format_but_not_of_the_languages() {
        let ok = checked(&[("t.bind", "record R = c::R { error: string?, get: u8 }")]);
        assert!(ok.is_ok(), "{ok:?}");
        assert_eq!(problems("record R = c::R { fn: u8, class: u8 }").len(), 2);
        assert_eq!(problems("fn error() = c::error").len(), 1);
    }

    #[test]
    fn names_have_a_case() {
        assert_eq!(problems("fn Run() = c::run").len(), 1);
        assert_eq!(problems("record shades = c::S { }").len(), 1);
    }

    #[test]
    fn strings_bytes_optionals_lists_enums_and_errors_are_resolved() {
        let interface = checked(&[(
            "t.bind",
            "enum Mode = c::Mode { Plain, Fancy { size: u8 } }
             error Failure = c::Failure { Missing, Invalid { message: string } }
             record R = c::R { name: string, data: bytes, modes: [Mode?]?, }
             fn f(r: R?, m: Mode) -> [R] throws Failure = c::f",
        )])
        .unwrap();
        let record = &interface.records[0];
        assert_eq!(record.fields[0].ty, model::Type::String);
        assert_eq!(record.fields[1].ty, model::Type::Bytes);
        assert_eq!(
            record.fields[2].ty,
            model::Type::Optional(Box::new(model::Type::List(Box::new(
                model::Type::Optional(Box::new(model::Type::Enum("Mode".into())))
            ))))
        );
        assert_eq!(interface.enums[0].variants[1].fields.len(), 1);
        assert_eq!(interface.errors[0].variants.len(), 2);
        assert_eq!(interface.functions[0].throws.as_deref(), Some("Failure"));
        assert_eq!(interface.rust_path("Failure"), "c::Failure");
    }

    #[test]
    fn errors_are_only_thrown_and_only_errors_are_thrown() {
        let found = problems(
            "error E = c::E { A }
             record R = c::R { }
             fn f(e: E) = c::f
             fn g() throws R = c::g
             fn h() throws Nope = c::h",
        );
        assert_eq!(
            found,
            [
                "t.bind:3:22: `E` is an error: it can only be thrown",
                "t.bind:4:28: `R` is not an error",
                "t.bind:5:28: unknown error `Nope`",
            ]
        );
    }

    #[test]
    fn variants_are_unique_upper_camel_and_not_reserved_in_swift() {
        let found = problems("enum E = c::E { A, A, snake, Default, Type }");
        assert_eq!(
            found,
            [
                "t.bind:1:20: `A` is declared twice",
                "t.bind:1:23: `snake` must be upper camel case, like `SomeName`",
                "t.bind:1:30: `default` is a reserved word",
                "t.bind:1:39: `Type` is a reserved word",
            ]
        );
    }

    #[test]
    fn a_variant_may_be_a_word_that_only_rust_reserves_lower_case() {
        assert!(checked(&[("t.bind", "enum E = c::E { Move, Loop }")]).is_ok());
    }

    #[test]
    fn a_callback_has_methods_and_is_a_type_of_parameters() {
        let interface = checked(&[(
            "t.bind",
            "error Bad = c::Bad { Failed }
             record Pair = c::Pair { a: u8 }
             /// Measures.
             callback Measure = c::Measure {
                 /// The width.
                 fn width(text: string) -> f64
                 fn check(pair: Pair) throws Bad
             }
             callback Measure2 = c::Measure2 { fn nothing() }
             object O = c::O { fn use_it(self, m: Measure) }
             fn run(m: Measure, n: u8) -> f64 = c::run",
        )])
        .unwrap();
        let measure = &interface.callbacks[0];
        assert_eq!(
            (measure.name.as_str(), measure.docs.as_str()),
            ("Measure", "Measures.")
        );
        assert_eq!(measure.methods[0].docs, "The width.");
        assert_eq!(measure.methods[0].rust, "width");
        assert_eq!(measure.methods[1].throws.as_deref(), Some("Bad"));
        assert_eq!(
            interface.functions[0].params[0].ty,
            model::Type::Callback("Measure".into())
        );
        assert_eq!(interface.rust_path("Measure"), "c::Measure");
    }

    #[test]
    fn an_import_is_a_function_of_the_client_whose_name_is_taken() {
        let interface = checked(&[(
            "t.bind",
            "/// The time.
             import fn now(unit: u8) -> f64 = Date::now",
        )])
        .unwrap();
        let [now] = &interface.imports[..] else {
            panic!("{interface:?}")
        };
        assert_eq!(
            (now.docs.as_str(), now.rust.as_str()),
            ("The time.", "Date::now")
        );
        assert_eq!(now.returns, Some(model::Type::Scalar(model::Scalar::F64)));
        assert!(interface.functions.is_empty());
        assert_eq!(
            problems("import fn now() = a::b\nfn now() = c::now"),
            ["t.bind:2:4: `now` is already declared at t.bind:1:11"]
        );
    }

    #[test]
    fn start_functions_are_kept_in_order() {
        let interface = checked(&[("t.bind", "start = a::first\nstart = b::second")]).unwrap();
        assert_eq!(interface.starts, ["a::first", "b::second"]);
    }

    #[test]
    fn a_callback_is_only_a_parameter_of_a_function_or_method() {
        let found = problems(
            "callback C = c::C { fn a(other: C) fn release() fn b() -> C fn b() }
             record R = c::R { c: C }
             enum E = c::E { A { c: C } }
             fn f(l: [C], o: C?) -> C = c::f
             object O = c::O { get c: C }",
        );
        let only = "a callback can only be a parameter of a function or method";
        assert_eq!(
            found,
            [
                format!("t.bind:1:33: {only}"),
                "t.bind:1:39: `release` is the name of the callback's own function".to_owned(),
                format!("t.bind:1:59: {only}"),
                "t.bind:1:64: `b` is declared twice".to_owned(),
                format!("t.bind:2:35: {only}"),
                format!("t.bind:3:37: {only}"),
                format!("t.bind:4:22: {only}"),
                format!("t.bind:4:30: {only}"),
                format!("t.bind:4:37: {only}"),
                format!("t.bind:5:39: {only}"),
            ]
        );
    }

    #[test]
    fn objects_have_constructors_methods_and_getters_and_are_types() {
        let interface = checked(&[(
            "t.bind",
            "error Bad = c::Bad { Failed { message: string } }
             record Holder = c::Holder { store: Store?, all: [Store] }
             /// The store.
             object Store = c::Store {
                 constructor open(path: string) throws Bad
                 constructor empty() = blank
                 /// Reads.
                 fn read(self, other: Store) -> [Store] throws Bad
                 get size: u64 = len
             }
             fn make(s: Store) -> Store = c::make",
        )])
        .unwrap();
        let store = &interface.objects[0];
        assert_eq!(
            (store.name.as_str(), store.docs.as_str()),
            ("Store", "The store.")
        );
        let kinds: Vec<_> = store.members.iter().map(|m| m.kind).collect();
        use model::MemberKind::*;
        assert_eq!(kinds, [Constructor, Constructor, Method, Getter]);
        assert_eq!(store.members[0].function.throws.as_deref(), Some("Bad"));
        assert_eq!(store.members[1].function.rust, "blank");
        assert_eq!(store.members[3].function.rust, "len");
        assert_eq!(
            store.members[1].function.returns,
            Some(model::Type::Object("Store".into()))
        );
        assert_eq!(
            interface.functions[0].returns,
            Some(model::Type::Object("Store".into()))
        );
        assert_eq!(interface.rust_path("Store"), "c::Store");
        let holder = model::Type::Record("Holder".into());
        assert!(interface.holds_object(&holder));
        assert!(!interface.holds_object(&model::Type::List(Box::new(model::Type::String))));
    }

    #[test]
    fn what_is_wrong_with_an_object_is_reported() {
        let found = problems(
            "object O = c::O {
                 constructor new() -> O
                 fn a(self)
                 fn a(self)
                 get handle: u8
                 get b: Nope
             }",
        );
        assert_eq!(
            found,
            [
                "t.bind:2:30: a constructor gives its object, nothing else",
                "t.bind:4:21: `a` is declared twice",
                "t.bind:5:22: `handle` is the name of the object's own property",
                "t.bind:6:25: unknown type `Nope`",
            ]
        );
    }

    #[test]
    fn an_enum_that_holds_itself_is_searched_once() {
        let interface = checked(&[(
            "t.bind",
            "enum Tree = c::Tree { Leaf, Node { children: [Tree] } }",
        )])
        .unwrap();
        assert!(!interface.holds_object(&model::Type::Enum("Tree".into())));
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
