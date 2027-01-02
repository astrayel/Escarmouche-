class_name Menu
extends Node
## Menu principal, escarmouche, salon LAN, sauvegardes, replays ; une bataille d'IA tourne en fond.
var main: Node; var core: Object; var msg := ""; var bg: Object = ClassDB.instantiate("Core"); var w: World3; var ui := Control.new(); var page: Control; var on_lobby := Callable(); var t_find := 0.; var find_list: VBoxContainer; var chat_log: RichTextLabel; var maps := []; var bg_ok := false; var sig := ""; var hold_name := ""; var rnd := 2
## Réglages du générateur : [clé, min, max, pas, libellés éventuels].
const CITY := 37  # rang de « Ville », après 0 à 36 quartiers
var GEN := [["biome", 0, 2, 1, ["BIOME_0", "BIOME_1", "BIOME_2"]], ["rivers", 0, 8, 1], ["hills", 0, 6, .1], ["mountains", 0, 6, .1], ["forest", 0, 6, .1], ["villages", 0, 50, 1], ["industry", 0, 24, 1], ["towns", 0, CITY, 1, range(CITY).map(func(i): return str(i)) + ["GEN_CITY"]], ["ruins", 0, 6, .1], ["trenches", 0, 8, 1]]
func _init(m: Node, s: String) -> void: main = m; core = m.core; msg = s
func _ready() -> void:
	var cl := CanvasLayer.new(); add_child(cl); ui.theme = App.theme; ui.set_anchors_preset(Control.PRESET_FULL_RECT); cl.add_child(ui); Snd.quiet(); Snd.music("menu"); maps = App.files("res://maps", ".rtsmap"); _again(); home()
func _process(dt: float) -> void:
	if bg_ok: bg.advance(dt); w.yaw += dt * .025; w.frame(dt, bg.events())
	if bg_ok and Engine.get_process_frames() % 600 == 0 and JSON.parse_string(bg.hud()).winner != 255: bg_ok = false; w.queue_free(); bg.quit(); _again()
	for n: Array in core.advance(dt):
		match n[0]:
			"start":
				bg.quit(); if core.begin(): main.game(core.saved_marks())
				else: main.menu("ERR_START")
				return
			"lobby", "map": if on_lobby.is_valid(): on_lobby.call()
			"chat": if chat_log: chat_log.append_text("[color=#e0a94a]%s[/color] : %s\n" % [n[1].replace("[", "("), n[2].replace("[", "(")])
			"lost", "kicked": msg = "ERR_LOST" if n[0] == "lost" else "ERR_KICKED"; home()
			"refused": msg = "ERR_REFUSED_%s" % n[1]; home()
	t_find -= dt; if find_list and t_find < 0.: t_find = .7; _found()
func _again() -> void:
	bg.demo(FileAccess.get_file_as_bytes(maps[randi() % 6]), 0, 70, randi() % 1000)
	for i in 3: bg.advance(.01)
	bg.begin(); w = World3.new(bg); w.dist = 40.; add_child(w); w.rebuild(); bg_ok = true; var z: Array = JSON.parse_string(bg.hud()).zones; if z: w.snap_cam(Vector3(z[0][1], 0, z[0][2]))

func _page(title: String, wd := 0, left := false) -> VBoxContainer:
	if page: page.queue_free()
	on_lobby = Callable(); find_list = null; chat_log = null; core.search(false); var p := PanelContainer.new(); page = p; ui.add_child(p); var v := VBoxContainer.new(); p.add_child(v); v.custom_minimum_size.x = wd
	p.set_anchors_and_offsets_preset(Control.PRESET_CENTER_LEFT if left else Control.PRESET_CENTER); p.grow_vertical = Control.GROW_DIRECTION_BOTH; p.grow_horizontal = Control.GROW_DIRECTION_END if left else Control.GROW_DIRECTION_BOTH
	if left: p.position.x = 70
	v.add_child(App.text(title, 28, App.GOLD, true)); return v
