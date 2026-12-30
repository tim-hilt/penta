//! The C side: the header Swift imports, and its module map.

use super::{
    Export, GENERATED, MODULE, c_scalar, exports, release_function, retain_function, vtable_type,
};
use crate::model::{Callback, Interface, Type};

pub fn c_header(interface: &Interface) -> String {
    let mut out = format!(
        "// {GENERATED}\n#pragma once\n\n#include <stdbool.h>\n#include <stdint.h>\n\n\
         /// Bytes that the core gives back; free each with `penta_buffer_free`, once.\n\
         typedef struct {{\n    uint8_t *ptr;\n    uint64_t len;\n    uint64_t cap;\n}} penta_Buffer;\n\n\
         void penta_buffer_free(penta_Buffer buffer);\n\
         /// Gives the bytes to the core as a buffer that it frees; how a callback gives back its result.\n\
         penta_Buffer penta_buffer_copy(const uint8_t *, uint64_t);\n"
    );
    for callback in &interface.callbacks {
        out.push('\n');
        out.push_str(&vtable(callback));
    }
    let exports = exports(interface);
    if !exports.is_empty() || !interface.objects.is_empty() {
        out.push('\n');
    }
    for object in &interface.objects {
        for function in [release_function(object), retain_function(object)] {
            out.push_str(&format!("void {function}(uint64_t handle);\n"));
        }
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

/// What Swift gives with a callback, for the core to call its methods with the
/// callback's handle and a buffer of arguments, and to give the handle up.
fn vtable(callback: &Callback) -> String {
    let methods: String = (callback.methods.iter())
        .map(|m| {
            format!(
                "    penta_Buffer (*{})(uint64_t handle, const uint8_t *, uint64_t);\n",
                m.name
            )
        })
        .collect();
    format!(
        "typedef struct {{\n    void (*release)(uint64_t handle);\n{methods}}} {};\n",
        vtable_type(callback)
    )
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
