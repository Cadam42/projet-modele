# Plays the role of the existing C build: it has cargo build the Rust module,
# then links the resulting .a into the C application.
CC := cc
# The workspace is at the repository root, so target/ is too.
LIB := ../target/debug/libapi_c.a
# System libraries the Rust .a needs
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
