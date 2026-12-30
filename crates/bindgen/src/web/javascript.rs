//! The JavaScript module and its TypeScript declarations.

use super::{GENERATED, Loading, WASM_BINDGEN_MODULE, export_name};
use crate::model::{Enumeration, Function, Interface, Record, Scalar, Type, Variant};
use crate::naming::camel_case;

/// The runtime, hand-written.
const RUNTIME: &str = include_str!("runtime.js");

/// The module: loading, the runtime, then a codec for each record and enum and a function for each function.
pub fn module(interface: &Interface, loading: Loading) -> String {
    let mut out = format!("// {GENERATED}\n\n{}\n{RUNTIME}", loader(loading));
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
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&function_body(function));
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
        Type::Record(name) | Type::Enum(name) | Type::Plain(name) => name.clone(),
        Type::Object(_) | Type::Callback(_) => unreachable!("the backend refuses these"),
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
        Type::Record(name) | Type::Enum(name) => format!("read{name}(reader)"),
        Type::Object(_) | Type::Callback(_) => unreachable!("the backend refuses these"),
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
        Type::Record(name) | Type::Enum(name) => format!("write{name}(writer, {value});"),
        Type::Object(_) | Type::Callback(_) => unreachable!("the backend refuses these"),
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
        "const read{name} = (reader) => Object.freeze({{ {} }});\n\n\
         function write{name}(writer, value) {{\n{writes}}}\n",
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
        "function read{name}(reader) {{\n  switch (reader.u32()) {{\n{reads}    default: throw new Error(\"not a variant of {name}\");\n  }}\n}}\n\n\
         function write{name}(writer, value) {{\n  switch (value.tag) {{\n{writes}    default: throw new Error(\"not a variant of {name}\");\n  }}\n}}\n"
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

fn function_declaration(function: &Function) -> String {
    let params: Vec<String> = (function.params.iter())
        .map(|p| format!("{}: {}", camel_case(&p.name), ts_type(&p.ty)))
        .collect();
    let returns = function.returns.as_ref().map_or("void".to_owned(), ts_type);
    format!(
        "{}export function {}({}): {returns};\n",
        jsdoc(&function.docs, ""),
        camel_case(&function.name),
        params.join(", ")
    )
}

fn function_body(function: &Function) -> String {
    let mut args: Vec<String> = (function.params.iter())
        .filter(|p| p.ty.is_direct())
        .map(|p| {
            let name = camel_case(&p.name);
            match p.ty {
                Type::Scalar(Scalar::Bool) => format!("{name} ? 1 : 0"),
                _ => name,
            }
        })
        .collect();
    let buffered: Vec<_> = (function.params.iter())
        .filter(|p| !p.ty.is_direct())
        .collect();
    if !buffered.is_empty() {
        args.push("writer.block, writer.length".to_owned());
    }
    let call = format!("wasm.{}({})", export_name(function), args.join(", "));
    let result = match (&function.throws, &function.returns) {
        (Some(_), returns) => {
            let value = returns
                .as_ref()
                .map_or(String::new(), |ty| format!(" return {};", read(ty)));
            format!(
                "{}take({call}, (reader) => {{ if (reader.bool()) throw new Error(reader.string());{value} }});",
                if returns.is_some() { "return " } else { "" }
            )
        }
        (None, None) => format!("{call};"),
        (None, Some(Type::Scalar(Scalar::Bool))) => format!("return {call} !== 0;"),
        // Wasm gives `u32` and `u64` as signed numbers.
        (None, Some(Type::Scalar(Scalar::U32))) => format!("return {call} >>> 0;"),
        (None, Some(Type::Scalar(Scalar::U64))) => format!("return BigInt.asUintN(64, {call});"),
        (None, Some(Type::Scalar(_) | Type::Plain(_))) => format!("return {call};"),
        (None, Some(Type::String)) => {
            format!("return takeText({call});")
        }
        (None, Some(Type::Bytes)) => {
            format!("return take({call}, (reader) => reader.wholeBytes());")
        }
        (None, Some(ty)) => format!("return take({call}, (reader) => {});", read(ty)),
    };
    let params: Vec<String> = (function.params.iter())
        .map(|p| camel_case(&p.name))
        .collect();
    let mut out = format!(
        "export function {}({}) {{\n",
        camel_case(&function.name),
        params.join(", ")
    );
    if buffered.is_empty() {
        out.push_str(&format!("  {result}\n"));
    } else {
        let writes: String = (buffered.iter())
            .map(|p| format!("    {}\n", write(&p.ty, &camel_case(&p.name), 0)))
            .collect();
        out.push_str(&format!(
            "  const writer = new Writer();\n  try {{\n{writes}    {result}\n  }} finally {{\n    writer.end();\n  }}\n"
        ));
    }
    out.push_str("}\n");
    out
}
