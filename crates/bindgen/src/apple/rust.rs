//! The Rust side: encoding and decoding of the core's types, and `extern "C"`
//! functions that call the core's real functions.

use super::{
    Direct, Export, GENERATED, RUNTIME_RUST, direct, exports, release_function, retain_function,
    rust_type, snake_case,
};
use crate::model::{
    Callback, Enumeration, Field, Function, Interface, MemberKind, Object, Record, Type, Variant,
};

/// The source of the module that `penta-bindings` includes: the runtime, then the glue.
pub fn rust_glue(interface: &Interface) -> String {
    let mut out = format!(
        "// {GENERATED}\n\n#[allow(dead_code, clippy::not_unsafe_ptr_arg_deref)]\npub mod runtime {{\n{RUNTIME_RUST}}}\n\n\
         #[allow(unused_imports)]\nuse runtime::{{Decode, Encode, Malformed, Reader, Writer}};\n"
    );
    for record in &interface.records {
        out.push('\n');
        out.push_str(&record_impls(record));
    }
    for enumeration in interface.enums.iter().chain(&interface.errors) {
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
    for export in exports(interface) {
        out.push('\n');
        out.push_str(&extern_function(interface, &export));
    }
    out
}

/// What the object's core type must be to be shared between threads, which the
/// compiler checks; the function that gives up a handle, which Swift calls
/// when its last reference goes; and the one that adds a reference for Rust to
/// take over, which Swift calls for an object that a callback gives back.
fn release(object: &Object) -> String {
    let core = &object.rust;
    format!(
        "const _: fn() = || {{\n    fn assert_send_sync<T: Send + Sync>() {{}}\n    assert_send_sync::<{core}>();\n}};\n\n\
         #[unsafe(no_mangle)]\npub extern \"C\" fn {}(handle: u64) {{\n    runtime::release::<{core}>(handle);\n}}\n\n\
         #[unsafe(no_mangle)]\npub extern \"C\" fn {}(handle: u64) {{\n    runtime::retain::<{core}>(handle);\n}}\n",
        release_function(object),
        retain_function(object),
    )
}

/// A callback in Swift, as the core's trait: a proxy of Swift's handle and vtable
/// (the C struct of the functions that Swift gives), which calls Swift's method
/// for each of the trait's, and gives the handle up when it is dropped. It is
/// in a module of its own, so that its names cannot clash with the interface's.
fn proxy(interface: &Interface, callback: &Callback) -> String {
    let core = &callback.rust;
    let module = format!("{}_callback", snake_case(&callback.name));
    let fields: String = (callback.methods.iter())
        .map(|m| format!("        {}: runtime::Method,\n", m.name))
        .collect();
    let methods: String = (callback.methods.iter())
        .map(|method| proxy_method(interface, method))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "mod {module} {{\n    #[allow(unused_imports)]\n    use super::runtime::{{self, Decode, Encode, Malformed, Reader, Writer}};\n\n\
         \x20   /// The functions that Swift gives for the callback; see the C header.\n\
         \x20   #[repr(C)]\n    struct VTable {{\n        release: extern \"C\" fn(handle: u64),\n{fields}    }}\n\n\
         \x20   /// Swift's object, for as long as Rust holds a reference.\n\
         \x20   struct Proxy {{\n        handle: u64,\n        vtable: &'static VTable,\n    }}\n\n\
         \x20   impl Drop for Proxy {{\n        fn drop(&mut self) {{\n            (self.vtable.release)(self.handle);\n        }}\n    }}\n\n\
         \x20   impl<'a> Decode<'a> for std::sync::Arc<dyn {core}> {{\n        fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {{\n\
         \x20           let handle = reader.read()?;\n\
         \x20           let vtable = runtime::vtable(reader.read()?);\n\
         \x20           Ok(std::sync::Arc::new(Proxy {{ handle, vtable }}))\n        }}\n    }}\n\n\
         \x20   impl {core} for Proxy {{\n{methods}    }}\n}}\n",
    )
}

