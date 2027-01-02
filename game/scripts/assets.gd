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
static var propre_meta := {} # nom -> {"raw": String, "info": Dictionary} ou {}
static var custom_meta := {} # custom_<id> -> textures tirées du .glb

static func drop_custom_cache(cname: String) -> void:
	meshes.erase(cname); custom_meta.erase(cname); tables.erase(cname); propre_meta.erase(cname)
	for k in mats.keys().filter(func(x): return str(x).begins_with(cname + ":")): mats.erase(k)

## Vide le cache mémoire d'un modèle du jeu (utilisé par les outils sans interface).
static func drop_model_cache(mname: String) -> void:
	meshes.erase(mname); tables.erase(mname + ".propre"); propre_meta.erase(mname)
	for k in mats.keys().filter(func(x): return str(x).begins_with(mname + ":")): mats.erase(k)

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
	var u := _custom_unit_def(n); var c := str(u.get("costume", "")); return c if c in ["truck", "acar"] else (c if c else "rifle") + ("_r" if int(u.get("helmet", 0)) == 1 else "_b")

static func image(t: Texture2D) -> Image:
	if t == null: return null
	var i: Image = t.get_image().duplicate()
	if i.is_compressed(): i.decompress()
	i.clear_mipmaps(); i.convert(Image.FORMAT_RGBA8); return i

## Lit un PNG du projet sans passer par l'import compressé quand le fichier est sur disque.
static func raw_png(res_path: String) -> Image:
	var gp := ProjectSettings.globalize_path(res_path)
	if FileAccess.file_exists(gp):
		var i := Image.load_from_file(gp)
		if i != null:
			i.clear_mipmaps(); i.convert(Image.FORMAT_RGBA8); return i
	return image(load(res_path))

static func mipped(i: Image) -> ImageTexture: i.generate_mipmaps(); return ImageTexture.create_from_image(i)

## Convertit un .glb / .gltf au format du jeu : {mesh, rigid, albedo, normal, table}, vide si le fichier est illisible ou si son squelette n'est pas celui du modèle `like`. Sans squelette, le modèle reste rigide.
static func bake_glb_to_game_mesh(path: String, like: String) -> Dictionary:
	var doc := GLTFDocument.new(); var st := GLTFState.new()
	if doc.append_from_file(path, st) != OK: return {}
	var sc := doc.generate_scene(st, 30.); if sc == null: return {}
	var r := rig(like); var o := _bake(sc, str(r[0]) if r else "", st); sc.free(); return o

static func _bake(sc: Node, rname: String, st: GLTFState = null) -> Dictionary:
	var found: MeshInstance3D = null
	for m: MeshInstance3D in sc.find_children("*", "MeshInstance3D", true, false):
		if found == null or (m.skin != null and found.skin == null) or ((m.skin == null) == (found.skin == null) and m.mesh.get_faces().size() > found.mesh.get_faces().size()): found = m
	if found == null: return {}
	var map := []
	if rname != "":
		bones(rname); var inf: Dictionary = info[rname]
		if inf.has("rig"):
			var names: Array = inf.rig.names; var skel := found.get_node_or_null(found.skeleton) as Skeleton3D
			for i in (found.skin.get_bind_count() if found.skin else 0):  # Blender réordonne les os : seul le nom compte, et la pose de repos doit être celle du jeu
				var bn := str(found.skin.get_bind_name(i)); if bn == "" and skel: bn = skel.get_bone_name(found.skin.get_bind_bone(i))
				var b := names.find(bn); if b < 0 or found.skin.get_bind_pose(i).affine_inverse().origin.distance_to(rest(inf, b).origin) > .02: return {}
				map.append(b)
	var tool := SurfaceTool.new(); tool.create_from(found.mesh, 0); tool.index(); tool.generate_tangents(); var src := tool.commit_to_arrays(); var nv: int = src[Mesh.ARRAY_VERTEX].size(); var a := []; a.resize(Mesh.ARRAY_MAX)
	for k in [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL, Mesh.ARRAY_TEX_UV, Mesh.ARRAY_INDEX]: a[k] = src[k]
	var c0 := PackedByteArray(); c0.resize(nv * 4); var c1 := c0.duplicate(); var bi := PackedInt32Array(src[Mesh.ARRAY_BONES] if map else []); var bw := PackedFloat32Array(src[Mesh.ARRAY_WEIGHTS] if map else []); var per := bi.size() / nv if nv > 0 else 0
	for i in (nv if map else 0):  # le nuanceur mélange deux os : les deux plus lourds, ramenés à une somme de 1
		var p := -1; var q := -1
		for k in range(i * per, (i + 1) * per):
			if p < 0 or bw[k] > bw[p]: q = p; p = k
			elif q < 0 or bw[k] > bw[q]: q = k
		c0[i * 4] = map[bi[p]]; c0[i * 4 + 1] = map[bi[q]]; c0[i * 4 + 2] = roundi(255. * bw[p] / maxf(bw[p] + bw[q], .001)); c0[i * 4 + 3] = 255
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
	if st != null and map:
		var tres := read_gltf_table(st, rname)
		if not tres.get("ok", false):
			push_warning("Animations .glb refusées, repli sur %s : %s" % [rname, "; ".join(PackedStringArray(tres.get("refusals", [])))])
		elif tres.get("has_propre", false):
			o.table = tres.texture; o.propre_json = tres.propre_json; o.propre_dict = tres.propre_dict
	return o

## Couleur et masque d'équipe ; une image opaque n'a pas de masque et garde ses couleurs telles quelles.
static func masked(i: Image) -> Image:
	i.convert(Image.FORMAT_RGBA8); if i.detect_alpha() != Image.ALPHA_NONE: return i
	var d := i.get_data()
	for k in range(3, d.size(), 4): d[k] = 0
	return Image.create_from_data(i.get_width(), i.get_height(), false, Image.FORMAT_RGBA8, d)

static func rest(inf: Dictionary, b: int) -> Transform3D: var r: Array = inf.rig.rest[b]; return Transform3D(Vector3(r[0], r[4], r[8]), Vector3(r[1], r[5], r[9]), Vector3(r[2], r[6], r[10]), Vector3(r[3], r[7], r[11]))
static func local(g: Array, par: Array, b: int) -> Transform3D: return g[b] if par[b] < 0 else g[int(par[b])].affine_inverse() * g[b]

