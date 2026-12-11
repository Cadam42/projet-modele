//! Build script: compiles the "existing" C lib with the target's C compiler and links it to the crate.

fn main() {
    cc::Build::new().file("c/sum.c").compile("sum");
    println!("cargo::rerun-if-changed=c");
}
