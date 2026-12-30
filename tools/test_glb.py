#!/usr/bin/env python3
"""Test automatisé court pour tools/glb.py : aller-retour, animation retouchée, empreinte périmée et refus."""
import json, os, shutil, struct, subprocess, sys, tempfile
from pathlib import Path
import numpy as np
from PIL import Image
from scipy.spatial import cKDTree

ROOT = Path(__file__).resolve().parent.parent
MODELS = ROOT / "game" / "assets" / "models"
GLB_PY = ROOT / "tools" / "glb.py"


def run_glb(*args) -> subprocess.CompletedProcess:
    return subprocess.run([sys.executable, str(GLB_PY), *args], capture_output=True, text=True)


def load_glb(path: Path):
    b = path.read_bytes()
    jlen = struct.unpack_from("<I", b, 12)[0]
    gl = json.loads(b[20 : 20 + jlen].decode("utf-8"))
    blen = struct.unpack_from("<I", b, 20 + jlen)[0]
    return gl, bytearray(b[28 + jlen : 28 + jlen + blen])


def save_glb(path: Path, gl: dict, bin_buf: bytearray) -> None:
    while len(bin_buf) % 4:
        bin_buf.append(0)
    gl["buffers"][0]["byteLength"] = len(bin_buf)
    jb = json.dumps(gl, separators=(",", ":")).encode("utf-8")
    while len(jb) % 4:
        jb += b" "
    total = 12 + 8 + len(jb) + 8 + len(bin_buf)
    out = struct.pack("<III", 0x46546C67, 2, total) + struct.pack("<II", len(jb), 0x4E4F534A) + jb + struct.pack("<II", len(bin_buf), 0x004E4942) + bin_buf
    path.write_bytes(out)


def read_msh(path: Path):
    sys.path.insert(0, str(ROOT / "tools"))
    import glb
    return glb.read_msh_lods(path)


def backup_model(mname: str, bdir: Path) -> list[Path]:
    saved = []
    for p in list(MODELS.glob(f"{mname}.msh")) + list(MODELS.glob(f"{mname}_a*.png")) + list(MODELS.glob(f"{mname}_n*.png")):
        shutil.copy2(p, bdir / p.name)
        saved.append(p)
    rep = MODELS / "remplaces.txt"
    if rep.exists():
        shutil.copy2(rep, bdir / "remplaces.txt")
    return saved


def restore_model(mname: str, bdir: Path) -> None:
    for p in bdir.iterdir():
        shutil.copy2(p, MODELS / p.name)
    for extra in (MODELS / f"{mname}.propre.bones", MODELS / f"{mname}.propre.sha256"):
        if extra.exists() and not (bdir / extra.name).exists():
            extra.unlink()
    rep = MODELS / "remplaces.txt"
    if rep.exists() and not (bdir / "remplaces.txt").exists():
        rep.unlink()


