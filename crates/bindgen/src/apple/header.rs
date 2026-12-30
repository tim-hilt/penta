//! The C side: the header Swift imports, and its module map.

use super::{GENERATED, MODULE, c_function, c_record, c_type};
use crate::model::{Field, Interface};

pub fn c_header(interface: &Interface) -> String {
    let mut out =
        format!("// {GENERATED}\n#pragma once\n\n#include <stdbool.h>\n#include <stdint.h>\n");
    for record in &interface.records {
        out.push_str("\ntypedef struct {\n");
        for field in &record.fields {
            out.push_str(&format!("    {} {};\n", c_type(&field.ty), field.name));
        }
        out.push_str(&format!("}} {};\n", c_record(&record.name)));
    }
    if !interface.functions.is_empty() {
        out.push('\n');
    }
    for function in &interface.functions {
        let returns = function.returns.as_ref().map_or("void".to_owned(), c_type);
        out.push_str(&format!(
            "{returns} {}({});\n",
            c_function(&function.name),
            c_params(&function.params)
        ));
    }
    out
}

fn c_params(params: &[Field]) -> String {
    if params.is_empty() {
        return "void".to_owned();
    }
    let params: Vec<String> = (params.iter())
        .map(|p| format!("{} {}", c_type(&p.ty), p.name))
        .collect();
    params.join(", ")
}

/// Declares the module that Swift imports; it goes into the XCFramework's
/// `module.modulemap`, next to those of other generators' modules.
pub fn module_map() -> String {
    format!(
        "module {MODULE} {{\n    header \"{MODULE}.h\"\n    export *\n    use \"Darwin\"\n    use \"_Builtin_stdbool\"\n    use \"_Builtin_stdint\"\n}}\n"
    )
}
