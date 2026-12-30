class_name Editor
extends Node
## Éditeur de cartes : relief, sols, végétation, bâtiments, ouvrages, zones et départs.
const G := ["GRASS", "DRY", "MUD", "ROAD", "FORD", "DEEP", "ROCK", "FIELD", "COBBLE", "SAND", "MARSH", "PATH"]
const BASILICA := 7  # rang du monument, voir plan::kind
const SQUARE := PI / 2  # ponts et quartiers suivent la trame ; le reste tourne au degré
const LINES := [10, 11, 12, 14]  # se posent en ligne, au glisser
const PILES := [11, 12, 14]  # s'empilent, voir map::o::tall
const T := {"ROADS": [["TAR", 0], ["SETT", 1], ["MACADAM", 2]], "RELIEF": [["RAISE", 0], ["LOWER", 1], ["SMOOTH", 2], ["FLAT", 3]], "NATURE": [["TREE0", 0], ["TREE1", 1], ["TREE2", 2], ["TREE3", 3], ["TREE4", 4], ["TREE5", 51], ["TREE6", 52], ["TREE7", 53], ["TREE8", 54], ["TREE9", 55], ["BOULDER", 16], ["HAY", 15]], "BUILDINGS": [["HOUSE", 20], ["NAVE", 21], ["TOWER", 22], ["FACTORY", 23], ["BUNKER", 24], ["STACK", 25], ["WATERTOWER", 26], ["MILL", 27], ["BASILICA", 29]], "TOWN": [["maison", 200], ["ouvrier", 201], ["immeuble", 202], ["commerce", 203], ["ecole", 204], ["public", 205], ["industrie", 206], ["fonderie", 207], ["scierie", 208], ["ferme", 209], ["quarters", 120]], "FACADES": [["FACADE", 130]], "WORKS": [["BRIDGE", 40], ["WALL", 12], ["WIRE", 10], ["SANDBAG", 11], ["HEDGEHOG", 13], ["FENCE", 14], ["LAMP", 17], ["CART", 18], ["FUEL", 19], ["LOGS", 5], ["PLANKS", 6], ["COAL", 7], ["CASTINGS", 8], ["STALL", 9], ["WHEEL0", 31], ["WHEEL1", 32], ["WHEEL2", 33], ["CRATER", 50]], "PORT": [["QUAY", 60], ["PIER", 61], ["CRANE", 62], ["BOLLARD", 63], ["CARGO", 64], ["BARGE", 65], ["BUOY", 66], ["LIGHTHOUSE", 67]], "RULES": [["ZONE0", 100], ["ZONE1", 101], ["ZONE2", 102], ["START", 110]]}
const TABS := [["TERRAIN", ["RELIEF", "SOIL"], "ed_terrain"], ["ROADS", ["ROADS"], "ed_roads"], ["NATURE", ["NATURE"], "ed_nature"], ["BUILD", ["BUILDINGS", "FACADES"], "ed_build"], ["TOWN", ["TOWN"], "ed_town"], ["WORKS", ["WORKS"], "ed_works"], ["PORT", ["PORT"], "ed_port"], ["RULES", ["RULES"], "ed_rules"]]
var cat: Dictionary = JSON.parse_string(ClassDB.class_call_static("Core", "catalog"))  ## modèles par catégorie, noms des quartiers
var main: Node; var core: Object; var w: World3; var data: PackedByteArray; var ui := Control.new(); var tool := ["RELIEF", 0]; var radius := 6.; var force := 12.; var rot := 0.; var opt := {"len": 5, "dep": 3, "floors": 2, "steeple": true, "skin": 0, "roof": 0, "flue": -1, "spans": 5, "rows": 1, "pick": 0, "dens": .5, "wide": 6., "kerb": false, "mark": 0}; var undo := []; var painting := false; var tick := 0.; var brush := MeshInstance3D.new(); var ghost: Ghost; var seed_ := randi() & 255; var laid := Vector3.INF; var cap: SpinBox; var lift := 0.; var first := false; var marks := Node3D.new(); var props := HFlowContainer.new(); var note: Label; var last := Vector3.INF; var dirty := false; var map_name := ""; var name_ed := LineEdit.new(); var save_dlg: Control = null; var testing := false
var tab_btns := {}; var tab_pages := {}; var active_tab := "TERRAIN"
var aimed := PackedInt32Array(); var span := 1; var frame := MultiMeshInstance3D.new()  ## façade choisie [bâtiment, mur, étage, panneau], portée des réglages, cadre affiché
var way := PackedVector2Array(); var draft := Node3D.new(); var draft_mat: ShaderMaterial; var shown := PackedVector2Array()  # route en cours : points posés, ruban d'aperçu
var stale := false; var cost := 0; var fresh := 0  # reconstruction différée : durée de la dernière et heure, en ms
func _init(m: Node, b: PackedByteArray) -> void: main = m; core = m.core; data = b
func _ready() -> void:
	core.ed_open(data); w = World3.new(core); w.dist = 90.; add_child(w); w.rebuild(); w.snap_cam(w.focus); w.ground_mat.set_shader_parameter("grid", 1.); w.add_child(marks); w.add_child(brush); ghost = Ghost.new(core); w.add_child(ghost); w.add_child(frame); w.add_child(draft); draft_mat = w.road_mat.duplicate(); var rm := PlaneMesh.new(); rm.size = Vector2(2, 2); brush.mesh = rm; brush.material_override = Assets.smat("overlay", {"kind": 0}); Snd.music("jeu"); Snd.want = 0.
	frame.material_override = Assets.smat("frame", {}); frame.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; frame.multimesh = MultiMesh.new(); frame.multimesh.transform_format = MultiMesh.TRANSFORM_3D; frame.multimesh.mesh = QuadMesh.new()
	var cl := CanvasLayer.new(); add_child(cl); ui.theme = App.theme; ui.set_anchors_preset(Control.PRESET_FULL_RECT); ui.mouse_filter = Control.MOUSE_FILTER_IGNORE; cl.add_child(ui); _build(); _marks()
