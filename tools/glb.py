#!/usr/bin/env python3
"""Aller-retour sans interface entre game/assets/models et des fichiers .glb.

Usage :
  python3 tools/glb.py exporter <dossier> [filtres...]
  python3 tools/glb.py verifier <dossier> [filtres...]
  python3 tools/glb.py integrer <dossier> [filtres...]
"""
import json, os, shutil, struct, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GAME = ROOT / "game"
MODELS_DIR = GAME / "assets" / "models"
REPLACED_FILE = MODELS_DIR / "remplaces.txt"

# Étape 1 : 22 fantassins + 4 cavaliers = 26 modèles
STAGE1 = [
    f"{u}_{s}"
    for u in ("rifle", "sabre", "smg", "lmg", "sniper", "grenadier", "sapper", "flamer", "officer", "medic", "crew", "cav_sabre", "cav_rifle")
    for s in ("b", "r")
]
ALL_MODELS = list(STAGE1)


def find_godot() -> str:
    for cand in (os.environ.get("GODOT"), shutil.which("godot"), str(Path.home() / ".local/bin/godot")):
        if cand and os.path.isfile(cand):
            return cand
    sys.exit("godot introuvable dans PATH (ou variable GODOT)")


def match_filters(names: list[str], filters: list[str]) -> list[str]:
    if not filters:
        return names
    out = []
    name_set = set(names)
    for f in filters:
        if f in name_set:
            if f not in out:
                out.append(f)
        else:
            for n in names:
                if f in n and n not in out:
                    out.append(n)
    return out


def read_msh_lods(path: Path) -> list[dict]:
    """Lit tous les niveaux d'un .msh (indices retournés en sens Godot)."""
    import numpy as np
    b = path.read_bytes()
    if b[:4] != b"MSH1":
        raise ValueError(f"en-tête MSH1 invalide : {path}")
    nlods, textured = struct.unpack_from("<II", b, 4)
    o = 12
    lods = []
    for _ in range(nlods):
        nv, ni = struct.unpack_from("<II", b, o)
        o += 8
        pos = np.frombuffer(b, "<f4", nv * 3, o).reshape(-1, 3).copy(); o += nv * 12
        nrm = np.frombuffer(b, "<f4", nv * 3, o).reshape(-1, 3).copy(); o += nv * 12
        uv = np.frombuffer(b, "<f4", nv * 2, o).reshape(-1, 2).copy(); o += nv * 8
        col = np.frombuffer(b, "u1", nv * 4, o).reshape(-1, 4).copy(); o += nv * 4
        bones = np.frombuffer(b, "u1", nv * 4, o).reshape(-1, 4).copy(); o += nv * 4
        idx = np.frombuffer(b, "<u4", ni, o).reshape(-1, 3).copy(); o += ni * 4
        lods.append({"pos": pos, "nrm": nrm, "uv": uv, "col": col, "bones": bones, "idx": idx, "textured": textured})
    return lods


def sample_texture(img_arr, uv):
    """Échantillonnage bilinéaire RGBA dans [0, 1] sur une image (H, W, 4) float32."""
    import numpy as np
    H, W = img_arr.shape[:2]
    x = np.clip(uv[:, 0] * W - 0.5, 0.0, W - 1.001)
    y = np.clip(uv[:, 1] * H - 0.5, 0.0, H - 1.001)
    x0 = np.floor(x).astype(np.int32); y0 = np.floor(y).astype(np.int32)
    x1 = np.minimum(x0 + 1, W - 1); y1 = np.minimum(y0 + 1, H - 1)
    fx = (x - x0)[:, None]; fy = (y - y0)[:, None]
    c00 = img_arr[y0, x0]; c10 = img_arr[y0, x1]; c01 = img_arr[y1, x0]; c11 = img_arr[y1, x1]
    return (c00 * (1 - fx) + c10 * fx) * (1 - fy) + (c01 * (1 - fx) + c11 * fx) * fy


