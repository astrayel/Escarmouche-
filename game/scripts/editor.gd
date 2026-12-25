class_name Editor
extends Node
## Éditeur de cartes : relief, sols, végétation, bâtiments, ouvrages, zones et départs.
const G := ["GRASS", "DRY", "MUD", "ROAD", "FORD", "DEEP", "ROCK", "FIELD", "COBBLE", "SAND", "MARSH", "PATH"]
const T := {"RELIEF": [["RAISE", 0], ["LOWER", 1], ["SMOOTH", 2], ["FLAT", 3]], "NATURE": [["TREE0", 0], ["TREE1", 1], ["TREE2", 2], ["TREE3", 3], ["TREE4", 4], ["BOULDER", 16], ["HAY", 15]], "BUILDINGS": [["HOUSE", 20], ["NAVE", 21], ["TOWER", 22], ["FACTORY", 23], ["BUNKER", 24], ["STACK", 25], ["WATERTOWER", 26], ["MILL", 27]], "WORKS": [["BRIDGE", 40], ["WALL", 12], ["WIRE", 10], ["SANDBAG", 11], ["HEDGEHOG", 13], ["FENCE", 14], ["LAMP", 17], ["CART", 18], ["FUEL", 19], ["CRATER", 50]], "RULES": [["ZONE0", 100], ["ZONE1", 101], ["ZONE2", 102], ["START", 110]]}
var main: Node; var core: Object; var w: World3; var data: PackedByteArray; var ui := Control.new(); var tool := ["RELIEF", 0]; var radius := 6.; var force := 12.; var rot := 0.; var opt := {"len": 5, "floors": 2, "skin": 0, "roof": 0, "spans": 5, "dens": .5}; var undo := []; var painting := false; var tick := 0.; var brush := MeshInstance3D.new(); var marks := Node3D.new(); var props := VBoxContainer.new(); var note: Label; var last := Vector3.INF; var dirty := false; var name_ed := LineEdit.new(); var testing := false
func _init(m: Node, b: PackedByteArray) -> void: main = m; core = m.core; data = b
func _ready() -> void:
	core.ed_open(data); w = World3.new(core); w.dist = 90.; add_child(w); w.rebuild(); w.snap_cam(w.focus); w.ground_mat.set_shader_parameter("grid", 1.); w.add_child(marks); w.add_child(brush); var rm := PlaneMesh.new(); rm.size = Vector2(2, 2); brush.mesh = rm; brush.material_override = Assets.smat("overlay", {"kind": 0}); Snd.music("jeu"); Snd.want = 0.
	var cl := CanvasLayer.new(); add_child(cl); ui.theme = App.theme; ui.set_anchors_preset(Control.PRESET_FULL_RECT); ui.mouse_filter = Control.MOUSE_FILTER_IGNORE; cl.add_child(ui); _build(); _marks()
func _build() -> void:
	var p := PanelContainer.new(); ui.add_child(p); p.set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE); var v := VBoxContainer.new(); v.custom_minimum_size.x = 250; p.add_child(v); v.add_child(App.text("EDITOR", 24, App.GOLD, true)); name_ed.text = JSON.parse_string(ClassDB.class_call_static("Core", "map_info", data)).name; name_ed.max_length = 40; name_ed.text_changed.connect(func(t): core.ed_name(t)); v.add_child(name_ed)
	var sc := ScrollContainer.new(); sc.size_flags_vertical = Control.SIZE_EXPAND_FILL; sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; v.add_child(sc); var b := VBoxContainer.new(); b.size_flags_horizontal = Control.SIZE_EXPAND_FILL; sc.add_child(b); var bg := ButtonGroup.new()
	for c: String in ["RELIEF", "SOIL", "NATURE", "BUILDINGS", "WORKS", "RULES", "ERASE"]:
		b.add_child(App.text("ED_" + c, 15, App.GOLD)); var g := GridContainer.new(); g.columns = 2; b.add_child(g); var l: Array = range(G.size()).map(func(i): return [G[i], i]) if c == "SOIL" else ([["ERASER", 5]] if c == "ERASE" else T[c])
		for t in l: var q := App.button("ED_" + t[0], func(): tool = [c, t[1]]; _props(), 118); q.toggle_mode = true; q.button_group = bg; q.add_theme_font_size_override("font_size", 13); g.add_child(q); if c == "RELIEF" and t[1] == 0: q.set_pressed_no_signal(true)
	v.add_child(HSeparator.new()); v.add_child(props); note = App.text("", 14, Color.WHITE); note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; v.add_child(note); var src: String = JSON.parse_string(ClassDB.class_call_static("Core", "map_info", data)).credit; if src: v.add_child(App.credit(src))
	for r in [["ED_UNDO", _undo], ["ED_CHECK", _check], ["SAVE", _save], ["ED_TEST", _test], ["QUIT_MENU", _quit]]: v.add_child(App.button(r[0], r[1]))
	_props()