func home() -> void:
	core.quit(); var v := _page("GAME_TITLE", 330, true); v.add_child(App.text("SUBTITLE", 14, App.DIM))
	if msg: var l := App.text(msg, 15, Color("ff8a5a")); l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; v.add_child(l); msg = ""
	for b in [["TUTORIAL", drills], ["SKIRMISH", _skirmish], ["MASS_TITLE", mass_menu], ["LAN", _lan], ["LOAD", _saves], ["REPLAYS", _replays], ["EDITOR", _editor], ["UNIT_CREATOR", _sub.bind(UnitEditor)], ["OPTIONS", _sub.bind(Options)], ["HELP", _sub.bind(Help)], ["QUIT", func(): get_tree().quit()]]: v.add_child(App.button(b[0], b[1]))
	v.add_child(main.maj.button()); v.add_child(App.text(main.maj.label(), 12, App.DIM))
const MassBattle := preload("res://scripts/mass.gd")

func mass_menu(index := 0, count := 10000, seed_value := 42, side_a := -1, previous := PackedInt32Array(), terrain := "", failed := false) -> void:
	var box := _page("MASS_TITLE",620)
	box.add_child(App.credit("MASS_DESC"))
	var description := App.credit("MASS_DESC_"+str(index))
	var scenario := App.choice(MassBattle.LABELS,index,func(i): description.text = "MASS_DESC_"+str(i),310)
	var paths := [""]
	var names := [tr("MASS_ARENA")]
	for path in _map_list():
		var label := _map_name(path)
		if label.is_empty(): continue
		paths.append(path)
		names.append(label+"  ·  "+path.get_file().get_basename()+(" ★" if path.begins_with("user://") else ""))
	var choose_map := func(i):
		scenario.disabled = i>0
		description.text = "MASS_TERRAIN" if i>0 else "MASS_DESC_"+str(scenario.selected)
	var terrain_box := App.choice(names,maxi(0,paths.find(terrain)),choose_map,345)
	terrain_box.name = "BattleMap"
	terrain_box.fit_to_longest_item = false
	terrain_box.clip_text = true
	box.add_child(App.row("MASS_MAP",terrain_box))
	box.add_child(App.row("MASS_CASE",scenario))
	box.add_child(description)
	choose_map.call(terrain_box.selected)
	if side_a<0: side_a = count/2
	var camps := GridContainer.new()
	camps.columns = 2
	camps.add_theme_constant_override("h_separation",24)
	var sides: Array[SpinBox] = []
	var show_sides := func(i):
		for j in sides.size(): sides[j].get_parent().visible = j<i+2
	var number := App.choice(range(2,9),maxi(0,previous.size()-2),show_sides,140)
	number.name = "CampCount"
	box.add_child(App.row("MASS_CAMPS",number))
	for i in 8:
		var field := SpinBox.new()
		field.name = "Side"+char(65+i)
		field.min_value = 1
		field.max_value = 2147483647
		field.value = previous[i] if previous.size()>i else (count-side_a if i==1 else side_a)
		field.custom_minimum_size.x = 150
		sides.append(field)
		var entry := App.row(tr("MASS_CAMP") % char(65+i),field)
		entry.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		camps.add_child(entry)
	box.add_child(camps)
	show_sides.call(number.selected)
	var presets := HBoxContainer.new()
	presets.alignment = BoxContainer.ALIGNMENT_CENTER
	for n in [100,1000,2500,5000,10000]:
		presets.add_child(App.button(str(n),func():
			for field in sides: field.value = n
		))
	box.add_child(App.row("MASS_EACH",presets))
	var value := SpinBox.new()
	value.max_value = 2147483647
	value.value = seed_value
	value.custom_minimum_size.x = 180
	box.add_child(App.row("MASS_SEED",value))
	if failed: box.add_child(App.text("MASS_NO_ROOM",14,Color("ffac8c")))
	box.add_child(App.button("MASS_PREPARE",func():
		value.apply()
		var roster := PackedInt32Array()
		var total := 0
		for i in number.selected+2:
			sides[i].apply()
			total += int(sides[i].value)
			roster.append(int(sides[i].value))
		bg.quit()
		main.swap(MassBattle.new(main,scenario.selected,total,int(value.value),roster[0],roster,paths[terrain_box.selected]))
	))
	box.add_child(App.button("BACK",home))

