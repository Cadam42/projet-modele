# Projet modèle Rust

Dépôt de départ pour un projet Rust qui cohabite avec du code C ou C++ : toolchain figée, règles de formatage et de lints, tests, couverture, contrôle des dépendances et script de CI. Il montre les deux sens de l'interopérabilité :

```
projet-modele/
├─ rust-calls-c/      du Rust qui réutilise une bibliothèque C existante (voir son README)
├─ c-calls-rust/      une application C et une C++ (Makefile) qui intègrent un module Rust (voir son README)
├─ ci/verify.sh       tous les contrôles qualité, en local comme en CI
├─ Cargo.toml         workspace : réglages communs aux deux parties Rust, dont les lints
├─ rust-toolchain.toml version de Rust figée et composants nécessaires
├─ vendor/            sources des dépendances, pour compiler sans réseau
├─ .cargo/config.toml dit à cargo de lire vendor/ au lieu de crates.io
├─ rustfmt.toml       formatage
├─ clippy.toml        réglages des lints
└─ deny.toml          règles sur les dépendances
```

Le dépôt se compile et se teste sur le PC (Linux x86_64).

## Les branches

| Branche | Contenu |
|---|---|
| `main` | le projet modèle, sur la version stable de Rust, sans Docker |
| `docker` | `main`, plus un `Dockerfile` : le même environnement de développement sur tous les postes, sans rien installer d'autre que Docker |
| `demo-miri-fuzz` | `main`, plus deux bugs volontaires que les tests ne voient pas, et les outils qui les trouvent, Miri et cargo-fuzz (voir `DEMO.md`) |

## Installation

Pas à pas sur Ubuntu 24.04, natif ou sous WSL2 (Windows). Compter 15 à 20 minutes, surtout pour compiler les outils de l'étape 3.

**1. Outils système** : compilateur C, `make`, `curl`.

```bash
sudo apt update
sudo apt install -y build-essential curl git
```