def sample_lod0_cloud(pos, nrm, uv, bones, f_py, alb_arr, nrm_arr, n_samples=80000):
    """Construit un nuage dense sur la surface du niveau 0 pour la cuisson des niveaux lointains."""
    import numpy as np
    v0, v1, v2 = pos[f_py[:, 0]], pos[f_py[:, 1]], pos[f_py[:, 2]]
    areas = 0.5 * np.linalg.norm(np.cross(v1 - v0, v2 - v0), axis=1)
    total = float(areas.sum())
    rng = np.random.default_rng(42)
    if total > 1e-12:
        fi = rng.choice(len(f_py), size=n_samples, p=areas / total)
        r1 = np.sqrt(rng.random(n_samples, dtype=np.float32))
        r2 = rng.random(n_samples, dtype=np.float32)
        w0 = (1.0 - r1)[:, None]; w1 = (r1 * (1.0 - r2))[:, None]; w2 = (r1 * r2)[:, None]
        i0, i1, i2 = f_py[fi, 0], f_py[fi, 1], f_py[fi, 2]
        sp = pos[i0] * w0 + pos[i1] * w1 + pos[i2] * w2
        suv = uv[i0] * w0 + uv[i1] * w1 + uv[i2] * w2
        # Os du sommet le plus proche dans le triangle
        pick = np.where((w0[:, 0] >= w1[:, 0]) & (w0[:, 0] >= w2[:, 0]), i0, np.where(w1[:, 0] >= w2[:, 0], i1, i2))
        sb = bones[pick]
    else:
        sp, suv, sb = pos, uv, bones
    # Ajoute tous les sommets exacts du niveau 0
    P = np.concatenate([pos, sp], axis=0).astype("f4")
    UV = np.concatenate([uv, suv], axis=0).astype("f4")
    B = np.concatenate([bones, sb], axis=0)
    a = sample_texture(alb_arr, UV)
    n_tex = sample_texture(nrm_arr, UV)
    N = n_tex[:, :3] * 2.0 - 1.0
    N /= np.linalg.norm(N, axis=1, keepdims=True) + 1e-9
    return P, N.astype("f4"), a[:, :3].astype("f4"), a[:, 3].astype("f4"), n_tex[:, 3].astype("f4"), B


def weld_mesh(q, f, eps=1e-4):
    """Fusionne les sommets confondus (coutures UV) pour permettre une décimation propre."""
    import numpy as np
    keys = np.round(q / eps).astype(np.int64)
    _, uniq_idx, inv = np.unique(keys, axis=0, return_index=True, return_inverse=True)
    wq = q[uniq_idx].astype("f4")
    wf = inv[f].astype("i4")
    valid = (wf[:, 0] != wf[:, 1]) & (wf[:, 1] != wf[:, 2]) & (wf[:, 2] != wf[:, 0])
    return wq, wf[valid]


def simplify_to_target(q, f, target_tris):
    """Réduit le maillage vers `target_tris` avec fast_simplification (après soudure des coutures UV)."""
    import fast_simplification
    cur_q, cur_f = weld_mesh(q, f)
    for agg in (5, 7, 9, 10):
        if len(cur_f) <= int(target_tris * 1.15):
            break
        nxt_q, nxt_f = fast_simplification.simplify(cur_q, cur_f, target_count=target_tris, agg=agg)
        if len(nxt_f) == 0:
            break
        cur_q, cur_f = nxt_q.astype("f4"), nxt_f.astype("i4")
    return cur_q, cur_f


def atomic_install(src: Path, dst: Path) -> None:
    tmp = dst.parent / f".{dst.name}.tmp.{os.getpid()}"
    shutil.copy2(src, tmp)
    os.replace(tmp, dst)


