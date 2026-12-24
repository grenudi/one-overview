#!/bin/sh
# Installs rhizoid, which reads a repository graph (git-rhizoid/rhizoid), from its pinned release into RHIZOID_DEST. The
# download is refused unless its sha256 is the one pinned here: the checksum asset comes from the same place as the binary
# and is no trust. Prints the path of the binary.
set -eu
version="${RHIZOID_VERSION:-0.8.1}"
# the sha256 of the x86_64 Linux binary of that release, moved by hand together with the version
sha="${RHIZOID_SHA256:-198fab160185fc3a5b22d750484c0a9764d6ae9f17aecd89e2d6e1c97bd390d2}"
[ "$(uname -s)-$(uname -m)" = Linux-x86_64 ] || { echo "install-rhizoid: only x86_64 Linux is released; cargo install --locked --git https://github.com/git-rhizoid/rhizoid --tag v$version --root DIR" >&2; exit 1; }
dest="${RHIZOID_DEST:-${XDG_CACHE_HOME:-$HOME/.cache}/one-overview/rhizoid-v$version}"
if [ -x "$dest/rhizoid" ] && [ "$(sha256sum "$dest/rhizoid" | cut -d' ' -f1)" = "$sha" ]; then echo "$dest/rhizoid"; exit 0; fi
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
curl -fsSL -o "$work/rhizoid" "https://github.com/git-rhizoid/rhizoid/releases/download/v$version/rhizoid-x86_64-unknown-linux-gnu"
[ "$(sha256sum "$work/rhizoid" | cut -d' ' -f1)" = "$sha" ] || { echo "install-rhizoid: the download is not the pinned release v$version (sha256 differs)" >&2; exit 1; }
mkdir -p "$dest" && install -m 755 "$work/rhizoid" "$dest/rhizoid"
echo "$dest/rhizoid"
