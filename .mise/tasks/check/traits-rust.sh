#!/usr/bin/env bash
#MISE description="Verify the isolated experimental reviewer without model credentials"
set -euo pipefail

cd tools/traits-rs-experimental
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
deslop-please --lang rust
cargo nextest run --locked
cargo test --locked --doc
cargo doc --locked --no-deps
cargo build --locked
