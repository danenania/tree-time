#!/usr/bin/env bash
# Build and validate Python package for PyPI
#
# NOTE: This script is for LOCAL TESTING ONLY (dry-run validation).
# CI/CD uses PyO3/maturin-action to build cross-platform wheels for:
#   - macOS: x86_64, aarch64
#   - Linux: x86_64, aarch64 (manylinux)
#   - Python versions: 3.9, 3.10, 3.11, 3.12
# See .github/workflows/release.yml (build-python-wheels jobs)

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT/tree-time-py"

echo "==> Building and validating Python package for PyPI"
echo ""

# Create venv if it doesn't exist
if [ ! -d ".venv" ]; then
    echo "--- Creating virtual environment"
    python3 -m venv .venv
fi

# Activate venv and install dependencies
echo "--- Installing build dependencies"
source .venv/bin/activate
pip install --quiet maturin twine

echo ""
echo "--- Building wheel with maturin"
maturin build --release

echo ""
echo "--- Running twine check on built wheel"
WHEEL=$(ls -t "$REPO_ROOT/target/wheels"/*.whl | head -1)
twine check "$WHEEL"

echo ""
echo "✅ Python package build and validation successful"
echo ""
echo "📦 Package details:"
ls -lh "$WHEEL"
unzip -l "$WHEEL" | head -20
