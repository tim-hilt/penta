//! The Apple backend: `extern "C"` Rust functions, a C header with its module
//! map, and Swift. The three describe the same functions and records, so they
//! share the names and types decided here.
//!
//! Numbers and booleans cross as they are, everything else in one buffer per
//! call, in the layout that `runtime.rs` documents. The runtimes, `runtime.rs`
//! and `runtime.swift`, are hand-written and hold all the `unsafe` code; the
//! generated code only calls them. The generated Rust builds and destructures
//! the core's own structs and enums field by field, and gives every call's
//! result its full type: the Rust compiler rejects a missing field, a wrong
//! type or a renamed function.

mod header;
#[cfg(test)]
#[allow(dead_code)]
#[path = "runtime.rs"]
mod runtime;
#[cfg(test)]
mod runtime_tests;
mod rust;
mod swift;

pub use header::{c_header, module_map};
pub use rust::rust_glue;
pub use swift::swift;

use crate::model::{Callback, Function, Interface, Member, MemberKind, Object, Scalar, Type};

/// Prefix of every C name, so that they cannot clash with the other bindings' or the system's.
const C_PREFIX: &str = "penta_";

/// The C module the Swift code imports.
pub const MODULE: &str = "pentaBindingsFFI";

/// The C name of a function.
fn c_function(name: &str) -> String {
    format!("{C_PREFIX}{name}")
}

/// `SomeName` as `some_name`.
fn snake_case(name: &str) -> String {
    let mut out = String::new();
    for (index, c) in name.char_indices() {
        if c.is_ascii_uppercase() {
            if index > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// What crosses as a number, not in a buffer: a number or boolean as it is, or the index of the
/// variant of an enum without fields (`u32`).
#[derive(Clone, Copy)]
enum Direct<'a> {
    Number(Scalar),
    Index(&'a str),
}

impl Direct<'_> {
    /// How the number is written in C, which is how it is in Rust.
    fn c_type(self) -> &'static str {
        match self {
            Direct::Number(scalar) => c_scalar(scalar),
            Direct::Index(_) => "uint32_t",
        }
    }

    fn rust_type(self) -> &'static str {
        match self {
            Direct::Number(scalar) => rust_scalar(scalar),
            Direct::Index(_) => "u32",
        }
    }
}

/// How `ty` crosses as a number, or `None` if it needs a buffer.
fn direct(ty: &Type) -> Option<Direct<'_>> {
    match ty {
        Type::Scalar(scalar) => Some(Direct::Number(*scalar)),
        Type::Plain(name) => Some(Direct::Index(name)),
        _ => None,
    }
}

/// A function that the C side exports: a free function, or a member of an
/// object, which also gets the object's handle. All of them are called the
/// same way, so the three outputs share this view.
struct Export<'a> {
    /// The name of the C function.
    c_name: String,
    function: &'a Function,
    /// For a member: its object and what it is.
    member: Option<(&'a Object, MemberKind)>,
}

impl Export<'_> {
    /// Whether the call is on an existing object: the handle comes first.
    fn takes_handle(&self) -> bool {
        matches!(
            self.member,
            Some((_, MemberKind::Method | MemberKind::Getter))
        )
    }

    /// What crosses as a number: the handle, then the direct parameters.
    fn direct_params(&self) -> Vec<(String, Direct<'_>)> {
        let handle = self
            .takes_handle()
            .then(|| ("handle".to_owned(), Direct::Number(Scalar::U64)));
        let directs = (self.function.params.iter())
            .filter_map(|p| direct(&p.ty).map(|direct| (p.name.clone(), direct)));
        handle.into_iter().chain(directs).collect()
    }
}

/// Every function of the interface that the C side exports, free ones first.
fn exports(interface: &Interface) -> Vec<Export<'_>> {
    let free = (interface.functions.iter()).map(|function| Export {
        c_name: c_function(&function.name),
        function,
        member: None,
    });
    let members = interface.objects.iter().flat_map(|object| {
        (object.members.iter()).map(move |Member { kind, function }| Export {
            c_name: c_function(&format!("{}_{}", snake_case(&object.name), function.name)),
            function,
            member: Some((object, *kind)),
        })
    });
    free.chain(members).collect()
}

