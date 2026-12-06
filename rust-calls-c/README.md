# rust-calls-c : du Rust qui réutilise une bibliothèque C

Ce dossier joue le rôle d'un projet Rust qui appelle une bibliothèque C existante, ici réduite à une fonction : `hc_sum`, la somme des octets d'une trame. Le C n'est pas réécrit : Rust le déclare, l'enveloppe dans une fonction sûre, et cargo le lie.

```
rust-calls-c/
├─ Cargo.toml        cc en build-dependency
├─ build.rs          compile c/sum.c en libsum.a et le fait lier à la crate
├─ c/sum.h, sum.c    la bibliothèque C « existante »
├─ src/lib.rs        la déclaration extern et la fonction sûre sum()
├─ src/main.rs       une démo qui appelle sum()
└─ tests/sum.rs      un test d'intégration, par l'API publique seulement
```

## Construire et lancer

Depuis la racine du dépôt :

```bash
cargo run -p rust-calls-c     # sum of [1, 2, 3, 255] = 261
cargo test -p rust-calls-c    # tests unitaires, test d'intégration et doctest
```

Contrairement à `c-calls-rust`, il n'y a pas de `Makefile` : cargo lance `build.rs` avant de compiler la crate, et `build.rs` compile le C avec le compilateur C de la cible (crate `cc`).

## Le motif : une déclaration `unsafe`, une fonction sûre

```rust
unsafe extern "C" {
    fn hc_sum(data: *const u8, len: usize) -> u32;   // private: callable only from this crate
}

pub fn sum(data: &[u8]) -> u32 {
    // SAFETY: `data.as_ptr()` is readable for `data.len()` bytes, and hc_sum only reads.
    unsafe { hc_sum(data.as_ptr(), data.len()) }
}
```

- La déclaration `extern` est **privée**. Le reste du code n'appelle que `sum`, qui prend une slice : le pointeur et la longueur viennent forcément de la même slice, et le cas d'une slice vide est couvert.
- Le bloc `unsafe` est le seul endroit où le contrat de `hc_sum` est engagé. Le commentaire `// SAFETY:` dit pourquoi il est respecté. Les lints du workspace l'exigent (`undocumented_unsafe_blocks`), et chaque bloc ne contient qu'une opération `unsafe` (`multiple_unsafe_ops_per_block`).
- La déclaration est écrite à la main d'après `c/sum.h`. Comme `api_c.h` dans l'autre sens, **rien ne vérifie qu'elle correspond au header** : une erreur de type compile sans avertissement. Toute modification de `sum.h` se reporte dans `src/lib.rs` dans le même commit.

Pour un vrai header de plusieurs dizaines de fonctions, `bindgen` écrit ces déclarations à partir du header C (`bindgen c/sum.h -o src/bindings.rs`). C'est le pendant de `cbindgen`. On relit le fichier généré et on le garde dans le dépôt, comme pour le header de `c-calls-rust`.

## Lier une bibliothèque déjà compilée

Ici `build.rs` compile `c/sum.c`, pour que l'exemple soit autonome. Quand la bibliothèque existe déjà, compilée par son propre build, `build.rs` ne compile plus rien : il dit seulement à cargo où la trouver.

```rust
#[expect(clippy::expect_used, reason = "a build script reports errors by panicking")]
fn main() {
    // Folder that holds libsum.a, given by the caller: HC_LIB_DIR=/opt/hc/lib cargo build
    let dir = std::env::var("HC_LIB_DIR").expect("HC_LIB_DIR: folder of libsum.a");
    println!("cargo::rustc-link-search=native={dir}");
    println!("cargo::rustc-link-lib=static=sum");   // dylib=sum for libsum.so
    println!("cargo::rerun-if-env-changed=HC_LIB_DIR");
}
```

`cc` disparaît alors des `[build-dependencies]`. Le `#[expect]` est nécessaire parce que les lints du workspace s'appliquent aussi à `build.rs`, et que `expect` y est signalé. Or un script de build n'a pas d'autre moyen de signaler une erreur que de paniquer : cargo affiche alors le message et arrête le build.

## Ce que Miri ne voit pas

Sur la branche `demo-miri-fuzz`, `cargo miri test -p rust-calls-c --lib` s'arrête sur `can't call foreign function hc_sum` : Miri interprète le Rust mais n'exécute pas le C. Il contrôle le côté Rust de la frontière, pas l'autre. Pour l'ensemble, il faut Valgrind ou les sanitizers.
