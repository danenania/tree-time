#!/usr/bin/env bash
# Publish mstamp to npm (dry-run mode)

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT/mstamp-node"

echo "==> Publishing mstamp to npm (dry-run)"
echo ""

echo "--- Building native module"
npm run build

echo ""
echo "--- Running npm publish --dry-run"
npm publish --dry-run

echo ""
echo "✅ Dry-run publish successful for npm package"
echo ""
echo "📦 Package details:"
npm pack --dry-run 2>&1 | tail -10
