class_name Options
extends PanelContainer
## Réglages : image, son, jeu, touches.
signal closed
var tabs := TabContainer.new(); var waiting := ""; var wait_btn: Button
func _ready() -> void:
	set_anchors_and_offsets_preset(PRESET_CENTER); grow_horizontal = GROW_DIRECTION_BOTH; grow_vertical = GROW_DIRECTION_BOTH; var v := VBoxContainer.new(); add_child(v); v.add_child(App.text("OPTIONS", 28, App.GOLD, true)); tabs.custom_minimum_size = Vector2(760, 520); v.add_child(tabs); _fill(); v.add_child(App.button("BACK", func(): App.store(); closed.emit()))
func _tab(n: String) -> VBoxContainer: var s := ScrollContainer.new(); s.name = n; s.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; var v := VBoxContainer.new(); v.size_flags_horizontal = SIZE_EXPAND_FILL; s.add_child(v); tabs.add_child(s); tabs.set_tab_title(tabs.get_tab_count() - 1, n); return v
func _put(k: String, x: Variant) -> void: App.opt[k] = x; App.apply()
func _fill() -> void:
	var cur := tabs.current_tab
	for c in tabs.get_children(): tabs.remove_child(c); c.queue_free()
	var o: Dictionary = App.opt; var q := ["Q_OFF", "Q_LOW", "Q_MED", "Q_HIGH"]; var sel := func(k: String, l: Array) -> OptionButton: return App.choice(l, o[k], func(i): _put(k, i), 200)
	var v := _tab("VIDEO"); var pr := HBoxContainer.new()
	for i in 4: pr.add_child(App.button(["Q_LOW", "Q_MED", "Q_HIGH", "Q_ULTRA"][i], func(): App.opt.merge(App.PRESETS[i], true); App.apply(); _fill()))
	v.add_child(App.row("PRESET", pr)); v.add_child(App.check("FULLSCREEN", o.full, func(x): _put("full", x))); v.add_child(App.check("VSYNC", o.vsync, func(x): _put("vsync", x)))
	var fps := [0, 30, 60, 90, 120, 144, 165, 240]; v.add_child(App.row("FPS_CAP", App.choice(fps.map(func(f): return "∞" if f == 0 else str(f)), maxi(0, fps.find(o.fps)), func(i): _put("fps", fps[i]), 200)))
	v.add_child(App.row("UPSCALE", App.choice(["NATIVE", "FSR 1", "FSR 2.2"], o.upscale, func(x): _put("upscale", x); _fill(), 200)))
	if o.upscale: v.add_child(App.row("SCALE", App.slider(.5, 1., .01, o.scale, func(x): _put("scale", x), "%d %%", 100.))); var tg := [60, 90, 120, 144, 165, 240]; var tc := App.choice(tg, maxi(0, tg.find(o.target)), func(i): _put("target", tg[i]), 200); v.add_child(App.check("ADAPT", o.adapt, func(x): _put("adapt", x))); v.add_child(App.row("TARGET", tc))
	if o.upscale != 2: v.add_child(App.row("MSAA", sel.call("msaa", ["Q_OFF", "×2", "×4", "×8"])))
	v.add_child(App.row("SHADOWS", sel.call("shadows", q)))
	v.add_child(App.row("GRASS", sel.call("grass", q))); v.add_child(App.row("DETAIL", sel.call("detail", ["Q_LOW", "Q_MED", "Q_HIGH"]))); v.add_child(App.row("PARTICLES", sel.call("particles", ["Q_LOW", "Q_MED", "Q_HIGH", "Q_ULTRA"])))
	v.add_child(App.check("SSAO", o.ssao, func(x): _put("ssao", x))); v.add_child(App.check("TILT", o.dof, func(x): _put("dof", x))); v.add_child(App.row("UI_SCALE", App.slider(.8, 1.5, .05, o.ui, func(x): App.opt.ui = x, "%d %%", 100.))); v.add_child(App.text("RELOAD_NOTE", 13, App.DIM))
	v = _tab("AUDIO"); for k in ["master", "music", "sfx"]: v.add_child(App.row("VOL_" + k.to_upper(), App.slider(0., 1., .01, o[k], func(x): _put(k, x), "%d %%", 100.)))
	v.add_child(App.text("SOUND_NOTE", 14, App.DIM)); v.add_child(App.button("OPEN_FOLDER", func(): OS.shell_open(ProjectSettings.globalize_path("user://sons"))))
	v = _tab("GAMEPLAY"); v.add_child(App.row("LANGUAGE", App.choice(["Français", "English"], 0 if o.lang == "fr" else 1, func(i): _put("lang", ["fr", "en"][i]), 200)))
	var n := LineEdit.new(); n.text = o.name; n.max_length = 24; n.custom_minimum_size.x = 260; n.text_changed.connect(func(t): App.opt.name = t if t.strip_edges() else "?"); v.add_child(App.row("PLAYER_NAME", n))
	v.add_child(App.check("EDGE_SCROLL", o.edge, func(x): _put("edge", x))); v.add_child(App.row("SCROLL_SPEED", App.slider(.3, 2.5, .1, o.scroll, func(x): _put("scroll", x), "%d %%", 100.))); v.add_child(App.row("SHAKE", App.slider(0., 1., .05, o.shake, func(x): _put("shake", x), "%d %%", 100.)))
	var au := [0, 2, 3, 5, 10]; v.add_child(App.row("AUTOSAVE_EVERY", App.choice(au.map(func(x): return "Q_OFF" if x == 0 else "%d min" % x), maxi(0, au.find(o.auto)), func(i): _put("auto", au[i]), 200)))
	v = _tab("KEYS"); v.add_child(App.text("KEYS_NOTE", 14, App.DIM)); var g := GridContainer.new(); g.columns = 4; g.add_theme_constant_override("h_separation", 14); v.add_child(g)
	for a: String in App.KEYS:
		var l := App.text(tr("K_CARD") % (int(a.trim_prefix("c")) + 1) + " · " + Tip.title("O_" + Game.CARD[int(a.trim_prefix("c"))]) if a.trim_prefix("c").is_valid_int() else "K_" + a.to_upper(), 14); l.custom_minimum_size.x = 215; l.clip_text = true; g.add_child(l); var b := App.button(App.label(a), func(): pass, 120); b.pressed.connect(func(): waiting = a; wait_btn = b; b.text = "…"); g.add_child(b)
	v.add_child(App.button("KEYS_RESET", func(): App.opt.keys = {}; _fill())); tabs.current_tab = maxi(cur, 0)
func _input(e: InputEvent) -> void:
	if not e is InputEventKey or not e.pressed: return
	if waiting:
		if e.physical_keycode >= KEY_0 and e.physical_keycode <= KEY_9: return  # réservées aux groupes
		if e.keycode != KEY_ESCAPE:
			for a in App.KEYS:
				if a != waiting and App.key(a) == e.physical_keycode: App.opt.keys[a] = App.key(waiting)
			App.opt.keys[waiting] = int(e.physical_keycode)
		waiting = ""; _fill(); get_viewport().set_input_as_handled()
	elif e.keycode == KEY_ESCAPE: App.store(); closed.emit(); get_viewport().set_input_as_handled()
