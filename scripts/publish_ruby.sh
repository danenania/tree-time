#!/usr/bin/env bash
# Build and validate Ruby gem

set -euo pipefail

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

cd "$REPO_ROOT/mstamp-rb"

echo "==> Building and validating Ruby gem"
echo ""

# Initialize rbenv
eval "$(rbenv init -)"

echo "--- Installing dependencies"
bundle install

echo ""
echo "--- Compiling native extension"
bundle exec rake compile

echo ""
echo "--- Building gem"
bundle exec rake build

echo ""
echo "✅ Ruby gem build successful"
echo ""
echo "📦 Package details:"
GEM=$(ls -t pkg/*.gem | head -1)
ls -lh "$GEM"
echo ""
echo "--- Gem specification:"
gem specification "$GEM" | head -40
