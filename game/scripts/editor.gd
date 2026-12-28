class_name Editor
extends Node
## Éditeur de cartes : relief, sols, végétation, bâtiments, ouvrages, zones et départs.
const G := ["GRASS", "DRY", "MUD", "ROAD", "FORD", "DEEP", "ROCK", "FIELD", "COBBLE", "SAND", "MARSH", "PATH"]
const BASILICA := 7  # rang du monument, voir plan::kind
const SQUARE := PI / 2  # bâtiments, ponts et quartiers suivent la trame ; le reste tourne par huitièmes
const T := {"ROADS": [["TAR", 0], ["SETT", 1], ["MACADAM", 2]], "RELIEF": [["RAISE", 0], ["LOWER", 1], ["SMOOTH", 2], ["FLAT", 3]], "NATURE": [["TREE0", 0], ["TREE1", 1], ["TREE2", 2], ["TREE3", 3], ["TREE4", 4], ["BOULDER", 16], ["HAY", 15]], "BUILDINGS": [["HOUSE", 20], ["NAVE", 21], ["TOWER", 22], ["FACTORY", 23], ["BUNKER", 24], ["STACK", 25], ["WATERTOWER", 26], ["MILL", 27], ["BASILICA", 29]], "TOWN": [["maison", 200], ["ouvrier", 201], ["immeuble", 202], ["commerce", 203], ["ecole", 204], ["public", 205], ["industrie", 206], ["fonderie", 207], ["scierie", 208], ["ferme", 209], ["quarters", 120]], "WORKS": [["BRIDGE", 40], ["WALL", 12], ["WIRE", 10], ["SANDBAG", 11], ["HEDGEHOG", 13], ["FENCE", 14], ["LAMP", 17], ["CART", 18], ["FUEL", 19], ["LOGS", 5], ["PLANKS", 6], ["COAL", 7], ["CASTINGS", 8], ["STALL", 9], ["CRATER", 50]], "RULES": [["ZONE0", 100], ["ZONE1", 101], ["ZONE2", 102], ["START", 110]]}
var cat: Dictionary = JSON.parse_string(ClassDB.class_call_static("Core", "catalog"))  ## modèles par catégorie, noms des quartiers
var main: Node; var core: Object; var w: World3; var data: PackedByteArray; var ui := Control.new(); var tool := ["RELIEF", 0]; var radius := 6.; var force := 12.; var rot := 0.; var opt := {"len": 5, "floors": 2, "skin": 0, "roof": 0, "spans": 5, "pick": 0, "dens": .5, "wide": 6., "kerb": false}; var undo := []; var painting := false; var tick := 0.; var brush := MeshInstance3D.new(); var ghost: Ghost; var seed_ := randi() & 255; var laid := Vector3.INF; var cap: Label; var marks := Node3D.new(); var props := VBoxContainer.new(); var note: Label; var last := Vector3.INF; var dirty := false; var name_ed := LineEdit.new(); var testing := false
var way := PackedVector2Array(); var draft := Node3D.new(); var draft_mat: ShaderMaterial; var shown := PackedVector2Array()  # route en cours : points posés, ruban d'aperçu
var stale := false; var cost := 0; var fresh := 0  # reconstruction différée : durée de la dernière et heure, en ms
func _init(m: Node, b: PackedByteArray) -> void: main = m; core = m.core; data = b
func _ready() -> void:
	core.ed_open(data); w = World3.new(core); w.dist = 90.; add_child(w); w.rebuild(); w.snap_cam(w.focus); w.ground_mat.set_shader_parameter("grid", 1.); w.add_child(marks); w.add_child(brush); ghost = Ghost.new(core); w.add_child(ghost); w.add_child(draft); draft_mat = w.road_mat.duplicate(); var rm := PlaneMesh.new(); rm.size = Vector2(2, 2); brush.mesh = rm; brush.material_override = Assets.smat("overlay", {"kind": 0}); Snd.music("jeu"); Snd.want = 0.
	var cl := CanvasLayer.new(); add_child(cl); ui.theme = App.theme; ui.set_anchors_preset(Control.PRESET_FULL_RECT); ui.mouse_filter = Control.MOUSE_FILTER_IGNORE; cl.add_child(ui); _build(); _marks()
