//! `penta-bindgen apple|web <interface-dir> <out-dir>`: writes what a client
//! compiles and links. For Apple: the C header and its module map, and the Swift.
//! For the web: the JavaScript module and its TypeScript declarations. The Rust
//! glue is made by the builds of `penta-bindings` and `penta-web`, which include it.

use std::fs;
use std::path::Path;
use std::process::exit;

use penta_bindgen::web::Web;
use penta_bindgen::{apple, apple::MODULE, exit_with, load_or_exit};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [backend, interface_dir, out_dir] = &args[..] else {
        usage()
    };
    let interface = load_or_exit(Path::new(interface_dir));
    let files = match backend.as_str() {
        "apple" => vec![
            (format!("{MODULE}.h"), apple::c_header(&interface)),
            (format!("{MODULE}.modulemap"), apple::module_map()),
            ("pentaBindings.swift".to_owned(), apple::swift(&interface)),
        ],
        "web" => {
            let web = Web::new(&interface).unwrap_or_else(|refused| exit_with(refused));
            vec![
                ("penta.js".to_owned(), web.javascript()),
                ("penta.d.ts".to_owned(), web.declarations()),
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
    eprintln!("usage: penta-bindgen apple|web <interface-dir> <out-dir>");
    exit(2)
}
