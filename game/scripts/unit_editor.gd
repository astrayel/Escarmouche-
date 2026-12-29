class_name UnitEditor
extends PanelContainer
## Atelier professionnel de création d'unités intégré : prévisualisation 3D animée (rotation 360°),
## onglets Identité / Apparence / Armes / Stats / Arcanes (54 pouvoirs via code secret) et import JSON.
signal closed

const COSTUMES := ["rifle", "sabre", "smg", "lmg", "sniper", "grenadier", "sapper", "flamer", "officer", "medic", "cav_sabre", "cav_rifle"]
const HELMETS := ["adrian", "stahlhelm"]
const BUILDINGS := ["barracks", "stable", "hq"]
const SCHOOLS := ["all", "fire", "ice", "storm", "earth", "light", "shadow"]
const SWATCHES := [["Bleu Horizon", "5b7fa6"], ["Feldgrau", "6d7664"], ["Kaki", "7d714f"], ["Forêt", "3e4f39"], ["Garde", "7a2e2e"], ["Nocturne", "2e3038"], ["Or", "c9a24c"], ["Arcane", "5a3d7a"]]

var weapons: Array = []
var powers: Array = []
var magic_unlocked := false
var cur := {}
var list_box := VBoxContainer.new()
var note := Label.new()
var summary_lbl := Label.new()
var magic_box := VBoxContainer.new()
var magic_opt: OptionButton
var magic_desc := Label.new()
var school_filter := "all"
var controls := {}

# Prévisualisation 3D temps réel
var vp: SubViewport
var preview_mi: MultiMeshInstance3D
var preview_cam: Camera3D
var preview_yaw := 0.55
var preview_drag := false
var preview_anim := "idle"
var preview_t := 0.0
var preview_clip := Vector4(0, 1, 0, 1)

func _ready() -> void:
	weapons = JSON.parse_string(ClassDB.class_call_static("Core", "weapon_catalog"))
	powers = JSON.parse_string(ClassDB.class_call_static("Core", "magic_catalog"))
	set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	grow_horizontal = Control.GROW_DIRECTION_BOTH; grow_vertical = Control.GROW_DIRECTION_BOTH
	custom_minimum_size = Vector2(1180, 680)
	_reset_cur()
	_build()
	_refresh_list()
	_sync_form()

func _reset_cur() -> void:
	cur = {
		"format": "escarmouche-unit-v1",
		"id": "custom_" + str(int(Time.get_unix_time_from_system()) % 10000),
		"name": {"fr": "Soldat d'élite", "en": "Elite Trooper"},
		"description": {"fr": "Unité personnalisée.", "en": "Custom unit."},
		"at": "barracks", "squad": 6, "cost": [100, 0], "time": 180,
		"appearance": {"costume": "rifle", "helmet": "adrian", "tint": "", "tint_strength": 0.65, "scale": 1.0},
		"stats": {"hp": 240, "armor": 4, "speed": 300, "sight": 58, "aura": 0, "heal": 0, "mines": 0, "smoke": 0},
		"weapon1": "rifle_std", "weapon2": "none", "magic": null,
	}

func _lang() -> String: return "en" if str(App.opt.lang) == "en" else "fr"

