//! The JavaScript module and its TypeScript declarations.

use super::{GENERATED, Loading, WASM_BINDGEN_MODULE, export_name, release_function};
use crate::model::{
    Enumeration, Function, Interface, Member, MemberKind, Object, Record, Scalar, Type, Variant,
};
use crate::naming::camel_case;

/// The runtime, hand-written.
const RUNTIME: &str = include_str!("runtime.js");

/// The runtime of objects, for a module that has some.
const OBJECTS_RUNTIME: &str = include_str!("runtime_objects.js");

/// The module: loading, the runtime, then a codec for each record and enum and a function for each function.
pub fn module(interface: &Interface, loading: Loading) -> String {
    let mut out = format!("// {GENERATED}\n\n{}\n{RUNTIME}", loader(loading));
    if !interface.objects.is_empty() {
        out.push('\n');
        out.push_str(OBJECTS_RUNTIME);
    }
    for record in &interface.records {
        out.push('\n');
        out.push_str(&record_codec(record));
    }
    for enumeration in &interface.enums {
        out.push('\n');
        out.push_str(&if enumeration.is_plain() {
            plain_enum(enumeration)
        } else {
            enum_codec(enumeration)
        });
    }
    for object in &interface.objects {
        out.push('\n');
        out.push_str(&object_class(object));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&function_source(function, Role::Function));
    }
    out
}

/// The declarations: the types of what `wasm-bindgen` makes if it loads, then the records, enums and functions.
pub fn declarations(interface: &Interface, loading: Loading) -> String {
    let mut out = format!(
        "// {GENERATED}\n\n{}",
        match loading {
            Loading::WasmBindgen => format!(
                "export * from \"{WASM_BINDGEN_MODULE}\";\nexport {{ default }} from \"{WASM_BINDGEN_MODULE}\";\n"
            ),
            Loading::Standalone => "/** Loads the wasm module, once. */\nexport default function load(module: BufferSource | WebAssembly.Module): Promise<WebAssembly.Exports>;\n\n\
                 /** Loads the wasm module from bytes or a compiled module, at once. */\nexport function initSync(module: BufferSource | WebAssembly.Module): WebAssembly.Exports;\n".to_owned(),
        }
    );
    for record in &interface.records {
        out.push('\n');
        out.push_str(&record_declaration(record));
    }
    for enumeration in &interface.enums {
        out.push('\n');
        out.push_str(&enum_declaration(enumeration));
    }
    for object in &interface.objects {
        out.push('\n');
        out.push_str(&object_declaration(object));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&function_declaration(function));
    }
    out
}

/// How the module gets the wasm: `load` and `initSync` in either case.
fn loader(loading: Loading) -> String {
    match loading {
        Loading::WasmBindgen => format!(
            "import init, {{ initSync as bindgenInitSync }} from \"{WASM_BINDGEN_MODULE}\";\n\n\
             export * from \"{WASM_BINDGEN_MODULE}\";\n\n\
             /** Loads the wasm module, once. */\n\
             export default async function load(module) {{\n  \
               return loaded(await init(module));\n}}\n\
             /** Loads the wasm module from bytes or a compiled module, at once. */\n\
             export function initSync(module) {{\n  \
               return loaded(bindgenInitSync(module));\n}}\n"
        ),
        Loading::Standalone => "/** Loads the wasm module, once. */\n\
             export default async function load(module) {\n  \
               const instantiated = await WebAssembly.instantiate(module, {});\n  \
               return loaded((instantiated.instance ?? instantiated).exports);\n}\n\n\
             /** Loads the wasm module from bytes or a compiled module, at once. */\n\
             export function initSync(module) {\n  \
               const compiled = module instanceof WebAssembly.Module ? module : new WebAssembly.Module(module);\n  \
               return loaded(new WebAssembly.Instance(compiled, {}).exports);\n}\n"
            .to_owned(),
    }
}

/// `docs` as a JSDoc comment indented by `indent`.
fn jsdoc(docs: &str, indent: &str) -> String {
    let lines: Vec<&str> = docs.lines().collect();
    match lines[..] {
        [] => String::new(),
        [line] => format!("{indent}/** {line} */\n"),
        _ => {
            let body: String = (lines.iter())
                .map(|line| format!("{indent} * {line}").trim_end().to_owned() + "\n")
                .collect();
            format!("{indent}/**\n{body}{indent} */\n")
        }
    }
}