/// The C function that gives up a handle of the object.
fn release_function(object: &Object) -> String {
    c_function(&format!("{}_release", snake_case(&object.name)))
}

/// The C function that gives Rust another reference to the object, for Swift to give up.
fn retain_function(object: &Object) -> String {
    c_function(&format!("{}_retain", snake_case(&object.name)))
}

/// The C struct of the functions that Rust calls to reach a callback in Swift.
fn vtable_type(callback: &Callback) -> String {
    c_function(&format!("{}VTable", callback.name))
}

/// `some_name` as `someName`.
fn camel_case(name: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for c in name.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.push(c.to_ascii_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// `docs` as `///` lines indented by `indent`.
fn doc_comment(docs: &str, indent: &str) -> String {
    docs.lines()
        .map(|line| format!("{indent}/// {line}").trim_end().to_owned() + "\n")
        .collect()
}

fn rust_scalar(scalar: Scalar) -> &'static str {
    match scalar {
        Scalar::Bool => "bool",
        Scalar::U8 => "u8",
        Scalar::U16 => "u16",
        Scalar::U32 => "u32",
        Scalar::U64 => "u64",
        Scalar::I8 => "i8",
        Scalar::I16 => "i16",
        Scalar::I32 => "i32",
        Scalar::I64 => "i64",
        Scalar::F32 => "f32",
        Scalar::F64 => "f64",
    }
}

fn c_scalar(scalar: Scalar) -> &'static str {
    match scalar {
        Scalar::Bool => "bool",
        Scalar::U8 => "uint8_t",
        Scalar::U16 => "uint16_t",
        Scalar::U32 => "uint32_t",
        Scalar::U64 => "uint64_t",
        Scalar::I8 => "int8_t",
        Scalar::I16 => "int16_t",
        Scalar::I32 => "int32_t",
        Scalar::I64 => "int64_t",
        Scalar::F32 => "float",
        Scalar::F64 => "double",
    }
}

fn swift_scalar(scalar: Scalar) -> &'static str {
    match scalar {
        Scalar::Bool => "Bool",
        Scalar::U8 => "UInt8",
        Scalar::U16 => "UInt16",
        Scalar::U32 => "UInt32",
        Scalar::U64 => "UInt64",
        Scalar::I8 => "Int8",
        Scalar::I16 => "Int16",
        Scalar::I32 => "Int32",
        Scalar::I64 => "Int64",
        Scalar::F32 => "Float",
        Scalar::F64 => "Double",
    }
}

/// How `ty` is written in Swift.
fn swift_type(ty: &Type) -> String {
    match ty {
        Type::Scalar(scalar) => swift_scalar(*scalar).to_owned(),
        Type::String => "String".to_owned(),
        Type::Bytes => "Data".to_owned(),
        Type::Optional(inner) => format!("{}?", swift_type(inner)),
        Type::List(inner) => format!("[{}]", swift_type(inner)),
        Type::Record(name) | Type::Enum(name) | Type::Plain(name) | Type::Object(name) => {
            name.clone()
        }
        Type::Callback(name) => format!("any {name}"),
    }
}

/// How `ty` is written in Rust, with the core's types.
fn rust_type(interface: &Interface, ty: &Type) -> String {
    match ty {
        Type::Scalar(scalar) => rust_scalar(*scalar).to_owned(),
        Type::String => "String".to_owned(),
        Type::Bytes => "Vec<u8>".to_owned(),
        Type::Optional(inner) => format!("Option<{}>", rust_type(interface, inner)),
        Type::List(inner) => format!("Vec<{}>", rust_type(interface, inner)),
        Type::Record(name) | Type::Enum(name) | Type::Plain(name) => {
            interface.rust_path(name).to_owned()
        }
        Type::Object(name) => format!("std::sync::Arc<{}>", interface.rust_path(name)),
        Type::Callback(name) => format!("std::sync::Arc<dyn {}>", interface.rust_path(name)),
    }
}

