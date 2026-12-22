#!/bin/sh
# Installs stash on Linux (x86_64) and macOS, for this user only. No sudo.
#   install.sh [cli|desktop|all|uninstall]     default: cli
# STASH_VERSION=v0.3.0 picks a release instead of the newest.
# STASH_FROM=folder    installs files you downloaded yourself.
set -eu

REPO=psycocodes/stash
WHAT=${1:-cli}
BIN=$HOME/.local/bin
DATA=${XDG_DATA_HOME:-$HOME/.local/share}
ID=dev.stash.desktop

say() { printf '%s\n' "$*"; }
die() { say "stash: $*" >&2; exit 1; }

case $WHAT in cli | desktop | all | uninstall) ;; *) die "use cli, desktop, all or uninstall" ;; esac

case $(uname -s)/$(uname -m) in
  Linux/x86_64) OS=linux CLI=stash-cli-linux-x64.tar.gz APP=stash-desktop-linux-x64.tar.gz ;;
  Darwin/*) OS=macos CLI=stash-cli-macos.tar.gz APP=stash-desktop-macos.tar.gz ;;
  *) die "there is no ready build for $(uname -s) on $(uname -m). Build it from source: docs/INSTALL.md" ;;
esac

if [ "$WHAT" = uninstall ]; then
  rm -f "$BIN/stash" "$BIN/stash-desktop" "$DATA/applications/$ID.desktop" "$DATA/icons/hicolor/192x192/apps/$ID.png"
  if [ "$OS" = macos ]; then rm -rf "$HOME/Applications/stash.app"; fi
  say "stash is removed. Your downloads and settings are still there."
  exit 0
fi

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
trap 'exit 1' HUP INT TERM

get() {
  # gh reaches the releases while the repository is private; anyone else needs it to be public.
  if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
    gh release download ${STASH_VERSION:+"$STASH_VERSION"} -R "$REPO" -p "$1" -D "$TMP" || die "could not download $1"
  else
    if [ -n "${STASH_VERSION:-}" ]; then at=download/$STASH_VERSION; else at=latest/download; fi
    curl -fsSL --proto '=https' -o "$TMP/$1" "https://github.com/$REPO/releases/$at/$1" || die "could not download $1"
  fi
}
sum() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d ' ' -f 1; }
# Puts the unpacked archive in $TMP/<name>.d
unpack() {
  if [ -n "${STASH_FROM:-}" ]; then
    cp "$STASH_FROM/$1" "$TMP/$1"
  else
    say "Downloading $1"
    get "$1"
    [ -f "$TMP/SHA256SUMS" ] || get SHA256SUMS
    want=$(awk -v f="$1" '$2 == f { print $1 }' "$TMP/SHA256SUMS")
    if [ -z "$want" ] || [ "$want" != "$(sum "$TMP/$1")" ]; then die "$1 does not match its checksum, so nothing was installed"; fi
  fi
  mkdir "$TMP/$1.d"
  tar -xzf "$TMP/$1" -C "$TMP/$1.d"
}
# Through a new name, so a running stash is never written over.
put() { mkdir -p "$BIN"; cp "$1" "$BIN/.$2.new"; chmod 755 "$BIN/.$2.new"; mv -f "$BIN/.$2.new" "$BIN/$2"; }

if [ "$WHAT" != desktop ]; then
  unpack "$CLI"
  put "$TMP/$CLI.d/stash" stash
  say "Installed $BIN/stash"
fi

if [ "$WHAT" != cli ]; then
  unpack "$APP"
  if [ "$OS" = macos ]; then
    mkdir -p "$HOME/Applications"
    rm -rf "$HOME/Applications/stash.app"
    cp -R "$TMP/$APP.d/stash.app" "$HOME/Applications/"
    say "Installed $HOME/Applications/stash.app"
  else
    put "$TMP/$APP.d/stash-desktop" stash-desktop
    mkdir -p "$DATA/applications" "$DATA/icons/hicolor/192x192/apps"
    cp "$TMP/$APP.d/icon.png" "$DATA/icons/hicolor/192x192/apps/$ID.png"
    cat >"$DATA/applications/$ID.desktop" <<END
[Desktop Entry]
Type=Application
Name=stash
Comment=Paste a link, get the file
Exec="$BIN/stash-desktop"
Icon=$ID
Categories=Network;
StartupWMClass=$ID
END
    say "Installed $BIN/stash-desktop. It is in your app menu as stash."
  fi
fi

if [ "$WHAT" != desktop ]; then
  case ":$PATH:" in *":$BIN:"*) ;; *) say "Add this line to your shell's profile, then open a new terminal:"; say "  export PATH=\"$BIN:\$PATH\"" ;; esac
fi
if ! command -v ffmpeg >/dev/null 2>&1; then
  if [ "$OS" = macos ]; then how="brew install ffmpeg"; else how="your package manager, for example: sudo apt install ffmpeg"; fi
  say "stash needs FFmpeg to join video with sound. Get it with $how"
fi
