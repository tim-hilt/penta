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
    /// An enum whose variants have no fields, by the name it is declared with. It crosses
    /// as the `u32` index of its variant, like a number, where it is a parameter or result.
    Plain(String),
    /// A reference counted object of the core, by the name it is declared with.
    Object(String),
    /// An object that the client implements, by the name it is declared with.
    /// Only a function's parameter can be one.
    Callback(String),
}

impl Type {
    /// Whether it crosses the boundary as a number, and not in a buffer.
    pub fn is_direct(&self) -> bool {
        matches!(self, Type::Scalar(_) | Type::Plain(_))
    }

    /// Whether it is, or holds, a callback.
    pub fn contains_callback(&self) -> bool {
        match self {
            Type::Callback(_) => true,
            Type::Optional(inner) | Type::List(inner) => inner.contains_callback(),
            _ => false,
        }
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
/// these, named, or if `tuple` in this order, as `Name(a, b)`; without, it is a unit variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    pub docs: String,
    pub name: String,
    pub fields: Vec<Field>,
    pub tuple: bool,
}

/// An enum, or an error: what a function throws. `rust` is the path of the core's enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enumeration {
    pub docs: String,
    pub name: String,
    pub rust: String,
    pub variants: Vec<Variant>,
}

impl Enumeration {
    /// Whether no variant has fields: it crosses as the index of its variant.
    pub fn is_plain(&self) -> bool {
        self.variants.iter().all(|v| v.fields.is_empty())
    }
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
    /// Whether the function is called with a buffer, for the parameters that are not direct.
    pub fn takes_buffer(&self) -> bool {
        self.params.iter().any(|p| !p.ty.is_direct())
    }

    /// Whether the function gives a buffer back, rather than nothing or a scalar.
    pub fn gives_buffer(&self) -> bool {
        self.throws.is_some() || self.returns.as_ref().is_some_and(|ty| !ty.is_direct())
    }
}

/// What a member of an object is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberKind {
    /// Called on the type; the core's function gives the object (or fails to).
    Constructor,
    Method,
    /// A method without parameters that reads like a property.
    Getter,
}

/// A member of an object. Its function's `rust` is the name of the core's
/// function or method alone, without the object's path. A constructor `returns`
/// its object, and `throws` if it may fail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub kind: MemberKind,
    pub function: Function,
}

/// A reference counted object. `rust` is the path of the core's type, which
/// must be `Send + Sync`; constructors are its associated functions, methods
/// and getters take `&self`, and all take owned values, as functions do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub docs: String,
    pub name: String,
    pub rust: String,
    pub members: Vec<Member>,
}

/// An interface that the client implements and the core calls, from any thread.
/// `rust` is the path of the core's trait, which must be `Send + Sync`. Its
/// methods are the checked functions of the callback: each `rust` is the
/// method's name, and they take and give owned values, as the trait's do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Callback {
    pub docs: String,
    pub name: String,
    pub rust: String,
    pub methods: Vec<Function>,
}

/// Everything the interface files declare, in the order of the files (by name)
/// and of the declarations in them, so that output is deterministic.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Interface {
    pub records: Vec<Record>,
    pub enums: Vec<Enumeration>,
    pub errors: Vec<Enumeration>,
    pub objects: Vec<Object>,
    pub callbacks: Vec<Callback>,
    pub functions: Vec<Function>,
    /// Functions of the client that the core calls; each `rust` is the client's path, written
    /// with `::`.
    pub imports: Vec<Function>,
    /// The paths of the core's functions that run when the client loads the core, in order.
    pub starts: Vec<String>,
}

impl Interface {
    /// The path of the core's type or trait that the record, enum, error, object or callback `name` stands for.
    pub fn rust_path(&self, name: &str) -> &str {
        let records = self.records.iter().map(|r| (&r.name, &r.rust));
        let enums = (self.enums.iter().chain(&self.errors)).map(|e| (&e.name, &e.rust));
        let objects = self.objects.iter().map(|o| (&o.name, &o.rust));
        let callbacks = self.callbacks.iter().map(|c| (&c.name, &c.rust));
        (records
            .chain(enums)
            .chain(objects)
            .chain(callbacks)
            .find(|(declared, _)| *declared == name))
        .map(|(_, rust)| rust.as_str())
        .expect("the checker resolved every type")
    }

    /// Whether a value of `ty` holds an object, however deep: records and enums
    /// are searched through their fields.
    pub fn holds_object(&self, ty: &Type) -> bool {
        self.holds_object_seen(ty, &mut Vec::new())
    }

    fn holds_object_seen<'a>(&'a self, ty: &'a Type, seen: &mut Vec<&'a str>) -> bool {
        match ty {
            Type::Scalar(_) | Type::Plain(_) | Type::String | Type::Bytes | Type::Callback(_) => {
                false
            }
            Type::Object(_) => true,
            Type::Optional(inner) | Type::List(inner) => self.holds_object_seen(inner, seen),
            Type::Record(name) | Type::Enum(name) => {
                // Enums may hold their own kind: each is searched once.
                if seen.contains(&name.as_str()) {
                    return false;
                }
                seen.push(name);
                let fields: Vec<&Field> = match ty {
                    Type::Record(_) => self
                        .records
                        .iter()
                        .filter(|r| r.name == *name)
                        .flat_map(|r| &r.fields)
                        .collect(),
                    _ => self
                        .enums
                        .iter()
                        .filter(|e| e.name == *name)
                        .flat_map(|e| &e.variants)
                        .flat_map(|v| &v.fields)
                        .collect(),
                };
                fields
                    .into_iter()
                    .any(|f| self.holds_object_seen(&f.ty, seen))
            }
        }
    }
}
