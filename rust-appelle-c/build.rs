fn main() {
    // Compile la lib C « existante » avec le compilateur C de la cible et la lie à la crate.
    cc::Build::new().file("c/somme.c").compile("somme");
    println!("cargo::rerun-if-changed=c");
}
