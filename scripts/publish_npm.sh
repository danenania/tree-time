#!/usr/bin/env bash
# Publish tree-time to npm (dry-run mode)
#
# NOTE: This script is for LOCAL TESTING ONLY (dry-run validation).
# CI/CD uses matrix builds to create prebuilt binaries for:
#   - macOS: x86_64-apple-darwin, aarch64-apple-darwin (native builds on macos-13/macos-14)
#   - Linux: x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu (native + cross-compile)
#   - Windows: x86_64-pc-windows-msvc (native build on windows-latest)
# All binaries are packaged together in the npm tarball.

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT/tree-time-node"

echo "==> Publishing tree-time to npm (dry-run)"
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
