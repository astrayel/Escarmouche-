extends Node
## Outil sans interface exécuté par Godot (`--essai res://scripts/glb_tool.gd`) pour exporter, vérifier ou préparer l'intégration de modèles .glb.

var main: Node

func _ready() -> void:
	var args := _parse_args()
	var action: String = args.get("action", "")
	var dir: String = args.get("dir", "")
	var stage: String = args.get("stage", "")
	var report_path: String = args.get("report", "")
	var models: Array = []
	for s in str(args.get("models", "")).split(",", false):
		models.append(s)

	var report := {"action": action, "models": {}}
	for mname: String in models:
		if action == "exporter":
			report.models[mname] = _do_export(mname, dir)
		elif action == "verifier":
			report.models[mname] = _do_verify(mname, dir, "")
		elif action == "integrer":
			report.models[mname] = _do_verify(mname, dir, stage)
		else:
			report.models[mname] = {"ok": false, "refusals": ["action inconnue : " + action], "warnings": []}

	if report_path != "":
		var f := FileAccess.open(report_path, FileAccess.WRITE)
		if f:
			f.store_string(JSON.stringify(report, "\t"))
			f.close()
	get_tree().quit()

func _parse_args() -> Dictionary:
	var out := {}
	for a in OS.get_cmdline_user_args():
		var eq := a.find("=")
		if eq > 0:
			out[a.left(eq)] = a.substr(eq + 1)
	return out

func _do_export(mname: String, dir: String) -> Dictionary:
	var msh_path := Assets.DIR + mname + ".msh"
	if not FileAccess.file_exists(msh_path):
		return {"ok": false, "refusals": ["modèle introuvable : " + mname], "warnings": []}
	var root := Assets.build_export_scene(mname, [], null, {}, false)
	var doc := GLTFDocument.new()
	var st := GLTFState.new()
	var err := doc.append_from_scene(root, st)
	var out_path := dir.path_join(mname + ".glb")
	if err == OK:
		err = doc.write_to_filesystem(st, out_path)
	root.free()
	if err != OK:
		return {"ok": false, "refusals": ["écriture .glb échouée (code %d)" % err], "warnings": []}
	return {"ok": true, "refusals": [], "warnings": [], "path": out_path}

