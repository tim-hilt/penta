//! Writes the Rust glue of the interfaces, which `src/lib.rs` includes: for Apple of
//! `interface/` and `interface-apple/` (objects, callbacks and optionals of optionals),
//! for the web (`wasm32`) of `interface/` and `interface-web/`, and `interface-bench/` with the feature `bench`. The C header, the Swift and the
//! JavaScript come from `scripts/bindings-test.sh` and `scripts/build-web-bindings-test.sh`.

use std::path::Path;
use std::{env, fs};

use penta_bindgen::{exit_with, web::Web};

fn main() {
    println!("cargo::rerun-if-changed=interface");
    println!("cargo::rerun-if-changed=interface-apple");
    println!("cargo::rerun-if-changed=interface-bench");
    let web = env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let glue = if web {
        // The benchmark's functions are in the wasm only when it is made for that.
        let bench = env::var("CARGO_FEATURE_BENCH").is_ok();
        let mut dirs = vec![Path::new("interface"), Path::new("interface-web")];
        dirs.extend(bench.then_some(Path::new("interface-bench")));
        let interface = penta_bindgen::load_or_exit(&dirs);
        Web::new(&interface)
            .unwrap_or_else(|refused| exit_with(refused))
            .rust()
    } else {
        let interface =
            penta_bindgen::load_or_exit(&[Path::new("interface"), Path::new("interface-apple")]);
        penta_bindgen::apple::rust_glue(&interface)
    };
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("generated.rs");
    fs::write(out, glue).expect("OUT_DIR is writable");
}