## Entraînement : bataille guidée, puis une leçon par unité.
func drills() -> void:
	var v := _page("TUTORIAL", 890); v.add_child(App.button("TUTO_BASE", main.tutorial)); v.add_child(App.text("TUTO_UNITS", 15, App.DIM)); var all := HFlowContainer.new(); all.add_theme_constant_override("h_separation", 24); all.add_theme_constant_override("v_separation", 12); v.add_child(all)
	for c: String in Tip.CAT:
		var l := range(Rules.units.size()).filter(func(k): return not Rules.units[k].get("custom", false) and Tip.cat(Rules.units[k]) == c); if l.is_empty(): continue
		var g := VBoxContainer.new(); all.add_child(g); g.add_child(App.text("CAT_" + c, 16, Color(Tip.CAT[c]), true)); var r := HBoxContainer.new(); r.add_theme_constant_override("separation", 2); g.add_child(r)
		for k: int in l: var b := VBoxContainer.new(); r.add_child(b); var i := Game._pic(k, "✓" if Rules.units[k].id in App.opt.learnt else "", 0., 72, main.drill.bind(k)); i.size_flags_horizontal = Control.SIZE_SHRINK_CENTER; b.add_child(i); var n := App.text("U_" + Rules.units[k].id, 12); n.custom_minimum_size.x = 94; n.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; n.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; b.add_child(n)
	v.add_child(App.button("BACK", home))
func _sub(c: Variant) -> void: page.queue_free(); page = c.new(); page.closed.connect(home); ui.add_child(page)

func _map_list() -> Array: return maps + App.files("user://maps", ".rtsmap")
func _map_name(p: String) -> String: var i: Variant = JSON.parse_string(ClassDB.class_call_static("Core", "map_info", FileAccess.get_file_as_bytes(p))); return "%s  (%d)" % [i.name, i.players] if i else ""

# ---------------------------------------------------------------- salon
func _skirmish() -> void: core.solo(App.opt.name); core.use_map(FileAccess.get_file_as_bytes(maps[0])); core.edit_lobby(JSON.stringify({"slot": 1, "kind": 2, "team": 1, "level": 5})); _lobby()
func _lobby() -> void:
	var v := _page("LOBBY", 1120); var h := HBoxContainer.new(); v.add_child(h); h.add_theme_constant_override("separation", 24); var left := VBoxContainer.new(); left.custom_minimum_size.x = 690; h.add_child(left); var right := VBoxContainer.new(); right.size_flags_horizontal = Control.SIZE_EXPAND_FILL; h.add_child(right); var bar := HBoxContainer.new(); var err := App.text("", 15, Color("ff8a5a")); sig = ""
	v.add_child(err); v.add_child(bar); bar.add_child(App.button("BACK", home, 160)); on_lobby = func(): _fill_lobby(left, right)
	var l: Dictionary = JSON.parse_string(core.lobby())
	if l.host: bar.add_child(App.button("START", func(): var c: int = core.start(randi()); err.text = "" if c == 0 else "ERR_START_%d" % c, 220))
	if l.port or not l.host:
		chat_log = RichTextLabel.new(); chat_log.bbcode_enabled = true; chat_log.custom_minimum_size = Vector2(0, 110); chat_log.scroll_following = true; v.add_child(chat_log); v.move_child(chat_log, 2); var c := LineEdit.new(); c.placeholder_text = "CHAT_HINT"; c.max_length = 200; v.add_child(c); v.move_child(c, 3); c.text_submitted.connect(func(t): core.chat(t); c.clear())
	_fill_lobby(left, right)
