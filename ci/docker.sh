#!/usr/bin/env bash
# Runs a command in the development container, ci/verify.sh by default:
#   ./ci/docker.sh
#   ./ci/docker.sh bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Built only when the Dockerfile or the toolchain changes: offline, a build would fail
# (Docker asks the registry about the base image even when it is cached).
image=projet-modele:$(cat Dockerfile rust-toolchain.toml | sha256sum | cut -c1-12)
docker image inspect "$image" >/dev/null 2>&1 || docker build -t "$image" .

# Must exist first, or Docker creates it as root.
mkdir -p target
tty=()
if [ -t 0 ] && [ -t 1 ]; then tty=(-it); fi
# target/ is a volume: the container and the PC do not share their build outputs (different glibc).
docker run --rm "${tty[@]}" -u "$(id -u):$(id -g)" \
    -v "$PWD":/work -v projet-modele-target:/work/target \
    "$image" "$@"
