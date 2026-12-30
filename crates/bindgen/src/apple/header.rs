//! The C side: the header Swift imports, and its module map.

use super::{Export, GENERATED, MODULE, c_scalar, exports, release_function};
use crate::model::{Interface, Type};

pub fn c_header(interface: &Interface) -> String {
    let mut out = format!(
        "// {GENERATED}\n#pragma once\n\n#include <stdbool.h>\n#include <stdint.h>\n\n\
         /// Bytes that the core gives back; free each with `penta_buffer_free`, once.\n\
         typedef struct {{\n    uint8_t *ptr;\n    uint64_t len;\n    uint64_t cap;\n}} penta_Buffer;\n\n\
         void penta_buffer_free(penta_Buffer buffer);\n"
    );
    let exports = exports(interface);
    if !exports.is_empty() || !interface.objects.is_empty() {
        out.push('\n');
    }
    for object in &interface.objects {
        out.push_str(&format!(
            "void {}(uint64_t handle);\n",
            release_function(object)
        ));
    }
    for export in &exports {
        let function = export.function;
        let returns = match &function.returns {
            _ if function.gives_buffer() => "penta_Buffer",
            None => "void",
            Some(Type::Scalar(scalar)) => c_scalar(*scalar),
            Some(_) => unreachable!("only scalars cross as they are"),
        };
        out.push_str(&format!(
            "{returns} {}({});\n",
            export.c_name,
            c_params(export)
        ));
    }
    out
}

/// The handle and the scalars, then pointer and length of the buffer of the other parameters.
fn c_params(export: &Export) -> String {
    let mut params: Vec<String> = (export.scalar_params().into_iter())
        .map(|(name, scalar)| format!("{} {name}", c_scalar(scalar)))
        .collect();
    if export.function.takes_buffer() {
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
