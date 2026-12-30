//! The Rust side: `extern "C"` functions that call the core's real functions,
//! over the encoding and decoding of the core's types that the backends share.

use super::{
    GENERATED, IMPORT_MODULE, RUNTIME, callback_name, exports, import_name, release_function,
};
use crate::codec::{
    Direct, Export, WIRE, direct, enum_impls, param_type, plain_impl, record_impls, rust_type,
};
use crate::model::{Callback, Function, Interface, MemberKind, Object, Scalar, Type};
use crate::naming::{rust_scalar, snake_case};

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
    for callback in &interface.callbacks {
        out.push('\n');
        out.push_str(&proxy(interface, callback));
    }
    if !interface.imports.is_empty() {
        out.push('\n');
        out.push_str(&imports(interface));
    }
    if !interface.starts.is_empty() {
        out.push('\n');
        out.push_str(&start(interface));
    }
    for export in exports(interface) {
        out.push('\n');
        out.push_str(&extern_function(interface, &export));
    }
    out
}

/// The export that JavaScript calls once when it loads the module, which runs the core's functions
/// that are to run first.
fn start(interface: &Interface) -> String {
    let calls: String = (interface.starts.iter())
        .map(|path| format!("    {path}();\n"))
        .collect();
    format!(
        "#[unsafe(no_mangle)]\npub extern \"C\" fn {}() {{\n{calls}}}\n",
        super::START_EXPORT
    )
}

/// What a function that JavaScript implements is to Rust: its name in the wasm module, the
/// name that Rust calls it by, its parameters as written in Rust, and its result.
struct Host {
    link_name: String,
    name: String,
    params: String,
    returns: Option<String>,
}

/// A module `name` of the imports that `hosts` are, which are the wasm's imports from JavaScript.
/// Outside the browser nothing implements them, and calling one is a bug.
fn host_module(name: &str, hosts: &[Host]) -> String {
    let declared: String = (hosts.iter())
        .map(|host| {
            let returns = (host.returns.as_ref()).map_or(String::new(), |ty| format!(" -> {ty}"));
            format!(
                "        #[link_name = \"{}\"]\n        pub safe fn {}({}){returns};\n",
                host.link_name, host.name, host.params
            )
        })
        .collect();
    let stubs: String = (hosts.iter())
        .map(|host| {
            let returns = (host.returns.as_ref()).map_or(String::new(), |ty| format!(" -> {ty}"));
            format!(
                "    #[cfg(not(target_arch = \"wasm32\"))]\n    pub fn {}({}){returns} {{\n        unreachable!(\"JavaScript implements `{}`, which only runs in the browser\")\n    }}\n",
                host.name, host.params, host.link_name
            )
        })
        .collect();
    format!(
        "mod {name} {{\n    #![allow(unused_variables)]\n\n    #[cfg(target_arch = \"wasm32\")]\n    #[link(wasm_import_module = \"{IMPORT_MODULE}\")]\n    unsafe extern \"C\" {{\n{declared}    }}\n\n{stubs}}}\n"
    )
}

/// The functions of the client that the core calls, as Rust functions.
fn imports(interface: &Interface) -> String {
    let hosts: Vec<Host> = (interface.imports.iter())
        .map(|import| Host {
            link_name: import_name(import),
            name: import.name.clone(),
            params: scalar_params(import),
            returns: import.returns.as_ref().map(|ty| number_type(ty).to_owned()),
        })
        .collect();
    let mut out = host_module("imports", &hosts);
    for import in &interface.imports {
        let docs: String = (import.docs.lines())
            .map(|line| format!("/// {line}\n"))
            .collect();
        let params = scalar_params(import);
        let arguments: Vec<&str> = import.params.iter().map(|p| p.name.as_str()).collect();
        let returns = (import.returns.as_ref())
            .map_or(String::new(), |ty| format!(" -> {}", number_type(ty)));
        out.push_str(&format!(
            "\n{docs}pub fn {}({params}){returns} {{\n    imports::{0}({})\n}}\n",
            import.name,
            arguments.join(", ")
        ));
    }
    out
}

/// The parameters of an import, which are numbers.
fn scalar_params(function: &Function) -> String {
    let params: Vec<String> = (function.params.iter())
        .map(|p| format!("{}: {}", p.name, number_type(&p.ty)))
        .collect();
    params.join(", ")
}

fn number_type(ty: &Type) -> &'static str {
    match ty {
        Type::Scalar(scalar) => rust_scalar(*scalar),
        _ => unreachable!("the backend refuses what isn't a number"),
    }
}

