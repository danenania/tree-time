#!/usr/bin/env bash
# Build Ruby native gem for the current host platform
#
# This is a local wrapper for quick testing. For cross-platform builds,
# use rb_build_gems.sh (Docker) or let CI handle it.

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"
GEM_DIR="$REPO_ROOT/tree-time-rb"

cd "$GEM_DIR"

echo "==> Building Ruby native gem for host platform"
echo ""

# Initialize rbenv (per CLAUDE.md requirements)
eval "$(rbenv init -)"

# Build native gem for current platform
bundle install
bundle exec rake clean
bundle exec rake native gem

echo ""
echo "✅ Native gem built successfully"
echo ""
echo "📦 Built gem:"
ls -lh pkg/*.gem

echo ""
echo "To test:"
echo "  gem install pkg/tree-time-*.gem"
echo "  ruby -r tree_time -e 'puts TreeTime::VERSION'"