func _ed(d: Dictionary) -> void: core.edit_lobby(JSON.stringify(d)); if on_lobby.is_valid(): on_lobby.call()
func _fill_lobby(left: VBoxContainer, right: VBoxContainer) -> void:
	var txt: String = core.lobby(); if txt == sig: return
	sig = txt; var l: Dictionary = JSON.parse_string(txt); var host: bool = l.get("host", false); var edit: bool = host and not l.get("saved", false); var me := int(l.get("me", 0)); if not "slots" in l: return
	for c in left.get_children() + right.get_children(): c.queue_free()
	var kinds := {"Closed": 0, "Open": 1, "Ai": 2, "Human": 3}; var colors := range(8).map(func(i): return core.color_of(i))
	var fixed: bool = int(l.mode) in [0, 2, 3, 4]
	for i in l.slots.size():
		if i >= int(l.starts) and l.starts > 0: break
		var s: Dictionary = l.slots[i]; var k: int = kinds[s.kind]; var r := HBoxContainer.new(); left.add_child(r); var mineq: bool = i == me; var can: bool = edit or mineq and not l.get("saved", false); var n: Control
		if k == 3: n = App.text(s.name + ("  ✓" if s.ready else ""), 17, colors[int(s.color)].lightened(.4), true)
		else: n = App.choice(["CLOSED", "OPEN", "AI"], k, func(x): _ed({"slot": i, "kind": x})); n.disabled = not host; n.set_item_disabled(0, not edit); n.tooltip_text = s.name
		n.custom_minimum_size.x = 150; r.add_child(n); if k < 2: continue
		var put := func(key: String, x: int) -> void:
			if host: _ed({"slot": i, key: x})
			else: s[key] = x; core.mine(int(s.team), int(s.color), int(s.army), s.ready)
		var cb := OptionButton.new(); for c in 8: var im := Image.create(28, 18, false, Image.FORMAT_RGB8); im.fill(colors[c]); cb.add_icon_item(ImageTexture.create_from_image(im), "")
		cb.selected = int(s.color); cb.item_selected.connect(func(x): put.call("color", x)); cb.disabled = not can; r.add_child(cb); var tm := App.choice(range(8).map(func(x): return tr("TEAM") + " %d" % (x + 1)), int(s.team), func(x): put.call("team", x)); tm.disabled = not can; r.add_child(tm)
		if fixed:
			var hrec: bool = int(l.slots[0].army) == Rules.RECRUIT
			var a := App.choice(range(Rules.RECRUIT + 1).map(func(x): return "ARMY_%d" % x), int(s.army), func(x): put.call("army", x))
			if i > 0:
				if hrec: a.disabled = true
				else: a.set_item_disabled(Rules.RECRUIT, true)
			a.disabled = a.disabled or not can; a.tooltip_text = "ARMY_TIP"; r.add_child(a)
		if k == 2: var a := App.choice(range(10).map(func(x): return tr("LEVEL") + " %d" % (x + 1)), int(s.level) - 1, func(x): put.call("level", x + 1)); a.disabled = not edit; a.tooltip_text = "LEVEL_TIP"; r.add_child(a)
		if k == 3 and host and not mineq: r.add_child(App.button("KICK", func(): core.kick(i)))
		if mineq and not host: r.add_child(App.button("READY" if not s.ready else "NOT_READY", func(): core.mine(int(s.team), int(s.color), int(s.army), not s.ready)))
	if edit and l.starts > 2:
		var hb := HBoxContainer.new(); left.add_child(hb); var each := func(f: Callable) -> void:
			for i in int(l.starts): core.edit_lobby(JSON.stringify(f.call(i).merged({"slot": i})))
			_ed({})
		hb.add_child(App.button("FILL_AI", func(): each.call(func(i): return {"kind": 2} if l.slots[i].kind != "Human" else {}))); hb.add_child(App.button("TWO_TEAMS", func(): each.call(func(i): return {"team": 0 if i < (int(l.starts) + 1) / 2 else 1}))); hb.add_child(App.button("ALL_FREE", func(): each.call(func(i): return {"team": i})))
	left.add_child(HSeparator.new()); var md := App.choice(range(6).map(func(x): return "MODE_%d" % x), int(l.mode), func(x): _ed({"mode": x}), 260); left.add_child(App.row("MODE", md)); var dsc := App.text("MODE_D%d" % l.mode, 14, App.DIM); dsc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; left.add_child(dsc); var ds := [md]
	if fixed: var sl := [60, 100, 200, 300, 500]; var c := App.choice(sl, maxi(0, sl.find(int(l.size))), func(x): _ed({"size": sl[x]}), 260); left.add_child(App.row("ARMY_SIZE", c)); left.add_child(App.text(tr("BUDGET") % l.budget, 14, App.DIM)); ds.append(c)
	else: var c := App.choice(["RICH_0", "RICH_1", "RICH_2"], [300, 600, 1500].find(int(l.res[0])), func(x): _ed({"rich": x}), 260); left.add_child(App.row("RESOURCES", c)); ds.append(c)
	var ml := [0, 20, 40, 60]; var c2 := App.choice(ml.map(func(x): return "∞" if x == 0 else "%d min" % x), maxi(0, ml.find(int(l.minutes))), func(x): _ed({"minutes": ml[x]}), 260); left.add_child(App.row("TIME_LIMIT", c2)); var fg := App.check("FOG", l.fog, func(x): _ed({"fog": x})); var dp := App.check("DEPLOY_ON", l.deploy, func(x): _ed({"deploy": x})); dp.tooltip_text = "DEPLOY_TIP"; var sh := App.choice(range(4).map(func(x): return "SHARE_%d" % x), int(l.share), func(x): _ed({"share": x}))
	for d in ds + [c2, fg, dp, sh]: d.disabled = not edit
	if fixed and l.slots.any(func(s): return s.kind == "Human" and int(s.army) == Rules.RECRUIT): dp.set_pressed_no_signal(true); dp.disabled = true  # recruter exige un déploiement
	var pv: Image = core.preview(PackedByteArray()); var tx := TextureRect.new(); tx.custom_minimum_size = Vector2(370, 290); tx.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; tx.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED; if pv: tx.texture = ImageTexture.create_from_image(pv)
	right.add_child(tx); if l.credit: right.add_child(App.credit(l.credit))
	right.add_child(fg); right.add_child(dp); right.add_child(App.row("SHARE", sh)); if not edit: right.add_child(App.text(l.map, 18))
	if not host: return
	if l.port: right.add_child(App.text(tr("LAN_ADDR") + " " + ", ".join(Array(IP.get_local_addresses()).filter(func(a): return a.count(".") == 3 and not a.begins_with("127.") and not a.begins_with("169.254"))) + " : %d" % l.port, 14, App.DIM))
	if not edit: right.add_child(App.text("SAVED_TIP", 14, App.DIM)); return
	var lst := _map_list(); var nm := lst.map(_map_name); var idx := 0
	for i in nm.size():
		if nm[i].begins_with(l.map + "  ("): idx = i
	if hold_name == l.map: nm.append(l.map); idx = nm.size() - 1
	right.add_child(App.choice(nm, idx, func(i): if i < lst.size(): hold_name = ""; _use(FileAccess.get_file_as_bytes(lst[i]))))
	var rh := HBoxContainer.new(); right.add_child(rh); rh.add_child(App.choice(range(2, 9).map(func(x): return "%d " % x + tr("MAP_PLAYERS").to_lower()), rnd - 2, func(x): rnd = x + 2)); var rb := App.button("RANDOM_MAP", func(): hold_name = tr("RANDOM_NAME") + " %d" % (randi() % 1000); _use(ClassDB.class_call_static("Core", "gen_map", JSON.stringify({"name": hold_name, "players": rnd, "size": [[192, 256, 320], [320, 384, 448], [448, 512, 640], [640, 704, 768]][(rnd - 1) / 2][randi() % 3], "biome": randi() % 3, "mountains": maxf(0., randf_range(-.6, .8)), "industry": randi() % 3, "towns": [0, 1, 2, CITY][randi() % 4], "seed": randi(), "rivers": randi() % 3, "hills": randf(), "forest": randf() * .8, "villages": randi_range(1, 6), "ruins": randf() * .4, "trenches": randi() % 2})))); rb.size_flags_horizontal = Control.SIZE_EXPAND_FILL; rh.add_child(rb)