func _build() -> void:
	var root := VBoxContainer.new(); root.add_theme_constant_override("separation", 8); add_child(root)
	var hdr := HBoxContainer.new(); root.add_child(hdr)
	hdr.add_child(App.text("UNIT_CREATOR", 24, App.GOLD, true))
	var sp := Control.new(); sp.size_flags_horizontal = Control.SIZE_EXPAND_FILL; hdr.add_child(sp)
	hdr.add_child(App.button("UC_FOLDER", func(): OS.shell_open(Rules.units_dir())))
	hdr.add_child(App.button("UC_IMPORT", _import_dialog))
	hdr.add_child(App.button("BACK", func(): closed.emit()))

	var body := HBoxContainer.new(); body.size_flags_vertical = Control.SIZE_EXPAND_FILL; body.add_theme_constant_override("separation", 12); root.add_child(body)

	# 1. Colonne gauche : Bibliothèque d'unités
	var left := VBoxContainer.new(); left.custom_minimum_size.x = 210; body.add_child(left)
	left.add_child(App.button("UC_NEW", func(): _reset_cur(); _sync_form()))
	var lsc := ScrollContainer.new(); lsc.size_flags_vertical = Control.SIZE_EXPAND_FILL; lsc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; left.add_child(lsc)
	list_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL; lsc.add_child(list_box)
	left.add_child(App.button("UC_DELETE", _delete_cur))

	# 2. Colonne centrale : Prévisualisation 3D interactive + Résumé tactique
	var mid := VBoxContainer.new(); mid.custom_minimum_size.x = 340; mid.size_flags_vertical = Control.SIZE_EXPAND_FILL; body.add_child(mid)
	var vp_panel := PanelContainer.new(); vp_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL; mid.add_child(vp_panel)
	var vpc := SubViewportContainer.new(); vpc.stretch = true; vpc.size_flags_horizontal = Control.SIZE_EXPAND_FILL; vpc.size_flags_vertical = Control.SIZE_EXPAND_FILL
	vpc.gui_input.connect(_on_preview_input); vp_panel.add_child(vpc)
	vp = SubViewport.new(); vp.own_world_3d = true; vp.msaa_3d = Viewport.MSAA_4X; vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS; vpc.add_child(vp)
	_init_3d_stage()

	var anim_row := HBoxContainer.new(); mid.add_child(anim_row)
	for a in [["Repos", "idle"], ["Course", "run"], ["Visée", "aim"], ["Assaut", "strike"]]:
		var b := App.button(a[0], func(): preview_anim = a[1]; _update_preview_mesh(), 76); b.size_flags_horizontal = Control.SIZE_EXPAND_FILL; anim_row.add_child(b)

	var sum_panel := PanelContainer.new(); mid.add_child(sum_panel)
	summary_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; summary_lbl.add_theme_font_size_override("font_size", 14); summary_lbl.add_theme_color_override("font_color", App.INK); sum_panel.add_child(summary_lbl)

	# 3. Colonne droite : Inspecteur par onglets
	var tabs := TabContainer.new(); tabs.size_flags_horizontal = Control.SIZE_EXPAND_FILL; tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL; body.add_child(tabs)
	var make_tab := func(title: String) -> VBoxContainer:
		var sc := ScrollContainer.new(); sc.name = title; sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; tabs.add_child(sc)
		var vb := VBoxContainer.new(); vb.size_flags_horizontal = Control.SIZE_EXPAND_FILL; vb.add_theme_constant_override("separation", 7); sc.add_child(vb); return vb

	var t_id: VBoxContainer = make_tab.call("Identité")
	var t_gfx: VBoxContainer = make_tab.call("Apparence")
	var t_wep: VBoxContainer = make_tab.call("Armes")
	var t_stat: VBoxContainer = make_tab.call("Stats")
	var t_arc: VBoxContainer = make_tab.call("Arcanes")

	var add_line := func(parent: VBoxContainer, key: String, label_k: String) -> LineEdit:
		var e := LineEdit.new(); e.custom_minimum_size.x = 240; e.text_changed.connect(func(_s): _update_summary()); parent.add_child(App.row(label_k, e)); controls[key] = e; return e
	add_line.call(t_id, "id", "ID")
	add_line.call(t_id, "name_fr", "UC_NAME_FR")
	add_line.call(t_id, "name_en", "UC_NAME_EN")
	add_line.call(t_id, "desc_fr", "UC_DESC_FR")
	add_line.call(t_id, "desc_en", "UC_DESC_EN")
	var at_opt := App.choice(BUILDINGS.map(func(b): return tr("B_" + b)), 0, func(_i): _update_summary(), 240); t_id.add_child(App.row("UC_AT", at_opt)); controls["at"] = at_opt
	var add_spin := func(parent: VBoxContainer, key: String, lbl: String, mn: float, mx: float, st: float, val: float) -> void:
		var s := SpinBox.new(); s.min_value = mn; s.max_value = mx; s.step = st; s.value = val; s.value_changed.connect(func(_v): _update_summary(); _update_preview_mesh()); parent.add_child(App.row(lbl, s)); controls[key] = s
	add_spin.call(t_id, "squad", "UC_SQUAD", 1, 12, 1, 6)
	add_spin.call(t_id, "cost_s", "UC_COST_S", 20, 1000, 10, 100)
	add_spin.call(t_id, "cost_f", "UC_COST_F", 0, 500, 10, 0)

	# Onglet Apparence
	var c_opt := App.choice(COSTUMES.map(func(c): return tr("U_" + c)), 0, func(_i): _update_preview_mesh(), 250)
	t_gfx.add_child(App.row("UC_COSTUME", c_opt)); controls["costume"] = c_opt
	var h_opt := App.choice(["Adrian (Bleu)", "Stahlhelm (Rouge)"], 0, func(_i): _update_preview_mesh(), 250)
	t_gfx.add_child(App.row("UC_HELMET", h_opt)); controls["helmet"] = h_opt
	var tint_row := HBoxContainer.new(); var tint_on := CheckBox.new(); var tint_col := ColorPickerButton.new(); tint_col.custom_minimum_size = Vector2(90, 28); tint_col.color = Color("5b7fa6")
	tint_on.toggled.connect(func(_v): _update_preview_mesh()); tint_col.color_changed.connect(func(_c): tint_on.button_pressed = true; _update_preview_mesh())
	tint_row.add_child(tint_on); tint_row.add_child(tint_col)
	t_gfx.add_child(App.row("UC_TINT", tint_row)); controls["tint_on"] = tint_on; controls["tint_col"] = tint_col
	var sw_row := HBoxContainer.new(); t_gfx.add_child(sw_row)
	for sw in SWATCHES:
		var b := Button.new(); b.text = sw[0].left(3); b.tooltip_text = sw[0]; b.custom_minimum_size = Vector2(46, 28); b.modulate = Color(sw[1])
		b.pressed.connect(func(): tint_on.button_pressed = true; tint_col.color = Color(sw[1]); _update_preview_mesh())
		sw_row.add_child(b)
	add_spin.call(t_gfx, "tint_strength", "Intensité teinte", 0.1, 1.0, 0.05, 0.65)
	add_spin.call(t_gfx, "scale", "UC_SCALE", 0.75, 1.45, 0.05, 1.0)

	# Onglet Armes
	var w_labels := weapons.map(func(w): return "%s (%d dmg, %d m)" % [w[_lang()], int(w.w.dmg), int(w.w.range / 100)])
	var w1 := App.choice(w_labels, 0, func(_i): _update_summary(), 310); t_wep.add_child(App.row("UC_W1", w1)); controls["w1"] = w1
	var w2 := App.choice([tr("UC_NONE")] + w_labels, 0, func(_i): _update_summary(), 310); t_wep.add_child(App.row("UC_W2", w2)); controls["w2"] = w2

	# Onglet Stats
	add_spin.call(t_stat, "hp", "UC_HP", 60, 1500, 10, 240)
	add_spin.call(t_stat, "armor", "UC_ARMOR", 0, 100, 1, 4)
	add_spin.call(t_stat, "speed", "UC_SPEED", 120, 950, 10, 300)
	add_spin.call(t_stat, "sight", "UC_SIGHT", 30, 120, 5, 58)
	add_spin.call(t_stat, "aura", "UC_AURA", 0, 30, 2, 0)
	add_spin.call(t_stat, "heal", "UC_HEAL", 0, 25, 1, 0)
	add_spin.call(t_stat, "mines", "UC_MINES", 0, 12, 1, 0)
	add_spin.call(t_stat, "smoke", "UC_SMOKE", 0, 6, 1, 0)

	# Onglet Arcanes (code secret)
	var sec := LineEdit.new(); sec.placeholder_text = tr("UC_SECRET_PH"); sec.custom_minimum_size.x = 220
	sec.text_changed.connect(func(t: String):
		if not magic_unlocked and ClassDB.class_call_static("Core", "check_secret", t):
			magic_unlocked = true; magic_box.visible = true; note.modulate = Color("c77dff"); note.text = tr("UC_MAGIC_UNLOCKED")
	)
	t_arc.add_child(App.row("UC_SECRET", sec))
	magic_box.visible = false; magic_box.add_theme_constant_override("separation", 6); t_arc.add_child(magic_box)
	var sch := App.choice(SCHOOLS, 0, func(i): school_filter = SCHOOLS[i]; _fill_magic_opt(), 240)
	magic_box.add_child(App.row("UC_MAGIC_SCHOOL", sch))
	magic_opt = OptionButton.new(); magic_opt.custom_minimum_size.x = 300; magic_opt.item_selected.connect(func(_i): _update_magic_desc(); _update_summary())
	magic_box.add_child(App.row("UC_MAGIC_POWER", magic_opt))
	magic_desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; magic_desc.add_theme_color_override("font_color", Color("d8b4fe")); magic_box.add_child(magic_desc)
	_fill_magic_opt()

	# Pied de page
	var foot := HBoxContainer.new(); root.add_child(foot)
	note.size_flags_horizontal = Control.SIZE_EXPAND_FILL; foot.add_child(note)
	foot.add_child(App.button("UC_SAVE", _save_cur, 190))

