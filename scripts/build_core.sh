#!/usr/bin/env bash
# Build and test mstamp-core with full checks

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

echo "==> Building mstamp-core"
echo ""

echo "--- Running cargo fmt check"
cargo fmt --package mstamp-core -- --check

echo ""
echo "--- Running cargo clippy (warnings only, non-blocking)"
cargo clippy --package mstamp-core -- -D warnings || echo "⚠️  Clippy warnings present (non-blocking)"

echo ""
echo "--- Running cargo test"
cargo test --package mstamp-core

echo ""
echo "✅ mstamp-core build and tests passed"
