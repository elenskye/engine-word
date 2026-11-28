#!/bin/sh
# 每轮结束前跑：排版、两种配置（默认、samples）的测试和 clippy、Linux 上能编译。真实副本的核对另跑，见 tests/real.rs。
set -eu

cd "$(dirname "$0")/.."
# 测试不碰共用的花钱账本（GUIDE「五」；本引擎没有花钱的工具，照规矩设上）
ENGINE_LEDGER_DIR="$(mktemp -d "${TMPDIR:-/tmp}/engine-word-ledger-XXXXXX")"
export ENGINE_LEDGER_DIR
trap 'rm -rf "$ENGINE_LEDGER_DIR"' EXIT
cargo fmt --check
cargo test
cargo test --features samples
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features samples -- -D warnings
# 非 macOS 也要能编译（Mac 专属的都在 cfg 后面）；装了 Linux 的 target 才查
if rustup target list --installed 2>/dev/null | grep -q '^aarch64-unknown-linux-gnu$'; then
  cargo clippy --target aarch64-unknown-linux-gnu --all-targets --features samples -- -D warnings
fi