func _init_3d_stage() -> void:
	if DisplayServer.get_name() == "headless": return
	preview_cam = Camera3D.new(); preview_cam.fov = 26; vp.add_child(preview_cam)
	var sun := DirectionalLight3D.new(); sun.rotation_degrees = Vector3(-36, 52, 0); sun.light_color = Color("ffe0b0"); sun.light_energy = 1.8; vp.add_child(sun)
	var rim := DirectionalLight3D.new(); rim.rotation_degrees = Vector3(-18, -125, 0); rim.light_color = Color("7aa2d8"); rim.light_energy = 0.7; vp.add_child(rim)
	var env := Environment.new(); env.background_mode = Environment.BG_COLOR; env.background_color = Color("18120e"); env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; env.ambient_light_color = Color("a5b4cc"); env.ambient_light_energy = 0.75; env.tonemap_mode = Environment.TONE_MAPPER_ACES; preview_cam.environment = env
	# Socle bois + laiton
	var plinth := MeshInstance3D.new(); var cyl := CylinderMesh.new(); cyl.top_radius = 1.05; cyl.bottom_radius = 1.15; cyl.height = 0.16; plinth.mesh = cyl; plinth.position = Vector3(0, -0.08, 0)
	var pm := StandardMaterial3D.new(); pm.albedo_color = Color("3a2b1e"); pm.roughness = 0.75; plinth.material_override = pm; vp.add_child(plinth)
	preview_mi = MultiMeshInstance3D.new(); vp.add_child(preview_mi)
	Assets.bones("foot"); Assets.bones("horse")