func _do_verify(mname: String, dir: String, stage: String) -> Dictionary:
	var res := {"ok": false, "refusals": [], "warnings": [], "stats": {}, "changed": [], "has_propre": false}
	var glb_path := dir.path_join(mname + ".glb")
	if not FileAccess.file_exists(glb_path):
		res.refusals.append("fichier absent : " + glb_path)
		return res
	if not FileAccess.file_exists(Assets.DIR + mname + ".msh"):
		res.refusals.append("modèle d'origine inconnu : " + mname)
		return res

	var doc := GLTFDocument.new()
	var st := GLTFState.new()
	if doc.append_from_file(glb_path, st) != OK:
		res.refusals.append("fichier .glb illisible")
		return res
	var sc := doc.generate_scene(st, 120.)
	if sc == null:
		res.refusals.append("scène .glb invalide")
		return res

	# 1. Maillage unique, matériau unique, UV et texture de couleur
	var mesh_nodes := sc.find_children("*", "MeshInstance3D", true, false)
	if mesh_nodes.size() != 1:
		res.refusals.append("un seul maillage attendu (%d trouvés)" % mesh_nodes.size())
		sc.free(); return res
	var mi := mesh_nodes[0] as MeshInstance3D
	if mi.mesh == null or mi.mesh.get_surface_count() != 1:
		res.refusals.append("un seul matériau/surface attendu (%d trouvés)" % (mi.mesh.get_surface_count() if mi.mesh else 0))
		sc.free(); return res
	var mat := mi.get_active_material(0) as BaseMaterial3D
	if mat == null:
		res.refusals.append("matériau PBR manquant")
		sc.free(); return res
	if mat.albedo_texture == null:
		res.refusals.append("texture de couleur (albedo) absente")

	# 2. Contrôle du squelette (par nom, parents et pose de repos à 2 cm près)
	var r := Assets.rig(mname)
	var rname: String = str(r[0]) if not r.is_empty() else ""
	var expect_rig := false
	var inf := {}
	if rname != "":
		Assets.bones(rname)
		inf = Assets.info[rname]
		expect_rig = inf.has("rig")

	var bone_map := []
	if expect_rig:
		var names: Array = inf.rig.names
		var par: Array = inf.rig.parents
		var skel := mi.get_node_or_null(mi.skeleton) as Skeleton3D
		if mi.skin == null or skel == null:
			res.refusals.append("squelette ou skin manquant (table %s, %d os attendus)" % [rname, names.size()])
		else:
			if skel.get_bone_count() != names.size():
				res.refusals.append("nombre d'os différent (%d trouvés, %d attendus)" % [skel.get_bone_count(), names.size()])
			var skel_by_name := {}
			for sb in skel.get_bone_count():
				var sname := skel.get_bone_name(sb)
				if names.find(sname) < 0:
					res.refusals.append("os inconnu dans l'armature : " + sname)
				else:
					skel_by_name[sname] = sb
			for b in names.size():
				var bname: String = str(names[b])
				if bname not in skel_by_name:
					res.refusals.append("os manquant : " + bname)
					continue
				var sb: int = skel_by_name[bname]
				var sp := skel.get_bone_parent(sb)
				var got_par := "" if sp < 0 else skel.get_bone_name(sp)
				var exp_par := "" if int(par[b]) < 0 else str(names[int(par[b])])
				if got_par != exp_par:
					res.refusals.append("parent différent pour %s (%s au lieu de %s)" % [bname, got_par if got_par else "racine", exp_par if exp_par else "racine"])
			for i in mi.skin.get_bind_count():
				var bn := str(mi.skin.get_bind_name(i))
				if bn == "" and skel:
					bn = skel.get_bone_name(mi.skin.get_bind_bone(i))
				var b := names.find(bn)
				if b < 0:
					res.refusals.append("os inconnu dans le skin : " + bn)
					bone_map.append(0)
					continue
				var bp := mi.skin.get_bind_pose(i)
				if not bp.is_finite():
					res.refusals.append("pose de repos non finie pour l'os : " + bn)
					bone_map.append(b)
					continue
				var d := bp.affine_inverse().origin.distance_to(Assets.rest(inf, b).origin)
				if d > 0.02:
					res.refusals.append("pose de repos écartée de %.1f cm pour %s (max 2,0 cm)" % [d * 100.0, bn])
				bone_map.append(b)
	else:
		if mi.skin != null:
			res.warnings.append("modèle rigide : squelette ignoré")

	# 3. Géométrie, UV, finitude, budget de triangles et dimensions
	var stool := SurfaceTool.new()
	stool.create_from(mi.mesh, 0)
	stool.index()
	var raw_arr := mi.mesh.surface_get_arrays(0)
	var uvs_raw: Variant = raw_arr[Mesh.ARRAY_TEX_UV]
	if uvs_raw == null or (uvs_raw as PackedVector2Array).is_empty():
		res.refusals.append("coordonnées UV absentes")
		sc.free(); return res
	stool.generate_tangents()
	var src := stool.commit_to_arrays()
	var verts: PackedVector3Array = src[Mesh.ARRAY_VERTEX]
	var norms: PackedVector3Array = src[Mesh.ARRAY_NORMAL]
	var uvs: PackedVector2Array = src[Mesh.ARRAY_TEX_UV]
	var idx: PackedInt32Array = src[Mesh.ARRAY_INDEX]
	var nv := verts.size()
	var tris := idx.size() / 3
	if nv == 0 or tris == 0:
		res.refusals.append("maillage vide")
		sc.free(); return res
	if not _all_finite_v3(verts) or not _all_finite_v3(norms) or not _all_finite_v2(uvs):
		res.refusals.append("valeurs non finies dans la géométrie (sommets, normales ou UV)")

	var orig_mesh: ArrayMesh = Assets.mesh(mname)[0][0]
	var orig_arr := orig_mesh.surface_get_arrays(0)
	var orig_tris: int = (orig_arr[Mesh.ARRAY_INDEX] as PackedInt32Array).size() / 3
	var max_tris := int(floor(orig_tris * 1.5))
	res.stats["tris"] = tris
	res.stats["orig_tris"] = orig_tris
	res.stats["verts"] = nv
	if tris > max_tris:
		res.refusals.append("trop de triangles (%d > %d, soit 1,5x l'original %d)" % [tris, max_tris, orig_tris])

	var new_aabb := _aabb_of(verts)
	var old_aabb := orig_mesh.get_aabb()
	for ax in 3:
		var o := maxf(old_aabb.size[ax], 0.05)
		var ratio := new_aabb.size[ax] / o
		if ratio < 0.65 or ratio > 1.5:
			res.warnings.append("dimensions éloignées de l'original sur l'axe %s (%.2fm vs %.2fm)" % [["X", "Y", "Z"][ax], new_aabb.size[ax], old_aabb.size[ax]])

	# Poids d'os (2 plus lourds ramenés à 255)
	var c0 := PackedByteArray(); c0.resize(nv * 4)
	if expect_rig and bone_map.size() > 0:
		var bi := PackedInt32Array(src[Mesh.ARRAY_BONES])
		var bw := PackedFloat32Array(src[Mesh.ARRAY_WEIGHTS])
		if bi.is_empty() or bw.is_empty():
			res.refusals.append("poids d'os absents sur un modèle riggé")
		else:
			var per := bi.size() / nv
			for i in nv:
				var p := -1; var q := -1
				for k in range(i * per, (i + 1) * per):
					if not is_finite(bw[k]):
						res.refusals.append("poids d'os non fini")
						break
					if p < 0 or bw[k] > bw[p]: q = p; p = k
					elif q < 0 or bw[k] > bw[q]: q = k
				if p < 0 or bi[p] < 0 or bi[p] >= bone_map.size():
					res.refusals.append("indice d'os hors limites")
					break
				var b0: int = bone_map[bi[p]]
				var b1: int = bone_map[bi[q]] if (q >= 0 and bi[q] >= 0 and bi[q] < bone_map.size()) else b0
				var wp := bw[p]
				var wq := bw[q] if q >= 0 else 0.0
				c0[i * 4] = b0; c0[i * 4 + 1] = b1
				c0[i * 4 + 2] = roundi(255.0 * wp / maxf(wp + wq, 0.001))
				c0[i * 4 + 3] = 255
	else:
		for i in nv:
			c0[i * 4] = 0; c0[i * 4 + 1] = 0; c0[i * 4 + 2] = 255; c0[i * 4 + 3] = 255

	# 4. Textures
	var col_img: Image = Assets.image(mat.albedo_texture) if mat.albedo_texture != null else null
	if col_img != null and col_img.detect_alpha() == Image.ALPHA_NONE:
		res.warnings.append("couleur sans alpha (plus aucune teinte d'équipe)")

	# 5. Animations (lecture directe du glTF : noms libres, durées libres, extras)
	var anim_data := PackedFloat32Array()
	var propre_json := ""
	var gl_anims: Array = st.get_json().get("animations", [])
	if expect_rig:
		var expected_clips: int = inf.clips.size()
		var played := Array(ClassDB.class_call_static("Core", "played_sets", mname))
		if gl_anims.is_empty():
			res.stats["actions_received"] = 0
			res.stats["actions_expected"] = expected_clips
			res.stats["frames"] = int(inf.frames)
			res.stats["mib"] = snappedf(float(int(inf.frames) * int(inf.bones) * 48) / 1048576.0, 0.01)
			res.stats["provided"] = {}
			res.stats["inherited"] = {}
			var nm := []
			for ps: String in played:
				if not inf.sets.has(ps): nm.append(ps)
			res.stats["new_missing"] = nm
		else:
			var tres := Assets.read_gltf_table(st, rname)
			res.stats["actions_received"] = tres.get("matched", 0)
			res.stats["actions_expected"] = tres.get("expected", expected_clips)
			res.stats["frames"] = tres.get("frames", int(inf.frames))
			res.stats["mib"] = snappedf(float(tres.get("mib", 0.0)), 0.01)
			res.changed = tres.get("changed", [])
			for rf in tres.get("refusals", []):
				res.refusals.append(str(rf))
			for u in tres.get("unattached", []):
				res.warnings.append("action non rattachée ignorée : " + str(u))
			for w in tres.get("warnings", []):
				res.warnings.append(str(w))
			if not res.refusals.is_empty():
				sc.free(); return res
			var prov: Dictionary = tres.get("provided", {})
			var inh: Dictionary = tres.get("inherited", {})
			var prov_counts := {}
			for st_name: String in prov:
				prov_counts[st_name] = (prov[st_name] as Array).size()
			res.stats["provided"] = prov_counts
			res.stats["inherited"] = inh
			res.stats["unattached"] = tres.get("unattached", [])
			res.stats["blender_dups"] = tres.get("blender_dups", [])
			var never_played := []
			var new_missing := []
			if not played.is_empty():
				for st_name: String in prov:
					if st_name not in played:
						never_played.append(st_name)
						res.warnings.append("état jamais joué par %s : %s" % [mname, st_name])
				for ps: String in played:
					if not inf.sets.has(ps) and ps not in prov and ps not in inh:
						new_missing.append(ps)
			res.stats["never_played"] = never_played
			res.stats["new_missing"] = new_missing
			if tres.get("has_propre", false):
				_check_anims(rname, inf, tres, verts, c0, res.warnings)
				anim_data = tres.data
				propre_json = str(tres.propre_json)
				res.has_propre = true
	else:
		if not gl_anims.is_empty():
			res.warnings.append("modèle rigide : %d action(s) ignorée(s)" % gl_anims.size())

	if not res.refusals.is_empty():
		sc.free(); return res

	# 6. Écriture en zone tampon si `integrer`
	if stage != "":
		var mdir := stage.path_join(mname)
		DirAccess.make_dir_recursive_absolute(mdir)
		_write_lod0_msh(mdir.path_join("lod0.msh"), verts, norms, uvs, c0, idx)
		var alb := Assets.masked(col_img)
		alb.save_png(mdir.path_join("lod0_a.png"))
		var nrm := Assets.image(mat.normal_texture)
		var rgh := Assets.image(mat.roughness_texture)
		var side := nrm.get_width() if nrm != null else alb.get_width()
		if nrm == null:
			nrm = Image.create(side, side, false, Image.FORMAT_RGBA8); nrm.fill(Color(.5, .5, 1))
		if rgh == null:
			rgh = Image.create(side, side, false, Image.FORMAT_RGBA8); rgh.fill(Color(1, mat.roughness, 0))
		if nrm.get_width() != side or nrm.get_height() != side: nrm.resize(side, side)
		if rgh.get_width() != side or rgh.get_height() != side: rgh.resize(side, side)
		var obj_nrm: PackedByteArray = ClassDB.class_call_static("Core", "convert_normals", norms, src[Mesh.ARRAY_TANGENT], uvs, idx, nrm.get_data(), rgh.get_data(), side)[0]
		Image.create_from_data(side, side, false, Image.FORMAT_RGBA8, obj_nrm).save_png(mdir.path_join("lod0_n.png"))
		if res.has_propre:
			var bf := FileAccess.open(mdir.path_join("propre.bones"), FileAccess.WRITE)
			bf.store_buffer(anim_data.to_byte_array()); bf.close()
			var jf := FileAccess.open(mdir.path_join("propre.json"), FileAccess.WRITE)
			jf.store_string(propre_json); jf.close()

	res.ok = true
	sc.free()
	return res