/// How `scalar` is written in TypeScript: `u64` and `i64` are `bigint`, as a number holds 53 bits only.
fn ts_scalar(scalar: Scalar) -> &'static str {
    match scalar {
        Scalar::Bool => "boolean",
        Scalar::U64 | Scalar::I64 => "bigint",
        _ => "number",
    }
}

fn ts_type(ty: &Type) -> String {
    match ty {
        Type::Scalar(scalar) => ts_scalar(*scalar).to_owned(),
        Type::String => "string".to_owned(),
        Type::Bytes => "Uint8Array".to_owned(),
        Type::Optional(inner) => format!("{} | undefined", ts_type(inner)),
        Type::List(inner) => match **inner {
            Type::Optional(_) => format!("({})[]", ts_type(inner)),
            _ => format!("{}[]", ts_type(inner)),
        },
        Type::Record(name) | Type::Enum(name) | Type::Plain(name) | Type::Object(name) => {
            name.clone()
        }
        Type::Callback(_) => unreachable!("the backend refuses these"),
    }
}

/// How a value of `ty` is read from the reader, as an expression.
fn read(ty: &Type) -> String {
    match ty {
        Type::Scalar(scalar) => format!("reader.{}()", crate::naming::rust_scalar(*scalar)),
        Type::String => "reader.string()".to_owned(),
        Type::Bytes => "reader.bytes()".to_owned(),
        Type::Optional(inner) => format!("(reader.bool() ? {} : undefined)", read(inner)),
        Type::List(inner) => format!("reader.list((reader) => {})", read(inner)),
        Type::Plain(_) => "reader.u32()".to_owned(),
        Type::Record(name) | Type::Enum(name) | Type::Object(name) => {
            format!("_read{name}(reader)")
        }
        Type::Callback(_) => unreachable!("the backend refuses these"),
    }
}

/// How `value` of `ty` is written to the writer, as statements. `depth` keeps the names of
/// nested loops apart.
fn write(ty: &Type, value: &str, depth: usize) -> String {
    match ty {
        Type::Scalar(scalar) => {
            format!("writer.{}({value});", crate::naming::rust_scalar(*scalar))
        }
        Type::String => format!("writer.string({value});"),
        Type::Bytes => format!("writer.bytes({value});"),
        Type::Optional(inner) => format!(
            "if ({value} === undefined) {{ writer.bool(false); }} else {{ writer.bool(true); {} }}",
            write(inner, value, depth)
        ),
        Type::List(inner) => {
            let item = format!("item{depth}");
            format!(
                "writer.u32({value}.length); for (const {item} of {value}) {{ {} }}",
                write(inner, &item, depth + 1)
            )
        }
        Type::Plain(_) => format!("writer.u32({value});"),
        Type::Record(name) | Type::Enum(name) | Type::Object(name) => {
            format!("_write{name}(writer, {value});")
        }
        Type::Callback(_) => unreachable!("the backend refuses these"),
    }
}

fn record_codec(record: &Record) -> String {
    let name = &record.name;
    let fields: Vec<String> = (record.fields.iter())
        .map(|f| format!("{}: {}", camel_case(&f.name), read(&f.ty)))
        .collect();
    let writes: String = (record.fields.iter())
        .map(|f| {
            format!(
                "  {}\n",
                write(&f.ty, &format!("value.{}", camel_case(&f.name)), 0)
            )
        })
        .collect();
    format!(
        "const _read{name} = (reader) => Object.freeze({{ {} }});\n\n\
         function _write{name}(writer, value) {{\n{writes}}}\n",
        fields.join(", ")
    )
}

fn record_declaration(record: &Record) -> String {
    let mut out = jsdoc(&record.docs, "");
    out.push_str(&format!("export interface {} {{\n", record.name));
    for field in &record.fields {
        out.push_str(&jsdoc(&field.docs, "  "));
        out.push_str(&format!(
            "  readonly {}: {};\n",
            camel_case(&field.name),
            ts_type(&field.ty)
        ));
    }
    out.push_str("}\n");
    out
}

