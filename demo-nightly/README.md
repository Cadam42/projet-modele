# demo-nightly

Deux bugs que `cargo test` ne voit pas, pour la démo Miri et cargo-fuzz. Le déroulé commenté est dans [`../DEMO.md`](../DEMO.md), et les correctifs sont en commentaire sous les lignes fautives de `src/lib.rs`.

Ces commandes utilisent le nightly fixé par `rust-toolchain.toml` (installé au premier lancement) et demandent `cargo install cargo-fuzz --locked`. cargo-fuzz marche aussi sur la 1.100.1, sans AddressSanitizer (`-s none`).

## Miri

Depuis la racine du dépôt :

```sh
cargo test -p demo-nightly                    # 4 tests verts
cargo miri test -p demo-nightly               # comportement indéfini dans read_word
cargo miri test -p rust-calls-c --lib         # limite : Miri n'exécute pas le C
```

## Fuzzing

Depuis ce dossier (`demo-nightly/`) :

```sh
cargo fuzz run parse_frame                            # s'arrête au premier panic
cargo +1.100.1 fuzz run -s none parse_frame           # la même chose sans nightly
cargo fuzz run parse_frame -- -max_total_time=30      # borné à 30 s, après correction
cargo fuzz fmt parse_frame fuzz/artifacts/parse_frame/crash-<hash>   # affiche l'entrée fautive
cargo fuzz run parse_frame fuzz/artifacts/parse_frame/crash-<hash>   # rejoue cette entrée
```