/// The hand-written runtimes, which the generated Rust and Swift include.
const RUNTIME_RUST: &str = include_str!("runtime.rs");
const RUNTIME_SWIFT: &str = include_str!("runtime.swift");

const GENERATED: &str = "Generated by penta-bindgen from the interface files; do not edit.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{check, parser};

    /// An interface with a function of every shape and a type of every kind.
    fn interface() -> Interface {
        let source = "/// A point.\nrecord Point = core::Point { x: f64, long_name: [string?] }
                      /// A mode.\nenum Mode = core::Mode { Plain, /// Fancy.\nFancy { size: u8, label: string } }
                      error Failure = core::Failure { Missing, Invalid { message: string } }
                      /// Moves it.\nfn move_point(p: Point, by: i32, mode: Mode?) -> Point = core::move_point
                      enum Level = core::Level { Low, High }
                      fn level_up(level: Level, n: u8) -> Level = core::level_up
                      fn levels(level: Level, mode: Mode) = core::levels
                      fn reset() = core::reset
                      fn count() -> u64 = core::count
                      fn name(data: bytes) -> string throws Failure = core::name
                      fn check(ok: bool) throws Failure = core::check
                      fn flag(a: u8, ok: bool) -> bool throws Failure = core::flag
                      /// A store.\nobject Store = core::Store {
                          constructor open(path: string) throws Failure
                          constructor empty() = blank
                          constructor new(shelf: Shelf) = from_shelf
                          /// Merges.\nfn merge(self, other: Store, more: [Store?]) -> Store throws Failure
                          fn clear(self, n: u8)
                          get size: u64 = len
                          get label: string
                      }
                      record Shelf = core::Shelf { store: Store }
                      fn adopt(shelf: Shelf, n: u8) = core::adopt
                      /// Measures.\ncallback Measure = core::Measure {
                          /// The width.\nfn width(text: string, size: f64) -> f64
                          fn merge(store: Store) -> Store throws Failure
                          fn done()
                      }
                      fn run(measure: Measure, n: u8) -> f64 = core::run";
        let (items, errors) = parser::parse("t.bind", source);
        assert!(errors.is_empty(), "{errors:?}");
        check::check(&[check::File {
            name: "t.bind".into(),
            items,
        }])
        .unwrap()
    }

    #[test]
    fn camel_case_joins_the_words() {
        assert_eq!(camel_case("checked_fill"), "checkedFill");
        assert_eq!(camel_case("a"), "a");
    }

    #[test]
    fn output_is_deterministic_and_names_every_declaration() {
        let interface = interface();
        let generators: [fn(&Interface) -> String; 3] = [rust_glue, c_header, swift];
        for generate in generators {
            let first = generate(&interface);
            assert_eq!(first, generate(&interface));
        }
        let all = [
            rust_glue(&interface),
            c_header(&interface),
            swift(&interface),
        ];
        for name in [
            "move_point",
            "reset",
            "count",
            "name",
            "check",
            "flag",
            "store_open",
            "store_merge",
            "store_size",
            "store_release",
        ] {
            for text in &all {
                assert!(
                    text.contains(name) || text.contains(&camel_case(name)),
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn documentation_reaches_swift() {
        let swift = swift(&interface());
        for docs in ["/// A point.", "/// Moves it.", "/// A mode.", "/// Fancy."] {
            assert!(swift.contains(docs), "{docs}");
        }
    }

    #[test]
    fn a_function_passes_scalars_directly_and_the_rest_in_a_buffer() {
        let header = c_header(&interface());
        for declaration in [
            "penta_Buffer penta_move_point(int32_t by, const uint8_t *, uint64_t);",
            "void penta_reset(void);",
            "uint64_t penta_count(void);",
            "penta_Buffer penta_name(const uint8_t *, uint64_t);",
            "penta_Buffer penta_check(bool ok);",
            "penta_Buffer penta_flag(uint8_t a, bool ok);",
            "void penta_buffer_free(penta_Buffer buffer);",
        ] {
            assert!(header.contains(declaration), "{declaration}\n{header}");
        }
    }

    #[test]
    fn an_enum_without_fields_crosses_as_a_number_unless_it_shares_a_buffer() {
        let header = c_header(&interface());
        for declaration in [
            "uint32_t penta_level_up(uint32_t level, uint8_t n);",
            "void penta_levels(uint32_t level, const uint8_t *, uint64_t);",
        ] {
            assert!(header.contains(declaration), "{declaration}\n{header}");
        }
        let rust = rust_glue(&interface());
        for line in [
            "impl runtime::Plain for core::Level {",
            "let level: core::Level = runtime::Plain::from_index(level);",
            "runtime::Plain::index(&__value)",
        ] {
            assert!(rust.contains(line), "{line}\n{rust}");
        }
        let swift = swift(&interface());
        for line in [
            "enum Level: UInt32, Equatable, Hashable, Sendable {",
            "return Level(rawValue: penta_level_up(level.rawValue, n))!",
            "enum Mode: Equatable, Hashable, Sendable {",
        ] {
            assert!(swift.contains(line), "{line}\n{swift}");
        }
    }

    #[test]
    fn an_object_is_a_handle_that_members_get_first() {
        let header = c_header(&interface());
        for declaration in [
            "void penta_store_release(uint64_t handle);",
            "penta_Buffer penta_store_open(const uint8_t *, uint64_t);",
            "penta_Buffer penta_store_empty(void);",
            "penta_Buffer penta_store_merge(uint64_t handle, const uint8_t *, uint64_t);",
            "void penta_store_clear(uint64_t handle, uint8_t n);",
            "uint64_t penta_store_size(uint64_t handle);",
            "penta_Buffer penta_store_label(uint64_t handle);",
        ] {
            assert!(header.contains(declaration), "{declaration}\n{header}");
        }
    }

    #[test]
    fn rust_glue_shares_objects_and_requires_them_to_be_send_and_sync() {
        let rust = rust_glue(&interface());
        for line in [
            "assert_send_sync::<core::Store>();",
            "runtime::release::<core::Store>(handle);",
            "let __value: Result<std::sync::Arc<core::Store>, core::Failure> = core::Store::open(path).map(std::sync::Arc::new);",
            "let __value: std::sync::Arc<core::Store> = std::sync::Arc::new(core::Store::blank());",
            "let __self = runtime::borrow::<core::Store>(handle);",
            "let more: Vec<Option<std::sync::Arc<core::Store>>> = __args.arg();",
            "let __value: u64 = __self.len();",
            "let core::Shelf { store } = self;",
        ] {
            assert!(rust.contains(line), "{line}\n{rust}");
        }
    }

    #[test]
    fn swift_objects_give_up_their_handle_and_keep_what_a_call_passes_alive() {
        let swift = swift(&interface());
        for line in [
            "final class Store: Equatable, Hashable, @unchecked Sendable {",
            "lhs.handle == rhs.handle",
            "penta_store_release(handle)",
            "static func open(path: String) throws -> Store {",
            "static func empty() -> Store {",
            "convenience init(shelf: Shelf) {",
            "self.init(handle: withExtendedLifetime(shelf) { take(__writer.withBytes { penta_store_new($0, $1) }) })",
            "func merge(other: Store, more: [Store?]) throws -> Store {",
            "return try withExtendedLifetime((self, other, more)) { try takeThrowing(__writer.withBytes { penta_store_merge(handle, $0, $1) }, Failure.self) }",
            "withExtendedLifetime(self) { penta_store_clear(handle, n) }",
            "var size: UInt64 {",
            "var label: String {",
            "extension Store: Wire {",
            "withExtendedLifetime(shelf) { __writer.withBytes { penta_adopt(n, $0, $1) } }",
        ] {
            assert!(swift.contains(line), "{line}\n{swift}");
        }
        assert!(swift.contains("/// Merges."));
    }

    #[test]
    fn swift_frees_what_it_takes_and_throws_typed_errors() {
        let swift = swift(&interface());
        for line in [
            "struct Point: Equatable, Hashable, Sendable {",
            "var longName: [String?]",
            "enum Mode: Equatable, Hashable, Sendable {",
            "case fancy(size: UInt8, label: String)",
            "enum Failure: Error, Equatable, Hashable, Sendable {",
            "func name(data: Data) throws -> String {",
            "try takeThrowingVoid(penta_check(ok), Failure.self)",
        ] {
            assert!(swift.contains(line), "{line}\n{swift}");
        }
    }

    #[test]
    fn rust_glue_destructures_and_gives_calls_their_full_type() {
        let rust = rust_glue(&interface());
        for line in [
            "let core::Point { x, long_name } = self;",
            "core::Mode::Fancy { size, label } => {",
            "let __value: Result<String, core::Failure> = core::name(data);",
            "let mode: Option<core::Mode> = __args.arg();",
        ] {
            assert!(rust.contains(line), "{line}\n{rust}");
        }
    }

    #[test]
    fn a_callback_is_a_vtable_that_swift_gives_with_a_handle() {
        let header = c_header(&interface());
        for declaration in [
            "penta_Buffer penta_buffer_copy(const uint8_t *, uint64_t);",
            "void (*release)(uint64_t handle);",
            "penta_Buffer (*width)(uint64_t handle, const uint8_t *, uint64_t);",
            "penta_Buffer (*done)(uint64_t handle, const uint8_t *, uint64_t);",
            "} penta_MeasureVTable;",
            "void penta_store_retain(uint64_t handle);",
            "double penta_run(uint8_t n, const uint8_t *, uint64_t);",
        ] {
            assert!(header.contains(declaration), "{declaration}\n{header}");
        }
    }

    #[test]
    fn rust_implements_the_trait_over_swifts_functions() {
        let rust = rust_glue(&interface());
        for line in [
            "mod measure_callback {",
            "impl<'a> Decode<'a> for std::sync::Arc<dyn core::Measure> {",
            "impl core::Measure for Proxy {",
            "fn width(&self, text: String, size: f64) -> f64 {",
            "Encode::encode(&text, &mut __args);",
            "runtime::call(self.vtable.width, self.handle, __args)",
            "fn merge(&self, store: std::sync::Arc<core::Store>) -> Result<std::sync::Arc<core::Store>, core::Failure> {",
            "fn done(&self) {",
            "(self.vtable.release)(self.handle);",
            "let measure: std::sync::Arc<dyn core::Measure> = __args.arg();",
            "runtime::retain::<core::Store>(handle);",
        ] {
            assert!(rust.contains(line), "{line}\n{rust}");
        }
    }

    #[test]
    fn swift_declares_a_protocol_whose_errors_are_typed_and_serves_every_method() {
        let swift = swift(&interface());
        for line in [
            "protocol Measure: AnyObject, Sendable {",
            "/// The width.",
            "func width(text: String, size: Double) -> Double",
            "func merge(store: Store) throws(Failure) -> Store",
            "func done()",
            "mutating func put(_ target: any Measure) {",
            "put(callbackHandle(target, as: (any Measure).self))",
            "nonisolated(unsafe) private let measureVTable = makeVTable(penta_MeasureVTable(",
            "release: { callbackRelease($0, (any Measure).self) },",
            "let __value = __target.width(text: text, size: size)",
            "do throws(Failure) {",
            "let __value = try __target.merge(store: store)",
            "func run(measure: any Measure, n: UInt8) -> Double {",
            "__writer.put(measure)",
            "if writer.givesObjects { penta_store_retain(handle) }",
        ] {
            assert!(swift.contains(line), "{line}\n{swift}");
        }
    }
}
