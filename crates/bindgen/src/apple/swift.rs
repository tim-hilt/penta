//! The Swift side: the callers' names and types, over the C functions. All of
//! it is internal, so that what a target doesn't use is stripped from it.

use super::{
    Direct, Export, GENERATED, HANDLE, MODULE, RUNTIME_SWIFT, camel_case, doc_comment, exports,
    release_function, retain_function, swift_type, vtable_type,
};
use crate::check::lower_first;
use crate::model::{
    Callback, Enumeration, Field, Function, Interface, MemberKind, Object, Record, Type, Variant,
};

pub fn swift(interface: &Interface) -> String {
    let mut out =
        format!("// {GENERATED}\n\nimport Foundation\nimport {MODULE}\n\n{RUNTIME_SWIFT}");
    for record in &interface.records {
        out.push('\n');
        out.push_str(&struct_of(record));
    }
    for enumeration in &interface.enums {
        out.push('\n');
        // The raw value of a plain enum is the index of the variant, which is how it crosses as a number.
        let conformances = if enumeration.is_plain() {
            "UInt32, Equatable, Hashable, Sendable"
        } else {
            "Equatable, Hashable, Sendable"
        };
        out.push_str(&enum_of(enumeration, conformances));
    }
    for error in &interface.errors {
        out.push('\n');
        out.push_str(&enum_of(error, "Error, Equatable, Hashable, Sendable"));
    }
    for object in &interface.objects {
        out.push('\n');
        out.push_str(&class_of(interface, object));
    }
    for callback in &interface.callbacks {
        out.push('\n');
        out.push_str(&protocol_of(callback));
    }
    for export in exports(interface).iter().filter(|e| e.member.is_none()) {
        out.push('\n');
        out.push_str(&func_of(interface, export, ""));
    }
    out
}

/// `try Type.read(from: &reader)`
fn read(ty: &Type) -> String {
    read_from(ty, "reader")
}

