#!/usr/bin/env python3
"""Test automatisé pour tools/glb.py : aller-retour, animations libres, héritage, extras, refus et empreinte rig."""
import copy, json, math, os, shutil, struct, subprocess, sys, tempfile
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


def append_acc(gl: dict, buf: bytearray, arr: np.ndarray, acc_type: str, with_minmax: bool = False) -> int:
    while len(buf) % 4:
        buf.append(0)
    off = len(buf)
    a32 = np.ascontiguousarray(arr, dtype="<f4")
    buf.extend(a32.tobytes())
    bvs = gl.setdefault("bufferViews", [])
    accs = gl.setdefault("accessors", [])
    bv_idx = len(bvs)
    bvs.append({"buffer": 0, "byteOffset": off, "byteLength": a32.nbytes})
    acc = {"bufferView": bv_idx, "componentType": 5126, "count": int(a32.shape[0]), "type": acc_type}
    if with_minmax:
        acc["min"] = [float(a32.min())]
        acc["max"] = [float(a32.max())]
    idx = len(accs)
    accs.append(acc)
    return idx


def make_simple_anim(gl: dict, buf: bytearray, name: str, dur: float, dy: float = 0.05, extras: dict | None = None, interp: str = "LINEAR") -> dict:
    """Crée une animation bouclée simple sur le nœud `bassin`."""
    nidx = next(i for i, n in enumerate(gl["nodes"]) if n.get("name") == "bassin")
    ts = np.array([0.0, dur * 0.5, dur], dtype="<f4")
    ps = np.array([[0.0, 0.92, 0.0], [0.0, 0.92 + dy, 0.0], [0.0, 0.92, 0.0]], dtype="<f4")
    t_acc = append_acc(gl, buf, ts, "SCALAR", with_minmax=True)
    p_acc = append_acc(gl, buf, ps, "VEC3")
    anim = {
        "name": name,
        "samplers": [{"input": t_acc, "interpolation": interp, "output": p_acc}],
        "channels": [{"sampler": 0, "target": {"node": nidx, "path": "translation"}}],
    }
    if extras:
        anim["extras"] = extras
    return anim


def read_msh(path: Path):
    sys.path.insert(0, str(ROOT / "tools"))
    import glb
    return glb.read_msh_lods(path)


def backup_model(mname: str, bdir: Path) -> None:
    for p in list(MODELS.glob(f"{mname}.msh")) + list(MODELS.glob(f"{mname}_a*.png")) + list(MODELS.glob(f"{mname}_n*.png")):
        shutil.copy2(p, bdir / p.name)
    for extra in (MODELS / f"{mname}.propre.bones", MODELS / f"{mname}.propre.json", MODELS / "remplaces.txt"):
        if extra.exists():
            shutil.copy2(extra, bdir / extra.name)


def restore_model(mname: str, bdir: Path) -> None:
    for p in bdir.iterdir():
        shutil.copy2(p, MODELS / p.name)
    for extra in (MODELS / f"{mname}.propre.bones", MODELS / f"{mname}.propre.json", MODELS / f"{mname}.propre.sha256", MODELS / "remplaces.txt"):
        if extra.exists() and not (bdir / extra.name).exists():
            extra.unlink()