## L'outil pose un objet orientable.
func _placing() -> bool: return tool[0] in ["BUILDINGS", "TOWN", "WORKS"] and tool[1] != 50
func _build() -> void:
	var p := PanelContainer.new(); ui.add_child(p); p.set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE); var v := VBoxContainer.new(); v.custom_minimum_size.x = 250; p.add_child(v); v.add_child(App.text("EDITOR", 24, App.GOLD, true)); name_ed.text = JSON.parse_string(ClassDB.class_call_static("Core", "map_info", data)).name; name_ed.max_length = 40; name_ed.text_changed.connect(func(t): core.ed_name(t)); v.add_child(name_ed)
	var sc := ScrollContainer.new(); sc.size_flags_vertical = Control.SIZE_EXPAND_FILL; sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; v.add_child(sc); var b := VBoxContainer.new(); b.size_flags_horizontal = Control.SIZE_EXPAND_FILL; sc.add_child(b); var bg := ButtonGroup.new()
	for c: String in ["RELIEF", "SOIL", "ROADS", "NATURE", "BUILDINGS", "TOWN", "WORKS", "RULES", "ERASE"]:
		b.add_child(App.text("ED_" + c, 15, App.GOLD)); var g := GridContainer.new(); g.columns = 2; b.add_child(g); var l: Array = range(G.size()).map(func(i): return [G[i], i]) if c == "SOIL" else ([["ERASER", 5]] if c == "ERASE" else T[c])
		for t in l: var q := App.button("ED_" + t[0], func(): _finish(); tool = [c, t[1], t[0]]; opt.pick = 0; laid = Vector3.INF; _turn(0); _props(), 118); q.toggle_mode = true; q.button_group = bg; q.add_theme_font_size_override("font_size", 13); g.add_child(q); if c == "RELIEF" and t[1] == 0: q.set_pressed_no_signal(true)
	v.add_child(HSeparator.new()); v.add_child(props); note = App.text("", 14, Color.WHITE); note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; v.add_child(note); var src: String = JSON.parse_string(ClassDB.class_call_static("Core", "map_info", data)).credit; if src: v.add_child(App.credit(src))
	var acts := GridContainer.new(); acts.columns = 2; v.add_child(acts)
	for r in [["ED_UNDO", _undo], ["ED_CHECK", _check], ["SAVE", _save], ["ED_TEST", _test]]: var q := App.button(r[0], r[1], 118); q.add_theme_font_size_override("font_size", 13); q.size_flags_horizontal = Control.SIZE_EXPAND_FILL; acts.add_child(q)
	v.add_child(App.button("QUIT_MENU", _quit))
	_props()
