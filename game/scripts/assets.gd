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
static var descriptions := {} # modèle -> JSON brut de sa table propre
static var info := {}
static var custom_meta := {} # custom_<id> -> textures tirées du .glb

static func drop_custom_cache(cname: String) -> void:
	meshes.erase(cname); custom_meta.erase(cname); tables.erase(cname); descriptions.erase(cname)
	for k in mats.keys().filter(func(x): return str(x).begins_with(cname + ":")): mats.erase(k)

## Vide le cache mémoire d'un modèle du jeu (utilisé par les outils sans interface).
static func drop_model_cache(mname: String) -> void:
	meshes.erase(mname); tables.erase(mname + ".propre"); descriptions.erase(mname)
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
	var u := _custom_unit_def(n); var c := str(u.get("costume", "")); return (c if c else "rifle") + ("_r" if int(u.get("helmet", 0)) == 1 else "_b")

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
		if tres.texture != null: o.table = tres.texture; o.description = tres.desc
	else:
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
static func export_textures(mat: StandardMaterial3D, arr: Array, mname: String, custom_albedo: Image = null) -> void:
	var alb := custom_albedo if custom_albedo != null else raw_png(DIR + mname + "_a.png")
	var nrm := raw_png(DIR + mname + "_n.png"); var side := nrm.get_width()
	mat.albedo_texture = ImageTexture.create_from_image(alb)
	var maps: Array = ClassDB.class_call_static("Core", "convert_normals", arr[Mesh.ARRAY_NORMAL], arr[Mesh.ARRAY_TANGENT], arr[Mesh.ARRAY_TEX_UV], arr[Mesh.ARRAY_INDEX], nrm.get_data(), PackedByteArray(), side)
	var tex_fn := func(i: int) -> ImageTexture: return ImageTexture.create_from_image(Image.create_from_data(side, side, false, Image.FORMAT_RGBA8, maps[i]))
	mat.normal_enabled = true; mat.normal_texture = tex_fn.call(0); mat.roughness = 1.; mat.roughness_texture = tex_fn.call(1); mat.roughness_texture_channel = BaseMaterial3D.TEXTURE_CHANNEL_GREEN

## Construit une scène 3D exportable en .glb pour `mname`. Si `clip_pairs` est vide, exporte tous les clips de la table.
static func build_export_scene(mname: String, clip_pairs: Array = [], custom_albedo: Image = null, extras: Dictionary = {}, include_anims := true) -> Node3D:
	var root_3d := Node3D.new(); root_3d.name = mname
	if not extras.is_empty(): root_3d.set_meta("extras", extras)
	var mat := StandardMaterial3D.new()
	var mi := MeshInstance3D.new(); mi.name = "UnitMesh"; mi.material_override = mat
	var st := SurfaceTool.new(); st.create_from(skinned_mesh_from_msh(mesh(mname)[0][0]), 0); st.generate_tangents(); mi.mesh = st.commit()
	export_textures(mat, mi.mesh.surface_get_arrays(0), mname, custom_albedo)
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
	var pairs := clip_pairs
	if pairs.is_empty():
		var ks: Array = inf.clips.keys(); ks.sort()
		for k in ks: pairs.append([str(k), str(k)])
	for pair in pairs:
		var act_name: String = str(pair[0]); var cname: String = str(pair[1])
		if not inf.clips.has(cname): continue
		var cl: Array = inf.clips[cname]; var f0 := int(cl[0]); var n := int(cl[1]); var fps := rate(rig_name, cname); var cyc := int(cl[2]) == n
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