func _use(b: PackedByteArray) -> void:
	core.use_map(b); if on_lobby.is_valid(): on_lobby.call()

func _lan() -> void:
	var v := _page("LAN", 720); var n := LineEdit.new(); n.text = App.opt.name; n.max_length = 24; n.custom_minimum_size.x = 300; n.text_changed.connect(func(t): App.opt.name = t if t.strip_edges() else "?"); v.add_child(App.row("PLAYER_NAME", n))
	v.add_child(App.button("HOST", _host)); v.add_child(App.button("HOST_SAVE", _list.bind("HOST_SAVE", "user://saves", ".sauv", _host)))
	v.add_child(HSeparator.new()); v.add_child(App.text("FOUND", 18, App.GOLD)); find_list = VBoxContainer.new(); find_list.custom_minimum_size.y = 170; v.add_child(find_list); var h := HBoxContainer.new(); var a := LineEdit.new(); a.placeholder_text = "192.168.1.10"; a.text = App.opt.addr; a.size_flags_horizontal = Control.SIZE_EXPAND_FILL; h.add_child(a); h.add_child(App.button("JOIN", func(): App.opt.addr = a.text; App.store(); _join(a.text.strip_edges()))); v.add_child(h); v.add_child(App.button("BACK", home)); t_find = 0.