def build_and_install_model(mname: str, mdir: Path, has_propre: bool) -> list[int]:
    """Génère les niveaux lointains à partir du niveau 0 préparé et remplace les fichiers de façon atomique."""
    import numpy as np
    from PIL import Image
    from scipy.spatial import cKDTree
    sys.path.insert(0, str(ROOT / "assetgen"))
    import sculpt

    orig_lods = read_msh_lods(MODELS_DIR / f"{mname}.msh")
    target_tris = [len(l["idx"]) for l in orig_lods]
    with Image.open(MODELS_DIR / f"{mname}_a.png") as im0:
        base_size = im0.width

    lod0 = read_msh_lods(mdir / "lod0.msh")[0]
    q0, n0, uv0, b0 = lod0["pos"], lod0["nrm"], lod0["uv"], lod0["bones"]
    f0_py = lod0["idx"][:, ::-1].astype("i4")  # sens Python (sculpt.write inversera)

    alb_arr = np.asarray(Image.open(mdir / "lod0_a.png").convert("RGBA"), dtype="f4") / 255.0
    nrm_arr = np.asarray(Image.open(mdir / "lod0_n.png").convert("RGBA"), dtype="f4") / 255.0
    P, N, srgb, mask, rough, B = sample_lod0_cloud(q0, n0, uv0, b0, f0_py, alb_arr, nrm_arr)
    tree = cKDTree(P)

    # Niveau 0 intact (couleurs par sommet à blanc comme dans sculpt)
    c0_float = np.ones((len(q0), 4), dtype="f4")
    lods = [(q0, n0, uv0, c0_float, b0[:, :3].astype("i4"), f0_py)]

    out_stage = mdir / "out"
    out_stage.mkdir(exist_ok=True)
    shutil.copy2(mdir / "lod0_a.png", out_stage / f"{mname}_a.png")
    shutil.copy2(mdir / "lod0_n.png", out_stage / f"{mname}_n.png")

    old_out = sculpt.OUT
    sculpt.OUT = str(out_stage)
    try:
        prev_q, prev_f = q0, f0_py
        for l in range(1, len(orig_lods)):
            sz = sculpt.lod_size(base_size, l)
            q, f = simplify_to_target(prev_q, prev_f, target_tris[l])
            prev_q, prev_f = q, f
            g = q[f]
            ar = np.linalg.norm(np.cross(g[:, 1] - g[:, 0], g[:, 2] - g[:, 0]), axis=1)
            f = f[ar > 1e-10]
            vm, f, uv = sculpt.atlas(q.astype("f4"), f, sz)
            q = q[vm].astype("f4")
            k = tree.query(q)[1]
            nn = N[tree.query(q, 6)[1]].mean(1)
            nn /= np.linalg.norm(nn, axis=1, keepdims=True) + 1e-9
            g = q[f]
            t = np.cross(g[:, 1] - g[:, 0], g[:, 2] - g[:, 0])
            gn = np.zeros_like(nn)
            for i in range(3):
                np.add.at(gn, f[:, i], t)
            gn /= np.linalg.norm(gn, axis=1, keepdims=True) + 1e-12
            nn = np.where(((gn * nn).sum(1) < 0.3)[:, None], gn, nn)
            lods.append((q, nn, uv, np.concatenate([srgb[k], mask[k, None]], 1), B[k, :3].astype("i4"), f))
            sculpt.bake_tex(mname, str(l), q, uv, f, tree, srgb, mask, N, rough, sz)
        sculpt.write(mname, lods, base_size)
    finally:
        sculpt.OUT = old_out

    # Remplacement atomique dans game/assets/models (les .png.import sont conservés intacts)
    atomic_install(out_stage / f"{mname}.msh", MODELS_DIR / f"{mname}.msh")
    for l in range(len(lods)):
        sfx = "" if l == 0 else str(l)
        atomic_install(out_stage / f"{mname}_a{sfx}.png", MODELS_DIR / f"{mname}_a{sfx}.png")
        atomic_install(out_stage / f"{mname}_n{sfx}.png", MODELS_DIR / f"{mname}_n{sfx}.png")

    pb = MODELS_DIR / f"{mname}.propre.bones"
    pj = MODELS_DIR / f"{mname}.propre.json"
    old_ps = MODELS_DIR / f"{mname}.propre.sha256"
    if has_propre:
        atomic_install(mdir / "propre.bones", pb)
        atomic_install(mdir / "propre.json", pj)
        if old_ps.exists():
            old_ps.unlink()
    else:
        for p in (pb, pj, old_ps):
            if p.exists():
                p.unlink()

    return [len(l[5]) for l in lods]