static func _sample_v3(ts: PackedFloat32Array, vs: PackedFloat32Array, at: float, step := false) -> Vector3:
	var m := ts.size(); if m == 0: return Vector3.ZERO
	if m == 1 or at <= ts[0]: return Vector3(vs[0], vs[1], vs[2])
	if at >= ts[m - 1]: var j := (m - 1) * 3; return Vector3(vs[j], vs[j + 1], vs[j + 2])
	var lo := 0; var hi := m - 1
	while hi - lo > 1:
		var mid := (lo + hi) >> 1
		if ts[mid] <= at: lo = mid
		else: hi = mid
	var dt := ts[hi] - ts[lo]; var u := (at - ts[lo]) / dt if not step and dt > 1e-7 else 0.0
	var a := lo * 3; var b := hi * 3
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
	var dt := ts[hi] - ts[lo]; var u := (at - ts[lo]) / dt if not step and dt > 1e-7 else 0.0
	var a := lo * 4; var b := hi * 4
	return Quaternion(vs[a], vs[a + 1], vs[a + 2], vs[a + 3]).normalized().slerp(Quaternion(vs[b], vs[b + 1], vs[b + 2], vs[b + 3]).normalized(), u)

## Échantillonne les pistes glTF et construit une texture autonome pour ce modèle.
static func read_gltf_table(st: GLTFState, rname: String, model := "") -> Dictionary:
	var base := bones(rname).get_image(); var inf: Dictionary = info[rname]
	var names: Array = inf.rig.names; var parents: Array = inf.rig.parents; var nb := names.size()
	var rests := range(nb).map(func(b): return rest(inf, b))
	var inverse := rests.map(func(x: Transform3D): return x.affine_inverse())
	var locals := range(nb).map(func(b): return local(rests, parents, b))
	var order := []
	while order.size() < nb: order.append_array(range(nb).filter(func(b): return b not in order and (parents[b] < 0 or int(parents[b]) in order)))
	var gl: Dictionary = st.get_json(); var buffers: Array = st.get_buffers(); var nodes: Array = gl.get("nodes", [])
	var all: PackedStringArray = ClassDB.class_call_static("Core", "animation_states")
	var played: PackedStringArray = ClassDB.class_call_static("Core", "animation_played", model) if model else PackedStringArray()
	var aliases := {}
	for e in UnitEditor.ANIMS:
		var old: String = e[3] if rname == "horse" else e[2]
		if old in inf.clips: aliases[UnitEditor._anim_name(e)] = old
	var alternate := {"aimb":"aim", "kneelb":"kneel", "proneb":"prone", "idle_short":"idle", "idle_lead":"idle", "run_fight":"run"}
	var stride := nb * 12; var candidates := {}; var records := {}; var warnings := []; var unknown := []; var refusals := []
	var received := 0
	var pattern := RegEx.create_from_string("^[a-z0-9_]+(\\.[a-z0-9_]+)*$")
	var duplication := RegEx.create_from_string("\\.[0-9]{3}$")
	for ga: Dictionary in gl.get("animations", []):
		var action := str(ga.get("name", ""))
		if action in records: warnings.append("nom répété : " + action); continue
		var common := str(aliases.get(action, action))
		var legacy: bool = common in inf.clips
		var state := action.get_slice(".", 0); var states := []
		if legacy:
			for s: String in inf.sets:
				if common in inf.sets[s]: states.append(s)
		if state in all and pattern.search(action) and state not in states: states.append(state)
		if states.is_empty(): unknown.append(action); continue
		received += 1
		if duplication.search(action): warnings.append("doublon Blender : " + action)
		var tracks := {}; var duration := 0.0; var invalid := false
		for ch: Dictionary in ga.get("channels", []):
			var target: Dictionary = ch.get("target", {}); var property := str(target.get("path", ""))
			if not target.has("node") or property not in ["translation", "rotation", "scale"]: continue
			var b := names.find(str(nodes[int(target.node)].get("name", "")))
			if b < 0: continue
			var sampler: Dictionary = ga.samplers[int(ch.sampler)]; var kind := str(sampler.get("interpolation", "LINEAR"))
			if kind not in ["LINEAR", "STEP"]:
				refusals.append("%s : interpolation %s non prise en charge" % [action, kind]); invalid = true; break
			var times := _gltf_floats(gl, buffers, int(sampler.input)); var values := _gltf_floats(gl, buffers, int(sampler.output))
			var components := 4 if property == "rotation" else 3
			if times.is_empty() or values.size() != times.size() * components or _non_finite(times) or _non_finite(values):
				refusals.append("%s : clés invalides ou valeurs non finies" % action); invalid = true; break
			if absf(times[0]) > 1e-5 or not _increasing(times):
				refusals.append("%s : les temps doivent croître et commencer à 0 s" % action); invalid = true; break
			duration = maxf(duration, times[-1]); tracks[[b, property]] = [times, values, kind == "STEP"]
		if invalid: continue
		if tracks.is_empty(): unknown.append(action); continue
		var extras: Dictionary = ga.extras if ga.get("extras") is Dictionary else {}
		var props := {}
		for key in ["ips", "metres", "respiration", "poids"]:
			if key not in extras: continue
			var value: Variant = extras[key]
			if (value is not float and value is not int) or not is_finite(value):
				refusals.append("%s : propriété %s non finie ou non numérique" % [action, key]); invalid = true; break
			props[key] = float(value)
		if invalid: continue
		if float(props.get("ips", 20)) < 5 or float(props.get("ips", 20)) > 30 or float(props.get("poids", 1)) <= 0 or float(props.get("poids", 1)) > 1e30 or float(props.get("metres", 1)) <= 0 or float(props.get("metres", 1)) > 1e6 or ("respiration" in props and (props.respiration < 0.0 or props.respiration >= duration)):
			refusals.append("%s : propriété d'action hors limites" % action); continue
		var old: Array = inf.clips[common] if legacy else []
		var same := legacy and props.is_empty() and _matches_common(base, inf, common, duration, nb, rests, locals, parents, order, tracks)
		var mode := _anim_mode(states[0]); var gait: bool = (common in inf.gait) if legacy else mode == "gait"
		var cycle: bool = (old[2] == old[1]) if legacy else mode in ["gait", "cycle"]
		var samples := PackedFloat32Array(); var n := 0; var loop := 0; var pace := 0.0
		if not same:
			var ips := float(props.get("ips", 20))
			var breath := float(props.get("respiration", -1.0))
			if breath < 0 and legacy and not cycle and int(old[2]) > 0: breath = minf(duration, (old[1] - old[2]) / float(old[3]))
			if duration > 16384.0 / ips and not gait:
				refusals.append("%s : plus de 16 384 images" % action); continue
			if gait:
				n = 14 if rname == "horse" else 20; loop = n
				pace = float(props.get("metres", old[3] if legacy else _gait_metres(state, rname)))
			elif cycle:
				n = maxi(1, roundi(duration * ips)); loop = n; pace = n / maxf(duration, 1.0 / ips)
			elif breath >= 0.0 and breath < duration:
				var prefix := maxi(0, roundi(breath * ips)); loop = 8; n = prefix + loop
				pace = prefix / breath if prefix > 0 else ips
			else:
				n = maxi(1, roundi(duration * ips) + 1); pace = maxi(1, n - 1) / maxf(duration, 1.0 / ips)
			if n > 16384:
				refusals.append("%s : plus de 16 384 images" % action); continue
			if cycle or loop == 8:
				var first := _evaluate(locals, parents, order, tracks, 0.0 if cycle else breath)
				var last := _evaluate(locals, parents, order, tracks, duration)
				if not _near_poses(first, last, 0.001, 0.2): warnings.append("%s : cycle non bouclé" % action)
			samples.resize(n * stride)
			for k in n:
				var at := duration * k / maxi(1, n if cycle else n - 1)
				if not cycle and loop == 8: at = k / pace if k < n - loop else breath + (duration - breath) * (k - (n - loop)) / loop
				var transforms := _evaluate(locals, parents, order, tracks, at)
				for b in nb:
					var m: Transform3D = (transforms[b] as Transform3D) * (inverse[b] as Transform3D); var i := (k * nb + b) * 12
					if not m.is_finite(): invalid = true
					for j in 3: samples[i + j * 4] = m.basis.x[j]; samples[i + j * 4 + 1] = m.basis.y[j]; samples[i + j * 4 + 2] = m.basis.z[j]; samples[i + j * 4 + 3] = m.origin[j]
			if invalid: refusals.append("%s : valeurs non finies" % action); continue
		records[action] = {"same": same, "common": common, "samples": samples, "clip": [0, n, loop, pace], "gait": gait, "extras": props, "duration": duration}
		for s: String in states:
			if not candidates.has(s): candidates[s] = []
			candidates[s].append(action)
			if model and not played.is_empty() and s not in played and not same: warnings.append("%s : état %s jamais joué par %s" % [action, s, model])
	var result := {"matched": received, "expected": inf.clips.size(), "changed": [], "unknown": unknown, "warnings": warnings, "refusals": refusals, "texture": null, "data": PackedFloat32Array(), "desc": {}, "states": {}, "inherited": {}, "absent": []}
	if not refusals.is_empty(): return result
	var supplied := {}
	for s: String in candidates:
		var variants: Array = candidates[s]
		if variants.all(func(a): return records[a].same): continue
		variants.sort()
		for preferred in [s + ".base", s]:
			if preferred in variants: variants.erase(preferred); variants.push_front(preferred)
		if variants.size() > 255: refusals.append("%s : plus de 255 variantes" % s)
		supplied[s] = variants
		result.states[s] = variants.size()
	var sets := {}
	for s: String in all:
		if s in supplied: sets[s] = supplied[s]
		elif alternate.has(s) and supplied.has(alternate[s]):
			sets[s] = supplied[alternate[s]]; result.inherited[s] = alternate[s]
		elif s in inf.sets:
			sets[s] = inf.sets[s]
		elif all.find(s) >= 35 and (played.is_empty() or s in played): result.absent.append(s)
	if supplied.is_empty() or not refusals.is_empty(): return result
	var data := PackedFloat32Array(); var common_data := base.get_data().to_float32_array()
	var desc := {"table": rname, "rig": rig_stamp(rname), "bones": nb, "frames": 0, "clips": {}, "sets": sets, "gait": [], "poids": {}, "fournis": supplied.keys() + result.inherited.keys(), "extras": {}, "durees": {}, "actions": []}
	var copied := {}
	for s: String in sets:
		var is_own: bool = s in desc.fournis
		var keys: Array = sets[s].duplicate()
		for i in keys.size():
			var a: String = keys[i]
			var rec: Dictionary = records[a] if is_own else {}
			if rec.is_empty() or rec.same:
				var old_name := str(rec.get("common", a))
				var dest := old_name
				if records.has(dest) and not records[dest].same: dest = "@commun." + old_name
				keys[i] = dest
				if dest not in copied:
					var c: Array = inf.clips[old_name].duplicate()
					var f := int(c[0]); c[0] = data.size() / stride
					data.append_array(common_data.slice(f * stride, (f + int(c[1])) * stride))
					desc.clips[dest] = c
					if old_name in inf.gait: desc.gait.append(dest)
					copied[dest] = true
				if is_own and dest not in desc.actions: desc.actions.append(dest)
				continue
			if a in copied: continue
			var c: Array = rec.clip.duplicate()
			c[0] = data.size() / stride
			data.append_array(rec.samples); desc.clips[a] = c
			if rec.gait: desc.gait.append(a)
			if not rec.extras.is_empty(): desc.extras[a] = rec.extras
			if rec.extras.has("poids"): desc.poids[a] = rec.extras.poids
			desc.actions.append(a); desc.durees[a] = rec.duration; result.changed.append(a); copied[a] = true
		sets[s] = keys
		if data.size() / stride > 16384:
			refusals.append("table du modèle : plus de 16 384 images"); return result
	desc.frames = data.size() / stride
	if desc.frames > 4000: warnings.append("table propre : %d images (%.2f Mio)" % [desc.frames, data.size() * 4.0 / 1048576.0])
	result.data = data; result.desc = desc
	result.texture = ImageTexture.create_from_image(Image.create_from_data(nb * 3, int(desc.frames), false, Image.FORMAT_RGBAF, data.to_byte_array()))
	return result

