#!/usr/bin/env python3
"""Test automatisé court pour tools/glb.py : aller-retour, animation retouchée, empreinte périmée et refus."""
import copy, json, os, shutil, struct, subprocess, sys, tempfile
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
    for p in list(MODELS.glob(f"{mname}.msh")) + list(MODELS.glob(f"{mname}_a*.png")) + list(MODELS.glob(f"{mname}_n*.png")) + list(MODELS.glob(f"{mname}.propre.*")):
        shutil.copy2(p, bdir / p.name)
        saved.append(p)
    rep = MODELS / "remplaces.txt"
    if rep.exists():
        shutil.copy2(rep, bdir / "remplaces.txt")
    return saved


def restore_model(mname: str, bdir: Path) -> None:
    for p in bdir.iterdir():
        shutil.copy2(p, MODELS / p.name)
    for extra in MODELS.glob(f"{mname}.propre.*"):
        if extra.exists() and not (bdir / extra.name).exists():
            extra.unlink()
    rep = MODELS / "remplaces.txt"
    if rep.exists() and not (bdir / "remplaces.txt").exists():
        rep.unlink()

def custom_unit_check(pristine: dict, data: bytearray, work: Path) -> None:
    gl = copy.deepcopy(pristine)
    run = next(a for a in gl["animations"] if a["name"] == "run")
    reload = next(a for a in gl["animations"] if a["name"] == "reload")
    gl["animations"] = [dict(run, name="run.a"), dict(run, name="run.b"), dict(reload, name="reload.x")]
    asset = work / "anim_essai.glb"
    save_glb(asset, gl, bytearray(data))
    script = work / "custom_anim.gd"
    script.write_text(
        """extends Node
var main: Node
func _ready() -> void:
    var file := OS.get_cmdline_user_args()[-1].trim_prefix("fixture=")
    var d := Rules.units_dir(); var p := d.path_join("anim_essai.glb"); var j := d.path_join("anim_essai.json")
    DirAccess.copy_absolute(file, p)
    var stream := FileAccess.open(j, FileAccess.WRITE)
    stream.store_string(JSON.stringify({"id":"anim_essai", "appearance":{"costume":"rifle", "custom_mesh":"anim_essai.glb"}})); stream.close()
    Rules.refresh()
    var name := "custom_anim_essai"
    var desc := Assets.animation_info(name)
    var ok: bool = not desc.is_empty() and desc.sets.run == ["run.a","run.b"] and desc.sets.run_fight == ["run.a","run.b"] and desc.sets.reload == ["reload.x"]
    var studio := UnitEditor.new()
    studio._preview_state(desc, "rifle_b")
    ok = ok and ["run","run.b"] in studio.preview_choices and ["reload","reload.x"] in studio.preview_choices
    var battle := Node3D.new(); add_child(battle)
    Assets.batches(main.core, battle, 1.0)
    var batch := battle.get_node_or_null(name + "_0") as MultiMeshInstance3D
    ok = ok and batch != null and batch.material_override.get_shader_parameter("bones") == Assets.tables[name]
    for node in [studio.list_box, studio.note, studio.summary_lbl, studio.bench_lbl, studio.magic_desc]: node.free()
    studio.free(); main.core.drop_batches(); battle.queue_free()
    DirAccess.remove_absolute(j); DirAccess.remove_absolute(p)
    Rules.refresh()
    print("ANIM_CUSTOM=", ok)
    get_tree().quit(0 if ok else 1)
""".replace("    ", "\t"),
        encoding="utf-8",
    )
    import glb as glb_mod
    proc = subprocess.run(
        [glb_mod.find_godot(), "--headless", "--path", str(ROOT / "game"), "--", "--essai", str(script), f"fixture={asset}"],
        capture_output=True, text=True, timeout=100,
    )
    assert proc.returncode == 0 and "ANIM_CUSTOM=true" in proc.stdout, proc.stdout + proc.stderr
    print("ok unité ajoutée : variantes chargées par le Studio et le lot de bataille")


