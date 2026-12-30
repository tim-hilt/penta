//! What an interface file says, before anything is checked: every kind of
//! declaration the format has, whether a backend generates it yet or not.

use crate::diagnostic::Pos;

/// A name and where it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    pub pos: Pos,
}

/// A type as written: `u32`, `Shades`, `[T]` or `T?`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
    pub kind: TypeKind,
    pub pos: Pos,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    Named(String),
    Optional(Box<Type>),
    List(Box<Type>),
}

/// A record's field, an enum variant's field or a parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub docs: String,
    pub name: Name,
    pub ty: Type,
}

/// A function's name, parameters and what it gives back or fails with.
/// `takes_self` is true for methods of objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub name: Name,
    pub takes_self: bool,
    pub params: Vec<Field>,
    pub returns: Option<Type>,
    pub throws: Option<Name>,
}

/// `fn name(params) -> T = rust::path`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub docs: String,
    pub signature: Signature,
    pub rust: Name,
}

/// `record Name = rust::Path { fields }`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub docs: String,
    pub name: Name,
    pub rust: Name,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    pub docs: String,
    pub name: Name,
    /// Of a tuple variant, `Name(A, B)`, named `field0`, `field1`, …
    pub fields: Vec<Field>,
    pub tuple: bool,
}

/// `enum` or `error Name = rust::Path { variants }`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enumeration {
    pub docs: String,
    pub name: Name,
    pub rust: Name,
    pub variants: Vec<Variant>,
}

/// What an object offers. `rust` is the name of the Rust method, defaulting to the declared one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Member {
    Constructor {
        docs: String,
        signature: Signature,
        rust: Option<Name>,
    },
    Method {
        docs: String,
        signature: Signature,
        rust: Option<Name>,
    },
    Getter {
        docs: String,
        name: Name,
        ty: Type,
        rust: Option<Name>,
    },
}

/// `object Name = rust::Path { members }`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub docs: String,
    pub name: Name,
    pub rust: Name,
    pub members: Vec<Member>,
}

/// `callback Name = rust::Trait { methods }`: implemented by the client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Callback {
    pub docs: String,
    pub name: Name,
    pub rust: Name,
    pub methods: Vec<(String, Signature)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Function(Function),
    /// `import fn name(params) -> T = Js::path`: what the core calls in the client; `rust` is
    /// the client's function, a path written with `::`.
    Import(Function),
    /// `start = rust::path`: a function of the core that runs when the client loads it, before any
    /// other call.
    Start(Name),
    Record(Record),
    Enum(Enumeration),
    Error(Enumeration),
    Object(Object),
    Callback(Callback),
}

impl Item {
    /// The keyword that declares it.
    pub fn keyword(&self) -> &'static str {
        match self {
            Item::Function(_) => "fn",
            Item::Import(_) => "import",
            Item::Start(_) => "start",
            Item::Record(_) => "record",
            Item::Enum(_) => "enum",
            Item::Error(_) => "error",
            Item::Object(_) => "object",
            Item::Callback(_) => "callback",
        }
    }

    pub fn name(&self) -> &Name {
        match self {
            Item::Function(f) | Item::Import(f) => &f.signature.name,
            Item::Record(r) => &r.name,
            Item::Enum(e) | Item::Error(e) => &e.name,
            Item::Object(o) => &o.name,
            Item::Callback(c) => &c.name,
            Item::Start(rust) => rust,
        }
    }
}