func _on_preview_input(ev: InputEvent) -> void:
	if ev is InputEventMouseButton and ev.button_index == MOUSE_BUTTON_LEFT:
		preview_drag = ev.pressed
	elif ev is InputEventMouseMotion and preview_drag:
		preview_yaw += ev.relative.x * 0.014

func _process(dt: float) -> void:
	if DisplayServer.get_name() == "headless" or preview_mi == null or preview_mi.multimesh == null: return
	preview_t += dt
	if not preview_drag: preview_yaw += dt * 0.35
	var f0 := preview_clip.x; var cnt := maxf(1.0, preview_clip.y); var spd := maxf(0.1, preview_clip.w)
	var ph := fmod(preview_t * spd, 1.0) * cnt
	var a := f0 + floorf(ph); var b := f0 + fmod(floorf(ph) + 1.0, cnt)
	preview_mi.multimesh.set_instance_custom_data(0, Color(a, b, ph - floorf(ph), 0.0))
	var sc := clampf(float(controls.scale.value) if "scale" in controls else 1.0, 0.75, 1.45)
	preview_mi.multimesh.set_instance_transform(0, Transform3D(Basis(Vector3.UP, preview_yaw).scaled(Vector3.ONE * sc), Vector3.ZERO))

func _update_preview_mesh() -> void:
	if DisplayServer.get_name() == "headless" or preview_mi == null or not ("costume" in controls): return
	var cost: String = COSTUMES[controls.costume.selected]
	var hcode := "r" if controls.helmet.selected == 1 else "b"
	var mname := cost + "_" + hcode
	var horse := cost.begins_with("cav_")
	var ms: ArrayMesh = Assets.mesh(mname)[0][0]
	var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.use_custom_data = true; mm.mesh = ms; mm.instance_count = 1
	var base := Color(0.62, 0.22, 0.20, 0.0) if hcode == "r" else Color(0.16, 0.34, 0.78, 0.0)
	if controls.tint_on.button_pressed:
		var tc: Color = controls.tint_col.color
		var ts := clampf(float(controls.tint_strength.value), 0.1, 1.0)
		base = Color(lerpf(base.r, tc.r, ts), lerpf(base.g, tc.g, ts), lerpf(base.b, tc.b, ts), 0.0)
	mm.set_instance_color(0, base)
	preview_mi.multimesh = mm; preview_mi.material_override = Assets.material(mname, 0)
	var clips: Dictionary = Assets.info.horse.clips if horse else Assets.info.foot.clips
	var cname := "ridle" if horse else "idle"
	if horse:
		cname = "rgallop" if preview_anim == "run" else ("sstrike" if preview_anim == "strike" else ("raim" if preview_anim == "aim" else "ridle"))
	else:
		cname = "run" if preview_anim == "run" else ("sstrike" if preview_anim == "strike" else ("aim" if preview_anim == "aim" else "idle"))
	var c: Array = clips.get(cname, clips.values()[0])
	preview_clip = Vector4(float(c[0]), float(c[1]), float(c[2]), float(c[3]) / maxf(1.0, float(c[1])))
	var focus := Vector3(0, 1.35 if horse else 0.95, 0)
	var dist_cam := 6.2 if horse else 3.8
	preview_cam.look_at_from_position(focus + Vector3(0.55, 0.36, 0.85).normalized() * dist_cam, focus)

