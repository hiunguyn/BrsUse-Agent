#!/bin/sh
set -eu

REPO="hiunguyn/BrsUse-Agent"
BIN_DIR="${BRS_BIN_DIR:-$HOME/.local/bin}"

os=$(uname -s)
arch=$(uname -m)

case "$os:$arch" in
  Linux:x86_64|Linux:amd64)
    archive="brs-linux-x64.tar.gz"
    ;;
  Darwin:arm64|Darwin:aarch64)
    archive="brs-macos-arm64.tar.gz"
    ;;
  Darwin:x86_64)
    archive="brs-macos-x64.tar.gz"
    ;;
  *)
    echo "brs: unsupported platform: $os/$arch" >&2
    exit 1
    ;;
esac

if [ -n "${BRS_INSTALL_VERSION:-}" ]; then
  ver="$BRS_INSTALL_VERSION"
  case "$ver" in
    v*) ;;
    *) ver="v$ver" ;;
  esac
  base_url="https://github.com/$REPO/releases/download/$ver"
else
  base_url="https://github.com/$REPO/releases/latest/download"
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

echo "Downloading $archive..."
curl -fsSL "$base_url/$archive" -o "$tmp/$archive"
curl -fsSL "$base_url/SHA256SUMS.txt" -o "$tmp/SHA256SUMS.txt"

expected=$(awk -v f="$archive" '$2 == f || $2 == ("./" f) || $2 == ("*" f) { print $1; exit }' "$tmp/SHA256SUMS.txt")
if [ -z "$expected" ]; then
  echo "brs: checksum for $archive not found in SHA256SUMS.txt" >&2
  exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$tmp/$archive" | awk '{print $1}')
elif command -v shasum >/dev/null 2>&1; then
  actual=$(shasum -a 256 "$tmp/$archive" | awk '{print $1}')
else
  echo "brs: neither sha256sum nor shasum found" >&2
  exit 1
fi

if [ "$actual" != "$expected" ]; then
  echo "brs: checksum mismatch for $archive (expected $expected, got $actual)" >&2
  exit 1
fi

tar -xzf "$tmp/$archive" -C "$tmp"
mkdir -p "$BIN_DIR"
mv -f "$tmp/brs" "$BIN_DIR/brs"
chmod +x "$BIN_DIR/brs"
echo "Installed brs to $BIN_DIR/brs"

status=0
if [ -t 1 ] && [ ! -t 0 ] && [ -r /dev/tty ]; then
  "$BIN_DIR/brs" install "$@" </dev/tty || status=$?
else
  "$BIN_DIR/brs" install "$@" || status=$?
fi

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    echo "To use \`brs\` in this terminal right now, run:"
    echo "  export PATH=\"$BIN_DIR:\$PATH\""
    ;;
esac

exit "$status"