static func _non_finite(values: PackedFloat32Array) -> bool:
	for v in values:
		if not is_finite(v): return true
	return false

static func _increasing(times: PackedFloat32Array) -> bool:
	for i in range(1, times.size()):
		if times[i] <= times[i - 1]: return false
	return true

static func _evaluate(locals: Array, parents: Array, order: Array, tracks: Dictionary, at: float) -> Array:
	var result := []; result.resize(locals.size())
	for b in order:
		var t: Transform3D = locals[b]
		var q: Array = tracks.get([b, "rotation"], [])
		var p: Array = tracks.get([b, "translation"], [])
		var z: Array = tracks.get([b, "scale"], [])
		if q: t.basis = Basis(_sample_q(q[0], q[1], at, q[2]))
		if z: t.basis = t.basis.scaled_local(_sample_v3(z[0], z[1], at, z[2]))
		if p: t.origin = _sample_v3(p[0], p[1], at, p[2])
		result[b] = t if parents[b] < 0 else (result[int(parents[b])] as Transform3D) * t
	return result

static func _near_poses(first: Array, second: Array, dp: float, dq: float) -> bool:
	for b in first.size():
		var a: Transform3D = first[b]; var z: Transform3D = second[b]
		if not a.is_finite() or not z.is_finite() or a.origin.distance_to(z.origin) > dp or (a.basis.get_scale() - z.basis.get_scale()).length() > 0.005: return false
		if rad_to_deg(a.basis.orthonormalized().get_rotation_quaternion().angle_to(z.basis.orthonormalized().get_rotation_quaternion())) > dq: return false
	return true

