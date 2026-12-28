#!/usr/bin/env python3
"""Écrit maj.json et maj.cfg dans un export. Usage : manifeste.py <dossier> <rang> <version> <adresse>

Le .pck est découpé par fichier embarqué : le client recopie de l'ancien les blocs inchangés et ne télécharge que les autres (game/scripts/maj.gd).
maj.cfg reste hors du manifeste pour ne jamais être remplacé."""
import hashlib, json, struct, sys
from pathlib import Path

def cuts(d):
    """Limites des fichiers d'un PCK Godot, format 3 (moteur 4.5)."""
    if d[:4] != b"GDPC": return []
    v, _, _, _, _, base, at = struct.unpack_from("<5I2Q", d, 4)
    assert v == 3, f"format PCK {v} non géré"
    n, = struct.unpack_from("<I", d, at); p = at + 4; out = [base, at]
    for _ in range(n):
        l, = struct.unpack_from("<I", d, p); o, size = struct.unpack_from("<2Q", d, p + 4 + l); p += 4 + l + 36; out += [base + o, base + o + size]
    return out

def entry(f):
    d = f.read_bytes(); c = sorted({0, len(d), *cuts(d)}); assert c[-1] == len(d), f"{f} : index incohérent"
    return {"size": len(d), "sha256": hashlib.sha256(d).hexdigest(), "blocks": [[b - a, hashlib.sha256(memoryview(d)[a:b]).hexdigest()[:16]] for a, b in zip(c, c[1:])]}

out, build, version, url = Path(sys.argv[1]), int(sys.argv[2]), *sys.argv[3:]
files = {f.name: entry(f) for f in sorted(out.iterdir()) if f.name not in ("maj.json", "maj.cfg")}
(out / "maj.json").write_text(json.dumps({"build": build, "version": version, "files": files}, separators=(",", ":")))
(out / "maj.cfg").write_text(f'; Mise à jour : adresse (http ou https) du dossier où sont publiés maj.json et les fichiers du jeu. Vide : désactivée.\n[maj]\nurl="{url}"\n; true : installe sans demander.\nauto=false\n', encoding="utf-8")