## Matrice 3x4 d'un os à l'image `frame` dans une texture de table d'animation.
static func bone_xform(bones_img: Image, b: int, frame: int) -> Transform3D:
	var a: Color = bones_img.get_pixel(b * 3, frame)
	var c: Color = bones_img.get_pixel(b * 3 + 1, frame)
	var d: Color = bones_img.get_pixel(b * 3 + 2, frame)
	var basis := Basis(Vector3(a.r, c.r, d.r), Vector3(a.g, c.g, d.g), Vector3(a.b, c.b, d.b))
	return Transform3D(basis, Vector3(a.a, c.a, d.a))

## Convertit un ArrayMesh du format .msh (CUSTOM0 = os0, os1, poids) vers un maillage skippé glTF standard.
static func skinned_mesh_from_msh(src_mesh: ArrayMesh) -> ArrayMesh:
	var src: Array = src_mesh.surface_get_arrays(0)
	var verts: PackedVector3Array = src[Mesh.ARRAY_VERTEX]; var nv := verts.size()
	var c0: PackedByteArray = src[Mesh.ARRAY_CUSTOM0]
	var arr := []; arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts; arr[Mesh.ARRAY_NORMAL] = src[Mesh.ARRAY_NORMAL]
	arr[Mesh.ARRAY_TEX_UV] = src[Mesh.ARRAY_TEX_UV]; arr[Mesh.ARRAY_INDEX] = src[Mesh.ARRAY_INDEX]
	if c0.size() == nv * 4:
		var bi := PackedInt32Array(); bi.resize(nv * 4); var bw := PackedFloat32Array(); bw.resize(nv * 4)
		for i in nv:
			var w0 := float(c0[i * 4 + 2]) / 255.0
			bi[i * 4] = int(c0[i * 4]); bi[i * 4 + 1] = int(c0[i * 4 + 1]); bi[i * 4 + 2] = 0; bi[i * 4 + 3] = 0
			bw[i * 4] = w0; bw[i * 4 + 1] = 1.0 - w0; bw[i * 4 + 2] = 0.0; bw[i * 4 + 3] = 0.0
		arr[Mesh.ARRAY_BONES] = bi; arr[Mesh.ARRAY_WEIGHTS] = bw
	var out := ArrayMesh.new(); out.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr); return out

## Couleur avec le masque d'équipe en alpha (lue sans perte sur disque), normales tangentes et rugosité glTF.
static func export_textures(mat: StandardMaterial3D, arr: Array, mname: String, custom_albedo: Image = null, surface: Image = null) -> void:
	var alb := custom_albedo if custom_albedo != null else raw_png(DIR + mname + "_a.png")
	var nrm := surface if surface != null else raw_png(DIR + mname + "_n.png")
	var side := nrm.get_width()
	if nrm.get_height() != side:
		nrm = nrm.duplicate()
		nrm.resize(side,side)
	mat.albedo_texture = ImageTexture.create_from_image(alb)
	var maps: Array = ClassDB.class_call_static("Core", "convert_normals", arr[Mesh.ARRAY_NORMAL], arr[Mesh.ARRAY_TANGENT], arr[Mesh.ARRAY_TEX_UV], arr[Mesh.ARRAY_INDEX], nrm.get_data(), PackedByteArray(), side)
	var tex_fn := func(i: int) -> ImageTexture: return ImageTexture.create_from_image(Image.create_from_data(side, side, false, Image.FORMAT_RGBA8, maps[i]))
	mat.normal_enabled = true; mat.normal_texture = tex_fn.call(0); mat.roughness = 1.; mat.roughness_texture = tex_fn.call(1); mat.roughness_texture_channel = BaseMaterial3D.TEXTURE_CHANNEL_GREEN

## Construit une scène 3D exportable en .glb pour `mname`. Si `clip_pairs` est vide, exporte tous les clips de la table.
static func build_export_scene(mname: String, clip_pairs: Array = [], custom_albedo: Image = null, extras: Dictionary = {}, include_anims := true, surface: Image = null) -> Node3D:
	var root_3d := Node3D.new(); root_3d.name = mname
	if not extras.is_empty(): root_3d.set_meta("extras", extras)
	var mat := StandardMaterial3D.new()
	var mi := MeshInstance3D.new(); mi.name = "UnitMesh"; mi.material_override = mat
	var st := SurfaceTool.new(); st.create_from(skinned_mesh_from_msh(mesh(mname)[0][0]), 0); st.generate_tangents(); mi.mesh = st.commit()
	export_textures(mat, mi.mesh.surface_get_arrays(0), mname, custom_albedo, surface)
	var r := rig(mname)
	if r.is_empty():
		root_3d.add_child(mi); mi.owner = root_3d; return root_3d
	var rig_name: String = str(r[0]); var table := bones_for(mname, rig_name).get_image(); var inf: Dictionary = info[rig_name]
	if not inf.has("rig"):
		root_3d.add_child(mi); mi.owner = root_3d; return root_3d
	var nb := int(inf.bones); var par: Array = inf.rig.parents
	var skel := Skeleton3D.new(); skel.name = "Armature"; root_3d.add_child(skel); skel.owner = root_3d
	var skin := Skin.new(); var rests: Array[Transform3D] = []
	for b in nb:
		rests.append(rest(inf, b)); skel.add_bone(inf.rig.names[b]); skin.add_bind(b, rests[b].affine_inverse())
	for b in nb: skel.set_bone_parent(b, int(par[b])); skel.set_bone_rest(b, local(rests, par, b)); skel.set_bone_pose(b, local(rests, par, b))
	skel.add_child(mi); mi.owner = root_3d; mi.skin = skin; mi.skeleton = NodePath("..")
	if not include_anims: return root_3d
	var ap := AnimationPlayer.new(); ap.name = "AnimationPlayer"; root_3d.add_child(ap); ap.owner = root_3d; var lib := AnimationLibrary.new()
	var tinf: Dictionary = table_info(mname)
	var tclips: Dictionary = tinf.get("clips", inf.clips)
	var pairs := clip_pairs
	if pairs.is_empty():
		var ks: Array = tclips.keys(); ks.sort()
		for k in ks: pairs.append([str(k), str(k)])
	for pair in pairs:
		var act_name: String = str(pair[0]); var cname: String = str(pair[1])
		if not tclips.has(cname): continue
		var cl: Array = tclips[cname]; var f0 := int(cl[0]); var n := int(cl[1]); var fps := rate_in(tinf, cname); var cyc := int(cl[2]) == n
		var anim := Animation.new(); anim.step = 1.0 / fps; anim.length = maxf(1, n if cyc else n - 1) / fps; anim.loop_mode = Animation.LOOP_LINEAR if cyc else Animation.LOOP_NONE
		var poses := range(n + int(cyc)).map(func(k): return range(nb).map(func(b): return bone_xform(table, b, f0 + k % n) * rests[b]))
		for b in nb:
			var path := NodePath("Armature:" + str(inf.rig.names[b])); var tr := [anim.add_track(Animation.TYPE_POSITION_3D), anim.add_track(Animation.TYPE_ROTATION_3D)]
			var sized := poses.any(func(g): return absf(g[b].basis.x.length() - 1.) > .005)
			if sized: tr.append(anim.add_track(Animation.TYPE_SCALE_3D))
			for t in tr: anim.track_set_path(t, path)
			for k in poses.size():
				var x: Transform3D = local(poses[k], par, b); var at := k / fps
				anim.position_track_insert_key(tr[0], at, x.origin)
				anim.rotation_track_insert_key(tr[1], at, x.basis.orthonormalized().get_rotation_quaternion())
				if sized: anim.scale_track_insert_key(tr[2], at, x.basis.get_scale())
		lib.add_animation(act_name, anim)
	ap.add_animation_library("", lib)
	return root_3d