func _props() -> void:
	for c in props.get_children(): c.queue_free()
	if tool[0] in ["RELIEF", "SOIL", "NATURE", "ERASE"]: props.add_child(App.slider(1.5, 30., .5, radius, func(x): radius = x, tr("ED_RADIUS") + " %d"))
	if tool[0] == "RELIEF": props.add_child(App.slider(2., 160., 2., force, func(x): force = x, tr("ED_FORCE") + " %d"))
	if tool[0] == "NATURE": props.add_child(App.slider(.1, 1., .05, opt.dens, func(x): opt.dens = x, tr("ED_DENS") + " %d", 100.))
	if tool[0] == "BUILDINGS":
		props.add_child(App.row("ED_LEN", App.choice(range(2, 11), opt.len - 2, func(i): opt.len = i + 2))); props.add_child(App.row("ED_FLOORS", App.choice(range(1, 8), opt.floors - 1, func(i): opt.floors = i + 1))); props.add_child(App.row("ED_SKIN", App.choice(["SKIN0", "SKIN1", "SKIN2", "SKIN3", "SKIN4", "SKIN5"], opt.skin, func(i): opt.skin = i))); props.add_child(App.row("ED_ROOF", App.choice(["ROOF0", "ROOF1", "ROOF2"], opt.roof, func(i): opt.roof = i)))
	if tool[1] == 40 and tool[0] == "WORKS": props.add_child(App.row("ED_SPANS", App.choice(range(2, 11), opt.spans - 2, func(i): opt.spans = i + 2)))
	props.add_child(App.text("ED_TIP", 13, App.DIM))
func _push() -> void: undo.append(core.ed_bytes()); dirty = true; if undo.size() > 40: undo.pop_front()
func _undo() -> void:
	if undo: core.ed_open(undo.pop_back()); w.refresh_ground(); _marks()
func _check() -> void: var l: PackedStringArray = core.ed_check(); note.modulate = Color("9fe08a") if l.is_empty() else Color("ffb08a"); note.text = tr("CHK_OK") if l.is_empty() else "\n".join(Array(l).map(func(k): return "• " + tr(k)))
func _path() -> String: return "user://maps/%s.rtsmap" % App.clean(name_ed.text)
func _save() -> void: _check(); var f := FileAccess.open(_path(), FileAccess.WRITE); if f: f.store_buffer(core.ed_bytes()); f.close(); dirty = false; note.text += "\n" + tr("SAVED") + " : " + name_ed.text
func _test() -> void:
	if core.ed_check().size(): _check(); return
	_save(); var b: PackedByteArray = core.ed_bytes(); core.solo(App.opt.name); core.use_map(b); core.edit_lobby(JSON.stringify({"slot": 1, "kind": 2, "team": 1, "level": 2, "size": 100})); core.start(randi()); testing = true
func _quit() -> void:
	if dirty: dirty = false; note.text = tr("ED_UNSAVED")
	else: main.menu()
func _marks() -> void:
	for c in marks.get_children(): c.queue_free()
	for p: Vector3 in core.ed_marks(): var m := MeshInstance3D.new(); var c := CylinderMesh.new(); c.top_radius = .3; c.bottom_radius = 2.; c.height = 7; m.mesh = c; var s := StandardMaterial3D.new(); s.albedo_color = App.GOLD; s.emission_enabled = true; s.emission = App.GOLD; s.emission_energy_multiplier = .4; m.material_override = s; m.position = p + Vector3.UP * 3.5; marks.add_child(m)
