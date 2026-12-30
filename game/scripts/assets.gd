class_name Assets
## Charge les modèles .msh, compile les matériaux et déclare les lots d'instances au pont Rust.
const DIR := "res://assets/models/"
const RIG := {"tank": ["tank", Vector3(0, 1.52, .12), 1], "ltank": ["ltank", Vector3(0, 1.27, .02), 1], "htank": ["htank", Vector3(0, 1.95, .55), 1], "gun": ["gun", Vector3.ZERO, -1], "atgun": ["atgun", Vector3.ZERO, -1], "flak": ["flak", Vector3.ZERO, 1], "sidecar": ["sidecar", Vector3.ZERO, -1], "cow": ["horse", Vector3.ZERO, -1], "sheep": ["horse", Vector3.ZERO, -1], "deer": ["horse", Vector3.ZERO, -1], "bridger": ["tank", Vector3.ZERO, 1], "acar": ["acar", Vector3(0, 1.7, -.32), 1], "truck": ["truck", Vector3.ZERO, -1], "cav": ["horse", Vector3.ZERO, -1], "assault_boat": ["assault_boat", Vector3(0, .82, 1.35), 1], "gunboat": ["gunboat", Vector3(0, 1.0, 1.65), 1], "monitor": ["monitor", Vector3(0, 1.0, 1.1), 1], "recon_plane": ["recon_plane", Vector3.ZERO, -1], "fighter": ["fighter", Vector3.ZERO, -1], "bomber": ["bomber", Vector3.ZERO, -1]}
const FOOT := ["sabre", "rifle", "smg", "lmg", "sniper", "grenadier", "sapper", "flamer", "officer", "medic", "crew"]
const SOILS := ["grass", "dry", "mud", "road", "field", "cobble", "rock", "sand", "marsh", "path"]  # ordre des couches de terrain.gdshader
## Décor fixe patiné par model.gdshader, première clé trouvée en tête du nom ou après un « _ » : usure, mousse, puis motif [cell, slope] des éléments teintés un à un (dimensions d'assetgen/world.py).
const PAN := Vector4(-.5914, .8064, 1.1733, 9); const MUR := Vector4(1, 0, 0, .05)
const RANG := Vector4(1, 0, 0, 9)
const WEAR := {"stack": [.6, 0.], "wt_": [.6, .1], "mill_": [.6, .2], "bunker": [.7, .4], "silo": [.8, .1], "furnace": [.7, 0.], "gasometer": [.7, 0.], "fountain": [.7, .4], "chimney": [.6, 0.], "wheel": [.8, .25], "roof_tile": [1., .55, Vector4(.25, .3208, 0, .42), PAN], "roof_slate": [1., .45, Vector4(.25, .3208, .5, .5), PAN], "roof_iron": [1., .1, Vector4(.8, 1.9, 0, .3), PAN], "roof_flat": [1., .4], "roof_shed": [.9, .1], "roof_mans": [.9, .15], "gable_flat": [.7, .2], "pile": [1., 0.], "ruin": [1., .2], "corner": [.6, 0.],
	"stone": [.7, 0., Vector4(.5, .26, .5, .3), MUR], "wood": [.8, 0., Vector4(.2, 2.6, .37, .35), MUR], "plaster": [.6, 0.], "iron": [.8, 0., Vector4(.8, 1.3, .5, .22), MUR], "brick": [.7, 0., Vector4(.25, .1, .5, .4), MUR], "bay": [.7, 0., Vector4(.25, .1, .5, .4), MUR], "plinth": [.8, .5], "slab": [.8, 0.], "spire": [.8, .3],
	"wall": [.9, .6], "sandbag": [.8, 0.], "fence": [.8, .2], "boulder": [.8, .3], "span": [.8, .3], "quay": [.7, .35], "pier": [.75, .3], "crane": [.7, 0.], "bollard": [.7, .15], "cargo": [.6, 0.], "barge": [.75, .15], "buoy": [.6, .1], "lighthouse": [.5, .15],
	"half": [.7, .1], "conc": [.8, .1], "cbay": [.7, 0.], "shop": [.35, 0.], "gate": [.6, 0.], "open": [.8, 0.], "pediment": [.6, .1], "logs": [.8, .3], "planks": [.8, .1], "coal": [.8, 0.], "bas_": [.5, .25], "croupe": [.9, .45, Vector4(.25, .2, .5, .45), RANG], "toiture": [1., .45, Vector4(.25, .2, .5, .45), RANG], "contrefort": [.6, .1], "portail": [.5, 0.], "ceinture": [.6, .2], "rail": [.8, .1]}
