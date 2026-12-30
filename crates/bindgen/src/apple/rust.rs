//! The Rust side: `extern "C"` functions that call the core's real functions.

use super::{GENERATED, c_function, rust_scalar};
use crate::model::{Function, Interface, Record, Type};

/// The source of the module that `penta-bindings` includes.
pub fn rust_glue(interface: &Interface) -> String {
    let mut out = format!("// {GENERATED}\n");
    for record in &interface.records {
        out.push('\n');
        out.push_str(&raw_record(record));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&extern_function(function));
    }
    out
}

fn rust_type(ty: &Type) -> String {
    match ty {
        Type::Scalar(scalar) => rust_scalar(*scalar).to_owned(),
        Type::Record(name) => raw_name(name),
    }
}

/// The struct that crosses the boundary, as opposed to the core's own.
fn raw_name(record: &str) -> String {
    format!("{record}Raw")
}

/// The C-compatible struct of `record`, and its conversions from and into the
/// core's struct. Written with every field named, so that the core's struct
/// and the interface must agree.
fn raw_record(record: &Record) -> String {
    let raw = raw_name(&record.name);
    let core = &record.rust;
    let names: Vec<&str> = record.fields.iter().map(|f| f.name.as_str()).collect();
    let fields: String = (record.fields.iter())
        .map(|f| format!("    pub {}: {},\n", f.name, rust_type(&f.ty)))
        .collect();
    let take: String = (names.iter())
        .map(|name| format!("            {name}: raw.{name},\n"))
        .collect();
    format!(
        "#[repr(C)]\npub struct {raw} {{\n{fields}}}\n\n\
         impl From<{core}> for {raw} {{\n    fn from(core: {core}) -> Self {{\n\
         \x20       let {core} {{ {names} }} = core;\n        Self {{ {names} }}\n    }}\n}}\n\n\
         impl From<{raw}> for {core} {{\n    fn from(raw: {raw}) -> Self {{\n        Self {{\n{take}        }}\n    }}\n}}\n",
        names = names.join(", "),
    )
}

fn extern_function(function: &Function) -> String {
    let params: Vec<String> = (function.params.iter())
        .map(|p| format!("{}: {}", p.name, rust_type(&p.ty)))
        .collect();
    let arguments: Vec<String> = (function.params.iter())
        .map(|p| match p.ty {
            Type::Scalar(_) => p.name.clone(),
            Type::Record(_) => format!("{}.into()", p.name),
        })
        .collect();
    let (returns, convert) = match &function.returns {
        None => (String::new(), ""),
        Some(ty @ Type::Scalar(_)) => (format!(" -> {}", rust_type(ty)), ""),
        Some(ty @ Type::Record(_)) => (format!(" -> {}", rust_type(ty)), ".into()"),
    };
    format!(
        "#[unsafe(no_mangle)]\npub extern \"C\" fn {}({}){returns} {{\n    {}({}){convert}\n}}\n",
        c_function(&function.name),
        params.join(", "),
        function.rust,
        arguments.join(", "),
    )
}