/// A callback in JavaScript, as the core's trait: a proxy of JavaScript's handle, which calls
/// JavaScript's method for each of the trait's and gives the handle up when it is dropped. It is
/// in a module of its own, so that its names cannot clash with the interface's.
fn proxy(interface: &Interface, callback: &Callback) -> String {
    let core = &callback.rust;
    let module = format!("{}_callback", snake_case(&callback.name));
    let mut hosts = vec![Host {
        link_name: callback_name(callback, None),
        name: "release".to_owned(),
        params: "handle: u32".to_owned(),
        returns: None,
    }];
    hosts.extend(callback.methods.iter().map(|method| {
        let mut params = vec!["handle: u32".to_owned()];
        for p in method.params.iter().filter(|p| p.ty.is_direct()) {
            let ty = direct(&p.ty).expect("filtered").rust_type();
            params.push(format!("{}: {ty}", p.name));
        }
        if method.takes_buffer() {
            params.push("__wire: *const u8".to_owned());
            params.push("__wire_len: u32".to_owned());
        }
        Host {
            link_name: callback_name(callback, Some(method)),
            name: method.name.clone(),
            params: params.join(", "),
            returns: (method.returns.as_ref()).map(|ty| {
                direct(ty)
                    .expect("the backend refuses the rest")
                    .rust_type()
                    .to_owned()
            }),
        }
    }));
    let host = host_module("host", &hosts);
    let host: String = host.lines().map(|line| format!("    {line}\n")).collect();
    let methods: String = (callback.methods.iter())
        .map(|method| proxy_method(interface, method))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "mod {module} {{\n    #[allow(unused_imports)]\n    use super::runtime::{{self, Decode, Encode, Malformed, Reader, Writer}};\n\n{host}\n\
         \x20   /// JavaScript's object, for as long as Rust holds a reference.\n\
         \x20   struct Proxy {{\n        handle: u32,\n    }}\n\n\
         \x20   impl Drop for Proxy {{\n        fn drop(&mut self) {{\n            host::release(self.handle);\n        }}\n    }}\n\n\
         \x20   impl<'a> Decode<'a> for std::sync::Arc<dyn {core}> {{\n        fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {{\n\
         \x20           Ok(std::sync::Arc::new(Proxy {{ handle: reader.read()? }}))\n        }}\n    }}\n\n\
         \x20   impl {core} for Proxy {{\n{methods}    }}\n}}\n",
    )
}

/// A method of the trait, which has JavaScript run the method: numbers go as they are and the
/// rest in a block that JavaScript reads during the call.
fn proxy_method(interface: &Interface, method: &Function) -> String {
    let params: String = (method.params.iter())
        .map(|p| format!(", {}: {}", p.name, rust_type(interface, &p.ty)))
        .collect();
    let value = method.returns.as_ref();
    let returns = value.map_or(String::new(), |ty| {
        format!(" -> {}", rust_type(interface, ty))
    });
    let mut body = String::new();
    let mut arguments = vec!["self.handle".to_owned()];
    for p in method.params.iter().filter(|p| p.ty.is_direct()) {
        if let Some(Direct::Index(_)) = direct(&p.ty) {
            body.push_str(&format!(
                "            let {0} = runtime::Plain::index(&{0});\n",
                p.name
            ));
        }
        arguments.push(p.name.clone());
    }
    if method.takes_buffer() {
        body.push_str("            let mut __args = Writer::new();\n");
        for p in method.params.iter().filter(|p| !p.ty.is_direct()) {
            body.push_str(&format!(
                "            Encode::encode(&{}, &mut __args);\n",
                p.name
            ));
        }
        body.push_str("            let __wire = __args.into_bytes();\n");
        arguments.push("__wire.as_ptr()".to_owned());
        arguments.push("__wire.len() as u32".to_owned());
    }
    let call = format!("host::{}({})", method.name, arguments.join(", "));
    let finish = match value.and_then(direct) {
        Some(Direct::Index(_)) => {
            let ty = rust_type(interface, value.expect("matched"));
            format!(
                "            let __index = {call};\n            <{ty} as runtime::Plain>::from_index(__index)\n"
            )
        }
        _ => format!("            {call}\n"),
    };
    format!(
        "        fn {}(&self{params}){returns} {{\n{body}{finish}        }}\n",
        method.name
    )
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

/// What a function gives back that is not a number. Text and bytes are the whole block. An
/// optional that is nothing is no block at all, a null pointer, so that nothing is allocated for
/// it; one that is something is the block of the value.
fn encoding(ty: &Type) -> String {
    match ty {
        Type::Optional(inner) => {
            let value: String = (encoding(inner).lines())
                .map(|line| format!("        {line}\n"))
                .collect();
            format!(
                "    match __value {{\n        None => std::ptr::null_mut(),\n        Some(__value) => {{\n{value}        }}\n    }}\n"
            )
        }
        Type::String => "    runtime::give(__value.into_bytes())\n".to_owned(),
        Type::Bytes => "    runtime::give(__value)\n".to_owned(),
        _ => "    let mut __out = Writer::new();\n    Encode::encode(&__value, &mut __out);\n    __out.give()\n".to_owned(),
    }
}

/// A result starts with 0 and the value, or 1 and the message of the error.
fn throwing() -> String {
    "    let mut __out = Writer::new();\n    match &__value {\n        Ok(value) => {\n            Encode::encode(&0u8, &mut __out);\n            Encode::encode(value, &mut __out);\n        }\n        Err(error) => {\n            Encode::encode(&1u8, &mut __out);\n            Encode::encode(&error.to_string(), &mut __out);\n        }\n    }\n    __out.give()\n".to_owned()
}
