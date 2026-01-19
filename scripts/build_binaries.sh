#!/usr/bin/env bash
set -euo pipefail

# build_binaries.sh - Build cross-platform CLI binaries using cargo-dist
#
# This script wraps `cargo dist build` to create binaries for target platforms.
# No uploading is performed - this is purely for local testing.
#
# Note: Cross-compilation has limitations. On macOS, only macOS binaries can be built.
# On Linux, only Linux binaries can be built. GitHub Actions will build all platforms.

echo "==================================="
echo "Building CLI Binaries via cargo-dist"
echo "==================================="

# Check if cargo-dist is installed
if ! command -v cargo-dist &> /dev/null; then
    echo "ERROR: cargo-dist not found"
    echo "Install with: cargo install cargo-dist --version 0.22.1"
    exit 1
fi

echo ""
echo "Note: This will attempt to build for all configured targets."
echo "Cross-compilation may fail (this is expected locally)."
echo "GitHub Actions will build all platforms on native runners."
echo ""
echo "Running cargo dist build..."
echo ""

# Build artifacts for all configured targets
# --artifacts=local builds only platform-specific artifacts (no global ones)
# Errors in cross-compilation are expected and can be ignored for local testing
cargo dist build --artifacts=local || true

echo ""
echo "==================================="
echo "Build Complete!"
echo "==================================="
echo ""
echo "Successfully built binaries:"
find target/distrib -name "tree-time" -type f -exec ls -lh {} \; 2>/dev/null || echo "No binaries found"
