//! The Swift side: the callers' names and types, over the C functions. All of
//! it is internal, so that what a target doesn't use is stripped from it.

use super::{GENERATED, MODULE, c_function, c_record, camel_case, doc_comment, swift_type};
use crate::model::{Field, Function, Interface, Record, Type};

pub fn swift(interface: &Interface) -> String {
    let mut out = format!("// {GENERATED}\n\nimport {MODULE}\n");
    for record in &interface.records {
        out.push('\n');
        out.push_str(&struct_of(record));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&func_of(function));
    }
    out
}

/// The struct, and its conversions from and to the C struct, private to the file.
fn struct_of(record: &Record) -> String {
    let name = &record.name;
    let c = c_record(name);
    let mut out = doc_comment(&record.docs, "");
    out.push_str(&format!(
        "struct {name}: Equatable, Hashable, Sendable {{\n"
    ));
    for field in &record.fields {
        out.push_str(&doc_comment(&field.docs, "    "));
        out.push_str(&format!(
            "    var {}: {}\n",
            camel_case(&field.name),
            swift_type(&field.ty)
        ));
    }
    let from_c: Vec<String> = (record.fields.iter())
        .map(|f| format!("{}: raw.{}", camel_case(&f.name), f.name))
        .collect();
    let to_c: Vec<String> = (record.fields.iter())
        .map(|f| format!("{}: {}", f.name, camel_case(&f.name)))
        .collect();
    out.push_str(&format!(
        "}}\n\nextension {name} {{\n    fileprivate init(_ raw: {c}) {{\n        self.init({})\n    }}\n\n    fileprivate var raw: {c} {{\n        {c}({})\n    }}\n}}\n",
        from_c.join(", "),
        to_c.join(", "),
    ));
    out
}

fn func_of(function: &Function) -> String {
    let params: Vec<String> = (function.params.iter())
        .map(|p| format!("{}: {}", camel_case(&p.name), swift_type(&p.ty)))
        .collect();
    let returns = function
        .returns
        .as_ref()
        .map_or(String::new(), |ty| format!(" -> {}", swift_type(ty)));
    let call = format!(
        "{}({})",
        c_function(&function.name),
        arguments(&function.params)
    );
    let body = match &function.returns {
        Some(Type::Record(name)) => format!("{name}({call})"),
        _ => call,
    };
    format!(
        "{}func {}({}){returns} {{\n    {body}\n}}\n",
        doc_comment(&function.docs, ""),
        camel_case(&function.name),
        params.join(", "),
    )
}

/// What the C function is called with.
fn arguments(params: &[Field]) -> String {
    let arguments: Vec<String> = (params.iter())
        .map(|p| match p.ty {
            Type::Scalar(_) => camel_case(&p.name),
            Type::Record(_) => format!("{}.raw", camel_case(&p.name)),
        })
        .collect();
    arguments.join(", ")
}
