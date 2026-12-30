//! The Swift side: the callers' names and types, over the C functions. All of
//! it is internal, so that what a target doesn't use is stripped from it.

use super::{GENERATED, MODULE, RUNTIME_SWIFT, c_function, camel_case, doc_comment, swift_type};
use crate::check::lower_first;
use crate::model::{Enumeration, Field, Function, Interface, Record, Type, Variant};

pub fn swift(interface: &Interface) -> String {
    let mut out =
        format!("// {GENERATED}\n\nimport Foundation\nimport {MODULE}\n\n{RUNTIME_SWIFT}");
    for record in &interface.records {
        out.push('\n');
        out.push_str(&struct_of(record));
    }
    for enumeration in &interface.enums {
        out.push('\n');
        out.push_str(&enum_of(enumeration, "Equatable, Hashable, Sendable"));
    }
    for error in &interface.errors {
        out.push('\n');
        out.push_str(&enum_of(error, "Error, Equatable, Hashable, Sendable"));
    }
    for function in &interface.functions {
        out.push('\n');
        out.push_str(&func_of(function));
    }
    out
}

/// `try Type.read(from: &reader)`
fn read(ty: &Type) -> String {
    format!("try {}.read(from: &reader)", swift_type(ty))
}

fn struct_of(record: &Record) -> String {
    let name = &record.name;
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
    let writes: String = (record.fields.iter())
        .map(|f| format!("        self.{}.write(to: &writer)\n", camel_case(&f.name)))
        .collect();
    let reads: Vec<String> = (record.fields.iter())
        .map(|f| format!("{}: {}", camel_case(&f.name), read(&f.ty)))
        .collect();
    out.push_str(&format!(
        "}}\n\nextension {name}: Wire {{\n    func write(to writer: inout WireWriter) {{\n{writes}    }}\n\n\
         \x20   static func read(from reader: inout WireReader) throws -> {name} {{\n        {name}({})\n    }}\n}}\n",
        reads.join(", "),
    ));
    out
}

fn enum_of(enumeration: &Enumeration, conformances: &str) -> String {
    let name = &enumeration.name;
    let count = enumeration.variants.len();
    let mut out = doc_comment(&enumeration.docs, "");
    out.push_str(&format!("enum {name}: {conformances} {{\n"));
    for variant in &enumeration.variants {
        out.push_str(&doc_comment(&variant.docs, "    "));
        out.push_str(&format!("    case {}{}\n", case(variant), labels(variant)));
    }
    let writes: String = (enumeration.variants.iter().enumerate())
        .map(|(index, variant)| write_case(index, variant))
        .collect();
    let reads: String = (enumeration.variants.iter().enumerate())
        .map(|(index, variant)| {
            let values: Vec<String> = (variant.fields.iter())
                .map(|f| format!("{}: {}", camel_case(&f.name), read(&f.ty)))
                .collect();
            let arguments = if values.is_empty() {
                String::new()
            } else {
                format!("({})", values.join(", "))
            };
            format!(
                "        case {index}: return .{}{arguments}\n",
                case(variant)
            )
        })
        .collect();
    out.push_str(&format!(
        "}}\n\nextension {name}: Wire {{\n    func write(to writer: inout WireWriter) {{\n        switch self {{\n{writes}        }}\n    }}\n\n\
         \x20   static func read(from reader: inout WireReader) throws -> {name} {{\n        switch try reader.getVariant(below: {count}) {{\n{reads}\
         \x20       default: throw WireMalformed.badTag\n        }}\n    }}\n}}\n"
    ));
    out
}

/// The name of the variant's case in Swift.
fn case(variant: &Variant) -> String {
    camel_case(&lower_first(&variant.name))
}

/// `(a: Int, b: String)`, or nothing for a variant without fields.
fn labels(variant: &Variant) -> String {
    if variant.fields.is_empty() {
        return String::new();
    }
    let fields: Vec<String> = (variant.fields.iter())
        .map(|f| format!("{}: {}", camel_case(&f.name), swift_type(&f.ty)))
        .collect();
    format!("({})", fields.join(", "))
}

/// A case's arm of the writing: its index, then its fields, bound as `field0`, `field1`, …
fn write_case(index: usize, variant: &Variant) -> String {
    let bound: Vec<String> = (0..variant.fields.len())
        .map(|i| format!("field{i}"))
        .collect();
    let pattern = if bound.is_empty() {
        format!(".{}", case(variant))
    } else {
        format!("let .{}({})", case(variant), bound.join(", "))
    };
    let mut out =
        format!("        case {pattern}:\n            UInt32({index}).write(to: &writer)\n");
    for field in &bound {
        out.push_str(&format!("            {field}.write(to: &writer)\n"));
    }
    out
}

fn func_of(function: &Function) -> String {
    let params: Vec<String> = (function.params.iter())
        .map(|p| format!("{}: {}", camel_case(&p.name), swift_type(&p.ty)))
        .collect();
    let throws = if function.throws.is_some() {
        " throws"
    } else {
        ""
    };
    let returns = function
        .returns
        .as_ref()
        .map_or(String::new(), |ty| format!(" -> {}", swift_type(ty)));
    let mut body = String::new();
    let buffered: Vec<&Field> = function
        .params
        .iter()
        .filter(|p| !p.ty.is_scalar())
        .collect();
    if !buffered.is_empty() {
        body.push_str("    var __writer = WireWriter()\n");
    }
    for param in &buffered {
        body.push_str(&format!(
            "    {}.write(to: &__writer)\n",
            camel_case(&param.name)
        ));
    }
    let mut arguments: Vec<String> = (function.params.iter())
        .filter(|p| p.ty.is_scalar())
        .map(|p| camel_case(&p.name))
        .collect();
    let c = c_function(&function.name);
    let call = if buffered.is_empty() {
        format!("{c}({})", arguments.join(", "))
    } else {
        arguments.extend(["$0".to_owned(), "$1".to_owned()]);
        format!("__writer.withBytes {{ {c}({}) }}", arguments.join(", "))
    };
    let result = match (&function.throws, &function.returns) {
        (Some(error), Some(_)) => format!("try takeThrowing({call}, {error}.self)"),
        (Some(error), None) => format!("try takeThrowingVoid({call}, {error}.self)"),
        (None, Some(Type::String)) => format!("takeText({call})"),
        (None, Some(Type::Bytes)) => format!("takeBytes({call})"),
        (None, Some(ty)) if !ty.is_scalar() => format!("take({call})"),
        _ => call,
    };
    let keyword = if function.returns.is_some() {
        "return "
    } else {
        ""
    };
    body.push_str(&format!("    {keyword}{result}\n"));
    format!(
        "{}func {}({}){throws}{returns} {{\n{body}}}\n",
        doc_comment(&function.docs, ""),
        camel_case(&function.name),
        params.join(", "),
    )
}
