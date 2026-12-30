//! The JavaScript module and its TypeScript declarations.

use super::{GENERATED, WASM_BINDGEN_MODULE, export_name};
use crate::model::{Function, Interface, Record, Scalar, Type};
use crate::naming::{camel_case, rust_scalar};

/// The runtime, hand-written.
const RUNTIME: &str = include_str!("runtime.js");

/// The module: loading, the runtime, then a reader and writer for each record and a function for each function.
pub fn module(interface: &Interface) -> String {
    let mut out = format!(
        "// {GENERATED}\n\n\
         import init, {{ initSync as bindgenInitSync }} from \"{WASM_BINDGEN_MODULE}\";\n\n\
         export * from \"{WASM_BINDGEN_MODULE}\";\n\n\
         /** Loads the wasm module, once. */\n\
         export default async function load(module) {{\n  \
           const exports = await init(module);\n  wasm = exports;\n  return exports;\n}}\n\n\
         /** Loads the wasm module from bytes or a compiled module, at once. */\n\
         export function initSync(module) {{\n  \
           const exports = bindgenInitSync(module);\n  wasm = exports;\n  return exports;\n}}\n\n{RUNTIME}"
    );
    for record in &interface.records {
        out.push('\n');
        out.push_str(&record_codec(record));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&function_body(function));
    }
    out
}

/// The declarations: the types of what `wasm-bindgen` makes, then the records and functions.
pub fn declarations(interface: &Interface) -> String {
    let mut out = format!(
        "// {GENERATED}\n\n\
         export * from \"{WASM_BINDGEN_MODULE}\";\n\
         export {{ default }} from \"{WASM_BINDGEN_MODULE}\";\n"
    );
    for record in &interface.records {
        out.push('\n');
        out.push_str(&record_declaration(record));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&function_declaration(function));
    }
    out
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

/// How `scalar` is written in TypeScript.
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
        Type::Record(name) => name.clone(),
        _ => unreachable!("the backend refuses the other types"),
    }
}

/// The reader and writer method of a number or boolean, or the function of a record.
fn codec(ty: &Type, read: bool) -> String {
    match ty {
        Type::Scalar(scalar) => rust_scalar(*scalar).to_owned(),
        Type::Record(name) => format!("{}{name}", if read { "read" } else { "write" }),
        _ => unreachable!("the backend refuses the other types"),
    }
}

/// How a field or parameter is read from the reader, as an expression.
fn read(ty: &Type) -> String {
    match ty {
        Type::Scalar(_) => format!("reader.{}()", codec(ty, true)),
        _ => format!("{}(reader)", codec(ty, true)),
    }
}

/// How `value` is written to the writer, as a statement.
fn write(ty: &Type, value: &str) -> String {
    match ty {
        Type::Scalar(_) => format!("writer.{}({value});", codec(ty, false)),
        _ => format!("{}(writer, {value});", codec(ty, false)),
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
                write(&f.ty, &format!("value.{}", camel_case(&f.name)))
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
    let buffered: Vec<_> = function
        .params
        .iter()
        .filter(|p| !p.ty.is_direct())
        .collect();
    if !buffered.is_empty() {
        args.push("wire".to_owned());
    }
    let call = format!("wasm.{}({})", export_name(function), args.join(", "));
    let result = match &function.returns {
        None => format!("{call};"),
        Some(Type::Scalar(Scalar::Bool)) => format!("return {call} !== 0;"),
        Some(Type::Scalar(_)) => format!("return {call};"),
        Some(ty) => format!("return take({call}, (reader) => {});", read(ty)),
    };
    let params: Vec<String> = function
        .params
        .iter()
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
            .map(|p| format!(" {}", write(&p.ty, &camel_case(&p.name))))
            .collect();
        out.push_str(&format!(
            "  const wire = pass((writer) => {{{writes} }});\n  try {{\n    {result}\n  }} finally {{\n    wasm.penta_web_buffer_free(wire);\n  }}\n"
        ));
    }
    out.push_str("}\n");
    out
}
