#!/usr/bin/env bash
# Compile la bibliothèque et exporte le jeu. Usage : [MAJ_URL=https://…] tools/build.sh [linux] [windows]
set -euo pipefail
cd "$(dirname "$0")/.."; mkdir -p game/bin
# Lance le jeu exporté : Godot sort en 0 même sans la bibliothèque, seule la trace de godot-rust prouve son chargement.
essai() { local l; l=$(env -i PATH="$PATH" HOME="$HOME" WINEDEBUG=-all timeout 180 "$@" --headless --quit-after 60 2>&1) || true; grep -aq "Initialize godot-rust" <<< "$l" && ! grep -aEq "SCRIPT ERROR|Cannot get class" <<< "$l" || { echo "ECHEC au lancement de $*"; echo "$l"; return 1; }; echo "ok lancement de $*"; }
for os in ${@:-linux windows}; do
  if [ "$os" = windows ]; then t=x86_64-pc-windows-gnu; lib=bridge.dll; bin=Escarmouche.exe; else t=x86_64-unknown-linux-gnu; lib=libbridge.so; bin=Escarmouche.x86_64; fi
  cargo build --release -p bridge --target $t; cp target/$t/release/$lib game/bin/
  # l'éditeur charge toujours la version Linux
  [ -f game/bin/libbridge.so ] || { cargo build --release -p bridge; cp target/release/libbridge.so game/bin/; }
  [ -d game/.godot/imported ] || godot --headless --path game --import
  rm -rf "build/$os"; mkdir -p "build/$os"; godot --headless --path game --export-release "$os" "../build/$os/$bin"; test -s "build/$os/$bin"; python3 tools/manifeste.py "build/$os" "$(git log -1 --format=%ct)" "$(sed -n 's/^config\/version="\(.*\)"/\1/p' game/project.godot)" "${MAJ_URL:-}"  # rang : date du commit
  if [ "$os" = linux ]; then essai "build/$os/$bin"; elif command -v wine > /dev/null; then essai wine "build/$os/$bin"; else echo "wine absent : lancement de $bin non vérifié"; fi
done