static func _matches_common(base: Image, inf: Dictionary, clip: String, duration: float, nb: int, rests: Array, locals: Array, parents: Array, order: Array, tracks: Dictionary) -> bool:
	var c: Array = inf.clips[clip]; var n := int(c[1]); var span := n if int(c[2]) == n else n - 1
	var pace := float(c[3])
	if clip in inf.gait: pace = n * (1.5 if pace < 1.5 else (2.9 if pace < 3.0 else 7.8)) / pace
	if absf(duration - span / pace) > .0002: return false
	for k in n:
		var actual := _evaluate(locals, parents, order, tracks, duration * k / maxi(1, span)); var expected := []
		for b in nb: expected.append(bone_xform(base, b, int(c[0]) + k) * (rests[b] as Transform3D))
		if not _near_poses(actual, expected, .001, .2): return false
	return true

static func _anim_mode(state: String) -> String:
	if state in ["run", "run_fight", "walk", "srun", "flee", "haul", "crawl", "walk_hurt", "cgallop_s", "cgallop_r", "cgstrike", "cgaim", "cwalk", "cflee"]: return "gait"
	if state in ["idle", "idle_short", "idle_lead", "sidle", "cower", "dig", "mend", "mine", "plant", "build", "setup", "gunner", "spotter", "mg_gunner", "mortar_gunner", "cidle_s", "cidle_r", "graze"]: return "cycle"
	return "once"