## Ouvrages massifs dont le nuanceur trace les assises : rayon de la paroi, 0 si elle est plane.
const AROUND := {"stack": .75, "wt_": 1.75, "mill_": 2., "silo": 1.9, "gasometer": 3.7, "bunker": 0., "furnace": 0., "fountain": 0., "chimney": 0.}
const FMT := (Mesh.ARRAY_CUSTOM_RGBA8_UNORM << Mesh.ARRAY_FORMAT_CUSTOM0_SHIFT) | (Mesh.ARRAY_CUSTOM_RGBA8_UNORM << Mesh.ARRAY_FORMAT_CUSTOM1_SHIFT)
static var meshes := {}      # nom -> [Array[ArrayMesh], texturé]
static var mats := {}
static var tables := {}
static var info := {}
static var custom_meta := {} # custom_<id> -> textures tirées du .glb

static func drop_custom_cache(cname: String) -> void:
	meshes.erase(cname); custom_meta.erase(cname); tables.erase(cname)
	for k in mats.keys().filter(func(x): return str(x).begins_with(cname + ":")): mats.erase(k)

static func _find_unit_file(fname: String) -> String:
	if fname == "": return ""
	for d in Rules.unit_dirs():
		var p: String = d.path_join(fname)
		if FileAccess.file_exists(p): return p
	return ""

static func _custom_unit_def(cname: String) -> Dictionary:
	var uid := cname.trim_prefix("custom_")
	for u in Rules.units:
		if str(u.id) == uid: return u
	return {}

## Modèle du jeu dont une unité personnalisée reprend le squelette et, à défaut, l'aspect.
static func base(n: String) -> String:
	if not n.begins_with("custom_"): return n
	var u := _custom_unit_def(n); var c := str(u.get("costume", "")); return (c if c else "rifle") + ("_r" if int(u.get("helmet", 0)) == 1 else "_b")

static func image(t: Texture2D) -> Image:
	if t == null: return null
	var i: Image = t.get_image().duplicate()
	if i.is_compressed(): i.decompress()
	i.clear_mipmaps(); i.convert(Image.FORMAT_RGBA8); return i

static func mipped(i: Image) -> ImageTexture: i.generate_mipmaps(); return ImageTexture.create_from_image(i)

## Convertit un .glb / .gltf au format du jeu : {mesh, rigid, albedo, normal, table}, vide si le fichier est illisible ou si son squelette n'est pas celui du modèle `like`. Sans squelette, le modèle reste rigide.
static func bake_glb_to_game_mesh(path: String, like: String) -> Dictionary:
	var doc := GLTFDocument.new(); var st := GLTFState.new()
	if doc.append_from_file(path, st) != OK: return {}
	var sc := doc.generate_scene(st, 120.); if sc == null: return {}
	var o := _bake(sc, str(rig(like)[0])); sc.free(); return o

