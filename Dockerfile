# Development environment: the Rust toolchain of rust-toolchain.toml and the tools of ci/verify.sh.
# The sources are not copied: ci/docker.sh mounts the repository in /work.

FROM rust:1.100.1-slim-bookworm AS tools
RUN cargo install --locked cargo-deny@0.22.2 cargo-llvm-cov@0.9.2 cbindgen@0.29.4

FROM rust:1.100.1-slim-bookworm
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates g++ gcc git make \
    && rm -rf /var/lib/apt/lists/*
COPY --from=tools /usr/local/cargo/bin/cargo-deny /usr/local/cargo/bin/cargo-llvm-cov \
    /usr/local/cargo/bin/cbindgen /usr/local/cargo/bin/

WORKDIR /work
# Clippy, rustfmt...: the components listed in rust-toolchain.toml.
COPY rust-toolchain.toml .
RUN rustup toolchain install

# Advisory database of cargo-deny, so that ci/verify.sh also works without a network
# (cargo deny needs a Cargo.toml, hence the empty crate). Any user can refresh it.
RUN cargo init -q --vcs none --name empty /tmp/empty \
    && cd /tmp/empty && cargo deny fetch db && cd / && rm -rf /tmp/empty \
    && chmod -R a+rwX "$CARGO_HOME" \
    && git config --system --add safe.directory '*'

# The container runs with the user's uid, which has no home directory in the image.
ENV HOME=/tmp
# The volume that ci/docker.sh mounts here takes over these permissions.
RUN mkdir target && chmod 1777 target
CMD ["./ci/verify.sh"]