static func _gait_metres(state: String, rname: String) -> float:
	if state == "cwalk": return 1.9
	if rname == "horse": return 5.2
	return float({"crawl": .8, "walk_hurt": 1.1, "walk": 1.35, "flee": 2.05}.get(state, 1.95))

## Table d'os du jeu où les actions du .glb remplacent les clips de même nom ; les autres restent communs à toutes les unités.
static func _table(ap: AnimationPlayer, rname: String) -> ImageTexture:
	var base_img := bones(rname).get_image()
	var inf: Dictionary = info[rname]; var par: Array = inf.rig.parents; var names: Array = inf.rig.names; var nb := names.size()
	var rests := range(nb).map(func(b): return rest(inf, b))
	var data := base_img.get_data().to_float32_array(); var done := {}
	var order := []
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
				g[b] = l if par[b] < 0 else (g[int(par[b])] as Transform3D) * l
				var m: Transform3D = (g[b] as Transform3D) * (rests[b] as Transform3D).affine_inverse(); var i: int = ((int(c[0]) + k) * nb + b) * 12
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
		custom_meta[n] = got
		if "table" in got: tables[n] = got.table
		if "description" in got: descriptions[n] = JSON.stringify(got.description)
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

## Empreinte du squelette dans l'ordre des lignes du jeu.
static func rig_stamp(t: String) -> String:
	if info.is_empty(): info = JSON.parse_string(FileAccess.get_file_as_string(DIR + "anims.json"))
	var data: Dictionary = info[t].rig
	var parts := PackedStringArray()
	for i in data.names.size():
		parts.append("%s:%d" % [data.names[i], int(data.parents[i])])
		for v in data.rest[i]: parts.append("%.6f" % float(v))
	return "|".join(parts).sha256_text()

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