## Décode un accesseur glTF FLOAT (SCALAR, VEC3 ou VEC4) depuis GLTFState.
static func _gltf_floats(gl: Dictionary, bufs: Array, acc_idx: int) -> PackedFloat32Array:
	var acc: Dictionary = gl.accessors[acc_idx]; var bv: Dictionary = gl.bufferViews[int(acc.bufferView)]
	var raw: PackedByteArray = bufs[int(bv.get("buffer", 0))]
	var off := int(bv.get("byteOffset", 0)) + int(acc.get("byteOffset", 0))
	var comp := 1 if acc.type == "SCALAR" else (3 if acc.type == "VEC3" else 4)
	var cnt := int(acc.count); var stride := int(bv.get("byteStride", comp * 4))
	if stride == comp * 4:
		return raw.slice(off, off + cnt * comp * 4).to_float32_array()
	var out := PackedFloat32Array(); out.resize(cnt * comp)
	for i in cnt:
		var s := raw.slice(off + i * stride, off + i * stride + comp * 4).to_float32_array()
		for j in comp: out[i * comp + j] = s[j]
	return out

const STATE_MODE := {
	"idle": "cycle", "idle_short": "cycle", "idle_lead": "cycle", "sidle": "cycle", "cower": "cycle",
	"dig": "cycle", "mend": "cycle", "mine": "cycle", "plant": "cycle", "build": "cycle",
	"gunner": "cycle", "spotter": "cycle", "setup": "cycle", "mg_gunner": "cycle", "mortar_gunner": "cycle",
	"cidle_s": "cycle", "cidle_r": "cycle", "graze": "cycle",
	"run": "gait", "run_fight": "gait", "walk": "gait", "srun": "gait", "flee": "gait", "haul": "gait",
	"crawl": "gait", "walk_hurt": "gait", "cgallop_s": "gait", "cgallop_r": "gait",
	"cgstrike": "gait", "cgaim": "gait", "cwalk": "gait", "cflee": "gait",
	"aim": "aim", "aimb": "aim", "kneel": "aim", "kneelb": "aim", "prone": "aim", "proneb": "aim",
	"fire_hurt": "aim", "window": "aim", "loader": "aim", "mg_loader": "aim", "mortar_loader": "aim", "caim": "aim",
	"reload": "reload", "reload_kneel": "reload", "reload_prone": "reload",
	"prone_in": "once", "prone_out": "once", "throw": "once", "sstrike": "once", "cast": "once",
	"hit_bullet": "once", "hit_blade": "once", "hit_blast": "once",
	"deathb": "once", "deathf": "once", "death_blast": "once", "death_burn": "once",
	"death_prone": "once", "death_run": "once", "cstrike": "once", "cdeath": "once", "cdeath_run": "once",
}
const GAIT_DEFAULT_M := {
	"crawl": 0.8, "walk_hurt": 1.1, "cwalk": 1.9, "walk": 1.35, "flee": 2.05,
	"run": 1.95, "run_fight": 1.95, "srun": 1.95, "haul": 1.95,
	"cgallop_s": 5.2, "cgallop_r": 5.2, "cgstrike": 5.2, "cgaim": 5.2, "cflee": 5.2,
}
const PARENT_STATE := {"aimb": "aim", "kneelb": "kneel", "proneb": "prone", "idle_short": "idle", "idle_lead": "idle", "run_fight": "run"}

static func _sample_v3(ts: PackedFloat32Array, vs: PackedFloat32Array, at: float, step := false) -> Vector3:
	var m := ts.size(); if m == 0: return Vector3.ZERO
	if m == 1 or at <= ts[0]: return Vector3(vs[0], vs[1], vs[2])
	if at >= ts[m - 1]: var j := (m - 1) * 3; return Vector3(vs[j], vs[j + 1], vs[j + 2])
	var lo := 0; var hi := m - 1
	while hi - lo > 1:
		var mid := (lo + hi) >> 1
		if ts[mid] <= at: lo = mid
		else: hi = mid
	var a := lo * 3
	if step: return Vector3(vs[a], vs[a + 1], vs[a + 2])
	var dt := ts[hi] - ts[lo]; var u := (at - ts[lo]) / dt if dt > 1e-7 else 0.0
	var b := hi * 3
	return Vector3(vs[a], vs[a + 1], vs[a + 2]).lerp(Vector3(vs[b], vs[b + 1], vs[b + 2]), u)

