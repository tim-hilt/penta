//! The Rust side: encoding and decoding of the core's records, and `extern "C"`
//! functions that call the core's real functions.

use super::{GENERATED, export_name};
use crate::model::{Function, Interface, Record, Type};
use crate::naming::rust_scalar;

/// The runtime, hand-written and with all the `unsafe` code.
const RUNTIME: &str = include_str!("runtime.rs");

/// The source of the module that `penta-web` includes: the runtime, then the glue.
pub fn glue(interface: &Interface) -> String {
    let mut out = format!(
        "// {GENERATED}\n\n#[allow(dead_code, clippy::not_unsafe_ptr_arg_deref)]\npub mod runtime {{\n{RUNTIME}}}\n\n\
         #[allow(unused_imports)]\nuse runtime::{{Decode, Encode, Malformed, Reader, Writer}};\n"
    );
    for record in &interface.records {
        out.push('\n');
        out.push_str(&record_impls(record));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&export(interface, function));
    }
    out
}

/// How `ty` is written in Rust, with the core's types.
fn rust_type(interface: &Interface, ty: &Type) -> String {
    match ty {
        Type::Scalar(scalar) => rust_scalar(*scalar).to_owned(),
        Type::Record(name) => interface.rust_path(name).to_owned(),
        _ => unreachable!("the backend refuses the other types"),
    }
}

/// `Encode` and `Decode` of the core's struct, which name every field: a field that
/// is missing, of another type or renamed in the core fails to compile.
fn record_impls(record: &Record) -> String {
    let core = &record.rust;
    let names: Vec<&str> = record.fields.iter().map(|f| f.name.as_str()).collect();
    let writes: String = (names.iter())
        .map(|name| format!("        writer.write({name});\n"))
        .collect();
    let reads: Vec<String> = (names.iter())
        .map(|name| format!("{name}: reader.read()?"))
        .collect();
    format!(
        "impl Encode for {core} {{\n    fn encode(&self, writer: &mut Writer) {{\n        let {core} {{ {} }} = self;\n{writes}    }}\n}}\n\n\
         impl Decode for {core} {{\n    fn decode(reader: &mut Reader) -> Result<Self, Malformed> {{\n        Ok({core} {{ {} }})\n    }}\n}}\n",
        names.join(", "),
        reads.join(", "),
    )
}

/// The wasm export of a function: numbers and booleans are parameters and the
/// result as they are, the rest is in the block at `__wire` and in the block given back.
fn export(interface: &Interface, function: &Function) -> String {
    let mut params: Vec<String> = (function.params.iter())
        .filter(|p| p.ty.is_direct())
        .map(|p| format!("{}: {}", p.name, rust_type(interface, &p.ty)))
        .collect();
    let mut body = String::new();
    if function.takes_buffer() {
        params.push("__wire: *const u8".to_owned());
        body.push_str("    let mut __args = Reader::of_block(__wire);\n");
    }
    for param in function.params.iter().filter(|p| !p.ty.is_direct()) {
        body.push_str(&format!(
            "    let {}: {} = __args.arg();\n",
            param.name,
            rust_type(interface, &param.ty)
        ));
    }
    let arguments: Vec<&str> = function.params.iter().map(|p| p.name.as_str()).collect();
    let call = format!("{}({})", function.rust, arguments.join(", "));
    let name = export_name(function);
    let params = params.join(", ");
    let Some(returns) = &function.returns else {
        return format!(
            "#[unsafe(no_mangle)]\npub extern \"C\" fn {name}({params}) {{\n{body}    {call};\n}}\n"
        );
    };
    let value = rust_type(interface, returns);
    body.push_str(&format!("    let __value: {value} = {call};\n"));
    if returns.is_direct() {
        format!(
            "#[unsafe(no_mangle)]\npub extern \"C\" fn {name}({params}) -> {value} {{\n{body}    __value\n}}\n"
        )
    } else {
        format!(
            "#[unsafe(no_mangle)]\npub extern \"C\" fn {name}({params}) -> *mut u8 {{\n{body}    let mut __out = Writer::new();\n    __out.write(&__value);\n    __out.give()\n}}\n"
        )
    }
}