func _update_summary() -> void:
	if not ("w1" in controls): return
	var w1: Dictionary = weapons[controls.w1.selected].w
	var dps1 := float(w1.dmg) * (float(w1.acc) / 100.0) / maxf(0.1, float(w1.reload) / 10.0)
	var sq := int(controls.squad.value); var hp := int(controls.hp.value)
	var mg_txt := ""
	if magic_unlocked and magic_opt.selected > 0:
		var p: Dictionary = magic_opt.get_item_metadata(magic_opt.selected)
		mg_txt = "\n✦ Sort : %s" % p[_lang()]
	summary_lbl.text = "Escouade ×%d · %d PV totaux\nDPS escouade : %.1f · Portée %d m\nCoût : %d vivres / %d carb.%s" % [sq, sq * hp, dps1 * sq, int(w1.range / 100), int(controls.cost_s.value), int(controls.cost_f.value), mg_txt]

func _fill_magic_opt(select_id := "") -> void:
	magic_opt.clear()
	magic_opt.add_item(tr("UC_NONE")); magic_opt.set_item_metadata(0, "")
	var idx := 1; var pick := 0
	for p in powers:
		if school_filter != "all" and p.school != school_filter: continue
		magic_opt.add_item("[%s] %s" % [p.school, p[_lang()]])
		magic_opt.set_item_metadata(idx, p)
		if p.id == select_id: pick = idx
		idx += 1
	magic_opt.selected = pick
	_update_magic_desc()

