#!/usr/bin/env bash
# Tests Rust, parcours de l'interface et partie LAN locale, sans affichage.
set -uo pipefail
cd "$(dirname "$0")/.."; T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; bad=0
cargo test --release || bad=1
cargo build --release -p bridge && mkdir -p game/bin && cp target/release/libbridge.so game/bin/ || exit 1
[ -d game/.godot/imported ] || godot --headless --path game --import > /dev/null 2>&1
run() { XDG_DATA_HOME="$T/$1" timeout 150 godot --headless --path game -- --essai "$2" "$3" > "$T/$1.log" 2>&1; }
run studio res://tests/studio.gd standalone
run mass_menu res://tests/mass_menu.gd solo
for p in menus lecons perso armee spectateur replay recrues recents base editeur routes facades degre boutons lieu maj; do while [ "$(jobs -rp | wc -l)" -ge "$(nproc)" ]; do wait -n; done; run $p res://tests/parcours.gd partie=$p & done; wait  # 1,4 Go chacun : tous à la fois, la mémoire manque
for p in hote client; do run $p res://tests/lan.gd role=$p & done; wait
for l in "$T"/*.log; do echo "== $(basename "$l" .log)"; grep -E "^(ok|ECHEC|RESULTAT|tick)|SCRIPT ERROR" "$l"; grep -q "RESULTAT OK" "$l" && ! grep -Eq "SCRIPT ERROR|commande :|tables d.animation" "$l" || bad=1; done
python3 tools/test_glb.py || bad=1
exit $bad