static func _bake(sc: Node, rname: String) -> Dictionary:
	var found: MeshInstance3D = null
	for m: MeshInstance3D in sc.find_children("*", "MeshInstance3D", true, false):
		if found == null or (m.skin != null and found.skin == null) or ((m.skin == null) == (found.skin == null) and m.mesh.get_faces().size() > found.mesh.get_faces().size()): found = m
	if found == null: return {}
	bones(rname); var inf: Dictionary = info[rname]; var names: Array = inf.rig.names; var skel := found.get_node_or_null(found.skeleton) as Skeleton3D; var map := []
	for i in (found.skin.get_bind_count() if found.skin else 0):  # Blender réordonne les os : seul le nom compte, et la pose de repos doit être celle du jeu
		var bn := str(found.skin.get_bind_name(i)); if bn == "" and skel: bn = skel.get_bone_name(found.skin.get_bind_bone(i))
		var b := names.find(bn); if b < 0 or found.skin.get_bind_pose(i).affine_inverse().origin.distance_to(rest(inf, b).origin) > .02: return {}
		map.append(b)
	var tool := SurfaceTool.new(); tool.create_from(found.mesh, 0); tool.index(); tool.generate_tangents(); var src := tool.commit_to_arrays(); var nv: int = src[Mesh.ARRAY_VERTEX].size(); var a := []; a.resize(Mesh.ARRAY_MAX)
	for k in [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL, Mesh.ARRAY_TEX_UV, Mesh.ARRAY_INDEX]: a[k] = src[k]
	var c0 := PackedByteArray(); c0.resize(nv * 4); var c1 := c0.duplicate(); var bi := PackedInt32Array(src[Mesh.ARRAY_BONES] if map else []); var bw := PackedFloat32Array(src[Mesh.ARRAY_WEIGHTS] if map else []); var per := bi.size() / nv
	for i in (nv if map else 0):  # le nuanceur mélange deux os : les deux plus lourds, ramenés à une somme de 1
		var p := -1; var q := -1
		for k in range(i * per, (i + 1) * per):
			if p < 0 or bw[k] > bw[p]: q = p; p = k
			elif q < 0 or bw[k] > bw[q]: q = k
		c0[i * 4] = map[bi[p]]; c0[i * 4 + 1] = map[bi[q]]; c0[i * 4 + 2] = roundi(255. * bw[p] / maxf(bw[p] + bw[q], .001))
	a[Mesh.ARRAY_CUSTOM0] = c0; a[Mesh.ARRAY_CUSTOM1] = c1; var out := ArrayMesh.new(); out.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a, [], {}, FMT); var o := {"mesh": out, "rigid": map.is_empty()}
	var mat := found.get_active_material(0) as BaseMaterial3D
	if mat:
		var col := image(mat.albedo_texture); var nrm := image(mat.normal_texture); var rgh := image(mat.roughness_texture)
		if col:
			o.albedo = mipped(masked(col))
		var side := nrm.get_width() if nrm else 64
		if nrm == null: nrm = Image.create(side, side, false, Image.FORMAT_RGBA8); nrm.fill(Color(.5, .5, 1))
		if rgh == null: rgh = Image.create(side, side, false, Image.FORMAT_RGBA8); rgh.fill(Color(1, mat.roughness, 0))
		nrm.resize(side, side); rgh.resize(side, side); o.normal = mipped(Image.create_from_data(side, side, false, Image.FORMAT_RGBA8, ClassDB.class_call_static("Core", "convert_normals", src[Mesh.ARRAY_NORMAL], src[Mesh.ARRAY_TANGENT], src[Mesh.ARRAY_TEX_UV], src[Mesh.ARRAY_INDEX], nrm.get_data(), rgh.get_data(), side)[0]))
	var ap := sc.find_children("*", "AnimationPlayer", true, false)
	if ap and map: o.table = _table(ap[0], rname)
	return o

## Couleur et masque d'équipe ; une image opaque n'a pas de masque et garde ses couleurs telles quelles.
static func masked(i: Image) -> Image:
	i.convert(Image.FORMAT_RGBA8); if i.detect_alpha() != Image.ALPHA_NONE: return i
	var d := i.get_data()
	for k in range(3, d.size(), 4): d[k] = 0
	return Image.create_from_data(i.get_width(), i.get_height(), false, Image.FORMAT_RGBA8, d)

static func rest(inf: Dictionary, b: int) -> Transform3D: var r: Array = inf.rig.rest[b]; return Transform3D(Vector3(r[0], r[4], r[8]), Vector3(r[1], r[5], r[9]), Vector3(r[2], r[6], r[10]), Vector3(r[3], r[7], r[11]))
static func local(g: Array, par: Array, b: int) -> Transform3D: return g[b] if par[b] < 0 else g[int(par[b])].affine_inverse() * g[b]