func _check_anims(rname: String, inf: Dictionary, tres: Dictionary, verts: PackedVector3Array, c0: PackedByteArray, warnings: Array) -> void:
	var names: Array = inf.rig.names
	var nb := names.size()
	var rests := range(nb).map(func(b): return Assets.rest(inf, b))
	var base_img := Assets.bones(rname).get_image()
	var new_img := (tres.texture as ImageTexture).get_image()
	var pclips: Dictionary = tres.propre_dict.clips
	var root_bone := names.find("corps") if rname == "horse" else names.find("bassin")
	if root_bone < 0: root_bone = 0

	var nv := verts.size()
	var stride := maxi(1, nv / 600)
	for clip: String in tres.changed:
		if not pclips.has(clip): continue
		var c: Array = pclips[clip]
		var f0 := int(c[0]); var n := int(c[1])
		var has_old: bool = inf.clips.has(clip)
		var oc: Array = inf.clips[clip] if has_old else []
		var of0 := int(oc[0]) if has_old else 0
		var on := int(oc[1]) if has_old else 0

		var p0_new: Vector3 = (Assets.bone_xform(new_img, root_bone, f0) * (rests[root_bone] as Transform3D)).origin
		var p1_new: Vector3 = (Assets.bone_xform(new_img, root_bone, f0 + n - 1) * (rests[root_bone] as Transform3D)).origin
		var drift_new := Vector2(p1_new.x - p0_new.x, p1_new.z - p0_new.z).length()
		if drift_new > 0.05:
			if has_old:
				var p0_old: Vector3 = (Assets.bone_xform(base_img, root_bone, of0) * (rests[root_bone] as Transform3D)).origin
				var p1_old: Vector3 = (Assets.bone_xform(base_img, root_bone, of0 + on - 1) * (rests[root_bone] as Transform3D)).origin
				var drift_old := Vector2(p1_old.x - p0_old.x, p1_old.z - p0_old.z).length()
				warnings.append("%s : dérive bassin %.1f cm (commun %.1f cm)" % [clip, drift_new * 100.0, drift_old * 100.0])
			else:
				warnings.append("%s : dérive bassin %.1f cm" % [clip, drift_new * 100.0])

		var max_jump_new := 0.0; var max_jump_old := 0.0; var jump_bone := ""
		var min_y_new := 1e9; var min_y_old := 1e9
		var prev_new := []; var prev_old := []
		for k in n:
			var cur_new := []
			cur_new.resize(nb)
			for b in nb:
				var mn := Assets.bone_xform(new_img, b, f0 + k)
				cur_new[b] = mn
				if k > 0:
					var qn0: Quaternion = (prev_new[b] as Transform3D).basis.orthonormalized().get_rotation_quaternion()
					var qn1: Quaternion = mn.basis.orthonormalized().get_rotation_quaternion()
					var jn := rad_to_deg(qn0.angle_to(qn1))
					if jn > max_jump_new: max_jump_new = jn; jump_bone = str(names[b])
			for vi in range(0, nv, stride):
				var v := verts[vi]
				var b0 := c0[vi * 4]; var b1 := c0[vi * 4 + 1]; var w0 := float(c0[vi * 4 + 2]) / 255.0
				var yn := ((cur_new[b0] as Transform3D) * v).y * w0 + ((cur_new[b1] as Transform3D) * v).y * (1.0 - w0)
				if yn < min_y_new: min_y_new = yn
			prev_new = cur_new
		if has_old:
			for k in on:
				var cur_old := []
				cur_old.resize(nb)
				for b in nb:
					var mo := Assets.bone_xform(base_img, b, of0 + k)
					cur_old[b] = mo
					if k > 0:
						var qo0: Quaternion = (prev_old[b] as Transform3D).basis.orthonormalized().get_rotation_quaternion()
						var qo1: Quaternion = mo.basis.orthonormalized().get_rotation_quaternion()
						max_jump_old = maxf(max_jump_old, rad_to_deg(qo0.angle_to(qo1)))
				for vi in range(0, nv, stride):
					var v := verts[vi]
					var b0 := c0[vi * 4]; var b1 := c0[vi * 4 + 1]; var w0 := float(c0[vi * 4 + 2]) / 255.0
					var yo := ((cur_old[b0] as Transform3D) * v).y * w0 + ((cur_old[b1] as Transform3D) * v).y * (1.0 - w0)
					if yo < min_y_old: min_y_old = yo
				prev_old = cur_old
		if max_jump_new > 90.0:
			if has_old: warnings.append("%s : saut d'os %.1f° sur %s (commun %.1f°)" % [clip, max_jump_new, jump_bone, max_jump_old])
			else: warnings.append("%s : saut d'os %.1f° sur %s" % [clip, max_jump_new, jump_bone])
		if min_y_new < -0.02:
			if has_old: warnings.append("%s : sous le sol de %.1f cm (commun %.1f cm)" % [clip, -min_y_new * 100.0, maxf(0.0, -min_y_old * 100.0)])
			else: warnings.append("%s : sous le sol de %.1f cm" % [clip, -min_y_new * 100.0])

		var psets: Dictionary = tres.propre_dict.sets
		for gname: String in psets:
			var grp: Array = psets[gname]
			if clip in grp:
				var sibs := []
				for s in grp:
					if str(s) != clip and str(s) not in tres.changed:
						sibs.append(str(s))
				if not sibs.is_empty():
					warnings.append("%s : variantes du groupe '%s' restées communes : %s" % [clip, gname, ", ".join(sibs)])

func _write_lod0_msh(path: String, verts: PackedVector3Array, norms: PackedVector3Array, uvs: PackedVector2Array, c0: PackedByteArray, idx: PackedInt32Array) -> void:
	var nv := verts.size(); var ni := idx.size()
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_buffer("MSH1".to_ascii_buffer())
	f.store_32(1); f.store_32(1)
	f.store_32(nv); f.store_32(ni)
	f.store_buffer(verts.to_byte_array())
	f.store_buffer(norms.to_byte_array())
	f.store_buffer(uvs.to_byte_array())
	var col := PackedByteArray(); col.resize(nv * 4); col.fill(255)
	f.store_buffer(col)
	f.store_buffer(c0)
	f.store_buffer(idx.to_byte_array())
	f.close()

func _all_finite_v3(a: PackedVector3Array) -> bool:
	for v in a:
		if not v.is_finite(): return false
	return true

func _all_finite_v2(a: PackedVector2Array) -> bool:
	for v in a:
		if not v.is_finite(): return false
	return true

func _aabb_of(verts: PackedVector3Array) -> AABB:
	var a := AABB(verts[0], Vector3.ZERO)
	for v in verts: a = a.expand(v)
	return a