## L'outil pose un objet orientable.
func _placing() -> bool: return tool[0] in ["BUILDINGS", "TOWN", "WORKS", "PORT"] and tool[1] != 50
## Active la catégorie demandée dans la barre inférieure.
func open_tab(id: String) -> void:
	active_tab = id
	for k: String in tab_pages: tab_pages[k].visible = k == id
	if id in tab_btns: tab_btns[id].set_pressed_no_signal(true)
func _icon_btn(glyph_k: String, tip_k: String, f: Callable, tg: ButtonGroup = null) -> Button:
	var b := App.button("", f, 48); b.custom_minimum_size = Vector2(48, 44); b.tooltip_text = tip_k
	if tg: b.toggle_mode = true; b.button_group = tg
	var g := Glyph.new(glyph_k, 28); g.set_anchors_and_offsets_preset(Control.PRESET_CENTER); b.add_child(g)
	return b
func _build() -> void:
	map_name = str(JSON.parse_string(ClassDB.class_call_static("Core", "map_info", data)).name)
	# --- Barre de gauche : icônes des catégories + gomme + actions rapides ---
	var lp := PanelContainer.new(); ui.add_child(lp); lp.set_anchors_and_offsets_preset(Control.PRESET_LEFT_WIDE)
	lp.offset_left = 6; lp.offset_top = 6; lp.offset_bottom = -6; lp.offset_right = 76
	var lv := VBoxContainer.new(); lv.add_theme_constant_override("separation", 5); lp.add_child(lv)
	var tg := ButtonGroup.new(); var bg := ButtonGroup.new()
	for td in TABS:
		var id: String = td[0]; var q := _icon_btn(td[2], "ED_TAB_" + id, open_tab.bind(id), tg)
		lv.add_child(q); tab_btns[id] = q
	lv.add_child(HSeparator.new())
	var er := _icon_btn("ed_eraser", "ED_ERASER", func(): _finish(); tool = ["ERASE", 5, "ERASER"]; opt.pick = 0; laid = Vector3.INF; aimed.clear(); _turn(0); _coats(); _props(), bg)
	lv.add_child(er)
	var sp := Control.new(); sp.size_flags_vertical = Control.SIZE_EXPAND_FILL; lv.add_child(sp)
	for r in [["↶", "ED_UNDO", _undo], ["✓", "ED_CHECK", _check], ["💾", "SAVE", _save], ["▶", "ED_TEST", _test], ["✕", "QUIT_MENU", _quit]]:
		var b := App.button(r[0], r[2], 48); b.custom_minimum_size = Vector2(48, 36); b.tooltip_text = r[1]; b.add_theme_font_size_override("font_size", 15); lv.add_child(b)

	# --- Barre en bas de l'écran : outils de la catégorie + paramètres, listes, choix, aperçus ---
	var bp := PanelContainer.new(); ui.add_child(bp)
	bp.anchor_left = 0.0; bp.anchor_right = 1.0; bp.anchor_top = 1.0; bp.anchor_bottom = 1.0
	bp.offset_left = 82; bp.offset_right = -6; bp.offset_top = -184; bp.offset_bottom = -6
	var bh := HBoxContainer.new(); bh.add_theme_constant_override("separation", 10); bp.add_child(bh)

	# Zone gauche du bandeau bas : outils de la catégorie active
	var tsc := ScrollContainer.new(); tsc.size_flags_horizontal = Control.SIZE_EXPAND_FILL; tsc.size_flags_stretch_ratio = 0.95; tsc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; bh.add_child(tsc)
	var host := VBoxContainer.new(); host.size_flags_horizontal = Control.SIZE_EXPAND_FILL; host.add_theme_constant_override("separation", 4); tsc.add_child(host)
	for td in TABS:
		var id: String = td[0]; var page := VBoxContainer.new(); page.size_flags_horizontal = Control.SIZE_EXPAND_FILL; page.add_theme_constant_override("separation", 4); host.add_child(page); tab_pages[id] = page
		for c: String in td[1]:
			page.add_child(App.text("ED_" + c, 13, App.GOLD, true))
			var g := HFlowContainer.new(); g.add_theme_constant_override("h_separation", 4); g.add_theme_constant_override("v_separation", 4); page.add_child(g)
			var l: Array = range(G.size()).map(func(i): return [G[i], i]) if c == "SOIL" else T[c]
			for t in l:
				var q := App.button("ED_" + t[0], func(): _finish(); tool = [c, t[1], t[0]]; opt.pick = 0; laid = Vector3.INF; aimed.clear(); _turn(0); _coats(); _props(), 96)
				q.custom_minimum_size = Vector2(96, 30); q.toggle_mode = true; q.button_group = bg; q.add_theme_font_size_override("font_size", 12); g.add_child(q)
				if c == "RELIEF" and t[1] == 0: q.set_pressed_no_signal(true)
	open_tab("TERRAIN")

	bh.add_child(VSeparator.new())

	# Zone droite du bandeau bas : paramètres, listes, choix, aperçus + messages d'état
	var rv := VBoxContainer.new(); rv.size_flags_horizontal = Control.SIZE_EXPAND_FILL; rv.size_flags_stretch_ratio = 1.35; rv.add_theme_constant_override("separation", 4); bh.add_child(rv)
	var psc := ScrollContainer.new(); psc.size_flags_vertical = Control.SIZE_EXPAND_FILL; psc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; rv.add_child(psc)
	props.size_flags_horizontal = Control.SIZE_EXPAND_FILL; props.add_theme_constant_override("h_separation", 12); props.add_theme_constant_override("v_separation", 6); psc.add_child(props)
	var foot := HBoxContainer.new(); rv.add_child(foot)
	note = App.text("", 13, Color.WHITE); note.size_flags_horizontal = Control.SIZE_EXPAND_FILL; note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; foot.add_child(note)
	var src: String = JSON.parse_string(ClassDB.class_call_static("Core", "map_info", data)).credit
	if src: foot.add_child(App.credit(src))
	_props()
