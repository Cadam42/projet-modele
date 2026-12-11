# c-calls-rust : une application C ou C++ qui appelle du Rust

Ce dossier joue le rôle d'un projet C ou C++ existant, avec son propre build (ici un `Makefile`), dans lequel on ajoute un module écrit en Rust. Le module est compilé en bibliothèque statique (`.a`) que l'application lie comme n'importe quelle autre bibliothèque.

```
c-calls-rust/
├─ Makefile              le build C : fait construire le module Rust par cargo, puis lie le .a
├─ c/main.c              l'application C
├─ cpp/main.cpp          l'application C++
└─ rust/
   ├─ Cargo.toml         crate-type = ["staticlib", "rlib"]
   ├─ src/lib.rs         les fonctions exportées (extern "C", #[unsafe(no_mangle)])
   ├─ cbindgen.toml      les réglages de cbindgen, qui génère le header
   └─ include/api_c.h    le header généré, que les applications C et C++ incluent
```

## Construire et lancer

```bash
make run
```

Le `Makefile` :

1. lance `cargo build`, qui produit `../target/debug/libapi_c.a` (le `target/` est à la racine du dépôt, partagé par tout le workspace) ;
2. compile `c/main.c` et `cpp/main.cpp` avec `-Irust/include`, et lie chacun avec ce `.a` et les bibliothèques système dont il a besoin (`LIBS_SYS`).

`LIBS_SYS` vient de la commande suivante, à relancer si la cible ou la toolchain change :

```bash
cd rust && cargo rustc --lib --crate-type staticlib -- --print native-static-libs
```

## Le header est généré par cbindgen

`cbindgen` lit `src/lib.rs` et écrit `rust/include/api_c.h`. Après une modification d'une fonction exportée, d'un type ou d'un commentaire `///`, le régénérer depuis `rust/` :

```bash
cbindgen --config cbindgen.toml --output include/api_c.h
```

Ce qu'il produit :

- une déclaration C pour chaque fonction `extern "C"` exportée, avec les types traduits (`i32` devient `int32_t`, `*const c_char` devient `const char *`) ;
- un `typedef` pour chaque type `#[repr(C)]` utilisé par ces fonctions : ici l'énumération `Status` ;
- les commentaires `///` du code Rust, recopiés tels quels, dont les sections `# Safety` et les exemples en Rust ;
- les gardes `extern "C"` pour le C++ (option `cpp_compat`).

Le header est gardé dans le dépôt : il se relit en revue, et le build n'a pas besoin de cbindgen.

### Comparé à un header écrit à la main

| | Écrit à la main | Généré par cbindgen |
|---|---|---|
| Accord avec le code Rust | rien ne le vérifie | vérifié par `ci/verify.sh` |
| Après une modification | deux fichiers à changer | une commande à lancer |
| Commentaires | écrits pour le lecteur C | ceux du code Rust, avec leurs exemples en Rust |
| Outil à installer | aucun | cbindgen, seulement pour qui modifie l'interface |

L'interface est la même dans les deux cas : mêmes fonctions, mêmes types. La différence est l'accord avec le code Rust. Si un header écrit à la main déclare `int64_t a` alors que Rust attend un `i32`, tout compile et le programme peut même sembler fonctionner : l'erreur reste invisible tant que les valeurs restent petites.

`ci/verify.sh` lance la même commande avec `--verify`. Elle échoue (« Bindings changed ») si le header du dépôt ne correspond plus au code Rust :

```bash
cbindgen --config cbindgen.toml --output include/api_c.h --verify
```

## Appeler le module depuis le C++

`cpp/main.cpp` inclut le même header que `c/main.c`. Sa fonction `add` enveloppe `rust_add` : elle transforme le code de retour en `std::optional`, et le reste du code C++ ne voit ni pointeur ni code d'erreur.