func _props() -> void:
	for c in props.get_children(): c.queue_free()
	if tool[0] in ["RELIEF", "SOIL", "NATURE", "ERASE"]: props.add_child(App.slider(1.5, 30., .5, radius, func(x): radius = x, tr("ED_RADIUS") + " %d"))
	if tool[0] == "ROADS":
		props.add_child(App.slider(3., 12., .5, opt.wide, func(x): opt.wide = x, tr("ED_WIDE") + " %.1f m")); props.add_child(App.check("ED_KERB", opt.kerb, func(on): opt.kerb = on)); var tip := App.text("ED_ROAD_TIP", 13, App.DIM); tip.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; props.add_child(tip)
	if tool[0] == "RELIEF": props.add_child(App.slider(2., 160., 2., force, func(x): force = x, tr("ED_FORCE") + " %d"))
	if tool[0] == "NATURE": props.add_child(App.slider(.1, 1., .05, opt.dens, func(x): opt.dens = x, tr("ED_DENS") + " %d", 100.))
	if tool[0] == "BUILDINGS" and tool[1] < 24:  # les autres sont d'un seul modèle
		props.add_child(App.row("ED_LEN", App.choice(range(2, 11), opt.len - 2, func(i): opt.len = i + 2))); props.add_child(App.row("ED_FLOORS", App.choice(range(1, 8), opt.floors - 1, func(i): opt.floors = i + 1))); props.add_child(App.row("ED_SKIN", App.choice(["SKIN0", "SKIN1", "SKIN2", "SKIN3", "SKIN4", "SKIN5", "SKIN6", "SKIN7"], opt.skin, func(i): opt.skin = i))); props.add_child(App.row("ED_ROOF", App.choice(["ROOF0", "ROOF1", "ROOF2", "ROOF3", "ROOF4", "ROOF5"], opt.roof, func(i): opt.roof = i)))
	if tool[1] == 40 and tool[0] == "WORKS": props.add_child(App.row("ED_SPANS", App.choice(range(2, 11), opt.spans - 2, func(i): opt.spans = i + 2)))
	if tool[0] == "TOWN":
		var l := OptionButton.new(); for m in _models(): l.add_item(tr("QRT_" + m[0]) if tool[1] == 120 else m[2 if App.opt.lang == "en" else 1])
		l.clip_text = true; l.item_selected.connect(func(i): opt.pick = i); props.add_child(l)
	if _placing():
		var h := HBoxContainer.new(); cap = App.text("", 15, App.DIM); cap.custom_minimum_size.x = 44; cap.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		for r in [["turn", 1], ["", 0], ["turn_r", -1]]:
			if r[1] == 0: h.add_child(cap); continue
			var b := App.button("", _turn.bind(r[1]), 38); var g := Glyph.new(r[0], 24); g.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 6); b.add_child(g); h.add_child(b)
		props.add_child(App.row("ED_TURN", h)); _turn(0)
	if tool[0] == "ROADS" or _placing() and (tool[1] in range(20, 29) or tool[1] >= 200): props.add_child(App.check("%s [%s]" % [tr("MAGNET"), App.label("magnet")], App.opt.magnet, func(on): App.opt.magnet = on; App.store()))
	var tip := App.text(tr("ED_TIP").format({"rl": App.label("rot_l"), "rr": App.label("rot_r"), "s": App.label("save")}), 13, App.DIM); tip.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; props.add_child(tip)
	# Seule la saisie de texte prend le clavier : les flèches déplacent la vue. Retirer le focus pendant un appui annulerait le clic.
	for c: Control in ui.find_children("*", "Control", true, false): if not c is LineEdit: c.focus_mode = Control.FOCUS_NONE
## Pas de rotation de l'outil courant ; un monument tourne librement.
func _step() -> float: return SQUARE if tool[1] in [40, 120] or tool[1] >= 20 and tool[1] < 29 or tool[1] >= 200 else PI / 8
func _turn(n: int) -> void:
	rot = fposmod(snappedf(rot, _step()) + n * _step(), TAU); if is_instance_valid(cap): cap.text = "%d°" % roundi(rad_to_deg(rot))
## Objet que l'outil courant poserait en `g` : arguments de `Core.ed_add`.
func _item(g: Vector3, a: float) -> Array:
	var k: int = tool[1]; var v := 3; var u := 0
	if k >= 200: k = 28; v = int(_models()[opt.pick][0]); u = seed_
	elif k == 120: v = opt.pick; u = seed_
	elif k == 29: v = BASILICA
	elif k == 40: v = opt.spans
	elif tool[0] == "BUILDINGS": v = opt.len | opt.floors << 4; u = opt.skin | opt.roof << 4
	if App.opt.magnet: g = core.ed_snug(k, g, a, v, u)
	return [k, g.x, g.z, a, v, u]
func _models() -> Array: return cat.quarters if tool[1] == 120 else cat.cats[tool[2]]
func _push() -> void: undo.append(core.ed_bytes()); dirty = true; while undo.size() > 40 or undo.size() > 4 and undo.size() * undo[-1].size() > 400_000_000: undo.pop_front()
func _undo() -> void:
	if way: way.remove_at(way.size() - 1)
	elif undo: core.ed_open(undo.pop_back()); w.refresh_ground(); w.roads(); _marks()
