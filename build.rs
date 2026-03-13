use std::env;
use std::path::Path;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let out_path = Path::new(&out_dir).join("bindgen.rs");

    // Copy the pre-generated bindings to OUT_DIR where src/lib.rs expects them.
    std::fs::copy("sqlite3/bindgen_bundled_version.rs", &out_path)
        .expect("Failed to copy bindgen bindings");
}