func _props() -> void:
	for c in props.get_children(): c.queue_free()
	if tool[0] in ["RELIEF", "SOIL", "NATURE", "ERASE"]: props.add_child(App.slider(1.5, 30., .5, radius, func(x): radius = x, tr("ED_RADIUS") + " %d"))
	if tool[0] == "ROADS":
		props.add_child(App.slider(3., 12., .5, opt.wide, func(x): opt.wide = x; shown.clear(), tr("ED_WIDE") + " %.1f m"))
		props.add_child(App.check("ED_KERB", opt.kerb, func(on): opt.kerb = on; shown.clear()))
		props.add_child(App.row("ED_MARK", App.choice(range(6).map(func(i): return "ED_MARK%d" % i), opt.mark, func(i): opt.mark = i; shown.clear())))
		var tip := App.text("ED_ROAD_TIP", 12, App.DIM); tip.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; props.add_child(tip)
	if tool[0] == "RELIEF": props.add_child(App.slider(2., 160., 2., force, func(x): force = x, tr("ED_FORCE") + " %d"))
	if tool[0] == "NATURE": props.add_child(App.slider(.1, 1., .05, opt.dens, func(x): opt.dens = x, tr("ED_DENS") + " %d", 100.))
	if _plain():
		props.add_child(App.row("ED_LEN", App.choice(range(2, cat.max[0] + 1), opt.len - 2, func(i): opt.len = i + 2)))
		if tool[1] != 22: props.add_child(App.row("ED_DEP", App.choice([1, 2, 3, 4], opt.dep - 1, func(i): opt.dep = i + 1)))
		props.add_child(App.row("ED_FLOORS", App.choice(range(1, cat.max[1] + 1), opt.floors - 1, func(i): opt.floors = i + 1)))
		if tool[1] == 21: props.add_child(App.check("ED_STEEPLE", opt.steeple, func(on): opt.steeple = on))
	if tool[1] == 40 and tool[0] == "WORKS": props.add_child(App.row("ED_SPANS", App.choice(range(2, 11), opt.spans - 2, func(i): opt.spans = i + 2)))
	if tool[0] == "TOWN":
		var l := OptionButton.new(); for m in _models(): l.add_item(tr("QRT_" + m[0]) if tool[1] == 120 else m[2 if App.opt.lang == "en" else 1])
		l.clip_text = true; l.custom_minimum_size.x = 180; l.selected = opt.pick; l.item_selected.connect(func(i): opt.pick = i; _coats(); _later()); props.add_child(l)
	if tool[1] in PILES: props.add_child(App.row("ED_ROWS", App.choice(range(1, 9), opt.rows - 1, func(i): opt.rows = i + 1)))
	if _shape() >= 0:
		var works: Array = cat.works[_shape()]; props.add_child(App.row("ED_SKIN", _coat("skin", works)))
		if works.is_empty() or _shape() in [6, 7]: var n: String = "HEAD" if _shape() == 6 else "ROOF"; var auto := [] if _plain() else ["AUTO"]; props.add_child(App.row("ED_HEAD" if _shape() == 6 else "ED_ROOF", App.choice(auto + range(3 if _shape() == 7 else 6).map(func(i): return n + str(i)), opt.roof + auto.size(), func(i): opt.roof = i - auto.size())))
		if works.is_empty() and tool[1] != 23: props.add_child(App.row("ED_FLUE", _coat("flue", ["plaster", "stone", "brick", "conc", "iron"])))
	_facade()
	if _placing():
		var h := HBoxContainer.new(); cap = SpinBox.new(); cap.step = rad_to_deg(_step()); cap.max_value = 360. - cap.step; cap.suffix = "°"; cap.value_changed.connect(func(x): rot = deg_to_rad(x))
		for r in [["turn", 1], ["", 0], ["turn_r", -1]]:
			if r[1] == 0: h.add_child(cap); continue
			var b := App.button("", _turn.bind(r[1]), 34); b.custom_minimum_size.y = 32; var g := Glyph.new(r[0], 20); g.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 6); b.add_child(g); h.add_child(b)
		props.add_child(App.row("ED_TURN", h)); _turn(0)
	if tool[0] == "ROADS" or _placing() and (tool[1] in range(20, 29) or tool[1] >= 200 or tool[1] in PILES or tool[1] in [31, 32, 33, 60, 61]): props.add_child(App.check("%s [%s]" % [tr("ED_PILE" if tool[1] in PILES else "MAGNET"), App.label("magnet")], App.opt.magnet, func(on): App.opt.magnet = on; App.store()))
	var tip := App.text(tr("ED_TIP").format({"rl": App.label("rot_l"), "rr": App.label("rot_r"), "s": App.label("save")}), 12, App.DIM); props.add_child(tip)
	# Seule la saisie de texte prend le clavier : les flèches déplacent la vue. Retirer le focus pendant un appui annulerait le clic.
	for c: Control in ui.find_children("*", "Control", true, false): if not c is LineEdit: c.focus_mode = Control.FOCUS_NONE
