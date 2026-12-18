#!/usr/bin/env bash
set -euo pipefail

platform="$(uname -s)"
machine="$(uname -m)"

case "$platform" in
    Darwin)
        asset="parlo-macos-aarch64.tar.gz"
        dest="${PARLO_DIR:-$HOME/Applications/Parlo}"
        bin_dir="$HOME/.local/bin"
        ;;
    Linux)
        asset="parlo-linux-x86_64.tar.gz"
        dest="${PARLO_DIR:-$HOME/.local/opt/parlo}"
        bin_dir="$HOME/.local/bin"
        ;;
    *)
        echo "This installer handles macOS and Linux. On Windows run scripts\\install.ps1 in PowerShell." >&2
        exit 1
        ;;
esac

if [ "$platform" = "Darwin" ] && [ "$machine" != "arm64" ]; then
    echo "The published macOS build is for Apple silicon. Install from source with scripts/parlo-app.sh." >&2
    exit 1
fi
if [ "$platform" = "Linux" ] && [ "$machine" != "x86_64" ]; then
    echo "The published Linux build is for x86_64. Install from source with scripts/parlo-app.sh." >&2
    exit 1
fi

command -v curl >/dev/null || { echo "curl is needed to download Parlo." >&2; exit 1; }
command -v tar >/dev/null || { echo "tar is needed to unpack Parlo." >&2; exit 1; }

url="https://github.com/PedroNascimento09/Parlo/releases/latest/download/$asset"
archive="${TMPDIR:-/tmp}/$asset"

echo "Downloading $asset..."
curl -fL --retry 2 --progress-bar "$url" -o "$archive"

sums="${archive}.sums"
curl -fsSL "https://github.com/PedroNascimento09/Parlo/releases/latest/download/SHA256SUMS.txt" -o "$sums" \
    || { rm -f "$archive"; echo "The published hashes could not be downloaded, so nothing was verified or installed." >&2; exit 1; }
expected="$(awk -v name="$asset" '$2 == name || $2 == "*" name { print tolower($1); exit }' "$sums")"
rm -f "$sums"
if [ -z "$expected" ]; then
    rm -f "$archive"
    echo "The release publishes no hash for $asset, so nothing was installed." >&2
    exit 1
fi
if command -v sha256sum >/dev/null; then
    actual="$(sha256sum "$archive" | awk '{ print tolower($1) }')"
else
    actual="$(shasum -a 256 "$archive" | awk '{ print tolower($1) }')"
fi
if [ "$actual" != "$expected" ]; then
    rm -f "$archive"
    echo "The download does not match the published hash. Nothing was installed; run this again." >&2
    exit 1
fi

parent="$(dirname "$dest")"
mkdir -p "$parent"
staging="${dest}.new.$$"
rm -rf "$staging"
mkdir -p "$staging"
tar -xzf "$archive" -C "$staging"
rm -f "$archive"

app="$(find "$staging" -maxdepth 2 -name parlo-app -type f | head -n1)"
if [ -z "$app" ]; then
    rm -rf "$staging"
    echo "The archive did not contain parlo-app. Nothing was installed in $dest." >&2
    exit 1
fi

chmod +x "$app"
found_cli="$(find "$staging" -maxdepth 2 -name parlo -type f | head -n1)"
if [ -n "$found_cli" ]; then
    chmod +x "$found_cli"
fi

rm -rf "$dest"
mv "$staging" "$dest"
app="${dest}/${app#"$staging/"}"
if [ -n "$found_cli" ]; then
    found_cli="${dest}/${found_cli#"$staging/"}"
fi

mkdir -p "$bin_dir"
ln -sf "$app" "$bin_dir/parlo-app"
if [ -n "$found_cli" ]; then
    ln -sf "$found_cli" "$bin_dir/parlo"
fi

echo "Parlo is installed in $dest"
echo "Open it with parlo-app, or from the launcher if $bin_dir is on your PATH."
echo "The first run downloads about 800 MB of models, once."
