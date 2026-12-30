//! `penta-bindgen <interface-dir> <out-dir>`: writes what the Apple app compiles
//! and links: the C header and its module map, and the Swift. The Rust glue
//! is made by the build of `penta-bindings`, which includes it.

use std::fs;
use std::path::Path;
use std::process::exit;

use penta_bindgen::{apple, apple::MODULE, load_or_exit};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [interface_dir, out_dir] = &args[..] else {
        eprintln!("usage: penta-bindgen <interface-dir> <out-dir>");
        exit(2);
    };
    let interface = load_or_exit(Path::new(interface_dir));
    let out = Path::new(out_dir);
    let files = [
        (format!("{MODULE}.h"), apple::c_header(&interface)),
        (format!("{MODULE}.modulemap"), apple::module_map()),
        ("pentaBindings.swift".to_owned(), apple::swift(&interface)),
    ];
    for (name, text) in files {
        fs::write(out.join(&name), text).unwrap_or_else(|e| {
            eprintln!("error: {name}: {e}");
            exit(1)
        });
    }
}