## Refait la liste une fois terminé le clic qui l'a demandé : la détruire pendant ce clic fait planter Godot.
func _later() -> void: await get_tree().process_frame; await get_tree().process_frame; _props()
## Bâtiment aux cotes libres, dont le matériau et le toit sont toujours dits.
func _plain() -> bool: return tool[0] == "BUILDINGS" and tool[1] < 24
## Type de l'objet à poser (`shape` de Building), -1 s'il n'a pas de matériau à choisir.
func _shape() -> int: return int(_models()[opt.pick][3]) if tool[1] >= 200 else tool[1] - 20 if tool[0] == "BUILDINGS" and tool[1] < 29 else -1
func _coats() -> void: opt.skin = 0 if _plain() else -1; opt.roof = opt.skin; opt.flue = -1
## Liste des matériaux des familles `fams` (toutes si vide), chacun avec sa couleur ; « auto » laisse choisir le jeu.
func _coat(key: String, fams: Array) -> OptionButton:
	var b := OptionButton.new(); if key != "skin" or not _plain(): b.add_item("AUTO", 999)
	for i in cat.materials.size():
		var m: Dictionary = cat.materials[i]; if fams and m.fam not in fams: continue
		var g := Image.create_empty(14, 14, false, Image.FORMAT_RGB8); g.fill(Color(m.rgb)); b.add_icon_item(ImageTexture.create_from_image(g), m["en" if App.opt.lang == "en" else "fr"], i)
	b.selected = maxi(0, b.get_item_index(opt[key] if opt[key] >= 0 else 999)); b.clip_text = true; b.custom_minimum_size.x = 150; b.item_selected.connect(func(i): Snd.ui("click"); var c := b.get_item_id(i); opt[key] = -1 if c == 999 else c); return b
