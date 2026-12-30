//! What the Rust glue of every backend shares (ADR-0049): the runtime's wire part,
//! and `Encode`, `Decode` and `Plain` for the core's records and enums, each
//! written with every field named, so that the core's struct and the interface must agree.

use crate::model::{
    Enumeration, Field, Function, Interface, Member, MemberKind, Object, Record, Scalar, Type,
    Variant,
};
use crate::naming::{rust_scalar, snake_case};

/// The runtime's part that every backend includes: the wire layout, `Reader` and `Writer`.
pub const WIRE: &str = include_str!("wire.rs");

#[cfg(test)]
#[allow(dead_code)]
mod wire {
    include!("wire.rs");
}
#[cfg(test)]
mod wire_tests;

/// What crosses as a number, not in a buffer: a number or boolean as it is, or the index of the
/// variant of an enum without fields (`u32`).
#[derive(Clone, Copy)]
pub enum Direct<'a> {
    Number(Scalar),
    Index(&'a str),
}

impl Direct<'_> {
    pub fn rust_type(self) -> &'static str {
        match self {
            Direct::Number(scalar) => rust_scalar(scalar),
            Direct::Index(_) => "u32",
        }
    }
}

/// A function that a client calls by name: a free function, or a member of an
/// object, which also gets the object's handle. All of them are called the same
/// way, so the outputs of a backend share this view.
pub struct Export<'a> {
    /// The name of the exported function, with the backend's prefix.
    pub name: String,
    pub function: &'a Function,
    /// For a member: its object and what it is.
    pub member: Option<(&'a Object, MemberKind)>,
}

impl Export<'_> {
    /// Whether the call is on an existing object: the handle comes first.
    pub fn takes_handle(&self) -> bool {
        matches!(
            self.member,
            Some((_, MemberKind::Method | MemberKind::Getter))
        )
    }

    /// What crosses as a number: the handle, of the number type `handle`, then the direct parameters.
    pub fn direct_params(&self, handle: Scalar) -> Vec<(String, Direct<'_>)> {
        let handle = self
            .takes_handle()
            .then(|| ("handle".to_owned(), Direct::Number(handle)));
        let directs = (self.function.params.iter())
            .filter_map(|p| direct(&p.ty).map(|direct| (p.name.clone(), direct)));
        handle.into_iter().chain(directs).collect()
    }
}

/// Every function of the interface that a client calls, free ones first, named with `prefix`.
pub fn exports<'a>(interface: &'a Interface, prefix: &str) -> Vec<Export<'a>> {
    let free = (interface.functions.iter()).map(|function| Export {
        name: format!("{prefix}{}", function.name),
        function,
        member: None,
    });
    let members = interface.objects.iter().flat_map(|object| {
        (object.members.iter()).map(move |Member { kind, function }| Export {
            name: member_export_name(prefix, object, function),
            function,
            member: Some((object, *kind)),
        })
    });
    free.chain(members).collect()
}

/// The name that a client calls a member of `object` by.
pub fn member_export_name(prefix: &str, object: &Object, function: &Function) -> String {
    format!("{prefix}{}_{}", snake_case(&object.name), function.name)
}

/// How `ty` crosses as a number, or `None` if it needs a buffer.
pub fn direct(ty: &Type) -> Option<Direct<'_>> {
    match ty {
        Type::Scalar(scalar) => Some(Direct::Number(*scalar)),
        Type::Plain(name) => Some(Direct::Index(name)),
        _ => None,
    }
}

/// How `ty` is written in Rust, with the core's types.
pub fn rust_type(interface: &Interface, ty: &Type) -> String {
    match ty {
        Type::Scalar(scalar) => rust_scalar(*scalar).to_owned(),
        Type::String => "String".to_owned(),
        Type::Bytes => "Vec<u8>".to_owned(),
        Type::Optional(inner) => format!("Option<{}>", rust_type(interface, inner)),
        Type::List(inner) => format!("Vec<{}>", rust_type(interface, inner)),
        Type::Record(name) | Type::Enum(name) | Type::Plain(name) => {
            interface.rust_path(name).to_owned()
        }
        Type::Object(name) => format!("std::sync::Arc<{}>", interface.rust_path(name)),
        Type::Callback(name) => format!("std::sync::Arc<dyn {}>", interface.rust_path(name)),
    }
}

/// Encoding and decoding of the core's struct. Written with every field named,
/// so that the core's struct and the interface must agree.
pub fn record_impls(record: &Record) -> String {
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
pub fn enum_impls(enumeration: &Enumeration) -> String {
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
pub fn plain_impl(enumeration: &Enumeration) -> String {
    let core = &enumeration.rust;
    let from: String = (enumeration.variants.iter().enumerate())
        .map(|(index, v)| format!("            {index} => {core}::{},\n", v.name))
        .collect();
    let to: String = (enumeration.variants.iter().enumerate())
        .map(|(index, v)| format!("            {core}::{} => {index},\n", v.name))
        .collect();
    format!(
        "impl runtime::Plain for {core} {{\n    fn from_index(index: u32) -> Self {{\n        match index {{\n{from}\
         \x20           _ => unreachable!(\"the client gives the index of a variant\"),\n        }}\n    }}\n\n\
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

/// A parameter's type: text and bytes are borrowed, also in optionals and lists.
pub fn param_type(interface: &Interface, ty: &Type) -> String {
    match ty {
        Type::String => "&str".to_owned(),
        Type::Bytes => "&[u8]".to_owned(),
        Type::Optional(inner) => format!("Option<{}>", param_type(interface, inner)),
        Type::List(inner) => format!("Vec<{}>", param_type(interface, inner)),
        _ => rust_type(interface, ty),
    }
}
