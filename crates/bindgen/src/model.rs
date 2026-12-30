//! The checked interface: only what a backend can generate, with every name
//! and type resolved. Backends read this and never see a syntax error.

/// A number or boolean: crosses the boundary as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scalar {
    Bool,
    U8,
    U16,
    U32,
    U64,
    I8,
    I16,
    I32,
    I64,
    F32,
    F64,
}

impl Scalar {
    /// The scalar a type name stands for; Rust's own names.
    pub fn named(name: &str) -> Option<Scalar> {
        Some(match name {
            "bool" => Scalar::Bool,
            "u8" => Scalar::U8,
            "u16" => Scalar::U16,
            "u32" => Scalar::U32,
            "u64" => Scalar::U64,
            "i8" => Scalar::I8,
            "i16" => Scalar::I16,
            "i32" => Scalar::I32,
            "i64" => Scalar::I64,
            "f32" => Scalar::F32,
            "f64" => Scalar::F64,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Scalar(Scalar),
    String,
    Bytes,
    Optional(Box<Type>),
    List(Box<Type>),
    /// By the name it is declared with.
    Record(String),
    Enum(String),
}

impl Type {
    /// Whether it crosses the boundary as it is, and not in a buffer.
    pub fn is_scalar(&self) -> bool {
        matches!(self, Type::Scalar(_))
    }
}

/// A record's field, a variant's field or a function's parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub docs: String,
    pub name: String,
    pub ty: Type,
}

/// A struct. `rust` is the path of the core's struct, whose fields are exactly these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub docs: String,
    pub name: String,
    pub rust: String,
    pub fields: Vec<Field>,
}

/// A variant of an enum or error. With fields, the core's variant has exactly
/// these, named; without, it is a unit variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    pub docs: String,
    pub name: String,
    pub fields: Vec<Field>,
}

/// An enum, or an error: what a function throws. `rust` is the path of the core's enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enumeration {
    pub docs: String,
    pub name: String,
    pub rust: String,
    pub variants: Vec<Variant>,
}

/// A free function. `rust` is the path of the function it calls, which takes
/// owned values and, if it `throws`, gives a `Result` of the error's core type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub docs: String,
    pub name: String,
    pub rust: String,
    pub params: Vec<Field>,
    pub returns: Option<Type>,
    /// The name of the error.
    pub throws: Option<String>,
}

impl Function {
    /// Whether the function is called with a buffer, for the parameters that are not scalars.
    pub fn takes_buffer(&self) -> bool {
        self.params.iter().any(|p| !p.ty.is_scalar())
    }

    /// Whether the function gives a buffer back, rather than nothing or a scalar.
    pub fn gives_buffer(&self) -> bool {
        self.throws.is_some() || self.returns.as_ref().is_some_and(|ty| !ty.is_scalar())
    }
}

/// Everything the interface files declare, in the order of the files (by name)
/// and of the declarations in them, so that output is deterministic.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Interface {
    pub records: Vec<Record>,
    pub enums: Vec<Enumeration>,
    pub errors: Vec<Enumeration>,
    pub functions: Vec<Function>,
}

impl Interface {
    /// The path of the core's type that the record or enum `name` stands for.
    pub fn rust_path(&self, name: &str) -> &str {
        let records = self.records.iter().map(|r| (&r.name, &r.rust));
        let enums = (self.enums.iter().chain(&self.errors)).map(|e| (&e.name, &e.rust));
        (records.chain(enums).find(|(declared, _)| *declared == name))
            .map(|(_, rust)| rust.as_str())
            .expect("the checker resolved every type")
    }
}