def record_replaced(names: list[str]) -> None:
    cur = set()
    if REPLACED_FILE.exists():
        cur.update(l.strip() for l in REPLACED_FILE.read_text().splitlines() if l.strip())
    cur.update(names)
    tmp = REPLACED_FILE.parent / f".{REPLACED_FILE.name}.tmp.{os.getpid()}"
    tmp.write_text("\n".join(sorted(cur)) + "\n")
    os.replace(tmp, REPLACED_FILE)


def rig_stamp(inf: dict) -> str:
    import hashlib
    if "rig" not in inf:
        return hashlib.sha256(str(int(inf["bones"])).encode()).hexdigest()
    r = inf["rig"]
    parts = [
        f"{r['names'][i]}:{int(r['parents'][i])}:{float(r['rest'][i][0]):.4f},{float(r['rest'][i][1]):.4f},{float(r['rest'][i][2]):.4f}"
        for i in range(len(r["names"]))
    ]
    return hashlib.sha256("|".join(parts).encode()).hexdigest()


def rig_name_for(mname: str) -> str:
    if mname.startswith("cav_"):
        return "horse"
    base = mname[:-2] if mname.endswith(("_b", "_r")) else mname
    if base in ("rifle", "sabre", "smg", "lmg", "sniper", "grenadier", "sapper", "flamer", "officer", "medic", "crew"):
        return "foot"
    return ""