## Plus petit pas de rotation de l'outil courant.
func _step() -> float: return SQUARE if tool[1] in [40, 120] else PI / 180
func _turn(n: int, fine := false) -> void:
	rot = fposmod(snappedf(rot, SQUARE) + n * SQUARE, TAU) if _step() == SQUARE else Ghost.turn(rot, n, fine or n == 0); if is_instance_valid(cap): cap.value = roundi(rad_to_deg(rot)) % 360
## Objet que l'outil courant poserait en `g` : arguments de `Core.ed_add`.
func _item(g: Vector3, a: float) -> Array:
	var k: int = tool[1]; var v := 3; var u := 0
	if k >= 200: k = 28; v = int(_models()[opt.pick][0]); u = seed_
	elif k == 120: v = opt.pick; u = seed_
	elif k == 29: v = BASILICA
	elif k == 40: v = opt.spans
	elif k in PILES: v = 0; u = opt.rows - 1
	elif _plain(): v = opt.len & 15 | opt.len >> 4 << 7 | mini(opt.floors, 7) << 4 | (opt.floors << 8 if opt.floors > 7 else 0) | ((opt.dep << 16) if tool[1] != 22 else 0) | ((1 << 20) if tool[1] == 21 and opt.steeple else 0)
	if _shape() >= 0: u |= opt.skin + 1 << 8 | opt.roof + 1 << 16 | opt.flue + 1 << 24  # voir Put::add
	lift = 0.
	if App.opt.magnet: var q: Vector4 = core.ed_snug(k, g, a, v, u); g = Vector3(q.x, 0, q.z); a = q.w; lift = q.y; v = 1 if lift > 0. else v
	return [k, g.x, g.z, a, v, u]
