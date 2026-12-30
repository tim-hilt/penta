//! Writes the Rust glue of the interface files in `interface/` (ADR-0049), which
//! `src/lib.rs` includes. The C header and the Swift come from `make core-apple`.

use std::path::Path;
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=interface");
    let interface = penta_bindgen::load_or_exit(&[Path::new("interface")]);
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("generated.rs");
    fs::write(out, penta_bindgen::apple::rust_glue(&interface)).expect("OUT_DIR is writable");
}
