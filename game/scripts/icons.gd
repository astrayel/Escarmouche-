class_name Icons
## Vignettes des unités, photographiées au premier lancement à partir des modèles du jeu.
static var tex := {}; static var gray := {}  # en gris : troupes d'un autre joueur, dont la couleur diffère
static func make(host: Node) -> void:
	if not tex.is_empty() or DisplayServer.get_name() == "headless": return
	var im := Image.create(4, 4, false, Image.FORMAT_R8); im.fill(Color.WHITE); var white := ImageTexture.create_from_image(im); World3.gset("g_fog", white)
	var vp := SubViewport.new(); vp.size = Vector2i(160, 160); vp.own_world_3d = true; vp.transparent_bg = true; vp.msaa_3d = Viewport.MSAA_4X; host.add_child(vp)
	var cam := Camera3D.new(); cam.fov = 24; vp.add_child(cam); var sun := DirectionalLight3D.new(); sun.rotation_degrees = Vector3(-38, 60, 0); sun.light_color = Color("ffe0b0"); sun.light_energy = 1.7; vp.add_child(sun)
	var e := Environment.new(); e.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; e.ambient_light_color = Color("a5b4cc"); e.ambient_light_energy = .7; e.tonemap_mode = Environment.TONE_MAPPER_ACES; cam.environment = e
	var mi := MultiMeshInstance3D.new(); vp.add_child(mi); Assets.bones("foot")
	for u in Rules.units.size():
		var n: String = ClassDB.class_call_static("Core", "model_of", u, 0); var ms: ArrayMesh = Assets.mesh(n)[0][0]; var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.use_custom_data = true; mm.mesh = ms; mm.instance_count = 1; mm.set_instance_transform(0, Transform3D.IDENTITY); mm.set_instance_color(0, Color(.16, .34, .78, 0)); var fr := 0
		var r: Dictionary = Rules.units[u]; var foot: bool = r["class"] == "foot" and r.get("crew", 0) == 0; var horse: bool = r["class"] == "horse"; var boat: bool = r["class"] == "boat"; var air: bool = r["class"] == "air"
		var tinf := Assets.table_info(n)
		if foot and u > 0 and not tinf.is_empty():
			var l: Array = tinf.sets.get("aim", tinf.sets.get("aimb", []))
			if not l.is_empty() and tinf.clips.has(l[0]): fr = int(tinf.clips[l[0]][0])
		elif u == 8 and not tinf.is_empty():
			var l: Array = tinf.sets.get("cidle_r", [])
			if not l.is_empty() and tinf.clips.has(l[0]): fr = int(tinf.clips[l[0]][0])
		mm.set_instance_custom_data(0, Color(fr, fr, 0, 0)); mi.multimesh = mm; mi.material_override = Assets.material(n, 0)
		var b := Vector3(0, .95 if foot else (1.3 if horse else (.35 if air else (.75 if boat else clampf(r.radius * .008, .45, 1.4)))), .1)
		var d := 4.3 if foot else (7.2 if horse else ((24. if r.id == "bomber" else 17.5) if air else (13.5 + maxf(0., r.radius - 145.) * .15 if boat else 4.4 + maxf(0., r.radius - 70.) * .083)))
		cam.look_at_from_position(b + Vector3(.85, .68 if air else .42, .8).normalized() * d, b)
		vp.render_target_update_mode = SubViewport.UPDATE_ONCE; await RenderingServer.frame_post_draw; var ph := vp.get_texture().get_image(); tex[u] = ImageTexture.create_from_image(ph); ph.adjust_bcs(1., 1., 0.); gray[u] = ImageTexture.create_from_image(ph)
	vp.queue_free()
