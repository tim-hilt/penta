//! The Rust side: `extern "C"` functions that call the core's real functions,
//! over the encoding and decoding of the core's types that the backends share.

use super::{GENERATED, RUNTIME, exports, release_function};
use crate::codec::{
    Direct, Export, WIRE, direct, enum_impls, param_type, plain_impl, record_impls, rust_type,
};
use crate::model::{Interface, MemberKind, Object, Scalar, Type};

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
    for object in &interface.objects {
        out.push('\n');
        out.push_str(&release(object));
    }
    for export in exports(interface) {
        out.push('\n');
        out.push_str(&extern_function(interface, &export));
    }
    out
}

/// What the object's core type must be, which the compiler checks (the table of objects is
/// shared, and the core's types are shared between threads elsewhere), and the function
/// that gives up a handle of it, which JavaScript calls once for each.
fn release(object: &Object) -> String {
    let core = &object.rust;
    format!(
        "const _: fn() = || {{\n    fn assert_send_sync<T: Send + Sync + 'static>() {{}}\n    assert_send_sync::<{core}>();\n}};\n\n\
         #[unsafe(no_mangle)]\npub extern \"C\" fn {}(handle: u32) {{\n    runtime::release(handle);\n}}\n",
        release_function(object),
    )
}

/// The wasm export of a function or member: numbers, booleans and enums without fields are
/// parameters and the result as they are, the rest is in the block at `__wire` and
/// in the block given back. A method or getter is given the handle of its object first.
fn extern_function(interface: &Interface, export: &Export) -> String {
    let function = export.function;
    let directs = export.direct_params(Scalar::U32);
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
    let arguments = arguments.join(", ");
    let call = match export.member {
        None => format!("{}({arguments})", function.rust),
        Some((object, MemberKind::Constructor)) => {
            // The core's function gives the object itself, shared from here on.
            let call = format!("{}::{}({arguments})", object.rust, function.rust);
            match function.throws {
                Some(_) => format!("{call}.map(std::sync::Arc::new)"),
                None => format!("std::sync::Arc::new({call})"),
            }
        }
        Some((object, _)) => {
            // A clone for the call: a release meanwhile cannot free it.
            body.push_str(&format!(
                "    let __self = runtime::share::<{}>(handle);\n",
                object.rust
            ));
            format!("__self.{}({arguments})", function.rust)
        }
    };
    let name = &export.name;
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