def write_exact_glb_animations(glb_path: Path, mname: str) -> int:
    """Injecte toutes les animations avec leurs clés exactes et extras dans le .glb."""
    rname = rig_name_for(mname)
    if not rname:
        return 0
    import numpy as np
    from scipy.spatial.transform import Rotation

    anims_json = json.loads((MODELS_DIR / "anims.json").read_text())
    inf = anims_json.get(rname, {})
    if "rig" not in inf:
        return 0

    nb = int(inf["bones"]); nf = int(inf["frames"])
    clips_meta = inf["clips"]
    gait = set(inf.get("gait", []))
    poids_map = {}
    durations, breaths = {}, {}
    pb = MODELS_DIR / f"{mname}.propre.bones"
    pj = MODELS_DIR / f"{mname}.propre.json"
    if pb.exists() and pj.exists():
        try:
            pd = json.loads(pj.read_text())
            if pd.get("table") == rname and pd.get("rig") == rig_stamp(inf) and int(pd.get("bones", 0)) == nb:
                pnf = int(pd.get("frames", 0))
                if pnf > 0 and pb.stat().st_size == nb * pnf * 48:
                    nf = pnf
                    clips_meta = pd["clips"]
                    gait = set(pd.get("gait", []))
                    poids_map = pd.get("poids", {})
                    durations, breaths = pd.get("durees", {}), pd.get("respirations", {})
                    bones_path = pb
                else:
                    bones_path = MODELS_DIR / f"{rname}.bones"
            else:
                bones_path = MODELS_DIR / f"{rname}.bones"
        except Exception:
            bones_path = MODELS_DIR / f"{rname}.bones"
    else:
        bones_path = MODELS_DIR / f"{rname}.bones"
    data = np.fromfile(bones_path, "<f4").reshape(nf, nb, 3, 4)

    names = inf["rig"]["names"]
    par = [int(p) for p in inf["rig"]["parents"]]
    rests = [np.vstack([np.array(r, dtype=np.float64).reshape(3, 4), [0, 0, 0, 1]]) for r in inf["rig"]["rest"]]

    gait_speed = {"crawl": 0.9, "walk": 1.5, "walk_hurt": 1.3, "cwalk": 1.6, "flee": 3.3, "run": 2.9, "run_fight": 2.9, "srun": 2.9, "haul": 2.0, "cgallop_s": 7.8, "cgallop_r": 7.8, "cgstrike": 7.8, "cgaim": 7.8, "cflee": 8.4}

    def clip_rate(cname: str) -> float:
        c = clips_meta[cname]; m = float(c[3])
        if cname not in gait:
            return m
        st = cname.split(".", 1)[0]
        spd = gait_speed.get(st, 1.5 if m < 1.5 else (2.9 if m < 3.0 else 7.8))
        return float(c[1]) * spd / max(m, 0.05)

    raw = glb_path.read_bytes()
    jlen = struct.unpack_from("<I", raw, 12)[0]
    gl = json.loads(raw[20 : 20 + jlen].decode("utf-8"))
    blen = struct.unpack_from("<I", raw, 20 + jlen)[0]
    bin_buf = bytearray(raw[28 + jlen : 28 + jlen + blen])

    node_by_name = {n.get("name", ""): i for i, n in enumerate(gl.get("nodes", []))}
    bviews = gl.setdefault("bufferViews", [])
    accs = gl.setdefault("accessors", [])
    gl["animations"] = []

    def add_acc(arr: "np.ndarray", acc_type: str, with_minmax: bool = False) -> int:
        while len(bin_buf) % 4:
            bin_buf.append(0)
        off = len(bin_buf)
        a32 = np.ascontiguousarray(arr, dtype="<f4")
        bin_buf.extend(a32.tobytes())
        bv_idx = len(bviews)
        bviews.append({"buffer": 0, "byteOffset": off, "byteLength": a32.nbytes})
        acc = {"bufferView": bv_idx, "componentType": 5126, "count": int(a32.shape[0]), "type": acc_type}
        if with_minmax:
            acc["min"] = [float(a32.min())]
            acc["max"] = [float(a32.max())]
        acc_idx = len(accs)
        accs.append(acc)
        return acc_idx

    for cname in sorted(clips_meta.keys()):
        f0, n, loop, rate_v = clips_meta[cname]
        f0, n, loop, rate_v = int(f0), int(n), int(loop), float(rate_v)
        cyc = loop == n
        fps = clip_rate(cname)
        duration = durations.get(cname, 0)
        breath = breaths.get(cname, (n - loop) / fps)
        end_pose = 0
        if 0 < loop < n and 0 < breath < duration:
            end_pose = n - loop
            ts = np.r_[np.linspace(0, breath, end_pose, endpoint=False),
                       np.linspace(breath, duration, loop + 1)].astype("<f4")
        elif duration > 0:
            ts = np.linspace(0, duration, n + int(cyc), dtype="<f4")
        else:
            ts = (np.arange(n + int(cyc), dtype=np.float64) / fps).astype("<f4")
        nk = len(ts)
        t_acc = add_acc(ts, "SCALAR", with_minmax=True)

        # Poses monde de chaque image et os
        poses = []
        for k in range(nk):
            row = data[f0 + (k if k < n else end_pose)]
            g = []
            for b in range(nb):
                m = np.vstack([row[b].astype(np.float64), [0, 0, 0, 1]])
                g.append(m @ rests[b])
            poses.append(g)

        samplers = []
        channels = []
        for b in range(nb):
            nidx = node_by_name.get(names[b])
            if nidx is None:
                continue
            p_arr = np.empty((nk, 3), dtype="<f4")
            q_arr = np.empty((nk, 4), dtype="<f4")
            s_arr = np.empty((nk, 3), dtype="<f4")
            need_scale = False
            for k in range(nk):
                gb = poses[k][b]
                loc = gb if par[b] < 0 else np.linalg.inv(poses[k][par[b]]) @ gb
                p_arr[k] = loc[:3, 3]
                cols = loc[:3, :3]
                sc = np.linalg.norm(cols, axis=0)
                s_arr[k] = sc
                if np.abs(sc - 1.0).max() > 0.005:
                    need_scale = True
                rot_m = cols / np.maximum(sc, 1e-6)
                q = Rotation.from_matrix(rot_m).as_quat()  # x, y, z, w
                if k > 0 and float(np.dot(q_arr[k - 1], q)) < 0.0:
                    q = -q
                q_arr[k] = q

            p_acc = add_acc(p_arr, "VEC3")
            s_idx = len(samplers); samplers.append({"input": t_acc, "interpolation": "LINEAR", "output": p_acc})
            channels.append({"sampler": s_idx, "target": {"node": nidx, "path": "translation"}})

            q_acc = add_acc(q_arr, "VEC4")
            s_idx = len(samplers); samplers.append({"input": t_acc, "interpolation": "LINEAR", "output": q_acc})
            channels.append({"sampler": s_idx, "target": {"node": nidx, "path": "rotation"}})

            if need_scale:
                sc_acc = add_acc(s_arr, "VEC3")
                s_idx = len(samplers); samplers.append({"input": t_acc, "interpolation": "LINEAR", "output": sc_acc})
                channels.append({"sampler": s_idx, "target": {"node": nidx, "path": "scale"}})

        anim_obj = {"name": cname, "channels": channels, "samplers": samplers}
        extras = {}
        if cname in gait:
            extras["metres"] = round(rate_v, 4)
        else:
            extras["ips"] = round(rate_v, 4)
            if 0 < loop < n and rate_v > 0.0:
                extras["respiration"] = round(breath, 4)
        pw = float(poids_map.get(cname, 1.0))
        if abs(pw - 1.0) > 1e-4:
            extras["poids"] = round(pw, 4)
        if extras:
            anim_obj["extras"] = extras
        gl["animations"].append(anim_obj)

    while len(bin_buf) % 4:
        bin_buf.append(0)
    gl["buffers"][0]["byteLength"] = len(bin_buf)
    jbytes = json.dumps(gl, separators=(",", ":")).encode("utf-8")
    while len(jbytes) % 4:
        jbytes += b" "

    total = 12 + 8 + len(jbytes) + 8 + len(bin_buf)
    out = bytearray()
    out += struct.pack("<III", 0x46546C67, 2, total)
    out += struct.pack("<II", len(jbytes), 0x4E4F534A) + jbytes
    out += struct.pack("<II", len(bin_buf), 0x004E4942) + bin_buf
    tmp = glb_path.parent / f".{glb_path.name}.tmp.{os.getpid()}"
    tmp.write_bytes(out)
    os.replace(tmp, glb_path)
    return len(gl["animations"])