func _update_magic_desc() -> void:
	if magic_opt.selected <= 0: magic_desc.text = ""; return
	var p: Dictionary = magic_opt.get_item_metadata(magic_opt.selected)
	var dkey := "desc_" + _lang()
	magic_desc.text = "%s — Recharge %.1f s, portée %d m, rayon %.1f m" % [p.get(dkey, ""), float(p.cooldown) / 10.0, int(p.range / 100), float(p.radius) / 100.0]

func _refresh_list() -> void:
	for c in list_box.get_children(): c.queue_free()
	for dir in [Rules.units_dir()]:
		for path in App.files(dir, ".json"):
			var raw := FileAccess.get_file_as_string(path)
			var parsed: Variant = JSON.parse_string(raw)
			if not (parsed is Dictionary): continue
			var nm: String = parsed.get("name", {}).get(_lang(), parsed.get("id", path.get_file()))
			var b := App.button(nm, func(): cur = parsed; _sync_form(), 190)
			list_box.add_child(b)

func _sync_form() -> void:
	controls.id.text = str(cur.get("id", ""))
	controls.name_fr.text = str(cur.get("name", {}).get("fr", ""))
	controls.name_en.text = str(cur.get("name", {}).get("en", ""))
	controls.desc_fr.text = str(cur.get("description", {}).get("fr", ""))
	controls.desc_en.text = str(cur.get("description", {}).get("en", ""))
	var ap: Dictionary = cur.get("appearance", {})
	controls.costume.selected = maxi(0, COSTUMES.find(str(ap.get("costume", "rifle"))))
	controls.helmet.selected = 1 if str(ap.get("helmet", "adrian")) == "stahlhelm" else 0
	var tint := str(ap.get("tint", ""))
	controls.tint_on.button_pressed = tint.length() >= 6
	if tint.length() >= 6: controls.tint_col.color = Color(tint)
	controls.tint_strength.value = float(ap.get("tint_strength", 0.65))
	controls.scale.value = float(ap.get("scale", 1.0))
	var w1_id := str(cur.get("weapon1", "rifle_std")) if cur.get("weapon1") is String else str(cur.get("weapon1", {}).get("preset", "rifle_std"))
	var w2_id := str(cur.get("weapon2", "none")) if cur.get("weapon2") is String else str(cur.get("weapon2", {}).get("preset", "none"))
	var i1 := 0; var i2 := 0
	for i in weapons.size():
		if weapons[i].id == w1_id: i1 = i
		if weapons[i].id == w2_id: i2 = i + 1
	controls.w1.selected = i1; controls.w2.selected = i2
	controls.at.selected = maxi(0, BUILDINGS.find(str(cur.get("at", "barracks"))))
	controls.squad.value = int(cur.get("squad", 6))
	var st: Dictionary = cur.get("stats", {})
	controls.hp.value = int(st.get("hp", 240)); controls.armor.value = int(st.get("armor", 4))
	controls.speed.value = int(st.get("speed", 300)); controls.sight.value = int(st.get("sight", 58))
	controls.aura.value = int(st.get("aura", 0)) / 100; controls.heal.value = int(st.get("heal", 0))
	controls.mines.value = int(st.get("mines", 0)); controls.smoke.value = int(st.get("smoke", 0))
	var cost: Array = cur.get("cost", [100, 0])
	controls.cost_s.value = int(cost[0]); controls.cost_f.value = int(cost[1]) if cost.size() > 1 else 0
	var mg: Variant = cur.get("magic")
	var mid: String = mg.get("id", "") if mg is Dictionary else ""
	if mid != "": magic_unlocked = true; magic_box.visible = true
	_fill_magic_opt(mid)
	_update_preview_mesh()
	_update_summary()

