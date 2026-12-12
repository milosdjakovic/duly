#!/bin/sh
# Installs the `duly` command on macOS or Linux, without the app and without admin rights:
#   curl -fsSL https://github.com/milosdjakovic/duly/releases/latest/download/install.sh | sh
# DULY_VERSION=0.2.0 picks a release (default: the latest); DULY_INSTALL_DIR picks the folder
# (default: ~/.local/bin); DULY_DOWNLOAD_URL replaces the releases address (mirrors, tests).
set -eu

root=${DULY_DOWNLOAD_URL:-https://github.com/milosdjakovic/duly/releases}
if [ -n "${DULY_VERSION:-}" ]; then
	base="$root/download/v${DULY_VERSION#v}"
else
	base="$root/latest/download"
fi
dir=${DULY_INSTALL_DIR:-$HOME/.local/bin}

say() { printf '%s\n' "$*"; }
fail() {
	printf 'duly: %s\n' "$*" >&2
	exit 1
}

case "$(uname -s)" in
Darwin) os=apple-darwin ;;
Linux) os=unknown-linux-gnu ;;
*) fail "there's no build for $(uname -s). On Windows, use install.ps1." ;;
esac
case "$(uname -m)" in
x86_64 | amd64) arch=x86_64 ;;
arm64 | aarch64) arch=aarch64 ;;
*) fail "there's no build for $(uname -m) processors." ;;
esac
name="duly-$arch-$os.tar.gz"

fetch() {
	if command -v curl >/dev/null 2>&1; then
		curl -fsSL "$1" -o "$2"
	elif command -v wget >/dev/null 2>&1; then
		wget -q "$1" -O "$2"
	else
		fail "downloading needs curl or wget."
	fi
}
sha256() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum "$1" | cut -d' ' -f1
	else
		shasum -a 256 "$1" | cut -d' ' -f1
	fi
}

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
say "Downloading $base/$name"
fetch "$base/$name" "$tmp/$name" || fail "couldn't download $base/$name."
fetch "$base/$name.sha256" "$tmp/$name.sha256" || fail "couldn't download its checksum."
want=$(cut -d' ' -f1 <"$tmp/$name.sha256")
got=$(sha256 "$tmp/$name")
[ "$got" = "$want" ] || fail "the download's checksum doesn't match ($got, expected $want). Nothing was installed."

tar -xzf "$tmp/$name" -C "$tmp"
[ -f "$tmp/duly" ] || fail "the archive has no duly in it. Nothing was installed."
chmod 755 "$tmp/duly"
# Run it before it replaces anything: a build too new for this system (an older glibc) fails here.
version=$("$tmp/duly" --version 2>/dev/null) || fail "the downloaded duly doesn't run on this system. Nothing was installed."
mkdir -p "$dir"
# Into place in one step, so a running duly is never half replaced.
cp "$tmp/duly" "$dir/.duly.new"
chmod 755 "$dir/.duly.new"
mv -f "$dir/.duly.new" "$dir/duly"

say "Installed $version at $dir/duly."
case ":$PATH:" in
*":$dir:"*) ;;
*) say "$dir isn't on your PATH yet: add it in your shell's settings (e.g. export PATH=\"$dir:\$PATH\")." ;;
esac
say "Next: duly agents allow /path/to/your/vault, then duly agents on (both ask you to confirm)."