## Réglages de la façade choisie, et cadre autour de ce qu'ils couvrent.
func _facade() -> void:
	var d: Dictionary = JSON.parse_string(core.ed_wall(aimed, span)) if tool[0] == "FACADES" and aimed else {}; var l: Array = d.get("quads", []); frame.multimesh.instance_count = l.size()
	for i in l.size(): var q: Array = l[i]; var b := Basis(Vector3.UP, q[3]); frame.multimesh.set_instance_transform(i, Transform3D(b * Basis.from_scale(Vector3(q[4], q[5], 1)), Vector3(q[0], q[1] + q[5] / 2., q[2]) + b.z * .2))
	if tool[0] != "FACADES": return
	if l.is_empty(): var h := App.text("ED_FACADE_TIP", 13); props.add_child(h); return
	props.add_child(App.text(tr("ED_AT").format({"f": aimed[2] + 1, "p": aimed[3] + 1, "n": int(d.n)}) if d.n else tr("ED_GABLE"), 14, App.GOLD)); props.add_child(App.row("ED_SPAN", App.choice(range(5).map(func(i): return "SPAN%d" % i), span, func(i): span = i; _later())))
	var lang := "en" if App.opt.lang == "en" else "fr"; var own := func(t: String) -> String: return "%s (%s)" % [tr("ED_OWN"), t] if t else tr("ED_OWN")
	var pick := func(t: String, what: int, items: Array, now: int) -> void:  # items : [code, nom] ; le premier rend l'origine
		var at := items.find_custom(func(q): return int(q[0]) == now); props.add_child(App.row(t, App.choice(items.map(func(q): return q[1]), maxi(at, 0), func(i): _dress(what, int(items[i][0])))))
	if span > 0: var m: Array = cat.materials; pick.call("ED_SKIN", 0, [[255, own.call(m[d.base][lang])]] + range(m.size()).map(func(i): return [i, m[i][lang]]), d.skin)
	if d.n: pick.call("ED_PANEL", 1, [[0, own.call("")]] + cat.panels.map(func(c): return [c, "PANEL_" + char(c)]), d.panel)
	if d.n and span == 1:
		pick.call("ED_SIGN", 2, [[0, own.call("")], [255, "ED_NOSIGN"]] + cat.signs, d.sign)
		var te := LineEdit.new(); te.placeholder_text = tr("ED_SIGN_PH"); te.text = d.get("text", ""); te.max_length = 40; te.custom_minimum_size.x = 135
		var apply := func(t: String) -> void:
			var s := t.strip_edges(); if s == d.get("text", ""): return
			_sign_text(s)
		te.text_submitted.connect(func(t): apply.call(t); te.release_focus()); te.focus_exited.connect(func(): apply.call(te.text))
		props.add_child(App.row("ED_SIGN_TXT", te))
	props.add_child(App.button("ED_RESET", _dress.bind(3, 0)))
func _dress(what: int, v: int) -> void:
	_push(); var ok: bool = core.ed_dress(aimed, span, what, v); _place(ok); _later()
func _sign_text(t: String) -> void:
	_push(); var ok: bool = core.ed_sign_text(aimed, span, t.strip_edges()); _place(ok); _later()
func _aim(p: Vector2) -> void: aimed = core.ed_wall_at(w.cam.project_ray_origin(p), w.cam.project_ray_normal(p)); note.text = ""; _props()
func _models() -> Array: return cat.quarters if tool[1] == 120 else cat.cats[tool[2]]
func _push() -> void: undo.append(core.ed_bytes()); dirty = true; while undo.size() > 40 or undo.size() > 4 and undo.size() * undo[-1].size() > 400_000_000: undo.pop_front()
func _undo() -> void:
	if way: way.remove_at(way.size() - 1)
	elif undo:
		core.ed_open(undo.pop_back()); w.refresh_ground(); w.roads(); w.refresh_signs(); _marks()
		if aimed: _props()
func _check() -> void: var l: PackedStringArray = core.ed_check(); note.modulate = Color("9fe08a") if l.is_empty() else Color("ffb08a"); note.text = tr("CHK_OK") if l.is_empty() else "\n".join(Array(l).map(func(k): return "• " + tr(k)))
func _path() -> String: return "user://maps/%s.rtsmap" % App.clean(map_name)
func _close_save_dlg() -> void:
	if is_instance_valid(save_dlg): save_dlg.queue_free(); save_dlg = null
