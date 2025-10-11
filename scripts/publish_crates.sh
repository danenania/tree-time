#!/usr/bin/env bash
# Publish mstamp-core to crates.io (dry-run mode)

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

echo "==> Publishing mstamp-core to crates.io (dry-run)"
echo ""

echo "--- Running cargo publish --dry-run for mstamp-core"
cargo publish --package mstamp-core --dry-run

echo ""
echo "✅ Dry-run publish successful for mstamp-core"
echo ""
echo "📦 Package details:"
cargo package --package mstamp-core --list | head -20
