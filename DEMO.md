# Démo Miri et cargo-fuzz (branche `demo-miri-fuzz`)

Cette branche ajoute au projet modèle la crate `demo-nightly`. Elle contient deux bugs que `cargo test` ne voit pas : une lecture mal alignée dans du code `unsafe`, et un panic sur une trame mal formée. Miri, qui trouve le premier, demande la version nightly de Rust. cargo-fuzz, qui trouve le second, ne la demande que pour AddressSanitizer, qu'il active par défaut. D'où cette branche à part : `rust-toolchain.toml` y est passé en `nightly-2026-12-05`, et `main` reste sur la 1.100.1.

## Préparer, une fois, avec le réseau

Cette branche n'a pas le `.cargo/config.toml` de `main` : cargo y lit crates.io et non `vendor/`, parce que Miri et cargo-fuzz ont besoin de dépendances qui ne sont pas dans `vendor/`.

```sh
git switch demo-miri-fuzz
cargo test -p demo-nightly    # rustup installe le nightly de rust-toolchain.toml au premier lancement
cargo install cargo-fuzz --locked
```

Lancer une fois chaque commande de la démo avant la séance : les compilations sont faites et la démo ne dure que quelques secondes.

## 1. Les tests passent

```sh
cargo test -p demo-nightly
```

Quatre tests verts. `read_word` lit un mot de 32 bits dans une trame d'octets, et ses tests couvrent les quatre décalages possibles. `parse_frame` décode `[label, longueur, payload]`.

## 2. Miri : un comportement indéfini dans l'`unsafe`

```sh
cargo miri test -p demo-nightly
```

Miri exécute les tests dans un interpréteur qui contrôle chaque accès mémoire. Il s'arrête sur `read_word` :

```
error: Undefined Behavior: accessing memory based on pointer with alignment 1, but alignment 4 is required
  --> demo-nightly/src/lib.rs:16:32
```

Le commentaire `// SAFETY:` affirme que la lecture reste dans la trame, et c'est vrai. Mais `ptr.read()` exige aussi un pointeur aligné sur 4 octets, ce qu'un décalage de 1 dans un tableau d'octets ne garantit pas. Sur x86 la lecture passe quand même, d'où les tests verts. Sur d'autres processeurs (certains ARM), elle peut lever une exception matérielle. Et pour le compilateur, c'est un comportement indéfini : il peut optimiser en supposant que ça n'arrive jamais.

Deux corrections possibles :

- garder l'`unsafe` et remplacer `ptr.read()` par `ptr.read_unaligned()` ;
- mieux, se passer d'`unsafe` :

  ```rust
  let bytes = frame.get(offset..offset.checked_add(4)?)?;
  Some(u32::from_le_bytes(bytes.try_into().ok()?))
  ```

**Limite à montrer** : `cargo miri test -p rust-calls-c --lib` s'arrête sur `can't call foreign function hc_sum`. Miri n'exécute pas le code C. Il vérifie le côté Rust de la FFI, pas ce qui se passe de l'autre côté. Pour l'ensemble Rust et C, il faut Valgrind ou les sanitizers.

## 3. cargo-fuzz : un panic sur une entrée imprévue

```sh
cd demo-nightly
cargo fuzz run parse_frame
```

Le fuzzer génère des millions d'entrées et garde celles qui explorent du code nouveau. En quelques secondes :

```
thread '<unnamed>' panicked at demo-nightly/src/lib.rs:40:23
Test unit written to .../fuzz/artifacts/parse_frame/crash-...
```

L'entrée fautive est enregistrée. `cargo fuzz fmt parse_frame fuzz/artifacts/parse_frame/crash-*` l'affiche, par exemple `[10, 4]` : une trame qui annonce 4 octets de payload et n'en contient aucun. `&rest[..4]` panique.

Correction : `payload: rest.get(..usize::from(length))?,` renvoie `None` au lieu de paniquer. Relancé avec `-- -max_total_time=30`, le fuzzer ne trouve plus rien.

**Sans nightly** : `-s none` désactive AddressSanitizer, et cargo-fuzz tourne alors sur la version stable du projet.

```sh
cargo +1.100.1 fuzz run -s none parse_frame
```

Il trouve le même panic, qui vient du contrôle des bornes par Rust. AddressSanitizer reste utile dès que le code fuzzé contient de l'`unsafe` ou du C : il détecte les accès mémoire invalides qui ne provoquent pas de panic.

Le fichier `crash-...` devient naturellement un test de non-régression. Le même principe s'applique à tout décodeur qui lit des données venues de l'extérieur : trames ARINC429, liaison série.

## À retenir

- Les tests vérifient les cas auxquels on a pensé. Miri vérifie que ces mêmes cas ne cachent pas de comportement indéfini. Le fuzzer cherche les cas auxquels on n'a pas pensé.
- Miri demande nightly, cargo-fuzz seulement avec AddressSanitizer. Les deux restent des outils de poste ou de CI, pas de production.