func _host(save := "") -> void:
	App.store(); var e: String = core.host(App.opt.name, tr("GAME_OF") % App.opt.name, App.opt.port)
	if e: msg = tr("ERR_HOST") + " " + e; home()
	elif not save: core.use_map(FileAccess.get_file_as_bytes(maps[0])); _lobby()
	elif core.load_lan(App.read(save)): _lobby()
	else: msg = "ERR_FILE"; home()
func _found() -> void:
	var l: Array = JSON.parse_string(core.search(true)); for c in find_list.get_children(): c.queue_free()
	if l.is_empty(): find_list.add_child(App.text("SEARCHING", 15, App.DIM))
	for g in l: var b := App.button("%s — %s — %s" % [g.title, g.map, tr("COME_BACK" if App.opt.back else "RUNNING") if g.live else "%d/%d" % [g.players, g.max]], _join.bind(g.addr)); b.disabled = g.live and not App.opt.back; find_list.add_child(b)
func _join(a: String) -> void:
	if a == "": return
	var e: String = core.join(a, App.opt.name, int(App.opt.back)); if e: msg = tr("ERR_JOIN") + " " + e; home(); return
	var v := _page("CONNECTING", 500); v.add_child(App.button("BACK", home)); on_lobby = func():
		if JSON.parse_string(core.lobby()).get("starts", 0) > 0: _lobby()