**2. rustup**, l'installeur de Rust. Il ne sert qu'à installer la version de Rust demandée par le dépôt.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
source ~/.cargo/env
```

Puis, depuis la racine du dépôt, installer la toolchain et les composants listés dans `rust-toolchain.toml` :

```bash
rustup toolchain install
rustc --version     # doit afficher la version de rust-toolchain.toml
```

**3. Outils Cargo** : contrôle des dépendances, couverture et génération du header C. `--locked` et `--version` donnent exactement le même outil sur tous les postes.

```bash
cargo install cargo-deny --version 0.22.2 --locked
cargo install cargo-llvm-cov --version 0.9.2 --locked
cargo install cbindgen --version 0.29.4 --locked
```

**4. Vérifier l'installation** : tous les contrôles doivent passer.

```bash
./ci/verify.sh
```

La dernière ligne affichée est `== All green`.

**5. Éditeur** : VS Code avec l'extension `rust-analyzer` (et, sous Windows, l'extension WSL, en ouvrant le dossier depuis WSL). Le dossier `.vscode/` règle rust-analyzer pour afficher les lints clippy en direct.

## Avec Docker

À la place de l'installation ci-dessus, sur cette branche. Il faut seulement Docker, et le réseau au premier lancement, qui construit l'image (compter quelques minutes). Ensuite, le réseau n'est plus nécessaire : l'image n'est reconstruite que si `Dockerfile` ou `rust-toolchain.toml` changent.

```bash
./ci/docker.sh          # lance ci/verify.sh dans le conteneur
./ci/docker.sh bash     # ouvre un terminal dans le conteneur, pour cargo, make...
```

L'image contient Rust 1.100.1, gcc, g++, make, cargo-deny, cargo-llvm-cov et cbindgen. Elle ne contient pas le code : le dossier du dépôt est monté dans le conteneur, et on l'édite sur le poste comme d'habitude. Le `target/` du conteneur est dans un volume Docker, séparé de celui du poste.

## Au quotidien

Depuis la racine :

| Pour | Commande |
|---|---|
| tout compiler | `cargo build` |
| lancer la démo Rust → C | `cargo run -p rust-calls-c` |
| lancer les démos C → Rust et C++ → Rust | `make -C c-calls-rust run` |
| tous les tests | `cargo test` |
| les tests d'une crate, d'un fichier, un test | `cargo test -p api-c`, `cargo test -p api-c --test api`, `cargo test add_ok` |
| formater le code | `cargo fmt` |
| les lints | `cargo clippy --all-targets` |
| la documentation, dans le navigateur | `cargo doc --no-deps --open` (dans `target/doc/`) |
| la couverture, rapport HTML | `cargo llvm-cov --workspace --html` (dans `target/llvm-cov/html/`) |
| les dépendances | `cargo deny check` (sans réseau : `cargo deny --offline check`) |
| tout, avant de pousser | `./ci/verify.sh` |

## Couverture

`ci/verify.sh` affiche le taux de couverture, sans seuil : aucun taux ne fait échouer le script. Le taux compte tous les tests lancés par `cargo test` (unitaires et intégration), sauf les doctests.

Les tests n'exécutent pas `main`, dont les lignes comptent donc à 0 %. D'où un `main` réduit au minimum : la logique va dans la bibliothèque (`src/lib.rs`), où elle est testée.

## Travailler hors ligne

Les sources des dépendances sont dans `vendor/`, et `.cargo/config.toml` dit à cargo de les y lire. Une fois la toolchain et les outils installés, `./ci/verify.sh` va au bout sans réseau.

Sans réseau, cargo-deny contrôle les dépendances avec la dernière base de vulnérabilités téléchargée. `ci/verify.sh` essaie de la mettre à jour à chaque lancement et signale quand il n'y arrive pas. Deux limites :

- il faut l'avoir téléchargée au moins une fois (`cargo deny fetch db`, ou la copie d'un autre poste : `~/.cargo/advisory-dbs/`) ;
- au bout de 90 jours sans mise à jour, cargo-deny la refuse (réglage `maximum-db-staleness` de `deny.toml`).

**Ajouter une dépendance** demande le réseau, une fois : écrire la ligne dans le `Cargo.toml` de la crate, puis, depuis la racine :

```bash
cargo vendor        # télécharge les sources dans vendor/ et met Cargo.lock à jour
cargo check
```

`Cargo.lock` et `vendor/` vont dans le même commit. Les fichiers de `vendor/` ne se modifient pas : cargo vérifie leur somme de contrôle, et `.gitattributes` empêche Git de convertir leurs fins de ligne.

## Ne garder qu'un des deux sens

Un projet réel n'a souvent besoin que d'un sens : du C ou du C++ qui appelle du Rust (`c-calls-rust/`), ou du Rust qui réutilise du C (`rust-calls-c/`). Pour retirer l'autre, depuis la racine :

**Garder `c-calls-rust/`** (du C ou du C++ appelle du Rust) :

1. Supprimer le dossier : `git rm -r rust-calls-c`.
2. Dans `Cargo.toml`, ne laisser que `members = ["c-calls-rust/rust"]`.
3. `cargo vendor` : la seule dépendance, `cc`, servait à `rust-calls-c` ; `vendor/` se vide. `.cargo/config.toml` reste, pour la première dépendance que vous ajouterez.

**Garder `rust-calls-c/`** (du Rust réutilise du C) :

1. Supprimer le dossier : `git rm -r c-calls-rust`.
2. Dans `Cargo.toml`, ne laisser que `members = ["rust-calls-c"]`.
3. Dans `ci/verify.sh`, retirer les deux dernières étapes avant `All green` : « Generated C header » et « C and C++ applications ». cbindgen devient inutile.
4. `cargo vendor` ne change rien : `cc` sert toujours.

Dans les deux cas, terminer par `cargo check` puis `./ci/verify.sh`, et committer `Cargo.lock` et `vendor/` avec le reste. Mettre aussi à jour l'arborescence en haut de ce README. Les lignes de `.gitignore` qui visent `c-calls-rust/` peuvent rester.

## Règles du projet

Elles sont vérifiées automatiquement par `ci/verify.sh`.

- **Code formaté** par `cargo fmt`. On ne discute pas la mise en forme en revue.
- **Chaque bloc `unsafe` est précédé d'un `// SAFETY:`** qui explique pourquoi il est correct. Chaque `unsafe fn` documente son contrat dans une section `/// # Safety`.
- **Pas de panique dans le code livré** : pas de `unwrap()`, `expect()` ni `panic!` hors des tests. Une fonction appelée depuis le C renvoie un code d'erreur.
- **Tout élément public est documenté** par un commentaire `///`, avec un exemple sous `# Examples` quand c'est utile. Ces exemples sont des doctests : `cargo test` les compile et les exécute, donc la documentation ne peut pas diverger du code. La couverture ne les compte pas (il faudrait la version nightly de Rust).
- **Arithmétique vérifiée** : `checked_add` et équivalents plutôt que `+` quand le résultat peut déborder.
- **Dépendances** : seulement crates.io, licences de la liste de `deny.toml`, aucune vulnérabilité connue.
- **Interface C** : le header de `c-calls-rust` est généré par cbindgen à partir du code Rust, et gardé dans le dépôt. Il se régénère dans le même commit que le code Rust (voir `c-calls-rust/README.md`).

Les lints sont réglés dans `Cargo.toml` (section `[workspace.lints]`), avec une ligne d'explication pour chacun.

## Intégration continue

Le job de CI se résume à lancer `./ci/verify.sh` sur une machine où l'installation ci-dessus a été faite, en général dans une image préparée une fois pour toutes. Le script s'arrête au premier contrôle qui échoue, avec un code de retour non nul, ce que tous les systèmes de CI savent interpréter.

Exemple pour GitLab CI (`.gitlab-ci.yml`) :

```yaml
verify:
  image: <image-avec-les-outils-de-l-installation>
  script:
    - ./ci/verify.sh
```

Exemple pour Jenkins (`Jenkinsfile`) :

```groovy
pipeline {
    agent { label '<agent-avec-les-outils>' }
    stages {
        stage('Verify') { steps { sh './ci/verify.sh' } }
    }
}
```

Le script télécharge la base de vulnérabilités RustSec à chaque lancement : la machine de CI a besoin d'un accès à github.com, ou d'une copie de la base (voir « Travailler hors ligne »).