## Image commune ou table propre dont la description et le binaire sont appariés.
static func bones_for(mname: String, rname: String) -> ImageTexture:
	var key := mname + ".propre"
	if key in tables: return tables[key]
	var common := bones(rname)
	if not info[rname].has("rig"): return common
	var p := DIR + key + ".bones"; var jp := DIR + key + ".json"
	if FileAccess.file_exists(p) or FileAccess.file_exists(jp):
		var text := FileAccess.get_file_as_string(jp) if FileAccess.file_exists(jp) else ""
		var desc: Variant = JSON.parse_string(text) if text else null
		if FileAccess.file_exists(p) and valid_table(desc, rname):
			var raw := FileAccess.get_file_as_bytes(p)
			if raw.size() == int(desc.bones) * int(desc.frames) * 48 and (not desc.has("data_sha256") or FileAccess.get_sha256(p) == desc.data_sha256):
				tables[key] = ImageTexture.create_from_image(Image.create_from_data(int(desc.bones) * 3, int(desc.frames), false, Image.FORMAT_RGBAF, raw))
				descriptions[mname] = text
				return tables[key]
		push_warning("%s : table propre invalide ou périmée, à réintégrer" % mname)
	tables[key] = common
	return common

## Images par seconde d'un clip ; une allure, réglée en mètres par cycle, est montrée à sa vitesse usuelle.
static func rate(t: String, clip: String) -> float:
	var c: Array = info[t].clips[clip]; var m := float(c[3])
	return m if clip not in info[t].gait else float(c[1]) * (1.5 if m < 1.5 else (2.9 if m < 3. else 7.8)) / m

static func material(n: String, lod: int) -> Material:
	var leaf := n.ends_with("_f"); var key := "%s:%d" % [n, 0 if leaf else lod]
	if key in mats: return mats[key]
	if n.begins_with("custom_"):
		mesh(n); var got: Dictionary = custom_meta[n]; var own := _find_unit_file(str(_custom_unit_def(n).get("custom_texture", ""))); var pic := Image.load_from_file(own) if own else null
		var r := rig(n); mats[key] = mats.get(n + ":0", smat("model", {"tex_a": mipped(masked(pic)) if pic else got.get("albedo", load(DIR + base(n) + "_a.png")), "tex_n": got.get("normal", load(DIR + base(n) + "_n.png")), "bones": tables[n] if n in tables else bones_for(base(n), r[0]), "nb": int(not got.get("rigid", false)), "pivot": r[1], "spin_bone": r[2]})); return mats[key]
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
	var r := rig(n); var table: String = r[0] if r else ""
	core.add_batch(n, mms, PackedFloat32Array(d.slice(0, ms.size())), radius, shades, table, descriptions.get(n, descriptions.get(base(n), "")))
