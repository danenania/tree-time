#!/usr/bin/env bash
#
# mstamp installer script
#
# This script downloads and installs the latest mstamp CLI binary.
#
# Usage:
#   curl --proto '=https' --tlsv1.2 -LsSf https://raw.githubusercontent.com/danenania/mstamp/main/scripts/install.sh | sh
#
# Or with a specific version:
#   MSTAMP_VERSION=0.1.0 curl --proto '=https' --tlsv1.2 -LsSf https://raw.githubusercontent.com/danenania/mstamp/main/scripts/install.sh | sh
#
# Note: cargo-dist also generates mstamp-cli-installer.sh in GitHub releases,
# which provides an alternative installation method.

set -e

SCRIPT_DIR=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )

PLATFORM=
ARCH=
VERSION=
RELEASES_URL="https://github.com/danenania/mstamp/releases/download"

# Ensure cleanup happens on exit and on specific signals
trap cleanup EXIT
trap cleanup INT TERM

cleanup () {
  cd "${SCRIPT_DIR}"
  rm -rf mstamp_install_tmp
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
if [[ -z "${MSTAMP_VERSION}" ]]; then
  VERSION=$(curl -sL https://api.github.com/repos/danenania/mstamp/releases/latest | grep '"tag_name":' | sed -E 's/.*"v([^"]+)".*/\1/')
  if [[ -z "$VERSION" ]]; then
    echo "⚠️  Could not detect latest version. Using default: 0.1.0"
    VERSION="0.1.0"
  fi
else
  VERSION=$MSTAMP_VERSION
  echo "Using custom version $VERSION"
fi

welcome_mstamp () {
  echo ""
  echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
  echo ""
  echo "⏱  mstamp v$VERSION • Quick Install"
  echo ""
  echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
  echo ""
}

download_mstamp () {
  TAG="v${VERSION}"

  # cargo-dist format: mstamp-cli-{version}-{arch}-{platform}.tar.xz
  TARBALL="mstamp-cli-${ARCH}-${PLATFORM}.tar.xz"
  url="${RELEASES_URL}/${TAG}/${TARBALL}"

  mkdir -p mstamp_install_tmp
  cd mstamp_install_tmp

  echo "📥 Downloading mstamp tarball"
  echo ""
  echo "👉 $url"
  echo ""

  if ! curl -s -L -f -o mstamp.tar.xz "${url}"; then
    echo ""
    echo "❌ Failed to download mstamp"
    echo ""
    echo "URL attempted: $url"
    echo ""
    echo "Please check:"
    echo "  - Version ${VERSION} exists: https://github.com/danenania/mstamp/releases"
    echo "  - Platform ${ARCH}-${PLATFORM} is supported"
    echo ""
    exit 1
  fi

  echo "📦 Extracting tarball..."
  tar xf mstamp.tar.xz 1> /dev/null

  should_sudo=false

  if [ "$PLATFORM" == "apple-darwin" ] || $IS_DOCKER ; then
    if [[ -d /usr/local/bin ]]; then
      if ! mv mstamp /usr/local/bin/ 2>/dev/null; then
        echo "Permission denied when attempting to move mstamp to /usr/local/bin."
        if hash sudo 2>/dev/null; then
          should_sudo=true
          echo "Attempting to use sudo to complete installation."
          sudo mv mstamp /usr/local/bin/
          if [[ $? -eq 0 ]]; then
            echo "✅ mstamp is installed in /usr/local/bin"
            echo ""
          else
            echo "Failed to install mstamp using sudo. Please manually move mstamp to a directory in your PATH."
            exit 1
          fi
        else
          echo "sudo not found. Please manually move mstamp to a directory in your PATH."
          exit 1
        fi
      else
        echo "✅ mstamp is installed in /usr/local/bin"
      fi
    else
      echo >&2 'Error: /usr/local/bin does not exist. Create this directory with appropriate permissions, then re-install.'
      exit 1
    fi
  else
    if [ $UID -eq 0 ]
    then
      # we are root
      mv mstamp /usr/local/bin/
    elif hash sudo 2>/dev/null;
    then
      # not root, but can sudo
      sudo mv mstamp /usr/local/bin/
      should_sudo=true
    else
      echo "ERROR: This script must be run as root or be able to sudo to complete the installation."
      exit 1
    fi

    echo "✅ mstamp is installed in /usr/local/bin"
  fi
}

welcome_mstamp
download_mstamp

echo ""
echo "🎉 Installation complete"
echo ""
echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
echo ""
echo "⚡️ Run 'mstamp --help' to get started"
echo ""
echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
echo ""
echo "📚 Documentation 👉 https://github.com/danenania/mstamp"
echo ""
echo "$(printf '%*s' "$(tput cols)" '' | tr ' ' -)"
echo ""