# ---------------------------------------------------------------- fichiers
func _list(title: String, dir: String, ext: String, f: Callable) -> void:
	var v := _page(title, 640); var sc := ScrollContainer.new(); sc.custom_minimum_size.y = 420; v.add_child(sc); var b := VBoxContainer.new(); b.size_flags_horizontal = Control.SIZE_EXPAND_FILL; sc.add_child(b); var l := App.files(dir, ext); l.sort_custom(func(x, y): return FileAccess.get_modified_time(x) > FileAccess.get_modified_time(y)); if l.is_empty(): b.add_child(App.text("EMPTY", 16, App.DIM))
	for p: String in l:
		var h := HBoxContainer.new(); var o := App.button(p.get_file().trim_suffix(ext), f.bind(p)); o.size_flags_horizontal = Control.SIZE_EXPAND_FILL; h.add_child(o); var d := App.button("DELETE", func(): pass); h.add_child(d); b.add_child(h)
		d.pressed.connect(func():
			if d.text == "SURE": DirAccess.remove_absolute(p); _list(title, dir, ext, f)
			else: d.text = "SURE")
	v.add_child(App.button("BACK", home))
func _saves() -> void: _list("LOAD", "user://saves", ".sauv", _open.bind(true))
func _replays() -> void: _list("REPLAYS", "user://replays", ".replay", _open.bind(false))
func _open(p: String, save: bool) -> void:
	var b := App.read(p)
	if b and (core.load(b) if save else core.watch(b)): bg.quit(); main.game(core.saved_marks())
	else: msg = "ERR_FILE"; home()
func _editor() -> void:
	var v := _page("EDITOR", 760); var par := {"name": tr("NEW_MAP"), "size": 256, "players": 2, "biome": 0, "mountains": 0., "industry": 1, "towns": 0, "rivers": 1, "hills": .4, "forest": .4, "villages": 3, "ruins": .1, "trenches": 0, "seed": randi() % 100000}
	v.add_child(App.text("ED_GEN", 18, App.GOLD)); var n := LineEdit.new(); n.text = par.name; n.max_length = 40; n.custom_minimum_size.x = 300; n.text_changed.connect(func(t): par.name = t); v.add_child(App.row("MAP_NAME", n)); var sz := [128, 192, 256, 320, 384, 512, 640, 768, 1024, 1280, 1536, 1920, 2304]; v.add_child(App.row("MAP_SIZE", App.choice(sz.map(func(x): return "%d m" % x), 2, func(i): par.size = sz[i], 200))); v.add_child(App.row("MAP_PLAYERS", App.choice(range(2, 9), 0, func(i): par.players = i + 2, 200)))
	for r in GEN: v.add_child(App.row("GEN_" + r[0].to_upper(), App.choice(r[4], 0, func(i): par[r[0]] = i, 200) if r.size() > 4 else App.slider(r[1], r[2], r[3], par[r[0]], func(x): par[r[0]] = x, "%d" if r[3] == 1 else "%.2f")))
	var h := HBoxContainer.new(); v.add_child(h); h.add_child(App.button("GENERATE", func(): _edit(await _make(h.get_child(0), par)))); h.add_child(App.button("OSM_TITLE", _place)); h.add_child(App.button("BLANK", func(): _edit(ClassDB.class_call_static("Core", "ed_blank", par.name, par.size)))); v.add_child(HSeparator.new()); v.add_child(App.text("ED_OPEN", 18, App.GOLD)); var l := _map_list(); var pick := [0]; var o := HBoxContainer.new(); v.add_child(o); var c := App.choice(l.map(_map_name), 0, func(i): pick[0] = i); c.size_flags_horizontal = Control.SIZE_EXPAND_FILL; o.add_child(c); o.add_child(App.button("ED_LOAD", func(): _edit(FileAccess.get_file_as_bytes(l[pick[0]])))); v.add_child(App.button("BACK", home))
## Génère une carte ; `b` l'annonce, une grande demande plusieurs secondes.
func _make(b: Button, par: Dictionary) -> PackedByteArray:
	b.text = "GEN_BUSY"; b.disabled = true; for i in 2: await get_tree().process_frame
	b.disabled = false; return ClassDB.class_call_static("Core", "gen_map", JSON.stringify(par))
func _place() -> void: _sub(Place); page.made.connect(_edit)
func _edit(b: PackedByteArray) -> void: bg.quit(); main.editor(b)
func _exit_tree() -> void: bg.quit()