## Table d'os du jeu où les actions du .glb remplacent les clips de même nom ; les autres restent communs à toutes les unités.
static func _table(ap: AnimationPlayer, rname: String) -> ImageTexture:
	var inf: Dictionary = info[rname]; var par: Array = inf.rig.parents; var names: Array = inf.rig.names; var nb := names.size(); var rests := range(nb).map(func(b): return rest(inf, b)); var data := bones(rname).get_image().get_data().to_float32_array(); var done := {}
	var order := []  # parents d'abord
	while order.size() < nb: order.append_array(range(nb).filter(func(b): return b not in order and (par[b] < 0 or int(par[b]) in order)))
	for e in UnitEditor.ANIMS:
		var clip: String = e[3] if rname == "horse" else e[2]; var act := UnitEditor._anim_name(e)
		if clip in done or not inf.clips.has(clip) or not ap.has_animation(act): continue
		done[clip] = true; var an := ap.get_animation(act); var c: Array = inf.clips[clip]; var n := int(c[1]); var span := n if int(c[2]) == n else n - 1; var tr := {}
		for t in an.get_track_count(): tr["%s:%d" % [an.track_get_path(t).get_concatenated_subnames(), an.track_get_type(t)]] = t
		for k in n:
			var at := an.length * k / maxf(1, span); var g := []; g.resize(nb)
			for b in order:
				var l := local(rests, par, b); var key: String = names[b] + ":%d"; var pt: int = tr.get(key % Animation.TYPE_POSITION_3D, -1); var rt: int = tr.get(key % Animation.TYPE_ROTATION_3D, -1); var zt: int = tr.get(key % Animation.TYPE_SCALE_3D, -1)
				if rt >= 0: l.basis = Basis(an.rotation_track_interpolate(rt, at))
				if zt >= 0: l.basis = l.basis.scaled_local(an.scale_track_interpolate(zt, at))
				if pt >= 0: l.origin = an.position_track_interpolate(pt, at)
				g[b] = l if par[b] < 0 else g[int(par[b])] * l
				var m: Transform3D = g[b] * rests[b].affine_inverse(); var i: int = ((int(c[0]) + k) * nb + b) * 12
				for r in 3: data[i + r * 4] = m.basis.x[r]; data[i + r * 4 + 1] = m.basis.y[r]; data[i + r * 4 + 2] = m.basis.z[r]; data[i + r * 4 + 3] = m.origin[r]
	return ImageTexture.create_from_image(Image.create_from_data(nb * 3, int(inf.frames), false, Image.FORMAT_RGBAF, data.to_byte_array()))

## Matériaux et textures partagés.
static func shader(n: String) -> Shader: return load("res://shaders/%s.gdshader" % n)
static func tex(n: String) -> Texture2D: return load("res://assets/textures/%s.png" % n)
static func soils(sfx: String) -> Texture2DArray:
	var key := "sol" + sfx
	if key not in mats: var l: Array[Image] = []; l.assign(SOILS.map(func(n): return load("res://assets/ground/%s%s.webp" % [n, sfx]).get_image())); var a := Texture2DArray.new(); a.create_from_images(l); mats[key] = a
	return mats[key]
static func smat(n: String, p := {}) -> ShaderMaterial:
	var m := ShaderMaterial.new(); m.shader = shader(n)
	for k in p: m.set_shader_parameter(k, p[k])
	return m

static func mesh(n: String) -> Array:
	if n in meshes: return meshes[n]
	if n.begins_with("custom_"):  # .glb ou texture retouchée : le modèle le plus fin fait foi, les niveaux lointains en dérivent et gardent ses textures
		var glb := _find_unit_file(str(_custom_unit_def(n).get("custom_mesh", ""))); var got := bake_glb_to_game_mesh(glb, base(n)) if glb else {}; var l: Array[ArrayMesh] = [got.mesh if got else mesh(base(n))[0][0]]
		if glb and not got: push_warning("%s : squelette différent de celui du jeu, modèle d'origine affiché" % glb.get_file())
		for i in 3: l.append(far(l[-1]))
		custom_meta[n] = got; if "table" in got: tables[n] = got.table
		meshes[n] = [l, true]; return meshes[n]
	var b := FileAccess.get_file_as_bytes(DIR + n + ".msh"); var out: Array[ArrayMesh] = []; var o := 12
	for l in b.decode_u32(4):
		var nv := b.decode_u32(o); var ni := b.decode_u32(o + 4); o += 8
		var a := []; a.resize(Mesh.ARRAY_MAX)
		a[Mesh.ARRAY_VERTEX] = b.slice(o, o + nv * 12).to_vector3_array(); o += nv * 12
		a[Mesh.ARRAY_NORMAL] = b.slice(o, o + nv * 12).to_vector3_array(); o += nv * 12
		a[Mesh.ARRAY_TEX_UV] = b.slice(o, o + nv * 8).to_vector2_array(); o += nv * 8
		a[Mesh.ARRAY_CUSTOM1] = b.slice(o, o + nv * 4); o += nv * 4
		a[Mesh.ARRAY_CUSTOM0] = b.slice(o, o + nv * 4); o += nv * 4
		a[Mesh.ARRAY_INDEX] = b.slice(o, o + ni * 4).to_int32_array(); o += ni * 4
		var m := ArrayMesh.new(); m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a, [], {}, FMT); out.append(m)
	meshes[n] = [out, b.decode_u32(8) > 0]; return meshes[n]