/// An enum without fields, as TypeScript's `enum` is made: each name has its number
/// (the index of the variant), and each number its name.
fn plain_enum(enumeration: &Enumeration) -> String {
    let variants: String = (enumeration.variants.iter().enumerate())
        .map(|(index, v)| format!("  {}: {index}, \"{index}\": \"{0}\",\n", v.name))
        .collect();
    format!(
        "{}export const {} = Object.freeze({{\n{variants}}});\n",
        jsdoc(&enumeration.docs, ""),
        enumeration.name
    )
}

/// An enum with fields: a plain object with a `tag`, the name of its variant, and its fields.
fn enum_codec(enumeration: &Enumeration) -> String {
    let name = &enumeration.name;
    let reads: String = (enumeration.variants.iter().enumerate())
        .map(|(index, variant)| {
            let mut properties = vec![format!("tag: \"{}\"", variant.name)];
            properties.extend(
                (variant.fields.iter())
                    .map(|f| format!("{}: {}", camel_case(&f.name), read(&f.ty))),
            );
            format!(
                "    case {index}: return Object.freeze({{ {} }});\n",
                properties.join(", ")
            )
        })
        .collect();
    let writes: String = (enumeration.variants.iter().enumerate())
        .map(|(index, variant)| {
            let writes: String = (variant.fields.iter())
                .map(|f| {
                    format!(
                        " {}",
                        write(&f.ty, &format!("value.{}", camel_case(&f.name)), 0)
                    )
                })
                .collect();
            format!(
                "    case \"{}\": writer.u32({index});{writes} break;\n",
                variant.name
            )
        })
        .collect();
    format!(
        "function _read{name}(reader) {{\n  switch (reader.u32()) {{\n{reads}    default: throw new Error(\"not a variant of {name}\");\n  }}\n}}\n\n\
         function _write{name}(writer, value) {{\n  switch (value.tag) {{\n{writes}    default: throw new Error(\"not a variant of {name}\");\n  }}\n}}\n"
    )
}

fn enum_declaration(enumeration: &Enumeration) -> String {
    let mut out = jsdoc(&enumeration.docs, "");
    if enumeration.is_plain() {
        out.push_str(&format!("export enum {} {{\n", enumeration.name));
        for (index, variant) in enumeration.variants.iter().enumerate() {
            out.push_str(&jsdoc(&variant.docs, "  "));
            out.push_str(&format!("  {} = {index},\n", variant.name));
        }
        out.push_str("}\n");
        return out;
    }
    out.push_str(&format!("export type {} =\n", enumeration.name));
    for variant in &enumeration.variants {
        out.push_str(&variant_declaration(variant));
    }
    out
}

fn variant_declaration(variant: &Variant) -> String {
    let mut out = jsdoc(&variant.docs, "  ");
    let fields: String = (variant.fields.iter())
        .map(|f| format!("; readonly {}: {}", camel_case(&f.name), ts_type(&f.ty)))
        .collect();
    out.push_str(&format!(
        "  | {{ readonly tag: \"{}\"{fields} }}\n",
        variant.name
    ));
    out
}

/// What a parameter can't be named: the words that strict JavaScript reserves, and the names that a
/// generated function body uses besides its parameters (and the `kind…` constants of the classes).
const RESERVED: &[&str] = &[
    "arguments",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "eval",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "implements",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "new",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
    // The generated code's own.
    "wasm",
    "writer",
    "handle",
    "take",
    "takeText",
    "adopt",
    "enter",
    "leave",
];

/// The JavaScript name of a parameter: its camel case, with `_` behind it where that is reserved
/// (`RESERVED`); names from the interface never end in `_`.
fn param_name(name: &str) -> String {
    let name = camel_case(name);
    let kind_constant = (name.strip_prefix("kind"))
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()));
    if RESERVED.contains(&name.as_str()) || kind_constant {
        format!("{name}_")
    } else {
        name
    }
}

fn function_declaration(function: &Function) -> String {
    format!(
        "{}export function {}\n",
        jsdoc(&function.docs, ""),
        signature(function)
    )
}

