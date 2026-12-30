//! The C side: the header Swift imports, and its module map.

use super::{GENERATED, MODULE, c_function, c_scalar};
use crate::model::{Function, Interface, Type};

pub fn c_header(interface: &Interface) -> String {
    let mut out = format!(
        "// {GENERATED}\n#pragma once\n\n#include <stdbool.h>\n#include <stdint.h>\n\n\
         /// Bytes that the core gives back; free each with `penta_buffer_free`, once.\n\
         typedef struct {{\n    uint8_t *ptr;\n    uint64_t len;\n    uint64_t cap;\n}} penta_Buffer;\n\n\
         void penta_buffer_free(penta_Buffer buffer);\n"
    );
    if !interface.functions.is_empty() {
        out.push('\n');
    }
    for function in &interface.functions {
        let returns = match &function.returns {
            _ if function.gives_buffer() => "penta_Buffer",
            None => "void",
            Some(ty) => scalar(ty),
        };
        out.push_str(&format!(
            "{returns} {}({});\n",
            c_function(&function.name),
            c_params(function)
        ));
    }
    out
}

fn scalar(ty: &Type) -> &'static str {
    match ty {
        Type::Scalar(scalar) => c_scalar(*scalar),
        _ => unreachable!("only scalars cross as they are"),
    }
}

/// The scalars, then pointer and length of the buffer of the other parameters.
fn c_params(function: &Function) -> String {
    let mut params: Vec<String> = (function.params.iter())
        .filter(|p| p.ty.is_scalar())
        .map(|p| format!("{} {}", scalar(&p.ty), p.name))
        .collect();
    if function.takes_buffer() {
        params.push("const uint8_t *, uint64_t".to_owned());
    }
    if params.is_empty() {
        "void".to_owned()
    } else {
        params.join(", ")
    }
}

/// Declares the module that Swift imports; it goes into the XCFramework's
/// `module.modulemap`, next to those of other generators' modules.
pub fn module_map() -> String {
    format!(
        "module {MODULE} {{\n    header \"{MODULE}.h\"\n    export *\n    use \"Darwin\"\n    use \"_Builtin_stdbool\"\n    use \"_Builtin_stdint\"\n}}\n"
    )
}