static func _sample_q(ts: PackedFloat32Array, vs: PackedFloat32Array, at: float, step := false) -> Quaternion:
	var m := ts.size(); if m == 0: return Quaternion.IDENTITY
	if m == 1 or at <= ts[0]: return Quaternion(vs[0], vs[1], vs[2], vs[3]).normalized()
	if at >= ts[m - 1]: var j := (m - 1) * 4; return Quaternion(vs[j], vs[j + 1], vs[j + 2], vs[j + 3]).normalized()
	var lo := 0; var hi := m - 1
	while hi - lo > 1:
		var mid := (lo + hi) >> 1
		if ts[mid] <= at: lo = mid
		else: hi = mid
	var a := lo * 4
	if step: return Quaternion(vs[a], vs[a + 1], vs[a + 2], vs[a + 3]).normalized()
	var dt := ts[hi] - ts[lo]; var u := (at - ts[lo]) / dt if dt > 1e-7 else 0.0
	var b := hi * 4
	return Quaternion(vs[a], vs[a + 1], vs[a + 2], vs[a + 3]).normalized().slerp(Quaternion(vs[b], vs[b + 1], vs[b + 2], vs[b + 3]).normalized(), u)

static func _is_blender_dup(aname: String) -> bool:
	var dot := aname.rfind(".")
	if dot < 0 or aname.length() - dot != 4: return false
	var suf := aname.substr(dot + 1)
	return suf.is_valid_int() and suf.length() == 3