## Niveau lointain tiré du dernier niveau d'un modèle : mêmes sommets et textures, environ trois fois moins de triangles.
static func far(m: ArrayMesh) -> ArrayMesh:
	var im := ImporterMesh.new(); im.add_surface(Mesh.PRIMITIVE_TRIANGLES, m.surface_get_arrays(0), [], {}, null, "", FMT); im.generate_lods(60., 25., []); var a := im.get_surface_arrays(0); var n: int = a[Mesh.ARRAY_INDEX].size(); var best: PackedInt32Array = a[Mesh.ARRAY_INDEX]
	for i in im.get_surface_lod_count(0): var l := im.get_surface_lod_indices(0, i); if absi(l.size() - n / 3) < absi(best.size() - n / 3): best = l
	a[Mesh.ARRAY_INDEX] = best; var o := ArrayMesh.new(); o.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a, [], {}, FMT); return o

static func rig(n: String) -> Array:
	n = base(n); var kind := n.trim_suffix("_b").trim_suffix("_r")
	if kind in RIG: return RIG[kind]
	var b := n.get_slice("_", 0); return RIG.get(b, ["foot", Vector3.ZERO, -1] if b in FOOT else [])

static func bones(t: String) -> ImageTexture:
	if t not in tables:
		if info.is_empty(): info = JSON.parse_string(FileAccess.get_file_as_string(DIR + "anims.json"))
		tables[t] = ImageTexture.create_from_image(Image.create_from_data(int(info[t].bones) * 3, int(info[t].frames), false, Image.FORMAT_RGBAF, FileAccess.get_file_as_bytes(DIR + t + ".bones")))
	return tables[t]

## Images par seconde d'un clip ; une allure, réglée en mètres par cycle, est montrée à sa vitesse usuelle.
static func rate(t: String, clip: String) -> float:
	var c: Array = info[t].clips[clip]; var m := float(c[3])
	return m if clip not in info[t].gait else float(c[1]) * (1.5 if m < 1.5 else (2.9 if m < 3. else 7.8)) / m

static func material(n: String, lod: int) -> Material:
	var leaf := n.ends_with("_f"); var key := "%s:%d" % [n, 0 if leaf else lod]
	if key in mats: return mats[key]
	if n.begins_with("custom_"):
		mesh(n); var got: Dictionary = custom_meta[n]; var own := _find_unit_file(str(_custom_unit_def(n).get("custom_texture", ""))); var pic := Image.load_from_file(own) if own else null
		var r := rig(n); mats[key] = mats.get(n + ":0", smat("model", {"tex_a": mipped(masked(pic)) if pic else got.get("albedo", load(DIR + base(n) + "_a.png")), "tex_n": got.get("normal", load(DIR + base(n) + "_n.png")), "bones": bones(n if n in tables else r[0]), "nb": int(not got.get("rigid", false)), "pivot": r[1], "spin_bone": r[2]})); return mats[key]
	var m: ShaderMaterial
	if leaf:
		var conif := n in ["tree3_f", "tree6_f", "tree8_f"]
		m = smat("leaf", {"tex": tex("leaf1" if conif else "leaf0"), "sway": .03 if conif else .06})
	else:
		var s := (str(lod) if lod else "") + ".png"; m = smat("model", {"tex_a": load(DIR + n + "_a" + s), "tex_n": load(DIR + n + "_n" + s)})
		var k := WEAR.keys().filter(func(p): return n.begins_with(p) or "_" + p in n)
		if k:
			var u: Array = WEAR[k[0]]; m.set_shader_parameter("wear", u[0]); m.set_shader_parameter("moss", u[1])
			if k[0] in AROUND: m.set_shader_parameter("around", AROUND[k[0]])
			if u.size() > 2: m.set_shader_parameter("cell", u[2]); m.set_shader_parameter("slope", u[3])
		var r := rig(n)
		if r: m.set_shader_parameter("bones", bones(r[0])); m.set_shader_parameter("nb", 1); m.set_shader_parameter("pivot", r[1]); m.set_shader_parameter("spin_bone", r[2])
	mats[key] = m; return m

static func names() -> Array:
	var l := []
	for f in ResourceLoader.list_directory(DIR):
		if f.ends_with("_a.png"): l.append(f.trim_suffix("_a.png"))
	for i in [0, 1, 2, 3, 5, 6, 7, 8, 9]: l.append("tree%d_f" % i)
	for u in Rules.units:
		if u.get("custom", false) and str(u.get("custom_mesh", "")) + str(u.get("custom_texture", "")) != "": l.append("custom_" + str(u.id))
	return l