def main() -> int:
    mname = "rifle_b"
    foot_orig = (MODELS / "foot.bones").read_bytes()
    other = {p: p.read_bytes() for p in MODELS.glob("rifle_r*") if p.is_file()}
    with tempfile.TemporaryDirectory(prefix="esc_test_glb_") as tmp:
        tdir = Path(tmp)
        bdir = tdir / "backup"; bdir.mkdir()
        wdir = tdir / "work"; wdir.mkdir()
        saved = backup_model(mname, bdir)
        try:
            for path in saved:
                if ".propre." in path.name:
                    path.unlink()
            orig_lods = read_msh(MODELS / f"{mname}.msh")
            orig_a = np.asarray(Image.open(MODELS / f"{mname}_a.png").convert("RGBA"))
            orig_n = np.asarray(Image.open(MODELS / f"{mname}_n.png").convert("RGBA"))

            own_json = MODELS / f"{mname}.propre.json"
            own_bones = MODELS / f"{mname}.propre.bones"
            model_before = {p: p.read_bytes() for p in MODELS.glob(f"{mname}*") if p.is_file()}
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
            assert all(p.read_bytes() == data for p, data in model_before.items()), "fichiers du modèle réécrits"
            pristine, pristine_bytes = load_glb(wdir / f"{mname}.glb")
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
            assert (MODELS / f"{mname}.propre.json").exists(), "empreinte absente"
            assert (MODELS / "foot.bones").read_bytes() == foot_orig, "foot.bones modifié"
            inf = json.loads((MODELS / "anims.json").read_text())["foot"]
            nb_b = inf["bones"]; nf = inf["frames"]
            d_com = np.frombuffer(foot_orig, "<f4").reshape(nf, nb_b, 12)
            desc = json.loads(own_json.read_text(encoding="utf-8"))
            d_own = np.fromfile(own_bones, "<f4").reshape(desc["frames"], nb_b, 12)
            assert len(desc["sets"]["run"]) == 5 and len(desc["sets"]["run_fight"]) == 4
            assert "reload" not in desc["sets"], "le clip commun reload a activé un état absent"
            assert all(p.read_bytes() == data for p, data in other.items()), "camp opposé modifié"
            for name, (start, count, *_settings) in desc["clips"].items():
                name = name.removeprefix("@commun.")
                if name == "run":
                    continue
                old_start, old_count, *_ = inf["clips"][name]
                assert count == old_count and np.array_equal(d_own[start:start+count], d_com[old_start:old_start+old_count]), name
            assert "run" in desc["clips"] and own_bones.stat().st_size == desc["frames"] * nb_b * 48
            print("ok animation retouchée (run seul)")

            # 2b. Empreinte périmée -> Godot refuse la table propre et retombe sur la commune
            desc["rig"] = "0" * 64
            own_json.write_text(json.dumps(desc), encoding="utf-8")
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

            # Noms libres, durée et propriétés indépendantes.
            custom = copy.deepcopy(pristine)
            base_run = next(a for a in custom["animations"] if a["name"] == "run")
            base_run["name"] = "run.a"
            base_run["extras"] = {"metres": 2.2, "poids": 3.0}
            custom["animations"] = [base_run]
            save_glb(wdir / f"{mname}.glb", custom, bytearray(pristine_bytes))
            proc = run_glb("integrer", str(wdir), mname, "--no-import")
            assert proc.returncode == 0, proc.stdout + proc.stderr
            desc = json.loads(own_json.read_text(encoding="utf-8"))
            assert desc["sets"]["run"] == desc["sets"]["run_fight"] == ["run.a"]
            assert desc["clips"]["run.a"][3] == 2.2 and desc["poids"]["run.a"] == 3.0
            assert len(desc["sets"]["walk"]) == len(inf["sets"]["walk"])

            custom, data = copy.deepcopy(pristine), bytearray(pristine_bytes)
            idle = next(a for a in custom["animations"] if a["name"] == "idle")
            idle["name"] = "idle.long"
            for n in {sample["input"] for sample in idle["samplers"]}:
                acc = custom["accessors"][n]; bv = custom["bufferViews"][acc["bufferView"]]
                offset = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
                ts = np.frombuffer(data, "<f4", acc["count"], offset)
                ts *= 12.0 / ts[-1]
                acc["max"] = [12.0]
                del ts
            custom["animations"] = [idle]
            save_glb(wdir / f"{mname}.glb", custom, data)
            proc = run_glb("integrer", str(wdir), mname, "--no-import")
            assert proc.returncode == 0, proc.stdout + proc.stderr
            desc = json.loads(own_json.read_text(encoding="utf-8"))
            assert desc["clips"]["idle.long"][1:3] == [240, 240]
            print("ok variantes libres et durée d’un cycle")
            custom_unit_check(pristine, pristine_bytes, wdir)

            # Le nombre de lignes est vérifié avant l'installation.
            for n in {sample["input"] for sample in idle["samplers"]}:
                acc = custom["accessors"][n]; bv = custom["bufferViews"][acc["bufferView"]]
                offset = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
                ts = np.frombuffer(data, "<f4", acc["count"], offset)
                ts *= 100.0
                acc["max"] = [1200.0]
                del ts
            save_glb(wdir / f"{mname}.glb", custom, data)
            proc = run_glb("verifier", str(wdir), mname)
            assert proc.returncode and "16 384" in proc.stdout, proc.stdout + proc.stderr

            custom, data = copy.deepcopy(pristine), bytearray(pristine_bytes)
            ca = next(a for a in custom["animations"] if a["name"] == "run")
            sampler = ca["samplers"][0]
            acc = custom["accessors"][sampler["output"]]
            bv = custom["bufferViews"][acc["bufferView"]]
            offset = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
            vals = np.frombuffer(data, "<f4", acc["count"] * 3, offset).copy().reshape(-1, 3)
            cubic = np.zeros((len(vals), 3, 3), dtype="<f4")
            cubic[:, 1, :] = vals
            vid = len(custom["bufferViews"]); custom["bufferViews"].append({"buffer": 0, "byteOffset": len(data), "byteLength": cubic.nbytes})
            data.extend(cubic.tobytes())
            sampler["output"] = len(custom["accessors"]); sampler["interpolation"] = "CUBICSPLINE"
            custom["accessors"].append({"bufferView": vid, "componentType": 5126, "type": "VEC3", "count": len(vals) * 3})
            custom["animations"] = [ca]
            save_glb(wdir / f"{mname}.glb", custom, data)
            proc = run_glb("verifier", str(wdir), mname)
            assert proc.returncode and "run : interpolation CUBICSPLINE" in proc.stdout, proc.stdout + proc.stderr

            custom, data = copy.deepcopy(pristine), bytearray(pristine_bytes)
            broken = next(a for a in custom["animations"] if a["name"] == "run")
            accessor = custom["accessors"][broken["samplers"][0]["output"]]
            view = custom["bufferViews"][accessor["bufferView"]]
            struct.pack_into("<f", data, view.get("byteOffset", 0) + accessor.get("byteOffset", 0), float("nan"))
            custom["animations"] = [broken]
            save_glb(wdir / f"{mname}.glb", custom, data)
            proc = run_glb("verifier", str(wdir), mname)
            assert proc.returncode and "non finies" in proc.stdout, proc.stdout + proc.stderr

            # 3. .glb sans aucune action -> supprime la table propre
            gl2, buf2 = load_glb(wdir / f"{mname}.glb")
            gl2["animations"] = []
            save_glb(wdir / f"{mname}.glb", gl2, buf2)
            p = run_glb("integrer", str(wdir), mname, "--no-import")
            assert p.returncode == 0, f"integrer sans action échoué: {p.stdout}"
            assert not own_bones.exists() and not own_json.exists(), "table propre non supprimée"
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
