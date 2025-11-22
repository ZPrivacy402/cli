#!/bin/bash

set -e

VERSION="${1:-latest}"
INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux*)
    if [ "$ARCH" = "x86_64" ]; then
      PLATFORM="linux-amd64"
    elif [ "$ARCH" = "aarch64" ]; then
      PLATFORM="linux-arm64"
    fi
    ;;
  Darwin*)
    if [ "$ARCH" = "x86_64" ]; then
      PLATFORM="macos-amd64"
    elif [ "$ARCH" = "arm64" ]; then
      PLATFORM="macos-arm64"
    fi
    ;;
  *)
    echo "Unsupported operating system: $OS"
    exit 1
    ;;
esac

if [ -z "$PLATFORM" ]; then
  echo "Unsupported architecture: $ARCH"
  exit 1
fi

echo "Installing ZPrivacy402 CLI $VERSION for $PLATFORM..."

if [ "$VERSION" = "latest" ]; then
  DOWNLOAD_URL="https://github.com/ZPrivacy402/cli/releases/latest/download/zprivacy402-$PLATFORM"
else
  DOWNLOAD_URL="https://github.com/ZPrivacy402/cli/releases/download/$VERSION/zprivacy402-$PLATFORM"
fi

TMP_DIR="$(mktemp -d)"
trap "rm -rf $TMP_DIR" EXIT

echo "Downloading from $DOWNLOAD_URL..."
curl -L "$DOWNLOAD_URL" -o "$TMP_DIR/zprivacy402"

chmod +x "$TMP_DIR/zprivacy402"

if [ -w "$INSTALL_DIR" ]; then
  mv "$TMP_DIR/zprivacy402" "$INSTALL_DIR/zprivacy402"
else
  echo "Installing to $INSTALL_DIR (requires sudo)..."
  sudo mv "$TMP_DIR/zprivacy402" "$INSTALL_DIR/zprivacy402"
fi

echo "✓ ZPrivacy402 CLI installed successfully!"
echo ""
echo "Run 'zprivacy402 --version' to verify installation"
echo "Run 'zprivacy402 init' to get started"
