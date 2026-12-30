//! Writes the Rust glue of the interface files in `interface/` (ADR-0049), which
//! `src/lib.rs` includes. The JavaScript and its declarations come from `make web-wasm`.

use std::path::Path;
use std::{env, fs};

use penta_bindgen::{exit_with, web::Web};

fn main() {
    println!("cargo::rerun-if-changed=interface");
    let interface = penta_bindgen::load_or_exit(&[Path::new("interface")]);
    let web = Web::new(&interface).unwrap_or_else(|refused| exit_with(refused));
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("generated.rs");
    fs::write(out, web.rust()).expect("OUT_DIR is writable");
}
