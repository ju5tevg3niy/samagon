#!/usr/bin/env bash

set -xeuo pipefail

export RUST_BACKTRACE=1
export CARGO_BUILD_JOBS=2

cargo fmt --check
cargo clippy --quiet --workspace --all-targets -- -D warnings
cargo build  --quiet --workspace
cargo build  --quiet --workspace --release
cargo test   --quiet --workspace
# cargo doc --workspace
