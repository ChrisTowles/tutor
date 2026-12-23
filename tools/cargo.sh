#!/usr/bin/env bash
# cargo, inside the build container (tools/build.Dockerfile), with this PC's Rust toolchain and crate cache.
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
rustup=${RUSTUP_HOME:-$HOME/.rustup} cargo=${CARGO_HOME:-$HOME/.cargo}
docker build -q -t tutor-build - < "$repo/tools/build.Dockerfile" >/dev/null
exec docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp -e RUSTUP_HOME="$rustup" -e CARGO_HOME="$cargo" \
  -e PATH="$cargo/bin:/usr/bin:/bin" -v "$rustup:$rustup" -v "$cargo:$cargo" -v "$repo:$repo" -w "$repo" \
  tutor-build cargo "$@"