/// `name(params): result;` of a function or method.
fn signature(function: &Function) -> String {
    let params: Vec<String> = (function.params.iter())
        .map(|p| format!("{}: {}", param_name(&p.name), ts_type(&p.ty)))
        .collect();
    let returns = function.returns.as_ref().map_or("void".to_owned(), ts_type);
    format!(
        "{}({}): {returns};",
        camel_case(&function.name),
        params.join(", ")
    )
}

/// What a function is, which decides how it is written and called.
#[derive(Clone, Copy)]
enum Role<'a> {
    Function,
    /// A static function of the object's class that gives an object.
    Static(&'a Object),
    /// The class's `constructor`: the object it makes is `this`.
    Constructor(&'a Object),
    Method(&'a Object),
    Getter(&'a Object),
}

impl<'a> Role<'a> {
    fn of(object: &'a Object, member: &Member) -> Role<'a> {
        match (member.kind, member.function.name.as_str()) {
            (MemberKind::Constructor, "new") => Role::Constructor(object),
            (MemberKind::Constructor, _) => Role::Static(object),
            (MemberKind::Method, _) => Role::Method(object),
            (MemberKind::Getter, _) => Role::Getter(object),
        }
    }

    /// The object that the call is on.
    fn receiver(self) -> Option<&'a Object> {
        match self {
            Role::Method(object) | Role::Getter(object) => Some(object),
            _ => None,
        }
    }
}

/// The name of the constant that describes an object's class to the runtime.
fn kind(object: &Object) -> String {
    format!("kind{}", object.name)
}

/// A class: its constructors, methods and getters, and `free`; then what the runtime and the
/// codecs need of it.
fn object_class(object: &Object) -> String {
    let name = &object.name;
    let kind = kind(object);
    let mut out = jsdoc(&object.docs, "");
    out.push_str(&format!("export class {name} {{\n"));
    if !(object.members.iter()).any(|m| matches!(Role::of(object, m), Role::Constructor(_))) {
        out.push_str(&format!(
            "  constructor() {{\n    throw new TypeError(\"{name} has no constructor\");\n  }}\n\n"
        ));
    }
    for member in &object.members {
        out.push_str(&indent(&jsdoc(&member.function.docs, "")));
        out.push_str(&indent(&function_source(
            &member.function,
            Role::of(object, member),
        )));
        out.push('\n');
    }
    out.push_str(&format!(
        "  /** Gives the object up at once, which is otherwise done when it is collected. */\n  free() {{\n    freeObject(this, {kind});\n  }}\n}}\n\n"
    ));
    out.push_str(&format!(
        "const {kind} = {{ name: \"{name}\", Class: {name}, release: (handle) => wasm.{}(handle) }};\n\
         const _read{name} = (reader) => adopt(Object.create({name}.prototype), reader.u32(), {kind});\n\
         const _write{name} = (writer, value) => writer.u32(handleOf(value, {kind}));\n\
         if (Symbol.dispose) {name}.prototype[Symbol.dispose] = {name}.prototype.free;\n",
        release_function(object)
    ));
    out
}
/// `text` with every line that has text indented by two spaces.
fn indent(text: &str) -> String {
    text.lines()
        .map(|line| match line.is_empty() {
            true => "\n".to_owned(),
            false => format!("  {line}\n"),
        })
        .collect()
}

/// A function or member, as JavaScript: its header, then its body. A method and a getter keep their
/// object in use until they return, and a constructor adopts the handle it gets as `this`.
fn function_source(function: &Function, role: Role) -> String {
    let object = match role {
        Role::Function => None,
        Role::Static(object)
        | Role::Constructor(object)
        | Role::Method(object)
        | Role::Getter(object) => Some(object),
    };
    let mut args: Vec<String> = (function.params.iter())
        .filter(|p| p.ty.is_direct())
        .map(|p| {
            let name = param_name(&p.name);
            match p.ty {
                Type::Scalar(Scalar::Bool) => format!("{name} ? 1 : 0"),
                _ => name,
            }
        })
        .collect();
    if role.receiver().is_some() {
        args.insert(0, "handle".to_owned());
    }
    let buffered: Vec<_> = (function.params.iter())
        .filter(|p| !p.ty.is_direct())
        .collect();
    if !buffered.is_empty() {
        args.push("writer.block, writer.length".to_owned());
    }
    let call = format!(
        "wasm.{}({})",
        export_name(object, function),
        args.join(", ")
    );
    let failure = "if (reader.bool()) throw new Error(reader.string());";
    let result = match (role, &function.throws, &function.returns) {
        (Role::Constructor(object), throws, _) => {
            let check = if throws.is_some() {
                format!("{failure} ")
            } else {
                String::new()
            };
            format!(
                "adopt(this, take({call}, (reader) => {{ {check}return reader.u32(); }}), {});",
                kind(object)
            )
        }
        (_, Some(_), returns) => {
            let value = returns
                .as_ref()
                .map_or(String::new(), |ty| format!(" return {};", read(ty)));
            format!(
                "{}take({call}, (reader) => {{ {failure}{value} }});",
                if returns.is_some() { "return " } else { "" }
            )
        }
        (_, None, None) => format!("{call};"),
        (_, None, Some(Type::Scalar(Scalar::Bool))) => format!("return {call} !== 0;"),
        // Wasm gives `u32` and `u64` as signed numbers.
        (_, None, Some(Type::Scalar(Scalar::U32))) => format!("return {call} >>> 0;"),
        (_, None, Some(Type::Scalar(Scalar::U64))) => {
            format!("return BigInt.asUintN(64, {call});")
        }
        (_, None, Some(Type::Scalar(_) | Type::Plain(_))) => format!("return {call};"),
        (_, None, Some(Type::String)) => format!("return takeText({call});"),
        (_, None, Some(Type::Bytes)) => {
            format!("return take({call}, (reader) => reader.wholeBytes());")
        }
        (_, None, Some(ty)) => format!("return take({call}, (reader) => {});", read(ty)),
    };
    let mut body = String::new();
    if buffered.is_empty() {
        body.push_str(&format!("{result}\n"));
    } else {
        let writes: String = (buffered.iter())
            .map(|p| format!("  {}\n", write(&p.ty, &param_name(&p.name), 0)))
            .collect();
        body.push_str(&format!(
            "const writer = new Writer();\ntry {{\n{writes}  {result}\n}} finally {{\n  writer.end();\n}}\n"
        ));
    }
    if let Some(object) = role.receiver() {
        body = format!(
            "const handle = enter(this, {});\ntry {{\n{}}} finally {{\n  leave(this);\n}}\n",
            kind(object),
            indent(&body)
        );
    }
    let params: Vec<String> = (function.params.iter())
        .map(|p| param_name(&p.name))
        .collect();
    let name = camel_case(&function.name);
    let header = match role {
        Role::Function => format!("export function {name}({})", params.join(", ")),
        Role::Static(_) => format!("static {name}({})", params.join(", ")),
        Role::Constructor(_) => format!("constructor({})", params.join(", ")),
        Role::Method(_) => format!("{name}({})", params.join(", ")),
        Role::Getter(_) => format!("get {name}()"),
    };
    format!("{header} {{\n{}}}\n", indent(&body))
}

/// A class's declarations: constructors, static functions, methods and getters, and `free`.
fn object_declaration(object: &Object) -> String {
    let mut out = jsdoc(&object.docs, "");
    out.push_str(&format!("export class {} {{\n", object.name));
    let mut has_constructor = false;
    for member in &object.members {
        out.push_str(&jsdoc(&member.function.docs, "  "));
        let function = &member.function;
        let params: Vec<String> = (function.params.iter())
            .map(|p| format!("{}: {}", param_name(&p.name), ts_type(&p.ty)))
            .collect();
        let params = params.join(", ");
        match Role::of(object, member) {
            Role::Constructor(_) => {
                has_constructor = true;
                out.push_str(&format!("  constructor({params});\n"));
            }
            Role::Getter(_) => {
                let ty = function.returns.as_ref().map_or("void".to_owned(), ts_type);
                out.push_str(&format!(
                    "  readonly {}: {ty};\n",
                    camel_case(&function.name)
                ));
            }
            Role::Static(_) => out.push_str(&format!("  static {}\n", signature(function))),
            _ => out.push_str(&format!("  {}\n", signature(function))),
        }
    }
    if !has_constructor {
        out.push_str("  private constructor();\n");
    }
    out.push_str(
        "  /** Gives the object up at once, which is otherwise done when it is collected. */\n  free(): void;\n  [Symbol.dispose](): void;\n}\n",
    );
    out
}
