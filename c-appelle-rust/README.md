# c-appelle-rust : une application C qui appelle du Rust

Ce dossier joue le rôle d'un projet C existant, avec son propre build (ici un `Makefile`), dans lequel on ajoute un module écrit en Rust. Le module est compilé en bibliothèque statique (`.a`) que l'application C lie comme n'importe quelle autre bibliothèque.

```
c-appelle-rust/
├─ Makefile              le build C : fait construire le module Rust par cargo, puis lie le .a
├─ c/main.c              l'application C
└─ rust/
   ├─ Cargo.toml         crate-type = ["staticlib", "rlib"]
   ├─ src/lib.rs         les fonctions exportées (extern "C", #[unsafe(no_mangle)])
   └─ include/api_c.h    le header que l'application C inclut
```

## Construire et lancer

```bash
make run
```

Le `Makefile` :

1. lance `cargo build`, qui produit `../target/debug/libapi_c.a` (le `target/` est à la racine du dépôt, partagé par tout le workspace) ;
2. compile `c/main.c` avec `-Irust/include` et le lie avec ce `.a` et les bibliothèques système dont il a besoin (`LIBS_SYS`).

`LIBS_SYS` vient de la commande suivante, à relancer si la cible ou la toolchain change :

```bash
cd rust && cargo rustc --lib --crate-type staticlib -- --print native-static-libs
```

## Le header est écrit à la main

`rust/include/api_c.h` est écrit à la main : chaque signature doit correspondre exactement à la fonction Rust. **Rien ne le vérifie.** Si le header déclare `int64_t a` alors que Rust attend un `i32`, tout compile et le programme peut même sembler fonctionner : l'erreur reste invisible tant que les valeurs restent petites.

Règle : toute modification d'une fonction exportée dans `src/lib.rs` se reporte dans le header dans le même commit, et la revue compare les deux.

## Variante : générer le header avec cbindgen

`cbindgen` lit le code Rust et écrit le header. Il s'installe avec Cargo, sans autre dépendance :

```bash
cargo install cbindgen --version 0.29.4 --locked
```

Créer `rust/cbindgen.toml` :

```toml
language = "C"
pragma_once = true
cpp_compat = true          # gardes extern "C" pour un appelant C++

[enum]
prefix_with_name = true    # Status::Ok devient Status_Ok
```

Générer le header, depuis `rust/` :

```bash
cbindgen --config cbindgen.toml --output include/api_c.h
```

Les commentaires `///` du code Rust, dont les sections `# Safety`, sont recopiés dans le header.

On garde le header généré dans le dépôt : il se relit en revue, et le build n'a pas besoin de cbindgen. Pour s'assurer qu'il n'a pas été oublié après une modification du code Rust, la CI lance :

```bash
cbindgen --config cbindgen.toml --output include/api_c.h --verify
```

Cette commande échoue (« Bindings changed ») si le header du dépôt ne correspond plus au code Rust.