func _commit_save(n: String) -> void:
	var clean_n := n.strip_edges()
	if clean_n != "": map_name = clean_n
	core.ed_name(map_name)
	_close_save_dlg()
	_finish(); _check(); var f := FileAccess.open(_path(), FileAccess.WRITE); if f: f.store_buffer(core.ed_bytes()); f.close(); dirty = false; note.text += "\n" + tr("SAVED") + " : " + map_name
func _save() -> void:
	if is_instance_valid(save_dlg): _close_save_dlg(); return
	var veil := ColorRect.new(); veil.color = Color(0, 0, 0, .55); veil.set_anchors_preset(Control.PRESET_FULL_RECT); ui.add_child(veil); save_dlg = veil
	var cc := CenterContainer.new(); cc.set_anchors_preset(Control.PRESET_FULL_RECT); veil.add_child(cc)
	var p := PanelContainer.new(); p.custom_minimum_size.x = 380; cc.add_child(p)
	var vb := VBoxContainer.new(); vb.add_theme_constant_override("separation", 10); p.add_child(vb)
	vb.add_child(App.text("SAVE", 22, App.GOLD, true))
	name_ed = LineEdit.new(); name_ed.text = map_name; name_ed.max_length = 40; name_ed.placeholder_text = tr("NAME")
	name_ed.text_submitted.connect(func(t): _commit_save(t))
	vb.add_child(name_ed)
	var hb := HBoxContainer.new(); vb.add_child(hb)
	var ok_b := App.button("SAVE", func(): _commit_save(name_ed.text)); ok_b.size_flags_horizontal = Control.SIZE_EXPAND_FILL; hb.add_child(ok_b)
	var cn_b := App.button("CANCEL", _close_save_dlg); cn_b.size_flags_horizontal = Control.SIZE_EXPAND_FILL; hb.add_child(cn_b)
	name_ed.grab_focus(); name_ed.select_all()
func _test() -> void:
	_finish()
	if core.ed_check().size(): _check(); return
	_commit_save(map_name); var b: PackedByteArray = core.ed_bytes(); core.solo(App.opt.name); core.use_map(b); core.edit_lobby(JSON.stringify({"slot": 1, "kind": 2, "team": 1, "level": 5, "size": 100})); core.start(randi()); testing = true
func _quit() -> void:
	if is_instance_valid(save_dlg): _close_save_dlg(); return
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
	var r: float = radius if tool[0] in ["RELIEF", "SOIL", "NATURE", "ERASE"] else opt.wide / 2. if tool[0] == "ROADS" else 3.; brush.visible = g.y > -100. and tool[0] != "FACADES"; brush.position = g + Vector3.UP * .2; brush.scale = Vector3(r, 1, r)
	ghost.visible = brush.visible and _placing() and g.distance_to(laid) > 1.5 and get_viewport().gui_get_hovered_control() == null; if not ghost.visible: return
	laid = Vector3.INF; var i := _item(g, rot); ghost.pick(i[0], i[4], i[5]); brush.visible = false; g = Vector3(i[1], 0, i[2]); var p := Ghost.snap(g, i[3] if i[0] < 29 else 0.) if (i[0] in range(20, 29) or i[0] == 40 or i[0] == 29) or i[0] == 120 else g
	var gy := -1.1 if i[0] in [31, 32, 33, 60, 61, 65, 66] else maxf(core.ground_y(p.x, p.z) + lift, 0.15 if i[0] in [62, 63, 64, 67] else -100.)
	ghost.put([[Vector3(p.x, gy, p.z), i[3]]], core.callv("ed_can", i))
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
			var l := [g]; var a := rot
			if last != Vector3.INF:  # ligne continue : un élément tous les 2 m, le premier réorienté selon le tracé
				var d := Vector3(g.x - last.x, 0, g.z - last.z); if tool[1] not in LINES or d.length() < 2.: return
				a = atan2(d.x, d.z); l = range(1, int(d.length() / 2.) + 1).map(func(i): return last + d.normalized() * i * 2.)
				if first: core.ed_open(undo[-1]); l.push_front(last)
			first = last == Vector3.INF; last = l[-1]; laid = g; _place(l.map(func(p): return core.callv("ed_add", _item(p, a))).all(func(ok): return ok)); seed_ = randi() & 255; if tool[1] in [29, 120]: w.refresh_ground(); w.roads()  # sol pavé, rues
