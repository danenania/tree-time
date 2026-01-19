#!/usr/bin/env bash
# Publish tree-time-core to crates.io (dry-run mode)

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

echo "==> Publishing tree-time to crates.io (dry-run)"
echo ""

echo "--- Running cargo publish --dry-run for tree-time"
cargo publish --package tree-time --dry-run

echo ""
echo "✅ Dry-run publish successful for tree-time"
echo ""
echo "📦 Package details:"
cargo package --package tree-time --list | head -20
