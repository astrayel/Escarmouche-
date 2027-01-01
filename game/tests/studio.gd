extends Node
var main: Node
var failures := 0

func check(ok: bool, what: String) -> void:
	if not ok:
		print("ECHEC ",what)
		failures += 1

func _ready() -> void:
	await get_tree().process_frame
	var e := UnitEditor.new(not "embedded" in OS.get_cmdline_user_args())
	add_child(e)
	await get_tree().process_frame
	check(e.templates.size() == 30,"catalogue")
	if DisplayServer.get_name() != "headless":
		e._open_builtin(e.templates[1])
		e.tabs.current_tab = 2
		for button in e.find_children("*","CheckButton",true,false):
			if button.text == "Agrandir la texture": button.button_pressed = true
		e.canvas.grid.button_pressed = true
		for i in 12: await get_tree().process_frame
		var click := InputEventMouseButton.new()
		click.button_index = MOUSE_BUTTON_LEFT
		click.pressed = true
		click.position = Vector2(e.vp.size)*.5
		var uv := e._uv_at(click.position)
		check(uv.is_finite(),"impact 3D sur le fusilier")
		if uv.is_finite():
			e.canvas.doc.color = Color.MAGENTA
			e._on_preview_input(click)
			check(e.canvas.doc.sample(uv).is_equal_approx(Color.MAGENTA),"trait depuis la caméra")
			e.canvas.restore(false)
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("user://studio.png")
	var variants := PackedStringArray()
	for t in e.templates:
		e._open_builtin(t)
		var data := e._collect_form()
		variants.append(JSON.stringify(data))
		var id := str(t.appearance.costume)
		for key in ["at","squad","class","weapon1","weapon2","time"]:
			check(data.get(key) == t.get(key),id+" "+key+" "+str(data.get(key))+" / "+str(t.get(key)))
		check(data.cost[0] == t.cost[0] and data.cost[1] == t.cost[1],id+" cost")
		for k in t.stats:
			check(data.stats[k] == t.stats[k],id+" "+k+" "+str(data.stats[k])+" / "+str(t.stats[k]))
		check(e.canvas.doc.tree != null and e.tex_model_key == e._current_model_name(),id+" UV")
		for n in [1,2]:
			var preset = data["weapon"+str(n)]
			if not preset or preset == "none": continue
			var w: Dictionary = e.weapons.filter(func(x): return x.id == preset)[0].w
			for key in ["range","dmg","pen","reload","acc"]:
				check(e.controls["w"+str(n)+"_"+key].value == w[key],id+" "+key)
		e.controls.helmet.selected = 1
		e._on_costume_changed()
		check(e.canvas.doc.tree != null and e.tex_model_key == (id if id in ["truck","acar"] else id+"_r"),id+" camp rouge")
	check(ClassDB.class_call_static("Core","load_custom_units",variants) == 30,"chargement des variantes en simulation")
	Rules.units = JSON.parse_string(ClassDB.class_call_static("Core","rules")).units
	for u in Rules.units.slice(Rules.BASE_COUNT):
		var key := "custom_" + str(u.id)
		check(Assets.mesh(key)[0].size() == 4 and Assets.material(key,0) != null,key+" LOD")
	var doc = e.canvas.doc
	var pt := Vector2(.5,.4)
	var pos: Vector2i = doc.pixel(pt)
	var original: Color = doc.image().get_pixelv(pos)
	doc.mark()
	doc.color = Color.RED
	doc.stroke(pt)
	check(doc.image().get_pixelv(pos).r == 1 and doc.image().get_pixelv(pos).a == original.a,"masque préservé")
	check(doc.undo() and doc.image().get_pixelv(pos).is_equal_approx(original),"annuler")
	check(doc.undo(true) and doc.image().get_pixelv(pos).r == 1,"rétablir")
	doc.channel = 2
	doc.mark()
	doc.value = .25
	var normal: Color = doc.image().get_pixelv(doc.pixel(pt))
	doc.stroke(pt)
	var changed: Color = doc.image().get_pixelv(doc.pixel(pt))
	check(normal.r == changed.r and absf(changed.a-.25)<.01,"rugosité")
	var root := Assets.build_export_scene(e.tex_model_key,[],doc.images[0],{},false,doc.images[1])
	var exported := root.find_child("UnitMesh",true,false) as MeshInstance3D
	var mat := exported.material_override as StandardMaterial3D
	check(absf(mat.roughness_texture.get_image().get_pixelv(doc.pixel(pt)).g-.25)<.01,"rugosité glTF")
	root.free()
	var mesh := QuadMesh.new()
	doc.bind_mesh(mesh)
	check(doc.ray_uv(Vector3(0,0,1),Vector3.FORWARD).distance_to(Vector2(.5,.5)) < .01,"rayon UV")
	check(not doc.ray_uv(Vector3(5,5,1),Vector3.FORWARD).is_finite(),"hors modèle")
	var sample := Image.create(6,6,false,Image.FORMAT_RGBA8)
	sample.fill(Color.BLUE)
	for y in 6: sample.set_pixel(3,y,Color.GREEN)
	doc.setup(sample,sample)
	doc.channel = 0
	doc.color = Color.RED
	doc.fill(Vector2.ZERO)
	check(doc.sample(Vector2(.2,.8)) == Color.RED and doc.sample(Vector2(.9,.2)) == Color.BLUE,"remplissage contigu")
	doc.stroke(Vector2.ZERO,true)
	check(doc.sample(Vector2.ZERO) == Color.BLUE,"gomme")
	e.queue_free()
	await get_tree().process_frame
	print("RESULTAT OK" if not failures else "ECHEC STUDIO")
	get_tree().quit(1 if failures else 0)
