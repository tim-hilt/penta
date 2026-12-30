//! `penta-bindgen apple|web|web-standalone <out-dir> <interface-dir>...`: writes what a client
//! compiles and links. For Apple: the C header and its module map, and the Swift.
//! For the web: the JavaScript module and its TypeScript declarations; `web` loads the wasm
//! through `wasm-bindgen`, `web-standalone` by itself. The Rust glue is made by the builds
//! of the crates, which include it.

use std::fs;
use std::path::Path;
use std::process::exit;

use penta_bindgen::web::{Loading, Web};
use penta_bindgen::{apple, apple::MODULE, exit_with, load_or_exit};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [backend, out_dir, interface_dirs @ ..] = &args[..] else {
        usage()
    };
    if interface_dirs.is_empty() {
        usage()
    }
    let dirs: Vec<&Path> = interface_dirs.iter().map(Path::new).collect();
    let interface = load_or_exit(&dirs);
    let files = match backend.as_str() {
        "apple" => vec![
            (format!("{MODULE}.h"), apple::c_header(&interface)),
            (format!("{MODULE}.modulemap"), apple::module_map()),
            ("pentaBindings.swift".to_owned(), apple::swift(&interface)),
        ],
        "web" | "web-standalone" => {
            let loading = match backend.as_str() {
                "web" => Loading::WasmBindgen,
                _ => Loading::Standalone,
            };
            let web = Web::new(&interface).unwrap_or_else(|refused| exit_with(refused));
            vec![
                ("penta.js".to_owned(), web.javascript(loading)),
                ("penta.d.ts".to_owned(), web.declarations(loading)),
            ]
        }
        _ => usage(),
    };
    let out = Path::new(out_dir);
    for (name, text) in files {
        fs::write(out.join(&name), text).unwrap_or_else(|e| exit_with([format!("{name}: {e}")]));
    }
}

fn usage() -> ! {
    eprintln!("usage: penta-bindgen apple|web|web-standalone <out-dir> <interface-dir>...");
    exit(2)
}
