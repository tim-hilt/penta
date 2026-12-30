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
    /// By the name it is declared with.
    Record(String),
}

/// A record's field or a function's parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub docs: String,
    pub name: String,
    pub ty: Type,
}

/// A struct of scalars. `rust` is the path of the core's struct, whose fields
/// are exactly these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub docs: String,
    pub name: String,
    pub rust: String,
    pub fields: Vec<Field>,
}

/// A free function. `rust` is the path of the function it calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub docs: String,
    pub name: String,
    pub rust: String,
    pub params: Vec<Field>,
    pub returns: Option<Type>,
}

/// Everything the interface files declare, in the order of the files (by name)
/// and of the declarations in them, so that output is deterministic.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Interface {
    pub records: Vec<Record>,
    pub functions: Vec<Function>,
}