def main() -> int:
    mname = "rifle_b"
    foot_orig = (MODELS / "foot.bones").read_bytes()
    with tempfile.TemporaryDirectory(prefix="esc_test_glb_") as tmp:
        tdir = Path(tmp)
        bdir = tdir / "backup"; bdir.mkdir()
        wdir = tdir / "work"; wdir.mkdir()
        backup_model(mname, bdir)
        try:
            orig_lods = read_msh(MODELS / f"{mname}.msh")
            orig_a = np.asarray(Image.open(MODELS / f"{mname}_a.png").convert("RGBA"))
            orig_n = np.asarray(Image.open(MODELS / f"{mname}_n.png").convert("RGBA"))

            # 1. Aller-retour sans retouche
            p = run_glb("exporter", str(wdir), mname)
            assert p.returncode == 0, f"exporter échoué: {p.stdout}\n{p.stderr}"
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer aller-retour échoué: {p.stdout}\n{p.stderr}"
            assert not (MODELS / f"{mname}.propre.bones").exists(), "table propre écrite à tort sur aller-retour"
            assert (MODELS / "foot.bones").read_bytes() == foot_orig, "foot.bones modifié"

            new_lods = read_msh(MODELS / f"{mname}.msh")
            assert len(new_lods) == len(orig_lods), "nombre de niveaux modifié"
            # Positions à 0,1 mm près et poids à 1/255 près (à l'ordre des sommets près)
            tree = cKDTree(orig_lods[0]["pos"])
            dist, idx = tree.query(new_lods[0]["pos"])
            assert float(dist.max()) < 1e-4, f"écart positions trop grand: {dist.max()*1000:.3f} mm"
            ob = orig_lods[0]["bones"][idx]; nb = new_lods[0]["bones"]
            w_err = 0
            for i in range(len(nb)):
                if nb[i, 0] == ob[i, 0] and nb[i, 1] == ob[i, 1]:
                    w_err = max(w_err, abs(int(nb[i, 2]) - int(ob[i, 2])))
                elif nb[i, 0] == ob[i, 1] and nb[i, 1] == ob[i, 0]:
                    w_err = max(w_err, abs(int(nb[i, 2]) - (255 - int(ob[i, 2]))))
            assert w_err <= 1, f"écart poids > 1/255: {w_err}"

            new_a = np.asarray(Image.open(MODELS / f"{mname}_a.png").convert("RGBA"))
            assert np.array_equal(orig_a, new_a), "albedo+masque diffère sur aller-retour"
            for l in range(1, len(orig_lods)):
                ot, nt = len(orig_lods[l]["idx"]), len(new_lods[l]["idx"])
                assert abs(nt - ot) / max(ot, 1) <= 0.25, f"LOD{l} tris {nt} loin de {ot}"
                with Image.open(MODELS / f"{mname}_a{l}.png") as im:
                    assert im.width == (256 >> (l - 1)), f"taille texture LOD{l} invalide: {im.width}"
            print("ok aller-retour sans retouche")

            # 2. Animation retouchée (`run` seulement)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            run_a = next(a for a in gl["animations"] if a["name"] == "run")
            ch = next(c for c in run_a["channels"] if c["target"]["path"] == "translation")
            acc = gl["accessors"][run_a["samplers"][ch["sampler"]]["output"]]
            bv = gl["bufferViews"][acc["bufferView"]]
            off = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
            arr = np.frombuffer(buf, "<f4", acc["count"] * 3, off).reshape(-1, 3).copy()
            arr[:, 1] += 0.12  # +12 cm en Y sur le bassin pendant run
            buf[off : off + arr.nbytes] = arr.tobytes()
            save_glb(wdir / f"{mname}.glb", gl, buf)

            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer anim retouchée échoué: {p.stdout}\n{p.stderr}"
            assert (MODELS / f"{mname}.propre.bones").exists(), "table propre absente après retouche de run"
            assert (MODELS / f"{mname}.propre.sha256").exists(), "empreinte absente"
            assert (MODELS / "foot.bones").read_bytes() == foot_orig, "foot.bones modifié"
            inf = json.loads((MODELS / "anims.json").read_text())["foot"]
            nb_b = inf["bones"]; nf = inf["frames"]
            d_com = np.frombuffer(foot_orig, "<f4").reshape(nf, nb_b, 12)
            d_own = np.fromfile(MODELS / f"{mname}.propre.bones", "<f4").reshape(nf, nb_b, 12)
            f0, fn = inf["clips"]["run"][0], inf["clips"]["run"][1]
            assert not np.array_equal(d_com[f0 : f0 + fn], d_own[f0 : f0 + fn]), "clip run inchangé dans table propre"
            mask = np.ones(nf, bool); mask[f0 : f0 + fn] = False
            assert np.array_equal(d_com[mask], d_own[mask]), "autres clips modifiés dans table propre"
            print("ok animation retouchée (run seul)")

            # 2b. Empreinte périmée -> Godot refuse la table propre et retombe sur la commune
            (MODELS / f"{mname}.propre.sha256").write_text("0" * 64)
            chk_gd = tdir / "chk_stamp.gd"
            chk_gd.write_text(
                "extends Node\nvar main: Node\nfunc _ready() -> void:\n"
                "\tAssets.drop_model_cache('rifle_b')\n"
                "\tvar got := Assets.bones_for('rifle_b', 'foot')\n"
                "\tvar com := Assets.bones('foot')\n"
                "\tprint('STAMP_FALLBACK=', got == com)\n"
                "\tget_tree().quit()\n"
            )
            import glb as glb_mod
            gp = subprocess.run([glb_mod.find_godot(), "--headless", "--path", str(ROOT / "game"), "--", "--essai", str(chk_gd)], capture_output=True, text=True)
            assert "STAMP_FALLBACK=true" in gp.stdout, f"repli empreinte périmée échoué: {gp.stdout}\n{gp.stderr}"
            print("ok empreinte périmée refusée (repli table commune)")

            # 3. .glb sans aucune action -> supprime la table propre
            gl2, buf2 = load_glb(wdir / f"{mname}.glb")
            gl2["animations"] = []
            save_glb(wdir / f"{mname}.glb", gl2, buf2)
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer sans action échoué: {p.stdout}"
            assert not (MODELS / f"{mname}.propre.bones").exists(), "table propre non supprimée"
            print("ok glb sans action (repli table commune)")

            # 4. Refus sur squelette modifié (dépôt intact)
            before_msh = (MODELS / f"{mname}.msh").read_bytes()
            gl3, buf3 = load_glb(wdir / f"{mname}.glb")
            renamed = False
            for n in gl3["nodes"]:
                if n.get("name") == "head":
                    n["name"] = "head_inconnu"
                    renamed = True
            assert renamed, "os 'head' introuvable dans le glb"
            save_glb(wdir / f"{mname}.glb", gl3, buf3)
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode != 0 and f"REFUS {mname}" in p.stdout, f"refus attendu: {p.stdout}"
            assert (MODELS / f"{mname}.msh").read_bytes() == before_msh, "msh modifié malgré refus"
            print("ok refus squelette modifié")
            print("RESULTAT OK")
            return 0
        finally:
            restore_model(mname, bdir)


if __name__ == "__main__":
    sys.exit(main())
