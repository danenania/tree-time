#!/usr/bin/env bash
# Run all build and test scripts for all mstamp components

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT"

echo "════════════════════════════════════════════════════════════"
echo "  mstamp: Running all builds and tests"
echo "════════════════════════════════════════════════════════════"
echo ""

# Track failures
FAILED_COMPONENTS=()

# Test 1: Rust Core
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  1/5: Rust Core (mstamp-core)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if "$SCRIPT_DIR/build_core.sh"; then
    echo "✅ Rust Core passed"
else
    echo "❌ Rust Core failed"
    FAILED_COMPONENTS+=("Rust Core")
fi
echo ""

# Test 2: CLI
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  2/5: CLI (mstamp-cli)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if "$SCRIPT_DIR/build_cli.sh"; then
    echo "✅ CLI passed"
else
    echo "❌ CLI failed"
    FAILED_COMPONENTS+=("CLI")
fi
echo ""

# Test 3: Node.js
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  3/5: Node.js (mstamp-node)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if (cd mstamp-node && npm install && npm run build && npm test); then
    echo "✅ Node.js passed"
else
    echo "❌ Node.js failed"
    FAILED_COMPONENTS+=("Node.js")
fi
echo ""

# Test 4: Python
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  4/5: Python (mstamp-py)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if (cd mstamp-py && python3 -m venv .venv && source .venv/bin/activate && pip install -e . && pip install pytest && pytest); then
    echo "✅ Python passed"
else
    echo "❌ Python failed"
    FAILED_COMPONENTS+=("Python")
fi
echo ""

# Test 5: Ruby
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "  5/5: Ruby (mstamp-rb)"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if (cd mstamp-rb && gem install bundler:2.6.7 --user-install 2>/dev/null || true && bundle install && bundle exec rake compile && bundle exec rake test); then
    echo "✅ Ruby passed"
else
    echo "❌ Ruby failed"
    FAILED_COMPONENTS+=("Ruby")
fi
echo ""

# Summary
echo "════════════════════════════════════════════════════════════"
echo "  Summary"
echo "════════════════════════════════════════════════════════════"

if [ ${#FAILED_COMPONENTS[@]} -eq 0 ]; then
    echo "✅ All components passed!"
    exit 0
else
    echo "❌ Failed components: ${FAILED_COMPONENTS[*]}"
    exit 1
fi
