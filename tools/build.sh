#!/usr/bin/env bash
# Compile la bibliothèque et exporte le jeu. Usage : tools/build.sh [linux] [windows]
set -euo pipefail
cd "$(dirname "$0")/.."; mkdir -p game/bin
for os in ${@:-linux windows}; do
  if [ "$os" = windows ]; then t=x86_64-pc-windows-gnu; lib=bridge.dll; bin=Escarmouche.exe; else t=x86_64-unknown-linux-gnu; lib=libbridge.so; bin=Escarmouche.x86_64; fi
  cargo build --release -p bridge --target $t; cp target/$t/release/$lib game/bin/
  # l'éditeur charge toujours la version Linux
  [ -f game/bin/libbridge.so ] || { cargo build --release -p bridge; cp target/release/libbridge.so game/bin/; }
  [ -d game/.godot/imported ] || godot --headless --path game --import
  rm -rf "build/$os"; mkdir -p "build/$os"; godot --headless --path game --export-release "$os" "../build/$os/$bin"; test -s "build/$os/$bin"
done