func _process(dt: float) -> void:
	if testing:
		for n: Array in core.advance(dt):
			if n[0] == "start": testing = false; core.begin(); main.game(); return
		return
	var v := Vector2(int(Input.is_physical_key_pressed(KEY_RIGHT)) - int(Input.is_physical_key_pressed(KEY_LEFT)), int(Input.is_physical_key_pressed(KEY_DOWN)) - int(Input.is_physical_key_pressed(KEY_UP))); if v: w.focus += Vector3(v.x, 0, v.y).normalized().rotated(Vector3.UP, w.yaw) * dt * (12. + w.dist)
	var m := get_viewport().get_mouse_position(); var g: Vector3 = core.hit_ground(w.cam.project_ray_origin(m), w.cam.project_ray_normal(m)); brush.visible = g.y > -100.; var r := radius if tool[0] in ["RELIEF", "SOIL", "NATURE", "ERASE"] else 3.; if brush.visible: brush.position = g + Vector3.UP * .2; brush.scale = Vector3(r, 1, r)
	tick -= dt; if painting and tick <= 0. and brush.visible: tick = .05; _paint(g)
	core.events(); w.frame(dt, [])
func _paint(g: Vector3) -> void:
	match tool[0]:
		"RELIEF": core.ed_brush(tool[1], g.x, g.z, radius, force)
		"SOIL": core.ed_brush(4, g.x, g.z, radius, tool[1]); w.refresh_ground()
		"ERASE": core.ed_brush(5, g.x, g.z, radius, 0.); core.ed_refresh(); _marks()
		"NATURE":
			for i in maxi(1, int(radius * radius * .02 * opt.dens * 3)): var a := randf() * TAU; var r := sqrt(randf()) * radius; core.ed_add(tool[1], g.x + cos(a) * r, g.z + sin(a) * r, randf() * TAU, 0, 0)
			core.ed_refresh()
		_:
			var step := 2.1 if tool[1] in [10, 11, 12, 14] else INF; if last != Vector3.INF and g.distance_to(last) < step: return
			var a := rot; if last != Vector3.INF: a = atan2(g.x - last.x, g.z - last.z) - PI / 2
			last = g; var h: bool = tool[0] == "BUILDINGS"; var ok: bool = core.ed_add(tool[1], g.x, g.z, a, (opt.len | opt.floors << 4) if h else (opt.spans if tool[1] == 40 else 3), (opt.skin | opt.roof << 4) if h else 0); note.modulate = Color("ffb08a"); note.text = "" if ok else tr("ED_BAD"); core.ed_refresh(); _marks()
func _unhandled_input(e: InputEvent) -> void:
	if e is InputEventMouseButton:
		if e.button_index == MOUSE_BUTTON_LEFT:
			painting = e.pressed; last = Vector3.INF; tick = 0.
			if e.pressed: _push()
			elif tool[0] == "RELIEF": core.ed_refresh(); _marks()
		elif e.pressed and e.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			var s := 1. if e.button_index == MOUSE_BUTTON_WHEEL_UP else -1.
			if e.shift_pressed: rot += s * PI / 8
			else: w.dist = clampf(w.dist * (1. - s * .13), 12., World3.FAR)
	elif e is InputEventMouseMotion:
		if Input.is_mouse_button_pressed(MOUSE_BUTTON_RIGHT): w.focus += Vector3(-e.relative.x, 0, -e.relative.y).rotated(Vector3.UP, w.yaw) * w.dist * .0011
		elif Input.is_mouse_button_pressed(MOUSE_BUTTON_MIDDLE): w.yaw -= e.relative.x * .005
	elif e is InputEventKey and e.pressed:
		if e.keycode == KEY_Z and e.ctrl_pressed: _undo()
		elif e.keycode == KEY_S and e.ctrl_pressed: _save()
		elif e.keycode == KEY_ESCAPE: _quit()