/// A method of the trait, which writes its arguments, has Swift run the method
/// and reads what it gave back.
fn proxy_method(interface: &Interface, method: &Function) -> String {
    let params: String = (method.params.iter())
        .map(|p| format!(", {}: {}", p.name, rust_type(interface, &p.ty)))
        .collect();
    let value = method
        .returns
        .as_ref()
        .map_or("()".to_owned(), |ty| rust_type(interface, ty));
    let returns = match (&method.throws, value.as_str()) {
        (Some(error), _) => format!(" -> Result<{value}, {}>", interface.rust_path(error)),
        (None, "()") => String::new(),
        (None, _) => format!(" -> {value}"),
    };
    let writes: String = (method.params.iter())
        .map(|p| format!("            Encode::encode(&{}, &mut __args);\n", p.name))
        .collect();
    format!(
        "        fn {}(&self{params}){returns} {{\n            let mut __args = Writer::new();\n{writes}\
         \x20           runtime::call(self.vtable.{0}, self.handle, __args)\n        }}\n",
        method.name,
    )
}

/// Encoding and decoding of the core's struct. Written with every field named,
/// so that the core's struct and the interface must agree.
fn record_impls(record: &Record) -> String {
    let core = &record.rust;
    let names = names(&record.fields);
    let reads = reads(&record.fields, false);
    let writes = writes(&record.fields, "        ");
    format!(
        "impl Encode for {core} {{\n    #[allow(unused_variables)]\n    fn encode(&self, writer: &mut Writer) {{\n\
         \x20       let {core} {{ {names} }} = self;\n{writes}    }}\n}}\n\n\
         impl<'a> Decode<'a> for {core} {{\n    #[allow(unused_variables)]\n    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {{\n\
         \x20       Ok({core} {{ {reads} }})\n    }}\n}}\n",
    )
}

/// An enum's variants are numbered in the order of declaration.
fn enum_impls(enumeration: &Enumeration) -> String {
    let core = &enumeration.rust;
    let count = enumeration.variants.len();
    let encodes: String = (enumeration.variants.iter().enumerate())
        .map(|(index, variant)| encode_arm(core, index, variant))
        .collect();
    let decodes: String = (enumeration.variants.iter().enumerate())
        .map(|(index, variant)| {
            let path = format!("{core}::{}", variant.name);
            let value = if variant.fields.is_empty() {
                path
            } else if variant.tuple {
                format!("{path}({})", reads(&variant.fields, true))
            } else {
                format!("{path} {{ {} }}", reads(&variant.fields, false))
            };
            format!("            {index} => {value},\n")
        })
        .collect();
    format!(
        "impl Encode for {core} {{\n    #[allow(unused_variables)]\n    fn encode(&self, writer: &mut Writer) {{\n        match self {{\n{encodes}        }}\n    }}\n}}\n\n\
         impl<'a> Decode<'a> for {core} {{\n    #[allow(unused_variables)]\n    fn decode(reader: &mut Reader<'a>) -> Result<Self, Malformed> {{\n\
         \x20       Ok(match reader.variant({count})? {{\n{decodes}\
         \x20           _ => unreachable!(\"`variant` checks the index\"),\n        }})\n    }}\n}}\n",
    )
}

/// How a plain enum becomes a number and back, for where it crosses as one.
fn plain_impl(enumeration: &Enumeration) -> String {
    let core = &enumeration.rust;
    let from: String = (enumeration.variants.iter().enumerate())
        .map(|(index, v)| format!("            {index} => {core}::{},\n", v.name))
        .collect();
    let to: String = (enumeration.variants.iter().enumerate())
        .map(|(index, v)| format!("            {core}::{} => {index},\n", v.name))
        .collect();
    format!(
        "impl runtime::Plain for {core} {{\n    fn from_index(index: u32) -> Self {{\n        match index {{\n{from}\
         \x20           _ => unreachable!(\"Swift gives the index of a variant\"),\n        }}\n    }}\n\n\
         \x20   fn index(&self) -> u32 {{\n        match self {{\n{to}        }}\n    }}\n}}\n"
    )
}

fn encode_arm(core: &str, index: usize, variant: &Variant) -> String {
    let path = format!("{core}::{}", variant.name);
    if variant.fields.is_empty() {
        return format!("            {path} => writer.variant({index}),\n");
    }
    let pattern = match variant.tuple {
        true => format!("{path}({})", names(&variant.fields)),
        false => format!("{path} {{ {} }}", names(&variant.fields)),
    };
    format!(
        "            {pattern} => {{\n                writer.variant({index});\n{}            }}\n",
        writes(&variant.fields, "                "),
    )
}

fn names(fields: &[Field]) -> String {
    let names: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
    names.join(", ")
}

