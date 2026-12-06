# Projet modèle Rust

Dépôt de départ pour un projet Rust qui cohabite avec du code C : toolchain figée, règles de formatage et de lints, tests, couverture, contrôle des dépendances et script de CI. Il montre les deux sens de l'interopérabilité :

```
projet-modele/
├─ rust-calls-c/      du Rust qui réutilise une bibliothèque C existante (voir son README)
├─ c-calls-rust/      une application C (Makefile) qui intègre un module Rust (voir son README)
├─ ci/verify.sh       tous les contrôles qualité, en local comme en CI
├─ Cargo.toml         workspace : réglages communs aux deux parties Rust, dont les lints
├─ rust-toolchain.toml version de Rust figée et composants nécessaires
├─ rustfmt.toml       formatage
├─ clippy.toml        réglages des lints
└─ deny.toml          règles sur les dépendances
```

Le dépôt se compile et se teste sur le PC (Linux x86_64). La compilation pour la cible embarquée viendra dans une version suivante.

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

**3. Outils Cargo** : contrôle des dépendances et couverture. `--locked` et `--version` donnent exactement le même outil sur tous les postes.

```bash
cargo install cargo-deny --version 0.22.2 --locked
cargo install cargo-llvm-cov --version 0.9.2 --locked
```

**4. Vérifier l'installation** : tous les contrôles doivent passer.

```bash
./ci/verify.sh
```

La dernière ligne affichée est `== All green`.

**5. Éditeur** : VS Code avec l'extension `rust-analyzer` (et, sous Windows, l'extension WSL, en ouvrant le dossier depuis WSL). Le dossier `.vscode/` règle rust-analyzer pour afficher les lints clippy en direct.

## Au quotidien

Depuis la racine :

| Pour | Commande |
|---|---|
| tout compiler | `cargo build` |
| lancer la démo Rust → C | `cargo run -p rust-calls-c` |
| lancer la démo C → Rust | `make -C c-calls-rust run` |
| tous les tests | `cargo test` |
| les tests d'une crate, d'un fichier, un test | `cargo test -p api-c`, `cargo test -p api-c --test api`, `cargo test add_ok` |
| formater le code | `cargo fmt` |
| les lints | `cargo clippy --all-targets` |
| la documentation, dans le navigateur | `cargo doc --no-deps --open` (dans `target/doc/`) |
| la couverture, rapport HTML | `cargo llvm-cov --workspace --html` (dans `target/llvm-cov/html/`) |
| les dépendances | `cargo deny check` |
| tout, avant de pousser | `./ci/verify.sh` |

## Règles du projet

Elles sont vérifiées automatiquement par `ci/verify.sh`.

- **Code formaté** par `cargo fmt`. On ne discute pas la mise en forme en revue.
- **Chaque bloc `unsafe` est précédé d'un `// SAFETY:`** qui explique pourquoi il est correct. Chaque `unsafe fn` documente son contrat dans une section `/// # Safety`.
- **Pas de panique dans le code livré** : pas de `unwrap()`, `expect()` ni `panic!` hors des tests. Une fonction appelée depuis le C renvoie un code d'erreur.
- **Tout élément public est documenté** par un commentaire `///`, avec un exemple sous `# Examples` quand c'est utile. Ces exemples sont des doctests : `cargo test` les compile et les exécute, donc la documentation ne peut pas diverger du code. La couverture ne les compte pas (il faudrait la version nightly de Rust).
- **Arithmétique vérifiée** : `checked_add` et équivalents plutôt que `+` quand le résultat peut déborder.
- **Dépendances** : seulement crates.io, licences de la liste de `deny.toml`, aucune vulnérabilité connue.
- **Interface C** : le header de `c-calls-rust` est écrit à la main et se met à jour dans le même commit que le code Rust (voir `c-calls-rust/README.md`).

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

`cargo deny check` télécharge la base de vulnérabilités RustSec à chaque lancement : la machine de CI a besoin d'un accès à github.com, ou d'une copie locale de la base.