func _check() -> void: var l: PackedStringArray = core.ed_check(); note.modulate = Color("9fe08a") if l.is_empty() else Color("ffb08a"); note.text = tr("CHK_OK") if l.is_empty() else "\n".join(Array(l).map(func(k): return "• " + tr(k)))
func _path() -> String: return "user://maps/%s.rtsmap" % App.clean(name_ed.text)
func _save() -> void: _finish(); _check(); var f := FileAccess.open(_path(), FileAccess.WRITE); if f: f.store_buffer(core.ed_bytes()); f.close(); dirty = false; note.text += "\n" + tr("SAVED") + " : " + name_ed.text
func _test() -> void:
	_finish()
	if core.ed_check().size(): _check(); return
	_save(); var b: PackedByteArray = core.ed_bytes(); core.solo(App.opt.name); core.use_map(b); core.edit_lobby(JSON.stringify({"slot": 1, "kind": 2, "team": 1, "level": 5, "size": 100})); core.start(randi()); testing = true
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
	w.steer(dt, not _placing(), not painting); var g := w.ground(get_viewport().get_mouse_position())
	_ghost(g)
	if stale: _refresh()
	_draft(g); tick -= dt; if painting and tick <= 0.: tick = .05; _paint(g)
	core.events(); w.frame(dt, [])
## Montre l'objet à poser sous le curseur, sauf sur celui qui vient d'être posé.
func _ghost(g: Vector3) -> void:
	var r: float = radius if tool[0] in ["RELIEF", "SOIL", "NATURE", "ERASE"] else opt.wide / 2. if tool[0] == "ROADS" else 3.; brush.visible = g.y > -100.; brush.position = g + Vector3.UP * .2; brush.scale = Vector3(r, 1, r)
	ghost.visible = brush.visible and _placing() and g.distance_to(laid) > 1.5 and get_viewport().gui_get_hovered_control() == null; if not ghost.visible: return
	laid = Vector3.INF; var i := _item(g, rot); ghost.pick(i[0], i[4], i[5]); brush.visible = false; g = Vector3(i[1], 0, i[2]); var p := Ghost.snap(g) if i[0] in range(20, 41) or i[0] == 120 else g; ghost.put([[Vector3(p.x, core.ground_y(p.x, p.z), p.z), rot]], core.callv("ed_can", i))
func _paint(g: Vector3) -> void:
	if g.y < -100.: return
	match tool[0]:
		"RELIEF": core.ed_brush(tool[1], g.x, g.z, radius, force)
		"SOIL": core.ed_brush(4, g.x, g.z, radius, tool[1]); w.refresh_ground()
		"ROADS": if way and _spot(g).distance_to(way[-1]) > 10.: way.append(_spot(g))  # tracé à main levée
		"ERASE":
			var p := Vector2(g.x, g.z); var road: bool = core.ed_road_snap(p, radius) != p; core.ed_brush(5, g.x, g.z, radius, 0.); _refresh(); _marks()
			if road: w.refresh_ground(); w.roads()
		"NATURE":
			for i in maxi(1, int(radius * radius * .02 * opt.dens * 3)): var a := randf() * TAU; var r := sqrt(randf()) * radius; core.ed_add(tool[1], g.x + cos(a) * r, g.z + sin(a) * r, randf() * TAU, 0, 0)
			_refresh()
		_:
			var step := 2.1 if tool[1] in [10, 11, 12, 14] else INF; if last != Vector3.INF and g.distance_to(last) < step: return
			var a := rot; if last != Vector3.INF: a = atan2(g.x - last.x, g.z - last.z) - PI / 2
			last = g; laid = g; _place(core.callv("ed_add", _item(g, a))); seed_ = randi() & 255; if tool[1] in [29, 120]: w.refresh_ground(); w.roads()  # sol pavé, rues
