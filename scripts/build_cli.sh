#!/usr/bin/env bash
# Build and smoke test the tree-time CLI binary

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

echo "==> Building tree-time CLI"
echo ""

echo "--- Running cargo build for tree-time-cli"
cargo build --package tree-time-cli --release

echo ""
echo "--- Smoke testing CLI binary"
BINARY="./target/release/tree-time"

if [ ! -f "$BINARY" ]; then
    echo "❌ Error: Binary not found at $BINARY"
    exit 1
fi

# Test 1: Binary executes
echo "Testing: $BINARY --help"
"$BINARY" --help > /dev/null

# Test 2: Binary shows version
echo "Testing: $BINARY --version"
"$BINARY" --version

echo ""
echo "✅ tree-time CLI build and smoke tests passed"
