#!/usr/bin/env bash
set -euo pipefail

# release_cli.sh - Create and push a release tag for tree-time-cli
#
# This script helps create release tags that trigger the GitHub Actions release workflow.
# The workflow (defined in .github/workflows/release.yml) will:
# - Build binaries for all platforms via cargo-dist
# - Create a GitHub Release
# - Upload binaries and installers
# - Publish Homebrew formula
#
# Usage: ./scripts/release_cli.sh <version>
# Example: ./scripts/release_cli.sh 0.1.0

VERSION="${1:-}"

if [ -z "$VERSION" ]; then
    echo "ERROR: Version number required"
    echo "Usage: $0 <version>"
    echo "Example: $0 0.1.0"
    exit 1
fi

# Validate version format (basic semver check)
if ! [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.-]+)?(\+[a-zA-Z0-9.-]+)?$ ]]; then
    echo "ERROR: Invalid version format: $VERSION"
    echo "Expected format: MAJOR.MINOR.PATCH (e.g., 0.1.0, 1.0.0-beta.1)"
    exit 1
fi

TAG="v${VERSION}"

echo "==================================="
echo "Preparing Release: ${TAG}"
echo "==================================="
echo ""

# Check if tag already exists
if git rev-parse "$TAG" >/dev/null 2>&1; then
    echo "ERROR: Tag $TAG already exists"
    echo "Use 'git tag -d $TAG' to delete it locally if needed"
    exit 1
fi

# Check for uncommitted changes
if ! git diff-index --quiet HEAD --; then
    echo "ERROR: You have uncommitted changes"
    echo "Please commit or stash them before creating a release"
    git status --short
    exit 1
fi

# Show current version in Cargo.toml files
echo "Current versions in Cargo.toml files:"
grep "^version" tree-time-cli/Cargo.toml || true
echo ""

# Confirm with user
echo "This will:"
echo "  1. Create tag: $TAG"
echo "  2. Push tag to GitHub"
echo "  3. Trigger GitHub Actions release workflow"
echo ""
read -p "Continue? (y/N) " -n 1 -r
echo ""

if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "Cancelled."
    exit 0
fi

echo ""
echo "Creating tag: $TAG"
git tag -a "$TAG" -m "Release $TAG"

echo "Pushing tag to GitHub..."
git push origin "$TAG"

echo ""
echo "==================================="
echo "Release tag pushed successfully!"
echo "==================================="
echo ""
echo "GitHub Actions will now:"
echo "  - Build binaries for all platforms"
echo "  - Create GitHub Release"
echo "  - Upload artifacts and installers"
echo "  - Publish Homebrew formula"
echo ""
echo "Monitor progress at:"
echo "  https://github.com/danenania/tree-time/actions"
echo ""
echo "Release will be available at:"
echo "  https://github.com/danenania/tree-time/releases/tag/$TAG"
