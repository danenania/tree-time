#!/usr/bin/env bash
# Build and smoke test the mstamp CLI binary

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

echo "==> Building mstamp CLI"
echo ""

echo "--- Running cargo build for mstamp-cli"
cargo build --package mstamp-cli --release

echo ""
echo "--- Smoke testing CLI binary"
BINARY="./target/release/mstamp"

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
echo "✅ mstamp CLI build and smoke tests passed"