/// `name: reader.read()?` for each field, or only the reads for a tuple variant.
fn reads(fields: &[Field], tuple: bool) -> String {
    let reads: Vec<String> = (fields.iter())
        .map(|f| match tuple {
            true => "reader.read()?".to_owned(),
            false => format!("{}: reader.read()?", f.name),
        })
        .collect();
    reads.join(", ")
}

/// Statements that write the fields, bound by name, in order.
fn writes(fields: &[Field], indent: &str) -> String {
    (fields.iter())
        .map(|f| format!("{indent}Encode::encode({}, writer);\n", f.name))
        .collect()
}

fn extern_function(interface: &Interface, export: &Export) -> String {
    let function = export.function;
    let directs = export.direct_params();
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
        params.push("__wire_len: u64".to_owned());
        body.push_str("    let mut __args = Reader::from_raw(__wire, __wire_len);\n");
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
            format!("{}::{}({arguments})", object.rust, function.rust)
        }
        Some((object, _)) => {
            // Borrowed for the call: Swift keeps its reference until the call returns.
            body.push_str(&format!(
                "    let __self = runtime::borrow::<{}>(handle);\n",
                object.rust
            ));
            format!("__self.{}({arguments})", function.rust)
        }
    };
    // A constructor's core function gives the object itself, shared from here on.
    let call = match (export.member, &function.throws) {
        (Some((_, MemberKind::Constructor)), Some(_)) => {
            format!("{call}.map(std::sync::Arc::new)")
        }
        (Some((_, MemberKind::Constructor)), None) => format!("std::sync::Arc::new({call})"),
        _ => call,
    };
    let value = function
        .returns
        .as_ref()
        .map_or("()".to_owned(), |ty| rust_type(interface, ty));
    let (returns, finish) = match (&function.throws, &function.returns) {
        (Some(error), _) => {
            body.push_str(&format!(
                "    let __value: Result<{value}, {}> = {call};\n",
                interface.rust_path(error)
            ));
            ("runtime::Buffer", throwing())
        }
        (None, Some(ty)) if !ty.is_direct() => {
            body.push_str(&format!("    let __value: {value} = {call};\n"));
            ("runtime::Buffer", encoding(ty))
        }
        (None, returns) => {
            body.push_str(&format!("    let __value: {value} = {call};\n"));
            let number = returns
                .as_ref()
                .map(|ty| direct(ty).expect("a buffer was handled above"));
            let ty = number.map_or(String::new(), |number| {
                format!(" -> {}", number.rust_type())
            });
            let result = match number {
                Some(Direct::Index(_)) => "runtime::Plain::index(&__value)",
                _ => "__value",
            };
            return format!(
                "#[unsafe(no_mangle)]\npub extern \"C\" fn {}({}){ty} {{\n{body}    {result}\n}}\n",
                export.c_name,
                params.join(", "),
            );
        }
    };
    format!(
        "#[unsafe(no_mangle)]\npub extern \"C\" fn {}({}) -> {returns} {{\n{body}{finish}}}\n",
        export.c_name,
        params.join(", "),
    )
}

/// What a function gives back that is not a scalar. Text and bytes are the whole buffer.
fn encoding(ty: &Type) -> &'static str {
    match ty {
        Type::String => "    runtime::Buffer::of(__value.into_bytes())\n",
        Type::Bytes => "    runtime::Buffer::of(__value)\n",
        _ => {
            "    let mut __out = Writer::new();\n    Encode::encode(&__value, &mut __out);\n    __out.finish()\n"
        }
    }
}

/// A parameter's type: text and bytes are borrowed, also in optionals and lists.
fn param_type(interface: &Interface, ty: &Type) -> String {
    match ty {
        Type::String => "&str".to_owned(),
        Type::Bytes => "&[u8]".to_owned(),
        Type::Optional(inner) => format!("Option<{}>", param_type(interface, inner)),
        Type::List(inner) => format!("Vec<{}>", param_type(interface, inner)),
        _ => rust_type(interface, ty),
    }
}

/// A result starts with 0 and the value, or 1 and the error.
fn throwing() -> &'static str {
    "    let mut __out = Writer::new();\n    match &__value {\n        Ok(value) => {\n            Encode::encode(&0u8, &mut __out);\n            Encode::encode(value, &mut __out);\n        }\n        Err(error) => {\n            Encode::encode(&1u8, &mut __out);\n            Encode::encode(error, &mut __out);\n        }\n    }\n    __out.finish()\n"
}