## Lit les animations d'un GLTFState (noms libres `état.variante`, durées libres, extras) et construit une table propre autonome si nécessaire.
static func read_gltf_table(st: GLTFState, rname: String) -> Dictionary:
	var base_img := bones(rname).get_image()
	var inf: Dictionary = info[rname]; var par: Array = inf.rig.parents; var names: Array = inf.rig.names; var nb := names.size()
	var rests := range(nb).map(func(b): return rest(inf, b))
	var base_data := base_img.get_data().to_float32_array()
	var order := []
	while order.size() < nb: order.append_array(range(nb).filter(func(b): return b not in order and (par[b] < 0 or int(par[b]) in order)))
	var gl: Dictionary = st.get_json(); var bufs: Array = st.get_buffers()
	var nodes: Array = gl.get("nodes", []); var anims_raw: Array = gl.get("animations", [])
	var refusals := []; var warnings := []; var unattached := []; var blender_dups := []
	var by_name := {}
	for i in anims_raw.size():
		var aname := str(anims_raw[i].get("name", "anim_%d" % i))
		if aname not in by_name: by_name[aname] = anims_raw[i]
		else: warnings.append("action en double dans le .glb : %s" % aname)
	# Table inverse : ancien nom de clip -> états qui l'utilisent aujourd'hui dans la table commune
	var legacy_to_states := {}
	for st_name: String in inf.sets:
		for cname: String in inf.sets[st_name]:
			if cname not in legacy_to_states: legacy_to_states[cname] = []
			legacy_to_states[cname].append(st_name)
	# Alias du Studio (13 noms français -> clip commun)
	var studio_to_clip := {}
	for e in UnitEditor.ANIMS:
		var clip: String = e[3] if rname == "horse" else e[2]; var act := UnitEditor._anim_name(e)
		if inf.clips.has(clip) and act not in studio_to_clip: studio_to_clip[act] = clip
	# 1. Classement de chaque action du .glb
	var state_acts := {}   # state -> Array[{act, clip_id, orig, ga, mode}]
	var seen_clip_for_state := {}
	var add_state_act := func(st_name: String, entry: Dictionary) -> void:
		if st_name not in state_acts: state_acts[st_name] = []
		var key := st_name + "|" + str(entry.clip_id)
		if key in seen_clip_for_state: return
		seen_clip_for_state[key] = true
		state_acts[st_name].append(entry)
	var matched_actions := 0
	for aname: String in by_name:
		var ga: Dictionary = by_name[aname]
		# Contrôle de l'interpolation (LINEAR et STEP admis, CUBICSPLINE refusé)
		var bad_interp := ""
		for smp in ga.get("samplers", []):
			var itp := str((smp as Dictionary).get("interpolation", "LINEAR"))
			if itp not in ["LINEAR", "STEP"]: bad_interp = itp; break
		if bad_interp != "":
			refusals.append("%s : interpolation %s non prise en charge (clés linéaires uniquement)" % [aname, bad_interp])
			continue
		var prefix := aname.get_slice(".", 0)
		var is_legacy: bool = inf.clips.has(aname)
		var is_studio: bool = aname in studio_to_clip
		if is_legacy:
			matched_actions += 1
			var targets: Array = legacy_to_states.get(aname, [])
			if targets.is_empty() and STATE_MODE.has(aname): targets = [aname]
			for st_name: String in targets:
				add_state_act.call(st_name, {"act": aname, "clip_id": aname, "orig": aname, "ga": ga, "legacy": true})
		elif is_studio:
			matched_actions += 1
			var orig: String = studio_to_clip[aname]
			if orig in by_name:
				if orig != aname: warnings.append("doublon %s / %s : %s retenu" % [orig, aname, orig])
			else:
				var targets: Array = legacy_to_states.get(orig, [])
				if targets.is_empty() and STATE_MODE.has(orig): targets = [orig]
				for st_name: String in targets:
					add_state_act.call(st_name, {"act": aname, "clip_id": orig, "orig": orig, "ga": ga, "legacy": true})
		elif STATE_MODE.has(prefix) and aname == aname.to_lower():
			matched_actions += 1
			if _is_blender_dup(aname):
				blender_dups.append(aname)
				warnings.append("doublon Blender conservé comme variante : %s" % aname)
			add_state_act.call(prefix, {"act": aname, "clip_id": aname, "orig": "", "ga": ga, "legacy": false})
		else:
			unattached.append(aname)
	if not refusals.is_empty():
		return {"ok": false, "refusals": refusals, "warnings": warnings, "unattached": unattached, "blender_dups": blender_dups, "has_propre": false, "changed": []}

	# 2. Échantillonnage de chaque action unique rencontrée
	var sampled_frames := 0
	var sampled := {}   # clip_id -> {buf, n, loop, rate, poids, changed, is_gait, mode, orig, act, cycle_break}
	var non_finite := false
	for st_name: String in state_acts:
		var mode: String = str(STATE_MODE.get(st_name, "cycle"))
		for entry in state_acts[st_name]:
			var cid: String = entry.clip_id
			if cid in sampled: continue
			var ga: Dictionary = entry.ga; var orig: String = entry.orig
			var extras: Dictionary = ga.get("extras", {}) if ga.get("extras") is Dictionary else {}
			var samplers: Array = ga.get("samplers", []); var channels: Array = ga.get("channels", [])
			var tr := {}; var length := 0.0
			for ch in channels:
				var tgt: Dictionary = ch.get("target", {})
				if not tgt.has("node"): continue
				var bname := str(nodes[int(tgt.node)].get("name", ""))
				var path := str(tgt.get("path", ""))
				var smp: Dictionary = samplers[int(ch.sampler)]
				var ts := _gltf_floats(gl, bufs, int(smp.input))
				var vs := _gltf_floats(gl, bufs, int(smp.output))
				var is_step := str(smp.get("interpolation", "LINEAR")) == "STEP"
				if ts.size() > 0: length = maxf(length, ts[ts.size() - 1])
				tr[bname + ":" + path] = [ts, vs, is_step]
			var eval_at := func(at: float) -> Array:
				var g := []; g.resize(nb)
				for b in order:
					var l := local(rests, par, b); var bn := str(names[b])
					if (bn + ":rotation") in tr: var rq: Array = tr[bn + ":rotation"]; l.basis = Basis(_sample_q(rq[0], rq[1], at, rq[2]))
					if (bn + ":scale") in tr: var sq: Array = tr[bn + ":scale"]; l.basis = l.basis.scaled_local(_sample_v3(sq[0], sq[1], at, sq[2]))
					if (bn + ":translation") in tr: var pq: Array = tr[bn + ":translation"]; l.origin = _sample_v3(pq[0], pq[1], at, pq[2])
					g[b] = l if par[b] < 0 else (g[int(par[b])] as Transform3D) * l
				return g
			var is_gait := mode == "gait"
			var poids := maxf(float(extras.get("poids", 1.0)), 0.001)
			var n := 0; var loop_n := 0; var rate_v := 0.0; var clip_buf := PackedFloat32Array(); var clip_changed := true
			# Cas d'un ancien clip : comparer d'abord à l'original pour détecter s'il est inchangé
			if orig != "" and inf.clips.has(orig):
				var oc: Array = inf.clips[orig]; var on := int(oc[1]); var ol := int(oc[2]); var orate := float(oc[3])
				var ocyc := ol == on; var ospan := on if ocyc else maxi(1, on - 1)
				var exp_len := float(ospan) / rate(rname, orig)
				var orig_resp := float(on - ol) / orate if (ol > 0 and ol < on and orate > 0.0) else -1.0
				var same_ips := not extras.has("ips") or absf(float(extras.ips) - orate) < 0.05
				var same_m := not extras.has("metres") or absf(float(extras.metres) - orate) < 1e-3
				var same_resp := not extras.has("respiration") or (orig_resp >= 0.0 and absf(float(extras.respiration) - orig_resp) < 0.05)
				var same_meta := absf(poids - 1.0) < 1e-4 and same_ips and same_m and same_resp
				if same_meta and (is_gait or exp_len <= 0.0 or length <= 0.0 or absf(length - exp_len) / exp_len <= 0.05):
					var tmp_buf := PackedFloat32Array(); tmp_buf.resize(on * nb * 12); var diff := false
					for k in on:
						var at := length * k / float(ospan)
						var g: Array = eval_at.call(at)
						for b in nb:
							var gb: Transform3D = g[b]; var m: Transform3D = gb * (rests[b] as Transform3D).affine_inverse()
							if not m.is_finite(): non_finite = true
							var ci := (k * nb + b) * 12
							for r in 3:
								tmp_buf[ci + r * 4] = m.basis.x[r]; tmp_buf[ci + r * 4 + 1] = m.basis.y[r]
								tmp_buf[ci + r * 4 + 2] = m.basis.z[r]; tmp_buf[ci + r * 4 + 3] = m.origin[r]
							if not diff:
								var old_g: Transform3D = bone_xform(base_img, b, int(oc[0]) + k) * (rests[b] as Transform3D)
								var dp := gb.origin.distance_to(old_g.origin)
								var dq := rad_to_deg(gb.basis.orthonormalized().get_rotation_quaternion().angle_to(old_g.basis.orthonormalized().get_rotation_quaternion()))
								var ds := (gb.basis.get_scale() - old_g.basis.get_scale()).length()
								if dp > 0.001 or dq > 0.2 or ds > 0.005: diff = true
					if not diff:
						clip_changed = false; n = on; loop_n = ol; rate_v = orate
						var off0 := int(oc[0]) * nb * 12; clip_buf = base_data.slice(off0, off0 + on * nb * 12)
					else:
						clip_changed = true; n = on; loop_n = ol; rate_v = orate; clip_buf = tmp_buf
			if clip_buf.is_empty():
				var ips := clampf(float(extras.get("ips", 20.0)), 5.0, 30.0)
				if is_gait:
					n = 14 if rname == "horse" else 20; loop_n = n
					var def_m: float = float(inf.clips[orig][3]) if (orig != "" and inf.clips.has(orig) and orig in inf.gait) else float(GAIT_DEFAULT_M.get(st_name, 1.95))
					rate_v = maxf(float(extras.get("metres", def_m)), 0.05)
				elif mode == "cycle":
					n = maxi(2, roundi(maxf(length, 0.1) * ips)); loop_n = n
					rate_v = float(n) / maxf(length, 0.05)
				elif mode == "aim":
					var resp := float(extras.get("respiration", -1.0))
					if resp >= 0.0 and resp < length - 0.01:
						var once_n := maxi(1, roundi(resp * ips)); loop_n = 8; n = once_n + loop_n; rate_v = ips
					else:
						n = maxi(2, roundi(maxf(length, 0.05) * ips) + 1); loop_n = 0; rate_v = float(n - 1) / maxf(length, 0.05)
				else: # once ou reload
					n = maxi(2, roundi(maxf(length, 0.05) * ips) + 1); loop_n = 0; rate_v = float(n - 1) / maxf(length, 0.05)
				if n < 1 or loop_n < 0 or loop_n > n or rate_v <= 0.0:
					refusals.append("%s : découpage invalide (n=%d, boucle=%d, cadence=%.3f)" % [entry.act, n, loop_n, rate_v])
					continue
				# Éviter d'allouer les pistes hors budget avant le contrôle de la table finale.
				sampled_frames += n
				if sampled_frames > 16384:
					refusals.append("trop d'images à échantillonner (> 16384)")
					break
				clip_buf.resize(n * nb * 12)
				var cyc := loop_n == n
				var resp_t := float(extras.get("respiration", -1.0))
				for k in n:
					var at := 0.0
					if mode == "aim" and loop_n == 8 and resp_t >= 0.0 and resp_t < length - 0.01:
						var once_n := n - loop_n
						if k < once_n: at = resp_t * float(k) / float(maxi(1, once_n))
						else: at = resp_t + (length - resp_t) * float(k - once_n) / float(loop_n)
					else:
						var span := n if cyc else maxi(1, n - 1)
						at = length * float(k) / float(span)
					var g: Array = eval_at.call(at)
					for b in nb:
						var gb: Transform3D = g[b]; var m: Transform3D = gb * (rests[b] as Transform3D).affine_inverse()
						if not m.is_finite(): non_finite = true
						var ci := (k * nb + b) * 12
						for r in 3:
							clip_buf[ci + r * 4] = m.basis.x[r]; clip_buf[ci + r * 4 + 1] = m.basis.y[r]
							clip_buf[ci + r * 4 + 2] = m.basis.z[r]; clip_buf[ci + r * 4 + 3] = m.origin[r]
			var cyc_break := ""
			if loop_n == n and length > 0.0 and clip_changed:
				var g0: Array = eval_at.call(0.0); var g1: Array = eval_at.call(length)
				var mdp := 0.0; var mdq := 0.0
				for b in nb:
					var t0: Transform3D = g0[b]; var t1: Transform3D = g1[b]
					mdp = maxf(mdp, t0.origin.distance_to(t1.origin))
					mdq = maxf(mdq, rad_to_deg(t0.basis.orthonormalized().get_rotation_quaternion().angle_to(t1.basis.orthonormalized().get_rotation_quaternion())))
				if mdp > 0.005 or mdq > 2.0:
					cyc_break = "%s : cycle non bouclé (écart %.1f mm, %.1f°)" % [cid, mdp * 1000.0, mdq]
					warnings.append(cyc_break)
			sampled[cid] = {"duration": length, "respiration": float(extras.get("respiration", -1.0)), "buf": clip_buf, "n": n, "loop": loop_n, "rate": rate_v, "poids": poids, "changed": clip_changed, "is_gait": is_gait, "mode": mode, "orig": orig, "act": entry.act}
	if non_finite: refusals.append("valeurs non finies dans les pistes d'animation")
	if not refusals.is_empty():
		return {"ok": false, "refusals": refusals, "warnings": warnings, "unattached": unattached, "blender_dups": blender_dups, "has_propre": false, "changed": [], "non_finite": non_finite}

	# 3. Résolution des états (règles 1, 2, 3 du contrat)
	var provided := {}   # state -> Array[clip_id]
	var inherited := {}  # state -> parent_state
	for st_name: String in state_acts:
		var entries: Array = state_acts[st_name]
		var any_changed := false; var all_legacy := true
		for e in entries:
			if sampled[e.clip_id].changed: any_changed = true
			if not e.legacy: all_legacy = false
		if not any_changed: continue  # toutes identiques aux clips communs -> état non fourni
		var cids := entries.map(func(e): return str(e.clip_id))
		if cids.size() > 255:
			refusals.append("%s : trop de variantes (%d > 255)" % [st_name, cids.size()])
			continue
		if all_legacy and inf.sets.has(st_name):
			# Conserve l'ordre exact d'origine du jeu pour les anciens noms
			var ordered := []
			for oc: String in inf.sets[st_name]:
				if oc in cids: ordered.append(oc)
			for x in cids:
				if x not in ordered: ordered.append(x)
			cids = ordered
		else:
			cids.sort_custom(func(a: String, b: String) -> bool:
				var pa := 0 if (a == st_name or a == st_name + ".base") else 1
				var pb := 0 if (b == st_name or b == st_name + ".base") else 1
				return pa < pb if pa != pb else a < b)
		provided[st_name] = cids
	if not refusals.is_empty():
		return {"ok": false, "refusals": refusals, "warnings": warnings, "unattached": unattached, "blender_dups": blender_dups, "has_propre": false, "changed": []}

	if provided.is_empty():
		var com_tex := bones(rname)
		return {"ok": true, "refusals": [], "warnings": warnings, "unattached": unattached, "blender_dups": blender_dups, "has_propre": false, "changed": [], "provided": {}, "inherited": {}, "matched": matched_actions, "expected": inf.clips.size(), "frames": int(inf.frames), "mib": float(int(inf.frames) * nb * 48) / 1048576.0, "texture": com_tex, "data": base_data, "propre_json": "", "non_finite": false}

	# Résolution complète de `sets` (états fournis, puis hérités du parent, puis communs pour les 35 anciens)
	var final_sets := {}
	for st_name: String in STATE_MODE:
		if st_name in provided:
			final_sets[st_name] = provided[st_name]
		elif st_name in PARENT_STATE and PARENT_STATE[st_name] in provided:
			var par_st: String = PARENT_STATE[st_name]
			final_sets[st_name] = provided[par_st]
			inherited[st_name] = par_st
		elif inf.sets.has(st_name):
			final_sets[st_name] = inf.sets[st_name].duplicate()

	# 4. Empaquetage autonome (chaque clip référencé une seule fois)
	var durations := {}; var breaths := {}
	var packed_clips := {}; var packed_gait := []; var packed_poids := {}; var chunks := []; var total_frames := 0; var changed_clips := []
	var clip_order := []
	var seen_c := {}
	for st_name: String in final_sets:
		for cid: String in final_sets[st_name]:
			if cid not in seen_c: seen_c[cid] = true; clip_order.append(cid)
	for cid: String in clip_order:
		var n := 0; var loop_n := 0; var rate_v := 0.0; var buf := PackedFloat32Array(); var is_g := false; var pw := 1.0
		if cid in sampled and sampled[cid].changed:
			var s: Dictionary = sampled[cid]
			n = s.n; loop_n = s.loop; rate_v = s.rate; buf = s.buf; is_g = s.is_gait; pw = s.poids
			if s.duration > 0.0:
				durations[cid] = s.duration
				if loop_n > 0 and loop_n < n and s.respiration > 0.0 and s.respiration < s.duration:
					breaths[cid] = s.respiration
			changed_clips.append(cid)
		elif inf.clips.has(cid):
			var oc: Array = inf.clips[cid]; var f0 := int(oc[0])
			n = int(oc[1]); loop_n = int(oc[2]); rate_v = float(oc[3]); is_g = cid in inf.gait
			buf = base_data.slice(f0 * nb * 12, (f0 + n) * nb * 12)
		elif cid in sampled:
			var s: Dictionary = sampled[cid]
			n = s.n; loop_n = s.loop; rate_v = s.rate; buf = s.buf; is_g = s.is_gait; pw = s.poids
		else:
			continue
		packed_clips[cid] = [total_frames, n, loop_n, rate_v]
		if is_g: packed_gait.append(cid)
		if absf(pw - 1.0) > 1e-4: packed_poids[cid] = pw
		chunks.append(buf)
		total_frames += n

	if total_frames > 16384:
		refusals.append("trop d'images dans la table propre (%d > 16384)" % total_frames)
		return {"ok": false, "refusals": refusals, "warnings": warnings, "unattached": unattached, "blender_dups": blender_dups, "has_propre": false, "changed": changed_clips}
	var mib := float(total_frames * nb * 48) / 1048576.0
	if total_frames > 4000:
		warnings.append("table volumineuse : %d images (%.2f Mio)" % [total_frames, mib])

	var out_data := PackedFloat32Array(); out_data.resize(total_frames * nb * 12); var cur_off := 0
	for ch: PackedFloat32Array in chunks:
		for j in ch.size(): out_data[cur_off + j] = ch[j]
		cur_off += ch.size()
	var tex := ImageTexture.create_from_image(Image.create_from_data(nb * 3, total_frames, false, Image.FORMAT_RGBAF, out_data.to_byte_array()))
	var propre_dict := {"table": rname, "rig": rig_stamp(rname), "bones": nb, "frames": total_frames, "clips": packed_clips, "sets": final_sets, "gait": packed_gait, "poids": packed_poids, "durees": durations, "respirations": breaths}
	var propre_json := JSON.stringify(propre_dict)
	return {"ok": true, "refusals": [], "warnings": warnings, "unattached": unattached, "blender_dups": blender_dups, "has_propre": true, "changed": changed_clips, "provided": provided, "inherited": inherited, "matched": matched_actions, "expected": inf.clips.size(), "frames": total_frames, "mib": mib, "texture": tex, "data": out_data, "propre_dict": propre_dict, "propre_json": propre_json, "sampled": sampled, "non_finite": false}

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
		custom_meta[n] = got
		if "table" in got: tables[n] = got.table
		if "propre_json" in got: propre_meta[n] = {"raw": got.propre_json, "info": got.propre_dict}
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

