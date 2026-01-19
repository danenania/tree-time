#!/usr/bin/env bash
# Run all publish scripts in dry-run mode

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

echo "════════════════════════════════════════════════════════════"
echo "  tree-time: Dry-run publish validation"
echo "════════════════════════════════════════════════════════════"
echo ""

# Track failures
FAILED_COMPONENTS=()

# Test 1: crates.io
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  1/4: crates.io (tree-time-core)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if "$SCRIPT_DIR/publish_crates.sh"; then
    echo "✅ crates.io dry-run passed"
else
    echo "❌ crates.io dry-run failed"
    FAILED_COMPONENTS+=("crates.io")
fi
echo ""

# Test 2: npm
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  2/4: npm (tree-time)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if "$SCRIPT_DIR/publish_npm.sh"; then
    echo "✅ npm dry-run passed"
else
    echo "❌ npm dry-run failed"
    FAILED_COMPONENTS+=("npm")
fi
echo ""

# Test 3: PyPI
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  3/4: PyPI (tree-time)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if "$SCRIPT_DIR/publish_pypi.sh"; then
    echo "✅ PyPI dry-run passed"
else
    echo "❌ PyPI dry-run failed"
    FAILED_COMPONENTS+=("PyPI")
fi
echo ""

# Test 4: RubyGems
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  4/4: RubyGems (tree-time)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if "$SCRIPT_DIR/publish_ruby.sh"; then
    echo "✅ RubyGems dry-run passed"
else
    echo "❌ RubyGems dry-run failed"
    FAILED_COMPONENTS+=("RubyGems")
fi
echo ""

# Summary
echo "════════════════════════════════════════════════════════════"
echo "  Summary"
echo "════════════════════════════════════════════════════════════"

if [ ${#FAILED_COMPONENTS[@]} -eq 0 ]; then
    echo "✅ All dry-run publishes passed!"
    echo ""
    echo "Ready to publish to:"
    echo "  - crates.io (tree-time-core)"
    echo "  - npm (tree-time)"
    echo "  - PyPI (tree-time)"
    echo "  - RubyGems (tree-time)"
    exit 0
else
    echo "❌ Failed components: ${FAILED_COMPONENTS[*]}"
    exit 1
fi
