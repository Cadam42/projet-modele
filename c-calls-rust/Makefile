# Plays the role of the existing C/C++ build: it has cargo build the Rust module,
# then links the resulting .a into the C and C++ applications.
CC := cc
CXX := c++
# The workspace is at the repository root, so target/ is too.
LIB := ../target/debug/libapi_c.a
# System libraries the Rust .a needs
# (cargo rustc --lib --crate-type staticlib -- --print native-static-libs).
LIBS_SYS := -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc

all: app app-cpp

app: c/main.c rust
	$(CC) -Wall -Wextra -Irust/include c/main.c $(LIB) $(LIBS_SYS) -o $@

app-cpp: cpp/main.cpp rust
	$(CXX) -std=c++17 -Wall -Wextra -Irust/include cpp/main.cpp $(LIB) $(LIBS_SYS) -o $@

rust:
	cargo build --manifest-path rust/Cargo.toml

run: all
	./app
	./app-cpp

clean:
	cargo clean -p api-c
	rm -f app app-cpp

.PHONY: all rust run clean