## Empreinte SHA-256 du squelette `rig` d'une table dans anims.json.
static func rig_stamp(t: String) -> String:
	if info.is_empty(): info = JSON.parse_string(FileAccess.get_file_as_string(DIR + "anims.json"))
	var inf: Dictionary = info[t]
	if "rig" not in inf: return ("%d" % int(inf.bones)).sha256_text()
	var r: Dictionary = inf.rig; var parts := []
	for i in r.names.size():
		var p: Array = r.rest[i]
		parts.append("%s:%d:%.4f,%.4f,%.4f" % [str(r.names[i]), int(r.parents[i]), float(p[0]), float(p[1]), float(p[2])])
	return "|".join(parts).sha256_text()

static func bones(t: String) -> ImageTexture:
	if t not in tables:
		if info.is_empty(): info = JSON.parse_string(FileAccess.get_file_as_string(DIR + "anims.json"))
		tables[t] = ImageTexture.create_from_image(Image.create_from_data(int(info[t].bones) * 3, int(info[t].frames), false, Image.FORMAT_RGBAF, FileAccess.get_file_as_bytes(DIR + t + ".bones")))
	return tables[t]

## Les plages et références doivent toutes tomber dans la texture du modèle.
static func valid_table(desc: Variant, rname: String) -> bool:
	if desc is not Dictionary or desc.get("table") != rname or desc.get("rig") != rig_stamp(rname): return false
	var nb: int = info[rname].bones; var nf: Variant = desc.get("frames")
	if desc.get("bones") != nb or (nf is not int and nf is not float) or nf != floorf(nf) or nf < 1 or nf > 16384: return false
	var clips: Variant = desc.get("clips"); var sets: Variant = desc.get("sets"); var weights: Variant = desc.get("poids", {})
	if clips is not Dictionary or clips.is_empty() or sets is not Dictionary or weights is not Dictionary: return false
	for c in clips.values():
		if c is not Array or c.size() != 4: return false
		for v in c:
			if (v is not float and v is not int) or not is_finite(v): return false
		if c[0] != floorf(c[0]) or c[1] != floorf(c[1]) or c[2] != floorf(c[2]) or c[0] < 0 or c[1] < 1 or c[0] + c[1] > nf or c[2] < 0 or c[2] > c[1] or c[3] <= 0 or c[3] > 1e6: return false
	for l in sets.values():
		if l is not Array or l.is_empty() or l.size() > 255: return false
		for name in l:
			if name is not String or name not in clips: return false
	for name in weights:
		var w: Variant = weights[name]
		if name not in clips or (w is not float and w is not int) or not is_finite(w) or w <= 0 or w > 1e30: return false
	return true

