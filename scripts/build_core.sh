#!/usr/bin/env bash
# Build and test tree-time-core with full checks

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

echo "==> Building tree-time-core"
echo ""

echo "--- Running cargo fmt check"
cargo fmt --package tree-time -- --check

echo ""
echo "--- Running cargo clippy (warnings only, non-blocking)"
cargo clippy --package tree-time -- -D warnings || echo "⚠️  Clippy warnings present (non-blocking)"

echo ""
echo "--- Running cargo test"
cargo test --package tree-time

echo ""
echo "✅ tree-time-core build and tests passed"
