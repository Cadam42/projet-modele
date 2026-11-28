# Joue le rôle du build C existant : il fait construire le module Rust par cargo,
# puis lie le .a produit dans l'application C.
CC := cc
# Le workspace est à la racine du dépôt, donc target/ aussi.
LIB := ../target/debug/libapi_c.a
# Bibliothèques système dont le .a Rust a besoin
# (cargo rustc --lib --crate-type staticlib -- --print native-static-libs).
LIBS_SYS := -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc

app: c/main.c rust
	$(CC) -Wall -Wextra -Irust/include c/main.c $(LIB) $(LIBS_SYS) -o $@

rust:
	cargo build --manifest-path rust/Cargo.toml

run: app
	./app

clean:
	cargo clean -p api-c
	rm -f app

.PHONY: rust run clean