/// `try Type.read(from: &name)`
fn read_from(ty: &Type, reader: &str) -> String {
    format!("try {}.read(from: &{reader})", swift_type(ty))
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
                .map(|f| match variant.tuple {
                    true => read(&f.ty),
                    false => format!("{}: {}", camel_case(&f.name), read(&f.ty)),
                })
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

/// `(a: Int, b: String)`, `(Int, String)` for a tuple variant, or nothing for a variant without fields.
fn labels(variant: &Variant) -> String {
    if variant.fields.is_empty() {
        return String::new();
    }
    let fields: Vec<String> = (variant.fields.iter())
        .map(|f| match variant.tuple {
            true => swift_type(&f.ty),
            false => format!("{}: {}", camel_case(&f.name), swift_type(&f.ty)),
        })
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

/// An object is a class that holds the handle, gives it up in `deinit` and
/// offers the members. It is `Sendable` because the core's type is `Send + Sync`,
/// which the Rust glue makes the compiler check. Two are equal if they are the
/// same object of the core, which lets records that hold objects stay `Equatable`
/// and `Hashable`.
fn class_of(interface: &Interface, object: &Object) -> String {
    let name = &object.name;
    let mut out = doc_comment(&object.docs, "");
    out.push_str(&format!(
        "final class {name}: Equatable, Hashable, @unchecked Sendable {{\n\
         \x20   /// The reference to the core's object that this holds, given up in `deinit`.\n\
         \x20   let handle: UInt64\n\n\
         \x20   /// Takes over a reference that the core gave.\n\
         \x20   init(handle: UInt64) {{\n        self.handle = handle\n    }}\n\n\
         \x20   deinit {{\n        {}(handle)\n    }}\n\n\
         \x20   static func == (lhs: {name}, rhs: {name}) -> Bool {{\n        lhs.handle == rhs.handle\n    }}\n\n\
         \x20   func hash(into hasher: inout Hasher) {{\n        hasher.combine(handle)\n    }}\n",
        release_function(object),
    ));
    let all = exports(interface);
    for export in all
        .iter()
        .filter(|e| matches!(e.member, Some((o, _)) if o.name == *name))
    {
        out.push('\n');
        out.push_str(&func_of(interface, export, "    "));
    }
    out.push_str(&format!(
        "}}\n\nextension {name}: Wire {{\n    func write(to writer: inout WireWriter) {{\n        if writer.givesObjects {{ {}(handle) }}\n        writer.put(handle)\n    }}\n\n\
         \x20   static func read(from reader: inout WireReader) throws -> {name} {{\n        {name}(handle: try reader.get(UInt64.self))\n    }}\n}}\n",
        retain_function(object),
    ));
    out
}

/// A callback is a protocol that the app implements, with a method for each
/// of the core's, and a vtable of the functions that Rust calls them with. It is
/// `Sendable` because Rust calls it from any thread. A method that may fail
/// `throws` the error's type, so that Swift cannot throw another: nothing it
/// doesn't declare can be written. `put` passes an object of the protocol to Rust.
fn protocol_of(callback: &Callback) -> String {
    let name = &callback.name;
    let mut out = doc_comment(&callback.docs, "");
    out.push_str(&format!("protocol {name}: AnyObject, Sendable {{\n"));
    let declarations: Vec<String> = (callback.methods.iter())
        .map(|method| {
            format!(
                "{}    func {}\n",
                doc_comment(&method.docs, "    "),
                declaration(method)
            )
        })
        .collect();
    out.push_str(&declarations.join("\n"));
    let table = camel_case(&crate::check::lower_first(name)) + "VTable";
    let thunks: String = (callback.methods.iter())
        .map(|method| thunk_of(name, method))
        .collect();
    out.push_str(&format!(
        "}}\n\nextension WireWriter {{\n    /// Gives Rust a reference to `target`, which Rust gives up when it drops its last.\n\
         \x20   mutating func put(_ target: any {name}) {{\n        put(callbackHandle(target, as: (any {name}).self))\n        put(UInt64(UInt(bitPattern: {table})))\n    }}\n}}\n\n\
         nonisolated(unsafe) private let {table} = makeVTable({}(\n    release: {{ callbackRelease($0, (any {name}).self) }}{thunks}\n))\n",
        vtable_type(callback),
    ));
    out
}

/// A method as the protocol declares it: `name(label: Type) throws(Error) -> Type`.
fn declaration(method: &Function) -> String {
    let params: Vec<String> = (method.params.iter())
        .map(|p| format!("{}: {}", camel_case(&p.name), swift_type(&p.ty)))
        .collect();
    let throws =
        (method.throws.as_ref()).map_or(String::new(), |error| format!(" throws({error})"));
    let returns =
        (method.returns.as_ref()).map_or(String::new(), |ty| format!(" -> {}", swift_type(ty)));
    format!(
        "{}({}){throws}{returns}",
        camel_case(&method.name),
        params.join(", ")
    )
}

/// The function of the vtable for a method: reads the arguments, calls the
/// object, and writes what it gives back or throws.
fn thunk_of(callback: &str, method: &Function) -> String {
    let mut body = String::new();
    for param in &method.params {
        body.push_str(&format!(
            "            let {} = {}\n",
            camel_case(&param.name),
            read_from(&param.ty, "__reader")
        ));
    }
    let arguments: Vec<String> = (method.params.iter())
        .map(|p| format!("{0}: {0}", camel_case(&p.name)))
        .collect();
    let call = format!(
        "__target.{}({})",
        camel_case(&method.name),
        arguments.join(", ")
    );
    let bind = if method.returns.is_some() {
        "let __value = "
    } else {
        ""
    };
    match &method.throws {
        Some(error) => body.push_str(&format!(
            "            do throws({error}) {{\n                {bind}try {call}\n                UInt8(0).write(to: &__writer)\n{}\
             \x20           }} catch {{\n                UInt8(1).write(to: &__writer)\n                error.write(to: &__writer)\n            }}\n",
            if method.returns.is_some() { "                __value.write(to: &__writer)\n" } else { "" },
        )),
        None => {
            body.push_str(&format!("            {bind}{call}\n"));
            if method.returns.is_some() {
                body.push_str("            __value.write(to: &__writer)\n");
            }
        }
    }
    format!(
        ",\n    {}: {{ __handle, __args, __length in\n        serveCallback(__handle, __args, __length, (any {callback}).self) {{ __target, __reader, __writer in\n{body}        }}\n    }}",
        method.name
    )
}

/// A free function, or a member of an object, indented by `indent`.
fn func_of(interface: &Interface, export: &Export, indent: &str) -> String {
    let function = export.function;
    let member = export.member.map(|(_, kind)| kind);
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
    let body = indent.to_owned() + "    ";
    let mut lines = String::new();
    let buffered: Vec<&Field> = (function.params.iter())
        .filter(|p| !p.ty.is_direct())
        .collect();
    if !buffered.is_empty() {
        lines.push_str(&format!("{body}var __writer = WireWriter()\n"));
    }
    for param in &buffered {
        let name = camel_case(&param.name);
        lines.push_str(&match param.ty {
            Type::Callback(_) => format!("{body}__writer.put({name})\n"),
            _ => format!("{body}{name}.write(to: &__writer)\n"),
        });
    }
    let mut arguments: Vec<String> = (export.direct_params(HANDLE).into_iter())
        .map(|(name, direct)| {
            let name = if name == "handle" {
                name
            } else {
                camel_case(&name)
            };
            match direct {
                Direct::Index(_) => format!("{name}.rawValue"),
                Direct::Number(_) => name,
            }
        })
        .collect();
    let c = &export.name;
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
        (None, Some(ty @ Type::Plain(_))) => format!("{}(rawValue: {call})!", swift_type(ty)),
        (None, Some(ty)) if !ty.is_direct() => format!("take({call})"),
        _ => call,
    };
    // What the call passes to the core must live until it returns: the object
    // it is on, and every object in its arguments, however deep.
    let alive: Vec<String> = (export.takes_handle().then(|| "self".to_owned()).into_iter())
        .chain(
            (function.params.iter())
                .filter(|p| interface.holds_object(&p.ty))
                .map(|p| camel_case(&p.name)),
        )
        .collect();
    let result = match alive.as_slice() {
        [] => result,
        [one] => format!(
            "{}withExtendedLifetime({one}) {{ {result} }}",
            try_of(throws)
        ),
        many => format!(
            "{}withExtendedLifetime(({})) {{ {result} }}",
            try_of(throws),
            many.join(", ")
        ),
    };
    // The constructor `new` is the class's initializer, as Swift expects: the
    // buffer holds the new object's handle, which the class takes over.
    let initializer = member == Some(MemberKind::Constructor) && function.name == "new";
    if initializer {
        lines.push_str(&format!("{body}self.init(handle: {result})\n"));
    } else if function.returns.is_some() {
        lines.push_str(&format!("{body}return {result}\n"));
    } else {
        lines.push_str(&format!("{body}{result}\n"));
    }
    let docs = doc_comment(&function.docs, indent);
    let name = camel_case(&function.name);
    match member {
        Some(MemberKind::Getter) => {
            let ty = swift_type(function.returns.as_ref().expect("a getter gives a value"));
            format!("{docs}{indent}var {name}: {ty} {{\n{lines}{indent}}}\n")
        }
        Some(MemberKind::Constructor) if initializer => format!(
            "{docs}{indent}convenience init({}){throws} {{\n{lines}{indent}}}\n",
            params.join(", ")
        ),
        Some(MemberKind::Constructor) => format!(
            "{docs}{indent}static func {name}({}){throws}{returns} {{\n{lines}{indent}}}\n",
            params.join(", ")
        ),
        _ => format!(
            "{docs}{indent}func {name}({}){throws}{returns} {{\n{lines}{indent}}}\n",
            params.join(", ")
        ),
    }
}

/// `try ` before a call that rethrows what its body throws.
fn try_of(throws: &str) -> &'static str {
    if throws.is_empty() { "" } else { "try " }
}
