#!/bin/sh
# 每轮结束前跑：排版、两种配置（默认、samples）的测试和 clippy。真实副本的核对另跑，见 tests/real.rs。
set -eu

cd "$(dirname "$0")/.."
cargo fmt --check
cargo test
cargo test --features samples
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features samples -- -D warnings