def main() -> int:
    mname = "rifle_b"
    foot_orig = (MODELS / "foot.bones").read_bytes()
    rifle_r_orig = (MODELS / "rifle_r.msh").read_bytes()
    with tempfile.TemporaryDirectory(prefix="esc_test_glb_") as tmp:
        tdir = Path(tmp)
        bdir = tdir / "backup"; bdir.mkdir()
        wdir = tdir / "work"; wdir.mkdir()
        backup_model(mname, bdir)
        try:
            # Le modèle livré peut avoir sa table propre : on part de la table commune, `restore_model` la remet.
            for ext in ("bones", "json"):
                (MODELS / f"{mname}.propre.{ext}").unlink(missing_ok=True)

            orig_lods = read_msh(MODELS / f"{mname}.msh")
            orig_a = np.asarray(Image.open(MODELS / f"{mname}_a.png").convert("RGBA"))

            # 1. Aller-retour sans retouche -> aucune table propre
            p = run_glb("exporter", str(wdir), mname)
            assert p.returncode == 0, f"exporter échoué: {p.stdout}\n{p.stderr}"
            base_glb = (wdir / f"{mname}.glb").read_bytes()
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer aller-retour échoué: {p.stdout}\n{p.stderr}"
            assert not (MODELS / f"{mname}.propre.bones").exists(), "table propre écrite à tort sur aller-retour"
            assert not (MODELS / f"{mname}.propre.json").exists(), "json propre écrit à tort sur aller-retour"
            assert (MODELS / "foot.bones").read_bytes() == foot_orig, "foot.bones modifié"

            new_lods = read_msh(MODELS / f"{mname}.msh")
            assert len(new_lods) == len(orig_lods), "nombre de niveaux modifié"
            tree = cKDTree(orig_lods[0]["pos"])
            dist, idx = tree.query(new_lods[0]["pos"])
            assert float(dist.max()) < 1e-4, f"écart positions trop grand: {dist.max()*1000:.3f} mm"
            new_a = np.asarray(Image.open(MODELS / f"{mname}_a.png").convert("RGBA"))
            assert np.array_equal(orig_a, new_a), "albedo+masque diffère sur aller-retour"
            print("ok 1. aller-retour sans retouche")

            # 2. Une action retouchée (`run` sur `rifle_b`) : run garde 5 variantes, run_fight 4, reload absent
            gl, buf = load_glb(wdir / f"{mname}.glb")
            run_a = next(a for a in gl["animations"] if a["name"] == "run")
            ch = next(c for c in run_a["channels"] if c["target"]["path"] == "translation")
            acc = gl["accessors"][run_a["samplers"][ch["sampler"]]["output"]]
            bv = gl["bufferViews"][acc["bufferView"]]
            off = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
            arr = np.frombuffer(buf, "<f4", acc["count"] * 3, off).reshape(-1, 3).copy()
            arr[:, 1] += 0.12
            buf[off : off + arr.nbytes] = arr.tobytes()
            save_glb(wdir / f"{mname}.glb", gl, buf)

            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer run retouché échoué: {p.stdout}\n{p.stderr}"
            assert (MODELS / f"{mname}.propre.bones").exists() and (MODELS / f"{mname}.propre.json").exists()
            assert (MODELS / "foot.bones").read_bytes() == foot_orig, "foot.bones modifié"
            assert (MODELS / "rifle_r.msh").read_bytes() == rifle_r_orig, "rifle_r modifié"
            pj = json.loads((MODELS / f"{mname}.propre.json").read_text())
            assert len(pj["sets"]["run"]) == 5, f"run devrait garder 5 variantes: {pj['sets']['run']}"
            assert len(pj["sets"]["run_fight"]) == 4, f"run_fight devrait garder 4 variantes: {pj['sets']['run_fight']}"
            assert "reload" not in pj["sets"], "reload commun inchangé ne doit pas être dans sets"
            print("ok 2. action retouchée (run=5, run_fight=4, reload absent)")

            # 3. `run.a` seul -> run et run_fight n'ont plus que lui, autres états communs
            (wdir / f"{mname}.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            gl["animations"] = [make_simple_anim(gl, buf, "run.a", 0.7, extras={"metres": 2.1, "poids": 2.5})]
            save_glb(wdir / f"{mname}.glb", gl, buf)
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer run.a seul échoué: {p.stdout}\n{p.stderr}"
            pj = json.loads((MODELS / f"{mname}.propre.json").read_text())
            assert pj["sets"]["run"] == ["run.a"], f"run attendu ['run.a'], eu {pj['sets']['run']}"
            assert pj["sets"]["run_fight"] == ["run.a"], f"run_fight attendu ['run.a'], eu {pj['sets']['run_fight']}"
            assert abs(pj["clips"]["run.a"][3] - 2.1) < 1e-3, f"metres non relu: {pj['clips']['run.a']}"
            assert abs(pj["poids"]["run.a"] - 2.5) < 1e-3, f"poids non relu: {pj['poids']}"
            assert "idle" in pj["sets"] and len(pj["sets"]["idle"]) > 1, "autres états doivent rester communs"
            import glb as glb_mod
            path = wdir / f"{mname}.glb"
            glb_mod.write_exact_glb_animations(path, mname)
            exported, _ = load_glb(path)
            run = next(a for a in exported["animations"] if a["name"] == "run.a")
            end = exported["accessors"][run["samplers"][0]["input"]]["max"][0]
            assert abs(end - 0.7) < 1e-5, f"durée de run.a après export : {end}"
            print("ok 3. run.a seul + héritage run_fight + extras + durée")

            # 4. Durée libre : idle.long de 12 s (ips=20) -> 240 images, + doublon .001 + action non rattachée
            (wdir / f"{mname}.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            gl["animations"] = [
                make_simple_anim(gl, buf, "idle.long", 12.0, extras={"ips": 20}),
                make_simple_anim(gl, buf, "idle.fume.001", 2.0),
                make_simple_anim(gl, buf, "action_bidon", 1.0),
            ]
            save_glb(wdir / f"{mname}.glb", gl, buf)
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer idle.long échoué: {p.stdout}\n{p.stderr}"
            assert "doublon Blender" in p.stdout, f"avertissement doublon .001 manquant: {p.stdout}"
            assert "action non rattachée" in p.stdout, f"avertissement action non rattachée manquant: {p.stdout}"
            pj = json.loads((MODELS / f"{mname}.propre.json").read_text())
            assert pj["clips"]["idle.long"][1] == 240, f"240 images attendues pour 12s@20ips, eu {pj['clips']['idle.long']}"
            print("ok 4. durée libre (idle.long 12s -> 240 images) + doublon .001 + non rattachée")

            # 5. Empreinte rig périmée -> Godot refuse et retombe sur la table commune
            pj["rig"] = "0" * 64
            (MODELS / f"{mname}.propre.json").write_text(json.dumps(pj))
            chk_gd = tdir / "chk_stamp.gd"
            chk_gd.write_text(
                "extends Node\nvar main: Node\nfunc _ready() -> void:\n"
                "\tAssets.drop_model_cache('rifle_b')\n"
                "\tvar got := Assets.bones_for('rifle_b', 'foot')\n"
                "\tvar com := Assets.bones('foot')\n"
                "\tprint('STAMP_FALLBACK=', got == com)\n"
                "\tget_tree().quit()\n"
            )
            gp = subprocess.run([glb_mod.find_godot(), "--headless", "--path", str(ROOT / "game"), "--", "--essai", str(chk_gd)], capture_output=True, text=True)
            assert "STAMP_FALLBACK=true" in gp.stdout, f"repli empreinte périmée échoué: {gp.stdout}\n{gp.stderr}"
            print("ok 5. empreinte rig périmée -> repli table commune")

            # 6. Refus CUBICSPLINE (nomme l'action et la cause)
            (wdir / f"{mname}.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            gl["animations"] = [make_simple_anim(gl, buf, "idle.bezier", 2.0, interp="CUBICSPLINE")]
            save_glb(wdir / f"{mname}.glb", gl, buf)
            p = run_glb("verifier", str(wdir), mname)
            assert p.returncode != 0 and "idle.bezier" in p.stdout and "CUBICSPLINE" in p.stdout, f"refus CUBICSPLINE attendu: {p.stdout}"
            print("ok 6. refus CUBICSPLINE")

            # 7. Refus > 16384 images
            (wdir / f"{mname}.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            gl["animations"] = [make_simple_anim(gl, buf, "idle.geant", 600.0, extras={"ips": 30})]
            save_glb(wdir / f"{mname}.glb", gl, buf)
            p = run_glb("verifier", str(wdir), mname)
            assert p.returncode != 0 and "16384" in p.stdout, f"refus >16384 images attendu: {p.stdout}"
            print("ok 7. refus > 16384 images")

            # 8. Refus valeurs non finies
            (wdir / f"{mname}.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            gl["animations"] = [make_simple_anim(gl, buf, "idle.nan", 1.0, dy=float("nan"))]
            save_glb(wdir / f"{mname}.glb", gl, buf)
            p = run_glb("verifier", str(wdir), mname)
            assert p.returncode != 0 and "non finies" in p.stdout, f"refus valeurs non finies attendu: {p.stdout}"
            print("ok 8. refus valeurs non finies")

            # 9. .glb sans aucune action -> supprime .propre.bones et .propre.json
            (wdir / f"{mname}.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            gl["animations"] = []
            save_glb(wdir / f"{mname}.glb", gl, buf)
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer sans action échoué: {p.stdout}"
            assert not (MODELS / f"{mname}.propre.bones").exists() and not (MODELS / f"{mname}.propre.json").exists()
            print("ok 9. glb sans action supprime la table propre")

            # 10. Refus squelette modifié (dépôt intact)
            before_msh = (MODELS / f"{mname}.msh").read_bytes()
            (wdir / f"{mname}.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            for n in gl["nodes"]:
                if n.get("name") == "head":
                    n["name"] = "head_inconnu"
            save_glb(wdir / f"{mname}.glb", gl, buf)
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode != 0 and f"REFUS {mname}" in p.stdout
            assert (MODELS / f"{mname}.msh").read_bytes() == before_msh
            print("ok 10. refus squelette modifié")

            # 11. Unité ajoutée avec run.a, run.b et reload.x : jouée en bataille et listée dans le Studio
            (wdir / "custom_essai_anim.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / "custom_essai_anim.glb")
            gl["animations"] = [
                make_simple_anim(gl, buf, "run.a", 1.0, dy=0.05, extras={"metres": 2.0, "poids": 2}),
                make_simple_anim(gl, buf, "run.b", 1.2, dy=0.08, extras={"metres": 2.1}),
                make_simple_anim(gl, buf, "reload.x", 3.0, dy=0.04, extras={"ips": 20}),
            ]
            save_glb(wdir / "custom_essai_anim.glb", gl, buf)
            chk_u = tdir / "chk_custom.gd"
            chk_u.write_text(
                "extends Node\nvar main: Node\nfunc _ready() -> void:\n"
                "\tvar udir := Rules.units_dir()\n"
                f"\tvar src := {json.dumps(str(wdir / 'custom_essai_anim.glb'))}\n"
                "\tvar dst_glb := udir.path_join('essai_anim.glb')\n"
                "\tvar dst_json := udir.path_join('essai_anim.json')\n"
                "\tvar dst_base := udir.path_join('essai_base.json')\n"
                "\tDirAccess.copy_absolute(src, dst_glb)\n"
                "\tvar u1 := {'format':'escarmouche-unit-v1','id':'essai_anim','name':{'fr':'Essai','en':'Test'},'at':'barracks','squad':4,'cost':[100,0],'time':120,'appearance':{'costume':'rifle','helmet':'adrian','custom_mesh':'essai_anim.glb'},'stats':{'hp':200,'armor':4,'speed':300,'sight':58},'weapon1':'rifle_std'}\n"
                "\tvar u2 := {'format':'escarmouche-unit-v1','id':'essai_base','name':{'fr':'Base','en':'Base'},'at':'barracks','squad':4,'cost':[100,0],'time':120,'appearance':{'costume':'rifle','helmet':'adrian','custom_mesh':''},'stats':{'hp':200,'armor':4,'speed':300,'sight':58},'weapon1':'rifle_std'}\n"
                "\tvar f1 := FileAccess.open(dst_json, FileAccess.WRITE); f1.store_string(JSON.stringify(u1)); f1.close()\n"
                "\tvar f2 := FileAccess.open(dst_base, FileAccess.WRITE); f2.store_string(JSON.stringify(u2)); f2.close()\n"
                "\tRules.refresh()\n"
                "\tAssets.drop_custom_cache('custom_essai_anim')\n"
                "\tAssets.mesh('custom_essai_anim')\n"
                "\tvar pm: Dictionary = Assets.propre_meta.get('custom_essai_anim', {})\n"
                "\tvar sets_d: Dictionary = pm.get('info', {}).get('sets', {})\n"
                "\tvar ok_mesh: bool = sets_d.get('run', []) == ['run.a', 'run.b'] and sets_d.get('run_fight', []) == ['run.a', 'run.b'] and sets_d.get('reload', []) == ['reload.x'] and 'custom_essai_anim' in Assets.tables\n"
                "\tvar core: Object = ClassDB.instantiate('Core')\n"
                "\tvar holder := Node3D.new(); add_child(holder)\n"
                "\tAssets.batches(core, holder, 1.0)\n"
                "\tvar ed := UnitEditor.new(true); add_child(ed)\n"
                "\ted.cur = u1; ed._sync_form()\n"
                "\tvar found_ra := false; var found_rb := false; var found_rx := -1\n"
                "\tfor i in ed.model_anims.size():\n"
                "\t\tvar e: Array = ed.model_anims[i]\n"
                "\t\tif e[1] == 'run' and e[2] == 'run.a': found_ra = true\n"
                "\t\tif e[1] == 'run' and e[2] == 'run.b': found_rb = true\n"
                "\t\tif e[1] == 'reload' and e[2] == 'reload.x': found_rx = i\n"
                "\tvar ok_studio := found_ra and found_rb and found_rx >= 0\n"
                "\tif found_rx >= 0:\n"
                "\t\ted._select_model_anim(found_rx)\n"
                "\t\tok_studio = ok_studio and int(ed.preview_clip.y) == 61\n"
                "\tvar ok_base := Assets.base('custom_essai_base') == 'rifle_b' and Assets.table_info('custom_essai_base') == Assets.table_info('rifle_b')\n"
                "\tprint('CUSTOM_OK=', ok_mesh, ',', ok_studio, ',', ok_base)\n"
                "\tDirAccess.remove_absolute(dst_glb); DirAccess.remove_absolute(dst_json); DirAccess.remove_absolute(dst_base)\n"
                "\tAssets.drop_custom_cache('custom_essai_anim'); Rules.refresh()\n"
                "\tget_tree().quit()\n"
            )
            gp = subprocess.run([glb_mod.find_godot(), "--headless", "--path", str(ROOT / "game"), "--", "--essai", str(chk_u)], capture_output=True, text=True)
            assert "CUSTOM_OK=true,true,true" in gp.stdout, f"test unité ajoutée échoué: {gp.stdout}\n{gp.stderr}"
            print("ok 11. unité ajoutée (run.a, run.b, reload.x) en bataille + Studio + repli base")

            # 12. Export antérieur (durée flee/haul de main, sans extras) : aucune table propre écrite
            (wdir / f"{mname}.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / f"{mname}.glb")
            for a in gl.get("animations", []):
                a.pop("extras", None)
                scale = 3.3 / 2.9 if a.get("name") == "flee" else (2.0 / 2.9 if a.get("name") == "haul" else 1.0)
                if scale != 1.0:
                    seen_acc = set()
                    for smp in a.get("samplers", []):
                        ai = smp["input"]
                        if ai in seen_acc:
                            continue
                        seen_acc.add(ai)
                        acc = gl["accessors"][ai]
                        bv = gl["bufferViews"][acc["bufferView"]]
                        off = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
                        cnt = acc["count"]
                        ts = np.frombuffer(buf, dtype=np.float32, count=cnt, offset=off).copy() * np.float32(scale)
                        buf[off : off + cnt * 4] = ts.tobytes()
                        if "max" in acc:
                            acc["max"] = [float(ts.max())]
            save_glb(wdir / f"{mname}.glb", gl, buf)
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer export antérieur échoué: {p.stdout}\n{p.stderr}"
            assert not (MODELS / f"{mname}.propre.bones").exists() and not (MODELS / f"{mname}.propre.json").exists(), f"table propre écrite à tort sur export antérieur: {p.stdout}"
            print("ok 12. export antérieur (flee/haul ancienne durée) sans table propre")

            # 13. Refus non muet dans Assets._bake (CUBICSPLINE -> push_warning avec la cause)
            (wdir / "custom_bezier.glb").write_bytes(base_glb)
            gl, buf = load_glb(wdir / "custom_bezier.glb")
            gl["animations"] = [make_simple_anim(gl, buf, "idle.bezier", 2.0, interp="CUBICSPLINE")]
            save_glb(wdir / "custom_bezier.glb", gl, buf)
            chk_w = tdir / "chk_bake_warn.gd"
            chk_w.write_text(
                "extends Node\nvar main: Node\nfunc _ready() -> void:\n"
                f"\tvar got := Assets.bake_glb_to_game_mesh({json.dumps(str(wdir / 'custom_bezier.glb'))}, 'rifle_b')\n"
                "\tprint('BAKE_HAS_TABLE=', 'table' in got)\n"
                "\tget_tree().quit()\n"
            )
            gp = subprocess.run([glb_mod.find_godot(), "--headless", "--path", str(ROOT / "game"), "--", "--essai", str(chk_w)], capture_output=True, text=True)
            assert "BAKE_HAS_TABLE=false" in gp.stdout and "CUBICSPLINE" in gp.stderr and "idle.bezier" in gp.stderr, f"avertissement _bake attendu: out={gp.stdout}\nerr={gp.stderr}"
            print("ok 13. refus non muet dans _bake (push_warning CUBICSPLINE)")
            print("RESULTAT OK")
            return 0
        finally:
            restore_model(mname, bdir)


if __name__ == "__main__":
    sys.exit(main())
