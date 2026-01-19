#!/usr/bin/env bash
# Build Ruby native gems for multiple platforms using rake-compiler-dock
#
# Produces platform-specific gems:
#   - tree-time-0.1.0-x86_64-linux.gem
#   - tree-time-0.1.0-aarch64-linux.gem
#
# macOS gems (arm64-darwin, x86_64-darwin) should be built natively on macOS runners
# since cross-compiling for macOS in Docker is not practical.

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"
GEM_DIR="$REPO_ROOT/tree-time-rb"

cd "$GEM_DIR"

echo "==> Building Ruby native gems with rake-compiler-dock"
echo ""

# Docker image for cross-compilation
DOCK_IMAGE="larskanis/rake-compiler-dock:1.5.0-mri-x86_64-linux"

# Ensure pkg directory exists
mkdir -p pkg

# Build for Linux x86_64
echo "--- Building for x86_64-linux"
docker run --rm \
  -v "$GEM_DIR:/work" \
  -w /work \
  "$DOCK_IMAGE" \
  bash -c "bundle install && rake clean && rake native:x86_64-linux gem"

# Build for Linux aarch64 (requires QEMU for cross-compilation)
echo ""
echo "--- Building for aarch64-linux"
docker run --rm \
  -v "$GEM_DIR:/work" \
  -w /work \
  "$DOCK_IMAGE" \
  bash -c "bundle install && rake clean && rake native:aarch64-linux gem"

echo ""
echo "✅ Linux native gems built successfully"
echo ""
echo "📦 Built gems:"
ls -lh pkg/*.gem

echo ""
echo "Note: macOS gems (arm64-darwin, x86_64-darwin) should be built natively"
echo "      Run this script on macOS runners for native builds."