func _place(ok: bool) -> void: note.modulate = Color("ffb08a"); note.text = "" if ok else tr("ED_BAD"); core.ed_refresh(); w.refresh_signs(); _marks()
## Reconstruit la scène. Pendant un tracé, espace les reconstructions selon leur durée, sensible sur une grande carte.
func _refresh() -> void:
	var t := Time.get_ticks_msec(); stale = painting and t - fresh < cost * 4; if stale: return
	core.ed_refresh(); w.refresh_signs(); fresh = Time.get_ticks_msec(); cost = fresh - t
## Point de route visé, accroché à l'axe d'une route proche.
func _spot(g: Vector3) -> Vector2: var p := Vector2(g.x, g.z).clamp(Vector2.ZERO, Vector2(w.size)); return core.ed_road_snap(p, 6.) if App.opt.magnet else p
## Ajoute un point au tracé ; viser de nouveau le dernier point l'achève.
func _trace(g: Vector3) -> void:
	if g.y < -100.: return
	var p := _spot(g); if way and p.distance_to(way[-1]) < 2.5: _finish()
	else: way.append(p); note.text = ""
func _finish() -> void:
	var l := way; way = PackedVector2Array(); if l.size() < 2: return
	_push(); if not core.ed_road(tool[1], opt.wide / 2., opt.kerb, opt.mark, l): undo.pop_back(); note.modulate = Color("ffb08a"); note.text = "ED_ROAD_BAD"; return
	core.ed_refresh(); w.refresh_ground(); w.roads()
func _draft(g: Vector3) -> void:
	var l := way.duplicate(); if l and g.y > -100. and _spot(g).distance_to(l[-1]) > 1.: l.append(_spot(g))
	if l == shown: return
	shown = l; var fits: bool = l.size() < 2 or core.ed_road_can(opt.wide / 2., opt.kerb, l); draft_mat.set_shader_parameter("tint", Color(.55, .8, .35, .35) if fits else Color(.9, .2, .1, .6)); World3.ribbon(draft, core.road_draft(tool[1], opt.wide / 2., opt.kerb, opt.mark, l) if l.size() > 1 else [], draft_mat)
func _unhandled_input(e: InputEvent) -> void:
	if e is InputEventMouseButton:
		if e.button_index == MOUSE_BUTTON_LEFT and tool[0] == "FACADES":
			if e.pressed: get_viewport().gui_release_focus(); _aim(e.position)
		elif e.button_index == MOUSE_BUTTON_LEFT:
			painting = e.pressed; last = Vector3.INF; tick = .05
			if e.pressed and tool[0] == "ROADS": get_viewport().gui_release_focus(); _trace(w.ground(e.position))
			elif e.pressed: get_viewport().gui_release_focus(); _push(); _paint(w.ground(e.position))
			elif tool[0] == "RELIEF": core.ed_refresh(); _marks()
		elif e.pressed and e.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			if e.shift_pressed: _turn(1 if e.button_index == MOUSE_BUTTON_WHEEL_UP else -1, e.ctrl_pressed)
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
		elif _placing() and App.action(e) in ["rot_l", "rot_r"]: _turn(1 if App.action(e) == "rot_l" else -1, e.ctrl_pressed)
		elif not e.echo: _key(App.action(e))
## Mêmes touches qu'en bataille.
func _key(a: String) -> void:
	match a:
		"home": var l: Array = Array(core.ed_marks()); w.focus = l[0] if l else Vector3(w.size.x, 0, w.size.y) / 2.
		"save": _save()
		"north", "magnet", "hide", "shot":
			var m := w.act(a, ui); if a == "magnet": _props()
			if m: note.modulate = App.DIM; note.text = m