func _place(ok: bool) -> void: note.modulate = Color("ffb08a"); note.text = "" if ok else tr("ED_BAD"); core.ed_refresh(); _marks()
## Reconstruit la scène. Pendant un tracé, espace les reconstructions selon leur durée, sensible sur une grande carte.
func _refresh() -> void:
	var t := Time.get_ticks_msec(); stale = painting and t - fresh < cost * 4; if stale: return
	core.ed_refresh(); fresh = Time.get_ticks_msec(); cost = fresh - t
## Point de route visé, accroché à l'axe d'une route proche.
func _spot(g: Vector3) -> Vector2: var p := Vector2(g.x, g.z).clamp(Vector2.ZERO, Vector2(w.size)); return core.ed_road_snap(p, 6.) if App.opt.magnet else p
## Ajoute un point au tracé ; viser de nouveau le dernier point l'achève.
func _trace(g: Vector3) -> void:
	if g.y < -100.: return
	var p := _spot(g); if way and p.distance_to(way[-1]) < 2.5: _finish()
	else: way.append(p); note.text = ""
func _finish() -> void:
	var l := way; way = PackedVector2Array(); if l.size() < 2: return
	_push(); if not core.ed_road(tool[1], opt.wide / 2., opt.kerb, l): undo.pop_back(); note.modulate = Color("ffb08a"); note.text = "ED_ROAD_BAD"; return
	core.ed_refresh(); w.refresh_ground(); w.roads()
func _draft(g: Vector3) -> void:
	var l := way.duplicate(); if l and g.y > -100. and _spot(g).distance_to(l[-1]) > 1.: l.append(_spot(g))
	if l == shown: return
	shown = l; var fits: bool = l.size() < 2 or core.ed_road_can(opt.wide / 2., opt.kerb, l); draft_mat.set_shader_parameter("tint", Color(.55, .8, .35, .35) if fits else Color(.9, .2, .1, .6)); World3.ribbon(draft, core.road_draft(tool[1], opt.wide / 2., opt.kerb, l) if l.size() > 1 else [], draft_mat)
func _unhandled_input(e: InputEvent) -> void:
	if e is InputEventMouseButton:
		if e.button_index == MOUSE_BUTTON_LEFT:
			painting = e.pressed; last = Vector3.INF; tick = .05
			if e.pressed and tool[0] == "ROADS": get_viewport().gui_release_focus(); _trace(w.ground(e.position))
			elif e.pressed: get_viewport().gui_release_focus(); _push(); _paint(w.ground(e.position))
			elif tool[0] == "RELIEF": core.ed_refresh(); _marks()
		elif e.pressed and e.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			if e.shift_pressed: _turn(1 if e.button_index == MOUSE_BUTTON_WHEEL_UP else -1)
			else: w.wheel(e)
	elif e is InputEventMouseMotion:
		if e.button_mask & MOUSE_BUTTON_MASK_RIGHT: w.drag(e, true)
		elif e.button_mask & MOUSE_BUTTON_MASK_MIDDLE: w.drag(e, e.shift_pressed)
	elif e is InputEventKey and e.pressed:
		if e.keycode == KEY_Z and e.ctrl_pressed: _undo()
		elif e.keycode == KEY_S and e.ctrl_pressed: _save()
		elif way and e.keycode in [KEY_ENTER, KEY_KP_ENTER]: _finish()
		elif way and e.keycode == KEY_ESCAPE: way.clear()
		elif e.keycode == KEY_ESCAPE: _quit()
		elif not e.echo: _key(App.action(e))
## Mêmes touches qu'en bataille.
func _key(a: String) -> void:
	match a:
		"rot_l", "rot_r": if _placing(): _turn(1 if a == "rot_l" else -1)
		"home": var l: Array = Array(core.ed_marks()); w.focus = l[0] if l else Vector3(w.size.x, 0, w.size.y) / 2.
		"save": _save()
		"north", "magnet", "hide", "shot":
			var m := w.act(a, ui); if a == "magnet": _props()
			if m: note.modulate = App.DIM; note.text = m