## Description d'une table propre (`<mname>.propre.json`) si présente et à l'empreinte `rig` valide.
static func propre_info(mname: String, rname: String) -> Dictionary:
	if mname in propre_meta: return propre_meta[mname]
	var bp := DIR + mname + ".propre.bones"; var jp := DIR + mname + ".propre.json"
	if not FileAccess.file_exists(bp): propre_meta[mname] = {}; return {}
	if not FileAccess.file_exists(jp):
		push_warning("%s : table propre sans .json (à réintégrer), repli sur %s" % [mname, rname])
		propre_meta[mname] = {}; return {}
	bones(rname); var raw := FileAccess.get_file_as_string(jp); var d: Variant = JSON.parse_string(raw)
	if valid_table(d, rname):
		var blen := FileAccess.get_file_as_bytes(bp).size()
		if blen == int(d.bones) * int(d.frames) * 48:
			propre_meta[mname] = {"raw": raw, "info": d}; return propre_meta[mname]
	push_warning("%s : empreinte rig périmée ou invalide, repli sur %s" % [mname, rname])
	propre_meta[mname] = {}; return {}

## Table propre du modèle (`<mname>.propre.bones`) si présente et à l'empreinte `rig` valide, sinon table commune `rname`.
static func bones_for(mname: String, rname: String) -> ImageTexture:
	var key := mname + ".propre"
	if key in tables: return tables[key]
	var pm := propre_info(mname, rname)
	if not pm.is_empty():
		var raw := FileAccess.get_file_as_bytes(DIR + mname + ".propre.bones")
		tables[key] = ImageTexture.create_from_image(Image.create_from_data(int(pm.info.bones) * 3, int(pm.info.frames), false, Image.FORMAT_RGBAF, raw))
		return tables[key]
	return bones(rname)