def run_godot(godot: str, args: list[str]) -> subprocess.CompletedProcess:
    cmd = [godot, "--headless", "--path", str(GAME), "--", "--essai", "res://scripts/glb_tool.gd"] + args
    return subprocess.run(cmd, capture_output=True, text=True)


def main() -> int:
    if len(sys.argv) < 3 or sys.argv[1] not in ("exporter", "verifier", "integrer"):
        print(__doc__.strip(), file=sys.stderr)
        return 2
    action = sys.argv[1]
    target_dir = Path(sys.argv[2]).resolve()
    raw_args = sys.argv[3:]
    no_import = "--no-import" in raw_args
    filters = [a for a in raw_args if a != "--no-import"]

    godot = find_godot()
    if action == "exporter":
        target_dir.mkdir(parents=True, exist_ok=True)
        models = match_filters(ALL_MODELS, filters)
        if not models:
            print("REFUS : aucun modèle ne correspond aux filtres", file=sys.stderr)
            return 1
    else:
        if not target_dir.is_dir():
            print(f"REFUS : dossier introuvable : {target_dir}", file=sys.stderr)
            return 1
        found = sorted(p.stem for p in target_dir.glob("*.glb"))
        models = match_filters(found, filters)
        if not models:
            print(f"REFUS : aucun .glb correspondant dans {target_dir}", file=sys.stderr)
            return 1

    unknown_models = [m for m in models if m not in ALL_MODELS]
    known_models = [m for m in models if m in ALL_MODELS]
    had_refusal = False
    for u in unknown_models:
        print(f"REFUS {u} : modèle hors périmètre ou inconnu")
        had_refusal = True

    if not known_models:
        return 1

    with tempfile.TemporaryDirectory(prefix="esc_glb_") as tmp:
        tmp_path = Path(tmp)
        report_path = tmp_path / "report.json"
        stage_dir = tmp_path / "stage" if action == "integrer" else None
        if stage_dir:
            stage_dir.mkdir()
        g_args = [f"action={action}", f"dir={target_dir}", f"models={','.join(known_models)}", f"report={report_path}"]
        if stage_dir:
            g_args.append(f"stage={stage_dir}")
        proc = run_godot(godot, g_args)
        if not report_path.exists():
            print(f"REFUS : Godot n'a pas produit de rapport (code {proc.returncode})", file=sys.stderr)
            if proc.stderr:
                print(proc.stderr.strip(), file=sys.stderr)
            return 1
        report = json.loads(report_path.read_text())

        integrated = []
        for mname in known_models:
            entry = report.get("models", {}).get(mname, {"ok": False, "refusals": ["absent du rapport"], "warnings": []})
            for w in entry.get("warnings", []):
                print(f"AVERT {mname} : {w}")
            if not entry.get("ok"):
                had_refusal = True
                for r in entry.get("refusals", ["échec inconnu"]):
                    print(f"REFUS {mname} : {r}")
                continue

            st = entry.get("stats", {})
            if action == "exporter":
                nclips = write_exact_glb_animations(target_dir / f"{mname}.glb", mname)
                print(f"OK {mname} : exporté ({nclips} clips)")
            elif action == "verifier":
                prov = st.get("provided", {})
                inh = st.get("inherited", {})
                nmiss = st.get("new_missing", [])
                frames = st.get("frames", 0)
                mib = st.get("mib", 0.0)
                prov_txt = ", ".join(f"{k}({v})" for k, v in sorted(prov.items())) if prov else "aucun (table commune)"
                inh_txt = f", hérités: {','.join(f'{k}<-{v}' for k, v in sorted(inh.items()))}" if inh else ""
                miss_txt = f", nouveaux absents: {len(nmiss)}" if nmiss else ""
                print(f"OK {mname} : {st.get('tris', 0)}/{st.get('orig_tris', 0)} tris, {frames} images ({mib:.2f} Mio), fournis: {prov_txt}{inh_txt}{miss_txt}")
            elif action == "integrer":
                try:
                    lods_tris = build_and_install_model(mname, stage_dir / mname, bool(entry.get("has_propre")))
                    integrated.append(mname)
                    frames = st.get("frames", 0)
                    mib = st.get("mib", 0.0)
                    prov = st.get("provided", {})
                    tbl_txt = f"table propre ({len(prov)} états, {frames} images, {mib:.2f} Mio)" if entry.get("has_propre") else "table commune"
                    print(f"OK {mname} : intégré {lods_tris} tris, {tbl_txt}")
                except Exception as exc:
                    had_refusal = True
                    print(f"REFUS {mname} : échec génération LOD ({exc})")

        if action == "integrer" and integrated:
            record_replaced(integrated)
            if not no_import:
                subprocess.run([godot, "--headless", "--path", str(GAME), "--import"], capture_output=True)

    return 1 if had_refusal else 0


if __name__ == "__main__":
    sys.exit(main())