func _collect_form() -> Dictionary:
	var id := App.clean(controls.id.text).to_lower().replace(" ", "_")
	if id == "": id = "custom_" + str(int(Time.get_unix_time_from_system()) % 10000)
	var w1_id: String = weapons[controls.w1.selected].id
	var w2_id: String = weapons[controls.w2.selected - 1].id if controls.w2.selected > 0 else "none"
	var mg: Variant = null
	if magic_unlocked and magic_opt.selected > 0:
		var p: Dictionary = magic_opt.get_item_metadata(magic_opt.selected)
		mg = {"id": p.id, "cooldown": int(p.cooldown), "power": int(p.power)}
	return {
		"format": "escarmouche-unit-v1",
		"id": id,
		"name": {"fr": controls.name_fr.text.strip_edges(), "en": controls.name_en.text.strip_edges()},
		"description": {"fr": controls.desc_fr.text.strip_edges(), "en": controls.desc_en.text.strip_edges()},
		"at": BUILDINGS[controls.at.selected],
		"squad": int(controls.squad.value),
		"cost": [int(controls.cost_s.value), int(controls.cost_f.value)],
		"time": 180,
		"appearance": {
			"costume": COSTUMES[controls.costume.selected],
			"helmet": HELMETS[controls.helmet.selected],
			"tint": "#" + controls.tint_col.color.to_html(false) if controls.tint_on.button_pressed else "",
			"tint_strength": snappedf(float(controls.tint_strength.value), 0.05),
			"scale": snappedf(float(controls.scale.value), 0.05),
		},
		"stats": {
			"hp": int(controls.hp.value), "armor": int(controls.armor.value),
			"speed": int(controls.speed.value), "sight": int(controls.sight.value),
			"aura": int(controls.aura.value) * 100, "heal": int(controls.heal.value),
			"mines": int(controls.mines.value), "smoke": int(controls.smoke.value),
		},
		"weapon1": w1_id,
		"weapon2": w2_id if w2_id != "none" else null,
		"magic": mg,
	}

func _save_cur() -> void:
	var data := _collect_form()
	var path := Rules.units_dir().path_join(str(data.id) + ".json")
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null: note.modulate = Color("ff8a5a"); note.text = tr("UC_ERR"); return
	f.store_string(JSON.stringify(data, "\t")); f.close()
	cur = data
	var main := get_tree().root.get_node_or_null("Main")
	if main and main.has_method("reload_units"): main.reload_units()
	else: Rules.reload()
	_refresh_list()
	note.modulate = Color("86efac"); note.text = tr("UC_SAVED") % str(data.id)

func _delete_cur() -> void:
	var id := str(cur.get("id", ""))
	if id == "": return
	var path := Rules.units_dir().path_join(id + ".json")
	if FileAccess.file_exists(path): DirAccess.remove_absolute(path)
	Rules.reload(); _reset_cur(); _refresh_list(); _sync_form()
	note.modulate = App.DIM; note.text = tr("UC_DELETED")

func _import_dialog() -> void:
	var fd := FileDialog.new()
	fd.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.json ; Unit JSON"])
	fd.file_selected.connect(func(p: String):
		var raw := FileAccess.get_file_as_string(p)
		var parsed: Variant = JSON.parse_string(raw)
		if parsed is Dictionary and parsed.has("id"):
			var dst := Rules.units_dir().path_join(App.clean(str(parsed.id)) + ".json")
			var f := FileAccess.open(dst, FileAccess.WRITE); if f: f.store_string(raw); f.close()
			cur = parsed; Rules.reload(); _refresh_list(); _sync_form()
			note.modulate = Color("86efac"); note.text = tr("UC_IMPORTED") % str(parsed.id)
		else:
			note.modulate = Color("ff8a5a"); note.text = tr("UC_ERR")
		fd.queue_free()
	)
	add_child(fd); fd.popup_centered(Vector2i(680, 440))
