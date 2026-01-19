#!/usr/bin/env bash
#
# tree-time installer script
#
# This script downloads and installs the latest tree-time CLI binary.
#
# Usage:
#   curl --proto '=https' --tlsv1.2 -LsSf https://raw.githubusercontent.com/danenania/tree-time/main/scripts/install.sh | sh
#
# Or with a specific version:
#   TREE_TIME_VERSION=0.1.0 curl --proto '=https' --tlsv1.2 -LsSf https://raw.githubusercontent.com/danenania/tree-time/main/scripts/install.sh | sh
#
# Note: cargo-dist also generates tree-time-cli-installer.sh in GitHub releases,
# which provides an alternative installation method.

set -e

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )

PLATFORM=
ARCH=
VERSION=
RELEASES_URL="https://github.com/danenania/tree-time/releases/download"

# Ensure cleanup happens on exit and on specific signals
trap cleanup EXIT
trap cleanup INT TERM

cleanup () {
  cd "${SCRIPT_DIR}"
  rm -rf tree-time_install_tmp
}

# Set platform
case "$(uname -s)" in
 Darwin)
   PLATFORM='apple-darwin'
   ;;

 Linux)
   PLATFORM='unknown-linux-gnu'
   ;;

 FreeBSD)
   PLATFORM='unknown-freebsd'
   ;;

 CYGWIN*|MINGW*|MSYS*)
   PLATFORM='windows'
   ;;

 *)
   echo "Platform may or may not be supported. Will attempt to install."
   PLATFORM='unknown-linux-gnu'
   ;;
esac

if [[ "$PLATFORM" == "windows" ]]; then
  echo "🚨 Windows is only supported via WSL. It doesn't work in the Windows CMD prompt or PowerShell."
  echo "How to install WSL 👉 https://learn.microsoft.com/en-us/windows/wsl/about"
  exit 1
fi

# Set arch
if [[ "$(uname -m)" == 'x86_64' ]]; then
  ARCH="x86_64"
elif [[ "$(uname -m)" == 'arm64' || "$(uname -m)" == 'aarch64' ]]; then
  ARCH="aarch64"
else
  echo "🚨 Unsupported architecture: $(uname -m)"
  echo "Supported: x86_64, aarch64/arm64"
  exit 1
fi

if [[ "$(cat /proc/1/cgroup 2> /dev/null | grep docker | wc -l)" > 0 ]] || [ -f /.dockerenv ]; then
  IS_DOCKER=true
else
  IS_DOCKER=false
fi

# Set Version
if [[ -z "${TREE_TIME_VERSION}" ]]; then
  VERSION=$(curl -sL https://api.github.com/repos/danenania/tree-time/releases/latest | grep '"tag_name":' | sed -E 's/.*"v([^"]+)".*/\1/')
  if [[ -z "$VERSION" ]]; then
    echo "⚠️  Could not detect latest version. Using default: 0.1.0"
    VERSION="0.1.0"
  fi
else
  VERSION=$TREE_TIME_VERSION
  echo "Using custom version $VERSION"
fi


ensure_tt_alias () {
  local install_dir="/usr/local/bin"
  local target="${install_dir}/tree-time"
  local link="${install_dir}/tt"

  if [[ -e "${link}" ]]; then
    return
  fi

  if [[ -x "${target}" ]]; then
    if ln -s "${target}" "${link}" 2>/dev/null; then
      return
    fi
    if hash sudo 2>/dev/null; then
      sudo ln -s "${target}" "${link}" 2>/dev/null || true
    fi
  fi
}

welcome_tree_time () {
  echo ""
  echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
  echo ""
  echo "⏱  tree-time v$VERSION • Quick Install"
  echo ""
  echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
  echo ""
}

download_tree_time () {
  TAG="v${VERSION}"

  # cargo-dist format: tree-time-cli-{version}-{arch}-{platform}.tar.xz
  TARBALL="tree-time-cli-${ARCH}-${PLATFORM}.tar.xz"
  url="${RELEASES_URL}/${TAG}/${TARBALL}"

  mkdir -p tree-time_install_tmp
  cd tree-time_install_tmp

  echo "📥 Downloading tree-time tarball"
  echo ""
  echo "👉 $url"
  echo ""

  if ! curl -s -L -f -o tree_time.tar.xz "${url}"; then
    echo ""
    echo "❌ Failed to download tree-time"
    echo ""
    echo "URL attempted: $url"
    echo ""
    echo "Please check:"
    echo "  - Version ${VERSION} exists: https://github.com/danenania/tree-time/releases"
    echo "  - Platform ${ARCH}-${PLATFORM} is supported"
    echo ""
    exit 1
  fi

  echo "📦 Extracting tarball..."
  tar xf tree_time.tar.xz 1> /dev/null

  should_sudo=false

  if [ "$PLATFORM" == "apple-darwin" ] || $IS_DOCKER ; then
    if [[ -d /usr/local/bin ]]; then
      if ! mv tree-time /usr/local/bin/ 2>/dev/null; then
        echo "Permission denied when attempting to move tree-time to /usr/local/bin."
        if hash sudo 2>/dev/null; then
          should_sudo=true
          echo "Attempting to use sudo to complete installation."
          sudo mv tree-time /usr/local/bin/
          if [[ $? -eq 0 ]]; then
            echo "✅ tree-time is installed in /usr/local/bin"
            echo ""
          else
            echo "Failed to install tree-time using sudo. Please manually move tree-time to a directory in your PATH."
            exit 1
          fi
        else
          echo "sudo not found. Please manually move tree-time to a directory in your PATH."
          exit 1
        fi
      else
        echo "✅ tree-time is installed in /usr/local/bin"
      fi
    else
      echo >&2 'Error: /usr/local/bin does not exist. Create this directory with appropriate permissions, then re-install.'
      exit 1
    fi
  else
    if [ $UID -eq 0 ]
    then
      # we are root
      mv tree-time /usr/local/bin/
    elif hash sudo 2>/dev/null;
    then
      # not root, but can sudo
      sudo mv tree-time /usr/local/bin/
      should_sudo=true
    else
      echo "ERROR: This script must be run as root or be able to sudo to complete the installation."
      exit 1
    fi

    echo "✅ tree-time is installed in /usr/local/bin"
  fi
}

welcome_tree_time
download_tree_time
ensure_tt_alias

echo ""
echo "🎉 Installation complete"
echo ""
echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
echo ""
echo "⚡️ Run 'tree-time --help' (or 'tt --help') to get started"
echo ""
echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
echo ""
echo "📚 Documentation 👉 https://github.com/danenania/tree-time"
echo ""
echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
echo ""
