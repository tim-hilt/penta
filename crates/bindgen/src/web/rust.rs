//! The Rust side: `extern "C"` functions that call the core's real functions,
//! over the encoding and decoding of the core's types that the backends share.

use super::{GENERATED, RUNTIME, export_name};
use crate::codec::{
    Direct, WIRE, direct, enum_impls, param_type, plain_impl, record_impls, rust_type,
};
use crate::model::{Function, Interface, Type};

/// The source of the module that `penta-web` includes: the runtime, then the glue.
/// Errors are not encoded: JavaScript gets the message of the core's error, so the
/// glue asks the error for its `Display`.
pub fn glue(interface: &Interface) -> String {
    let mut out = format!(
        "// {GENERATED}\n\n#[allow(dead_code, clippy::not_unsafe_ptr_arg_deref)]\npub mod runtime {{\n{WIRE}\n{RUNTIME}}}\n\n\
         #[allow(unused_imports)]\nuse runtime::{{Decode, Encode, Malformed, Reader, Writer}};\n"
    );
    for record in &interface.records {
        out.push('\n');
        out.push_str(&record_impls(record));
    }
    for enumeration in &interface.enums {
        out.push('\n');
        out.push_str(&enum_impls(enumeration));
    }
    for enumeration in interface.enums.iter().filter(|e| e.is_plain()) {
        out.push('\n');
        out.push_str(&plain_impl(enumeration));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&export(interface, function));
    }
    out
}

/// The wasm export of a function: numbers, booleans and enums without fields are
/// parameters and the result as they are, the rest is in the block at `__wire` and
/// in the block given back.
fn export(interface: &Interface, function: &Function) -> String {
    let directs: Vec<(&str, Direct)> = (function.params.iter())
        .filter_map(|p| direct(&p.ty).map(|direct| (p.name.as_str(), direct)))
        .collect();
    let mut params: Vec<String> = (directs.iter())
        .map(|(name, direct)| format!("{name}: {}", direct.rust_type()))
        .collect();
    let mut body = String::new();
    for (name, direct) in &directs {
        if let Direct::Index(enumeration) = direct {
            body.push_str(&format!(
                "    let {name}: {} = runtime::Plain::from_index({name});\n",
                interface.rust_path(enumeration)
            ));
        }
    }
    if function.takes_buffer() {
        params.push("__wire: *const u8".to_owned());
        params.push("__wire_len: u32".to_owned());
        body.push_str("    let mut __args = Reader::of_block(__wire, __wire_len);\n");
    }
    for param in function.params.iter().filter(|p| !p.ty.is_direct()) {
        body.push_str(&format!(
            "    let {}: {} = __args.arg();\n",
            param.name,
            param_type(interface, &param.ty)
        ));
    }
    let arguments: Vec<&str> = function.params.iter().map(|p| p.name.as_str()).collect();
    let call = format!("{}({})", function.rust, arguments.join(", "));
    let name = export_name(function);
    let params = params.join(", ");
    let value = (function.returns.as_ref()).map_or("()".to_owned(), |ty| rust_type(interface, ty));
    let finish = match (&function.throws, &function.returns) {
        (Some(error), _) => {
            body.push_str(&format!(
                "    let __value: Result<{value}, {}> = {call};\n",
                interface.rust_path(error)
            ));
            throwing()
        }
        (None, returns) => {
            body.push_str(&format!("    let __value: {value} = {call};\n"));
            match returns {
                None => String::new(),
                Some(ty) => match direct(ty) {
                    Some(Direct::Index(_)) => "    runtime::Plain::index(&__value)\n".to_owned(),
                    Some(Direct::Number(_)) => "    __value\n".to_owned(),
                    None => encoding(ty),
                },
            }
        }
    };
    let returns = match (&function.throws, function.returns.as_ref().map(direct)) {
        (None, None) => String::new(),
        (None, Some(Some(direct))) => format!(" -> {}", direct.rust_type()),
        _ => " -> *mut u8".to_owned(),
    };
    format!(
        "#[unsafe(no_mangle)]\npub extern \"C\" fn {name}({params}){returns} {{\n{body}{finish}}}\n"
    )
}

/// What a function gives back that is not a number. Text and bytes are the whole block.
fn encoding(ty: &Type) -> String {
    match ty {
        Type::String => "    runtime::give(__value.into_bytes())\n".to_owned(),
        Type::Bytes => "    runtime::give(__value)\n".to_owned(),
        _ => "    let mut __out = Writer::new();\n    Encode::encode(&__value, &mut __out);\n    __out.give()\n".to_owned(),
    }
}

/// A result starts with 0 and the value, or 1 and the message of the error.
fn throwing() -> String {
    "    let mut __out = Writer::new();\n    match &__value {\n        Ok(value) => {\n            Encode::encode(&0u8, &mut __out);\n            Encode::encode(value, &mut __out);\n        }\n        Err(error) => {\n            Encode::encode(&1u8, &mut __out);\n            Encode::encode(&error.to_string(), &mut __out);\n        }\n    }\n    __out.give()\n".to_owned()
}