## Crée tous les MultiMesh sous `root`.
static func batches(core: Object, root: Node, detail: float) -> void:
	bones("foot"); core.drop_batches(); core.set_tables(FileAccess.get_file_as_string(DIR + "anims.json"))  # texte brut : JSON.stringify changerait les entiers en flottants
	for n: String in names():
		if n.begins_with("grass"): continue
		var ms: Array = mesh(n)[0]; var unit := not rig(n).is_empty() or n.begins_with("mortar") or n.begins_with("hmg"); var d := []
		if n.begins_with("tree"): d = [85., 190., World3.END]
		elif n in ["mine", "grenade", "bomb"]: d = [140., 140.]
		elif unit: d = [30., 90., 200., World3.END] if ms.size() > 3 else [90., 200., World3.END] if rig(n).is_empty() or rig(n)[0] in ["foot", "horse"] else [130., 260., World3.END]
		elif n.begins_with("sign"): d = [260.]
		else:
			d = [95., 240., World3.END] if ms.size() > 2 else [95., 170., World3.END]
			if ms.size() == 2: ms = ms + [far(ms[1])]
		_add(core, root, n, ms, d.map(func(v): return v * detail if v < 500. else v), func(l): return material(n, mini(l, mesh(n)[0].size() - 1)), ms[0].get_aabb().size.length())
	var q := QuadMesh.new(); q.size = Vector2(2, 2)
	var fl := PlaneMesh.new(); fl.size = Vector2(1.5, .95); fl.subdivide_width = 10; fl.orientation = PlaneMesh.FACE_Z; fl.center_offset = Vector3(.78, 2.95, 0)
	var ch := BoxMesh.new(); ch.size = Vector3(.24, .16, .2); var dc := SphereMesh.new(); dc.radius = .11; dc.height = .19; dc.radial_segments = 6; dc.rings = 3
	var rg := PlaneMesh.new(); rg.size = Vector2(2, 2)
	var rn := PlaneMesh.new(); rn.size = Vector2(2, 2); rn.subdivide_width = 20; rn.subdivide_depth = 20
	_add(core, root, "flag", [fl], [World3.END], func(_l): return smat("flag"), 4.)
	_add(core, root, "chunk_b", [ch], [140.], func(_l): return smat("chunk"), 1.)
	_add(core, root, "chunk_d", [dc], [140.], func(_l): return smat("chunk", {"base": Vector3(.17, .1, .05)}), 1.)
	_add(core, root, "ring", [rg], [World3.END], func(_l): return smat("overlay", {"kind": 0}), 1., 1)
	_add(core, root, "range", [rn], [World3.END], func(_l): return smat("range"), 1., 2)
	_add(core, root, "spr", [q], [World3.END], func(_l): return smat("sprite", {"smoke": tex("smoke"), "boom": tex("boom")}), 1., 2)
	_add(core, root, "bar", [q], [World3.END], func(_l): return smat("overlay", {"kind": 1}), 1., 3)

static func _add(core: Object, root: Node, n: String, ms: Array, d: Array, mat: Callable, radius: float, overlay := 0) -> void:
	var mms: Array[MultiMeshInstance3D] = []
	for l in ms.size():
		var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.use_custom_data = true; mm.mesh = ms[l]
		var i := MultiMeshInstance3D.new(); i.multimesh = mm; i.custom_aabb = AABB(Vector3(-100, -50, -100), Vector3(2600, 300, 2600)); i.name = "%s_%d" % [n, l]; mms.append(i)
		var m: ShaderMaterial = mat.call(l)
		if overlay: m.render_priority = overlay
		i.material_override = m; i.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF if overlay or n in ["mine", "chunk_d", "chunk_b"] else GeometryInstance3D.SHADOW_CASTING_SETTING_ON
		root.add_child(i)
	var shades: Array[MultiMeshInstance3D] = []; var by := 2 if ms.size() > 3 else 1  # les modèles fins ne projettent pas d'ombre : le niveau `by` s'en charge
	for l in (by if ms.size() > 1 and not overlay else 0):
		mms[l].cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.use_custom_data = true; mm.mesh = ms[by]
		var shade := MultiMeshInstance3D.new(); shades.append(shade); shade.multimesh = mm; shade.custom_aabb = mms[0].custom_aabb; shade.material_override = mat.call(by); shade.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY; root.add_child(shade)
	core.add_batch(n, mms, PackedFloat32Array(d.slice(0, ms.size())), radius, shades)
