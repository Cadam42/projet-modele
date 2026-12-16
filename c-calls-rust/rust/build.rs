//! Generates include/api_c.h from the exported functions (settings: cbindgen.toml).

fn main() {
    // Run again when the code, the settings or the header itself changes (or is deleted).
    for path in ["src", "cbindgen.toml", "include/api_c.h"] {
        println!("cargo::rerun-if-changed={path}");
    }
    match cbindgen::generate(env!("CARGO_MANIFEST_DIR")) {
        // The file is written only if its content changes.
        Ok(bindings) => {
            bindings.write_to_file("include/api_c.h");
        }
        // Code that does not parse: say nothing, rustc reports the error better.
        Err(cbindgen::Error::ParseSyntaxError { .. }) => {}
        Err(e) => {
            eprintln!("cbindgen: {e}");
            std::process::exit(1);
        }
    }
}