## Description active d'animation pour un modèle (table propre du .glb ou du dépôt, sinon commune).
static func table_info(mname: String) -> Dictionary:
	if mname in info: return info[mname]
	if mname in propre_meta and not propre_meta[mname].is_empty(): return propre_meta[mname].info
	var r := rig(mname); if r.is_empty(): return {}
	var rname := str(r[0]); bones(rname)
	var pm := propre_info(base(mname), rname)
	return pm.info if not pm.is_empty() else info.get(rname, {})

const GAIT_SPEED := {"crawl": 0.9, "walk": 1.5, "walk_hurt": 1.3, "cwalk": 1.6, "flee": 3.3, "run": 2.9, "run_fight": 2.9, "srun": 2.9, "haul": 2.0, "cgallop_s": 7.8, "cgallop_r": 7.8, "cgstrike": 7.8, "cgaim": 7.8, "cflee": 8.4}

## Images par seconde d'un clip dans une description d'animation ; la vitesse de présentation d'une allure dépend de l'état.
static func rate_in(inf: Dictionary, clip: String, state := "") -> float:
	if inf.is_empty() or not inf.get("clips", {}).has(clip): return 20.0
	var c: Array = inf.clips[clip]; var m := float(c[3])
	if clip not in inf.get("gait", []): return m
	var st := state if state != "" else clip.get_slice(".", 0)
	var spd := float(GAIT_SPEED.get(st, 1.5 if m < 1.5 else (2.9 if m < 3.0 else 7.8)))
	return float(c[1]) * spd / maxf(m, 0.05)

## Images par seconde d'un clip pour un modèle ; la vitesse de présentation d'une allure dépend de l'état.
static func rate(mname: String, clip: String, state := "") -> float:
	return rate_in(table_info(mname), clip, state)

static func material(n: String, lod: int) -> Material:
	var leaf := n.ends_with("_f"); var key := "%s:%d" % [n, 0 if leaf else lod]
	if key in mats: return mats[key]
	if n.begins_with("custom_"):
		mesh(n); var got: Dictionary = custom_meta[n]; var own := _find_unit_file(str(_custom_unit_def(n).get("custom_texture", ""))); var pic := Image.load_from_file(own) if own else null
		var surface := _find_unit_file(str(_custom_unit_def(n).get("custom_surface", "")))
		var normal := Image.load_from_file(surface) if surface else null
		var r := rig(n)
		var params := {"tex_a": mipped(pic) if pic else got.get("albedo", load(DIR + base(n) + "_a.png")),
			"tex_n": mipped(normal) if normal else got.get("normal", load(DIR + base(n) + "_n.png"))}
		if r and not got.get("rigid", false):
			params.merge({"bones": tables[n] if n in tables else bones_for(base(n), r[0]), "nb": 1, "pivot": r[1], "spin_bone": r[2]})
		mats[key] = mats.get(n + ":0", smat("model", params))
		return mats[key]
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
		if r: m.set_shader_parameter("bones", bones_for(n, r[0])); m.set_shader_parameter("nb", 1); m.set_shader_parameter("pivot", r[1]); m.set_shader_parameter("spin_bone", r[2])
	mats[key] = m; return m

static func names() -> Array:
	var l := []
	for f in ResourceLoader.list_directory(DIR):
		if f.ends_with("_a.png"): l.append(f.trim_suffix("_a.png"))
	for i in [0, 1, 2, 3, 5, 6, 7, 8, 9]: l.append("tree%d_f" % i)
	for u in Rules.units:
		if u.get("custom", false) and str(u.get("custom_mesh", "")) + str(u.get("custom_texture", "")) + str(u.get("custom_surface", "")) != "": l.append("custom_" + str(u.id))
	return l

## Crée tous les MultiMesh sous `root`.
static func batches(core: Object, root: Node, detail: float) -> void:
	bones("foot"); core.drop_batches(); core.set_tables(FileAccess.get_file_as_string(DIR + "anims.json"))  # texte brut : JSON.stringify changerait les entiers en flottants
	for n: String in names():
		if n.begins_with("grass"): continue
		var ms: Array = mesh(n)[0]; var r := rig(n); var unit := not r.is_empty() or base(n).begins_with("mortar") or base(n).begins_with("hmg"); var d := []
		if n.begins_with("tree"): d = [85., 190., World3.END]
		elif n in ["mine", "grenade", "bomb"]: d = [140., 140.]
		elif unit: d = [30., 90., 200., World3.END] if ms.size() > 3 else [90., 200., World3.END] if r.is_empty() or r[0] in ["foot", "horse"] else [130., 260., World3.END]
		elif n.begins_with("sign"): d = [260.]
		else:
			d = [95., 240., World3.END] if ms.size() > 2 else [95., 170., World3.END]
			if ms.size() == 2: ms = ms + [far(ms[1])]
		_add(core, root, n, ms, d.map(func(v): return v * detail if v < 500. else v), func(l): return material(n, mini(l, mesh(n)[0].size() - 1)), ms[0].get_aabb().size.length())
		if r:
			var own_pm: Dictionary = propre_meta.get(n, {})
			var pm := own_pm if not own_pm.is_empty() else propre_info(base(n), r[0])
			core.set_model_table(n, pm.raw if not pm.is_empty() else r[0])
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
