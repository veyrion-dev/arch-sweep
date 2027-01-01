#!/bin/sh
# Arch Sweep installer for Arch Linux / CachyOS.
# Installs the prebuilt `arch-sweep` binary found next to this script
# (or builds it with cargo if no binary is present) into ~/.local/bin
# and creates a desktop entry. No root needed.
set -eu

DIR="$(cd "$(dirname "$0")" && pwd)"
BIN_SRC="$DIR/arch-sweep"
if [ ! -x "$BIN_SRC" ]; then
  BIN_SRC="$DIR/src-tauri/target/release/arch-sweep"
fi
if [ ! -x "$BIN_SRC" ]; then
  echo "No prebuilt binary found; building with cargo (needs rust + webkit2gtk-4.1 + gtk3)..."
  (cd "$DIR/src-tauri" && cargo build --release)
  BIN_SRC="$DIR/src-tauri/target/release/arch-sweep"
fi

mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" \
         "$HOME/.local/share/icons/hicolor/512x512/apps"
install -m 755 "$BIN_SRC" "$HOME/.local/bin/arch-sweep"
if [ -f "$DIR/src-tauri/icons/icon.png" ]; then
  install -m 644 "$DIR/src-tauri/icons/icon.png" \
    "$HOME/.local/share/icons/hicolor/512x512/apps/arch-sweep.png"
fi
cat > "$HOME/.local/share/applications/arch-sweep.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Arch Sweep
Name[ar]=منظّف آرش
Comment=File cleaner and program manager for Arch Linux / CachyOS
Comment[ar]=منظّف ملفات ومدير برامج لـ Arch وCachyOS
Exec=$HOME/.local/bin/arch-sweep
Icon=arch-sweep
Terminal=false
Categories=System;Utility;
EOF
echo "Installed: $HOME/.local/bin/arch-sweep"
echo "Launch it from your application menu (Arch Sweep / منظّف آرش) or run: arch-sweep"
echo "Tip: install pacman-contrib for paccache-based package-cache cleaning."
