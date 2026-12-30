class_name UnitEditor
extends PanelContainer
## Studio 3D natif d'édition d'unités (utilisé à la fois comme application Windows autonome via EscarmoucheUnitEditor.exe
## et depuis le menu principal du jeu). Utilise directement les vrais modèles 3D .msh, animations .bones et shaders du jeu.
signal closed

const COSTUMES := ["rifle", "sabre", "smg", "lmg", "sniper", "grenadier", "sapper", "flamer", "officer", "medic", "cav_sabre", "cav_rifle"]
const HELMETS := ["adrian", "stahlhelm"]
const BUILDINGS := ["barracks", "stable", "hq", "factory", "shipyard", "airfield"]
const SCHOOLS := ["all", "fire", "ice", "storm", "earth", "light", "shadow"]
const EFFECTS := ["blast", "chain", "frost", "heal", "shield", "haste", "stealth", "blink", "fear", "drain", "smoke", "transmute", "quake", "barricade"]
const SWATCHES := [["Bleu", "5b7fa6"], ["Feld.", "6d7664"], ["Kaki", "7d714f"], ["Forêt", "3e4f39"], ["Garde", "7a2e2e"], ["Nuit", "2e3038"], ["Or", "c9a24c"], ["Arc.", "5a3d7a"]]
const SCHOOL_COL := {"fire": "ff6b35", "ice": "67e8f9", "storm": "facc15", "earth": "d97706", "light": "fef08a", "shadow": "a855f7"}

var standalone := false
var weapons: Array = []
var powers: Array = []
var magic_unlocked := false
var cur := {}
var list_box := VBoxContainer.new()
var search_edit: LineEdit
var note := Label.new()
var summary_lbl := Label.new()
var bench_lbl := Label.new()
var magic_box := VBoxContainer.new()
var magic_opt: OptionButton
var magic_desc := Label.new()
var json_edit: TextEdit
var school_filter := "all"
var controls := {}

# Scène 3D temps réel (vrais assets .msh / .bones / shaders)
var vp: SubViewport
var preview_mi: MultiMeshInstance3D
var preview_cam: Camera3D
var preview_sun: DirectionalLight3D
var preview_rim: DirectionalLight3D
var preview_env: Environment
var plinth_mi: MeshInstance3D
var ring_nodes := {}
var fx_root: Node3D
var fx_list: Array = []

var cam_yaw := 0.52
var cam_pitch := 0.34
var cam_dist := 4.4
var cam_pan_y := 0.0
var drag_mode := 0 # 0=none, 1=orbit, 2=pan
var show_squad := false
var squad_form := 0
var show_ranges := false
var ground_mode := 0
var light_mode := 0
var preview_anim := "idle"
var anim_paused := false
var anim_speed := 1.0
var preview_t := 0.0
var preview_clip := Vector4(0, 1, 0, 1)

func _init(is_standalone := false) -> void:
	standalone = is_standalone

func _ready() -> void:
	theme = App.theme
	weapons = JSON.parse_string(ClassDB.class_call_static("Core", "weapon_catalog"))
	powers = JSON.parse_string(ClassDB.class_call_static("Core", "magic_catalog"))
	_load_custom_powers()
	if standalone:
		set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	else:
		set_anchors_and_offsets_preset(Control.PRESET_CENTER)
		grow_horizontal = Control.GROW_DIRECTION_BOTH; grow_vertical = Control.GROW_DIRECTION_BOTH
		custom_minimum_size = Vector2(1380, 780)
	_reset_cur()
	_build()
	_refresh_list()
	_sync_form()

func _custom_powers_path() -> String: return Rules.units_dir().path_join("_custom_powers.json")

func _load_custom_powers() -> void:
	var p := _custom_powers_path()
	if not FileAccess.file_exists(p): return
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(p))
	if not (parsed is Array): return
	for cp in parsed:
		if not (cp is Dictionary) or not cp.has("id"): continue
		var replaced := false
		for i in powers.size():
			if str(powers[i].id) == str(cp.id): powers[i] = cp; replaced = true; break
		if not replaced: powers.append(cp)

func _reset_cur() -> void:
	cur = {
		"format": "escarmouche-unit-v1",
		"id": "unite_" + str(int(Time.get_unix_time_from_system()) % 10000),
		"name": {"fr": "Soldat d'élite", "en": "Elite Trooper"},
		"description": {"fr": "Unité personnalisée.", "en": "Custom unit."},
		"at": "barracks", "squad": 6, "cost": [100, 0], "time": 180,
		"appearance": {
			"costume": "rifle", "helmet": "adrian", "tint": "", "tint_strength": 0.65,
			"wear": 0.0, "scale": 1.0, "scale_xyz": [1.0, 1.0, 1.0],
			"vfx": {"muzzle_color": "#ffd27a", "aura_color": "#e0a94a", "magic_color": "#a78bfa", "trail": "none"},
		},
		"stats": {"hp": 240, "armor": 4, "speed": 300, "sight": 58, "aura": 0, "heal": 0, "mines": 0, "smoke": 0, "aa": 0, "aa_range": 0},
		"weapon1": "rifle_std", "weapon2": null, "magic": null,
	}

func _lang() -> String: return "en" if str(App.opt.lang) == "en" else "fr"

func _build() -> void:
	var root := VBoxContainer.new(); root.add_theme_constant_override("separation", 8); add_child(root)

	# --- BARRE SUPÉRIEURE ---
	var hdr := HBoxContainer.new(); hdr.add_theme_constant_override("separation", 8); root.add_child(hdr)
	hdr.add_child(App.text("ESCARMOUCHE · STUDIO D'UNITÉS 3D" if standalone else tr("UNIT_CREATOR"), 22, App.GOLD, true))
	var sp := Control.new(); sp.size_flags_horizontal = Control.SIZE_EXPAND_FILL; hdr.add_child(sp)
	hdr.add_child(App.button("Dupliquer", _duplicate_cur))
	hdr.add_child(App.button("UC_FOLDER", func(): OS.shell_open(Rules.units_dir())))
	hdr.add_child(App.button("UC_IMPORT", _import_dialog))
	hdr.add_child(App.button("Exporter JSON", _export_dialog))
	hdr.add_child(App.button("UC_SAVE", _save_cur, 150))
	hdr.add_child(App.button("Quitter" if standalone else "BACK", func():
		if standalone: get_tree().quit()
		else: closed.emit()
	))

	var body := HBoxContainer.new(); body.size_flags_vertical = Control.SIZE_EXPAND_FILL; body.add_theme_constant_override("separation", 10); root.add_child(body)

	# --- 1. BIBLIOTHÈQUE D'UNITÉS (GAUCHE) ---
	var left := VBoxContainer.new(); left.custom_minimum_size.x = 225; left.add_theme_constant_override("separation", 6); body.add_child(left)
	left.add_child(App.button("UC_NEW", func(): _reset_cur(); _sync_form()))
	search_edit = LineEdit.new(); search_edit.placeholder_text = "Rechercher…"; search_edit.text_changed.connect(func(_s): _refresh_list()); left.add_child(search_edit)
	var lsc := ScrollContainer.new(); lsc.size_flags_vertical = Control.SIZE_EXPAND_FILL; lsc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; left.add_child(lsc)
	list_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL; lsc.add_child(list_box)
	left.add_child(App.text("Modèles rapides", 13, App.DIM, true))
	var tpl_g := GridContainer.new(); tpl_g.columns = 2; left.add_child(tpl_g)
	for tpl in [["Chasseur", "chasseur"], ["Sniper", "sniper"], ["Hussard", "hussard"], ["Assaut", "assaut"]]:
		var tb := App.button(tpl[0], func(): _load_template(tpl[1]), 102); tb.custom_minimum_size.y = 30; tpl_g.add_child(tb)
	left.add_child(App.button("UC_DELETE", _delete_cur))

	# --- 2. SCÈNE 3D INTERACTIVE (CENTRE) ---
	var mid := VBoxContainer.new(); mid.size_flags_horizontal = Control.SIZE_EXPAND_FILL; mid.size_flags_vertical = Control.SIZE_EXPAND_FILL; mid.custom_minimum_size.x = 460; mid.add_theme_constant_override("separation", 6); body.add_child(mid)

	var vp_top := HBoxContainer.new(); vp_top.add_theme_constant_override("separation", 6); mid.add_child(vp_top)
	var sq_btn := CheckButton.new(); sq_btn.text = "Escouade 3D"; sq_btn.toggled.connect(func(v): show_squad = v; _update_preview_mesh()); vp_top.add_child(sq_btn)
	var fm_opt := App.choice(["Carré", "Ligne", "Colonne", "Coin"], 0, func(i): squad_form = i; _update_preview_mesh(), 96); vp_top.add_child(fm_opt)
	var rg_btn := CheckButton.new(); rg_btn.text = "Portées"; rg_btn.toggled.connect(func(v): show_ranges = v; _update_3d_rings()); vp_top.add_child(rg_btn)
	var lt_opt := App.choice(["Atelier", "Jour", "Crépuscule", "Nuit"], 0, func(i): light_mode = i; _apply_lighting(), 104); vp_top.add_child(lt_opt)
	var gr_opt := App.choice(["Socle", "Herbe", "Tranchée"], 0, func(i): ground_mode = i; _apply_ground(), 96); vp_top.add_child(gr_opt)
	var rst := App.button("Recentrer", func(): cam_yaw = 0.52; cam_pitch = 0.34; cam_dist = 4.4; cam_pan_y = 0.0, 88); rst.custom_minimum_size.y = 32; vp_top.add_child(rst)

	var vp_panel := PanelContainer.new(); vp_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL; mid.add_child(vp_panel)
	var vpc := SubViewportContainer.new(); vpc.stretch = true; vpc.size_flags_horizontal = Control.SIZE_EXPAND_FILL; vpc.size_flags_vertical = Control.SIZE_EXPAND_FILL
	vpc.gui_input.connect(_on_preview_input); vp_panel.add_child(vpc)
	vp = SubViewport.new(); vp.own_world_3d = true; vp.msaa_3d = Viewport.MSAA_4X; vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS; vpc.add_child(vp)
	_init_3d_stage()

	# Barre d'animations + déclencheurs VFX 3D
	var anim_row := HBoxContainer.new(); anim_row.add_theme_constant_override("separation", 5); mid.add_child(anim_row)
	for a in [["Repos", "idle"], ["Course", "run"], ["Visée", "aim"], ["Genou", "kneel"], ["Assaut", "strike"], ["Salut", "salute"]]:
		var b := App.button(a[0], func(): preview_anim = a[1]; anim_paused = false; _update_preview_mesh(), 66); b.custom_minimum_size.y = 32; anim_row.add_child(b)
	var pause_b := App.button("❚❚", func(): anim_paused = not anim_paused, 36); pause_b.custom_minimum_size.y = 32; anim_row.add_child(pause_b)
	var sp_v := Control.new(); sp_v.size_flags_horizontal = Control.SIZE_EXPAND_FILL; anim_row.add_child(sp_v)
	var fire_b := App.button("Tester tir", _trigger_3d_fire, 92); fire_b.custom_minimum_size.y = 32; anim_row.add_child(fire_b)
	var cast_b := App.button("Tester sort", _trigger_3d_cast, 96); cast_b.custom_minimum_size.y = 32; anim_row.add_child(cast_b); controls["btn_cast_3d"] = cast_b

	# Bandeau résumé tactique + coût équilibré
	var sum_bar := PanelContainer.new(); mid.add_child(sum_bar)
	var sum_h := HBoxContainer.new(); sum_bar.add_child(sum_h)
	summary_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL; summary_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	summary_lbl.add_theme_font_size_override("font_size", 14); summary_lbl.add_theme_color_override("font_color", App.INK); sum_h.add_child(summary_lbl)
	sum_h.add_child(App.button("Coût équilibré", _apply_suggested_cost, 130))

	# --- 3. INSPECTEUR 6 ONGLETS (DROITE) ---
	var tabs := TabContainer.new(); tabs.custom_minimum_size.x = 450; tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL; body.add_child(tabs)
	var make_tab := func(title: String) -> VBoxContainer:
		var sc := ScrollContainer.new(); sc.name = title; sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; tabs.add_child(sc)
		var vb := VBoxContainer.new(); vb.size_flags_horizontal = Control.SIZE_EXPAND_FILL; vb.add_theme_constant_override("separation", 7); sc.add_child(vb); return vb

	var t_id: VBoxContainer = make_tab.call("Identité")
	var t_gfx: VBoxContainer = make_tab.call("Modèle 3D")
	var t_wep: VBoxContainer = make_tab.call("Armes")
	var t_stat: VBoxContainer = make_tab.call("Stats")
	var t_arc: VBoxContainer = make_tab.call("Arcanes")
	var t_json: VBoxContainer = make_tab.call("JSON")

	var add_line := func(parent: VBoxContainer, key: String, label_k: String) -> LineEdit:
		var e := LineEdit.new(); e.custom_minimum_size.x = 220; e.text_changed.connect(func(_s): _on_edit()); parent.add_child(App.row(label_k, e)); controls[key] = e; return e
	var add_spin := func(parent: VBoxContainer, key: String, lbl: String, mn: float, mx: float, st: float, val: float) -> SpinBox:
		var s := SpinBox.new(); s.min_value = mn; s.max_value = mx; s.step = st; s.value = val; s.custom_minimum_size.x = 120
		s.value_changed.connect(func(_v): _on_edit()); parent.add_child(App.row(lbl, s)); controls[key] = s; return s

	# Onglet 1 : Identité
	add_line.call(t_id, "id", "ID")
	add_line.call(t_id, "name_fr", "UC_NAME_FR")
	add_line.call(t_id, "name_en", "UC_NAME_EN")
	add_line.call(t_id, "desc_fr", "UC_DESC_FR")
	add_line.call(t_id, "desc_en", "UC_DESC_EN")
	var at_opt := App.choice(BUILDINGS.map(func(b): return tr("B_" + b)), 0, func(_i): _on_edit(), 220); t_id.add_child(App.row("UC_AT", at_opt)); controls["at"] = at_opt
	add_spin.call(t_id, "squad", "UC_SQUAD", 1, 12, 1, 6)
	add_spin.call(t_id, "cost_s", "UC_COST_S", 10, 2000, 5, 100)
	add_spin.call(t_id, "cost_f", "UC_COST_F", 0, 1000, 5, 0)
	add_spin.call(t_id, "time", "Temps (tics)", 40, 1200, 10, 180)

	# Onglet 2 : Modèle 3D, Matériaux, Proportions & VFX
	var c_opt := App.choice(COSTUMES.map(func(c): return tr("U_" + c)), 0, func(_i): _on_edit(), 230)
	t_gfx.add_child(App.row("UC_COSTUME", c_opt)); controls["costume"] = c_opt
	var h_opt := App.choice(["Adrian (Bleu)", "Stahlhelm (Rouge)"], 0, func(_i): _on_edit(), 230)
	t_gfx.add_child(App.row("UC_HELMET", h_opt)); controls["helmet"] = h_opt
	var tint_row := HBoxContainer.new(); var tint_on := CheckBox.new(); var tint_col := ColorPickerButton.new(); tint_col.custom_minimum_size = Vector2(90, 28); tint_col.color = Color("5b7fa6")
	tint_on.toggled.connect(func(_v): _on_edit()); tint_col.color_changed.connect(func(_c): tint_on.button_pressed = true; _on_edit())
	tint_row.add_child(tint_on); tint_row.add_child(tint_col)
	t_gfx.add_child(App.row("UC_TINT", tint_row)); controls["tint_on"] = tint_on; controls["tint_col"] = tint_col
	var sw_grid := GridContainer.new(); sw_grid.columns = 4; t_gfx.add_child(sw_grid)
	for sw in SWATCHES:
		var b := Button.new(); b.text = sw[0]; b.custom_minimum_size = Vector2(96, 28); b.modulate = Color(sw[1])
		b.pressed.connect(func(): tint_on.button_pressed = true; tint_col.color = Color(sw[1]); _on_edit())
		sw_grid.add_child(b)
	add_spin.call(t_gfx, "tint_strength", "Intensité teinte", 0.1, 1.0, 0.05, 0.65)
	add_spin.call(t_gfx, "wear", "Usure / Patine", 0.0, 0.65, 0.05, 0.0)
	t_gfx.add_child(HSeparator.new()); t_gfx.add_child(App.text("Proportions 3D", 14, App.GOLD, true))
	add_spin.call(t_gfx, "scale", "UC_SCALE", 0.75, 1.45, 0.05, 1.0)
	add_spin.call(t_gfx, "scale_x", "Carrure (X)", 0.75, 1.45, 0.05, 1.0)
	add_spin.call(t_gfx, "scale_y", "Hauteur (Y)", 0.75, 1.45, 0.05, 1.0)
	add_spin.call(t_gfx, "scale_z", "Profondeur (Z)", 0.75, 1.45, 0.05, 1.0)
	t_gfx.add_child(HSeparator.new()); t_gfx.add_child(App.text("Couleurs VFX 3D", 14, App.GOLD, true))
	for vc in [["vfx_muzzle", "Flash de tir", "ffd27a"], ["vfx_aura", "Cercle d'aura", "e0a94a"], ["vfx_magic", "Énergie sort", "a78bfa"]]:
		var cp := ColorPickerButton.new(); cp.custom_minimum_size = Vector2(90, 28); cp.color = Color(vc[2]); cp.color_changed.connect(func(_c): _on_edit())
		t_gfx.add_child(App.row(vc[1], cp)); controls[vc[0]] = cp

	# Onglet 3 : Armes + Réglage fin
	var w_labels := weapons.map(func(w): return "%s (%d dmg, %d m)" % [w[_lang()], int(w.w.dmg), int(w.w.range / 100)])
	var w1 := App.choice(w_labels, 0, func(_i): _fill_w_tune(1); _on_edit(), 270); t_wep.add_child(App.row("UC_W1", w1)); controls["w1"] = w1
	var w1_custom := CheckBox.new(); w1_custom.text = "Réglage fin Arme 1"; w1_custom.toggled.connect(func(v): controls["w1_box"].visible = v; _on_edit()); t_wep.add_child(w1_custom); controls["w1_custom"] = w1_custom
	var w1_box := VBoxContainer.new(); w1_box.visible = false; t_wep.add_child(w1_box); controls["w1_box"] = w1_box
	add_spin.call(w1_box, "w1_range", "Portée (cm)", 150, 14000, 100, 5000)
	add_spin.call(w1_box, "w1_dmg", "Dégâts", 5, 600, 5, 58)
	add_spin.call(w1_box, "w1_pen", "Pénétration", 1, 200, 2, 12)
	add_spin.call(w1_box, "w1_reload", "Recharge (tics)", 4, 400, 2, 70)
	add_spin.call(w1_box, "w1_acc", "Précision", 1, 100, 1, 14)
	add_spin.call(w1_box, "w1_supp", "Suppression", 0, 100, 2, 12)
	add_spin.call(w1_box, "w1_splash", "Souffle (cm)", 0, 800, 25, 0)

	t_wep.add_child(HSeparator.new())
	var w2 := App.choice([tr("UC_NONE")] + w_labels, 0, func(_i): _fill_w_tune(2); _on_edit(), 270); t_wep.add_child(App.row("UC_W2", w2)); controls["w2"] = w2
	var w2_custom := CheckBox.new(); w2_custom.text = "Réglage fin Arme 2"; w2_custom.toggled.connect(func(v): controls["w2_box"].visible = v; _on_edit()); t_wep.add_child(w2_custom); controls["w2_custom"] = w2_custom
	var w2_box := VBoxContainer.new(); w2_box.visible = false; t_wep.add_child(w2_box); controls["w2_box"] = w2_box
	add_spin.call(w2_box, "w2_range", "Portée (cm)", 150, 14000, 100, 2200)
	add_spin.call(w2_box, "w2_dmg", "Dégâts", 5, 600, 5, 38)
	add_spin.call(w2_box, "w2_pen", "Pénétration", 1, 200, 2, 7)
	add_spin.call(w2_box, "w2_reload", "Recharge (tics)", 4, 400, 2, 26)
	add_spin.call(w2_box, "w2_acc", "Précision", 1, 100, 1, 20)

	# Onglet 4 : Stats + Banc d'Essai
	add_spin.call(t_stat, "hp", "UC_HP", 60, 2500, 10, 240)
	add_spin.call(t_stat, "armor", "UC_ARMOR", 0, 110, 1, 4)
	add_spin.call(t_stat, "speed", "UC_SPEED", 120, 1000, 10, 300)
	add_spin.call(t_stat, "sight", "UC_SIGHT", 25, 130, 5, 58)
	add_spin.call(t_stat, "aura", "UC_AURA", 0, 35, 2, 0)
	add_spin.call(t_stat, "heal", "UC_HEAL", 0, 25, 1, 0)
	add_spin.call(t_stat, "mines", "UC_MINES", 0, 12, 1, 0)
	add_spin.call(t_stat, "smoke", "UC_SMOKE", 0, 6, 1, 0)
	add_spin.call(t_stat, "aa", "Dégâts AA", 0, 50, 2, 0)
	add_spin.call(t_stat, "aa_range", "Portée AA (m)", 0, 110, 5, 0)
	t_stat.add_child(HSeparator.new()); t_stat.add_child(App.text("Banc d'Essai (vs unités officielles)", 14, App.GOLD, true))
	bench_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; bench_lbl.add_theme_font_size_override("font_size", 13); bench_lbl.add_theme_color_override("font_color", App.DIM); t_stat.add_child(bench_lbl)

	# Onglet 5 : Arcanes (Code secret + 54 pouvoirs + Créateur de pouvoirs personnalisés)
	var sec := LineEdit.new(); sec.placeholder_text = tr("UC_SECRET_PH"); sec.custom_minimum_size.x = 220
	sec.text_changed.connect(func(t: String):
		if not magic_unlocked and ClassDB.class_call_static("Core", "check_secret", t):
			magic_unlocked = true; magic_box.visible = true; note.modulate = Color("c77dff"); note.text = tr("UC_MAGIC_UNLOCKED"); _update_summary()
	)
	t_arc.add_child(App.row("UC_SECRET", sec))
	magic_box.visible = false; magic_box.add_theme_constant_override("separation", 6); t_arc.add_child(magic_box)
	var sch := App.choice(SCHOOLS, 0, func(i): school_filter = SCHOOLS[i]; _fill_magic_opt(), 230)
	magic_box.add_child(App.row("UC_MAGIC_SCHOOL", sch))
	magic_opt = OptionButton.new(); magic_opt.custom_minimum_size.x = 260; magic_opt.item_selected.connect(func(_i): _on_magic_selected())
	magic_box.add_child(App.row("UC_MAGIC_POWER", magic_opt))
	magic_desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; magic_desc.add_theme_color_override("font_color", Color("d8b4fe")); magic_box.add_child(magic_desc)
	magic_box.add_child(HSeparator.new())
	magic_box.add_child(App.text("Créer / Modifier un pouvoir personnalisé", 14, Color("c77dff"), true))
	add_line.call(magic_box, "cp_id", "ID pouvoir")
	add_line.call(magic_box, "cp_fr", "Nom (FR)")
	add_line.call(magic_box, "cp_en", "Nom (EN)")
	var cp_sch := App.choice(SCHOOLS.slice(1), 0, func(_i): pass, 220); magic_box.add_child(App.row("École", cp_sch)); controls["cp_school"] = cp_sch
	var cp_eff := App.choice(EFFECTS, 0, func(_i): pass, 220); magic_box.add_child(App.row("Effet", cp_eff)); controls["cp_effect"] = cp_eff
	add_spin.call(magic_box, "cp_cd", "Recharge (tics)", 40, 1200, 10, 220)
	add_spin.call(magic_box, "cp_pow", "Puissance", 10, 1000, 10, 200)
	add_spin.call(magic_box, "cp_range", "Portée (cm)", 500, 12000, 250, 6000)
	add_spin.call(magic_box, "cp_rad", "Rayon (cm)", 150, 1200, 50, 450)
	magic_box.add_child(App.button("Enregistrer & équiper ce pouvoir", _save_custom_power))
	_fill_magic_opt()

	# Onglet 6 : JSON ouvert en direct
	json_edit = TextEdit.new(); json_edit.custom_minimum_size.y = 480; json_edit.size_flags_vertical = Control.SIZE_EXPAND_FILL; t_json.add_child(json_edit)
	t_json.add_child(App.button("Appliquer ce JSON", _apply_json_text))

	# Pied de page
	var foot := HBoxContainer.new(); root.add_child(foot)
	note.size_flags_horizontal = Control.SIZE_EXPAND_FILL; note.add_theme_font_size_override("font_size", 14); foot.add_child(note)
	foot.add_child(App.text("Glisser gauche : Orbite 360° · Molette : Zoom · Clic droit : Hauteur", 12, App.DIM))

# ---------------------------------------------------------------- SCÈNE 3D TEMPS RÉEL
func _init_3d_stage() -> void:
	if DisplayServer.get_name() == "headless": return
	preview_cam = Camera3D.new(); preview_cam.fov = 28; vp.add_child(preview_cam)
	preview_sun = DirectionalLight3D.new(); preview_sun.shadow_enabled = true; vp.add_child(preview_sun)
	preview_rim = DirectionalLight3D.new(); vp.add_child(preview_rim)
	preview_env = Environment.new(); preview_env.background_mode = Environment.BG_COLOR; preview_env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; preview_env.tonemap_mode = Environment.TONE_MAPPER_ACES; preview_cam.environment = preview_env
	plinth_mi = MeshInstance3D.new(); vp.add_child(plinth_mi)
	preview_mi = MultiMeshInstance3D.new(); vp.add_child(preview_mi)
	fx_root = Node3D.new(); vp.add_child(fx_root)
	# Anneaux de portée 3D sur le sol
	for rk in ["w1", "aura", "heal", "magic"]:
		var rmi := MeshInstance3D.new(); var tm := TorusMesh.new(); tm.inner_radius = 0.96; tm.outer_radius = 1.0; tm.rings = 48; tm.ring_segments = 8
		rmi.mesh = tm; rmi.position.y = 0.04; rmi.visible = false
		var mat := StandardMaterial3D.new(); mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		rmi.material_override = mat; vp.add_child(rmi); ring_nodes[rk] = rmi
	Assets.bones("foot"); Assets.bones("horse")
	_apply_lighting(); _apply_ground()

func _apply_lighting() -> void:
	if preview_sun == null: return
	match light_mode:
		1: # Jour
			preview_sun.rotation_degrees = Vector3(-48, 42, 0); preview_sun.light_color = Color("fff3dc"); preview_sun.light_energy = 2.1
			preview_rim.rotation_degrees = Vector3(-20, -135, 0); preview_rim.light_color = Color("9cc4f0"); preview_rim.light_energy = 0.65
			preview_env.background_color = Color("3a4754"); preview_env.ambient_light_color = Color("b9cce0"); preview_env.ambient_light_energy = 0.85
		2: # Crépuscule
			preview_sun.rotation_degrees = Vector3(-16, 70, 0); preview_sun.light_color = Color("ff9e5e"); preview_sun.light_energy = 2.0
			preview_rim.rotation_degrees = Vector3(-25, -110, 0); preview_rim.light_color = Color("6b6fa8"); preview_rim.light_energy = 0.75
			preview_env.background_color = Color("241a24"); preview_env.ambient_light_color = Color("9c7c8e"); preview_env.ambient_light_energy = 0.65
		3: # Nuit
			preview_sun.rotation_degrees = Vector3(-40, -30, 0); preview_sun.light_color = Color("7ea4d8"); preview_sun.light_energy = 1.1
			preview_rim.rotation_degrees = Vector3(-18, 130, 0); preview_rim.light_color = Color("e0a94a"); preview_rim.light_energy = 0.9
			preview_env.background_color = Color("0e1118"); preview_env.ambient_light_color = Color("435570"); preview_env.ambient_light_energy = 0.5
		_: # Atelier 1914
			preview_sun.rotation_degrees = Vector3(-36, 52, 0); preview_sun.light_color = Color("ffe0b0"); preview_sun.light_energy = 1.85
			preview_rim.rotation_degrees = Vector3(-18, -125, 0); preview_rim.light_color = Color("7aa2d8"); preview_rim.light_energy = 0.75
			preview_env.background_color = Color("18120e"); preview_env.ambient_light_color = Color("a5b4cc"); preview_env.ambient_light_energy = 0.75

func _apply_ground() -> void:
	if plinth_mi == null: return
	var pm := StandardMaterial3D.new(); pm.roughness = 0.82
	if ground_mode == 0:
		var cyl := CylinderMesh.new(); cyl.top_radius = 1.25; cyl.bottom_radius = 1.38; cyl.height = 0.16; cyl.radial_segments = 48
		plinth_mi.mesh = cyl; plinth_mi.position = Vector3(0, -0.08, 0); pm.albedo_color = Color("3a2b1e")
	else:
		var pl := PlaneMesh.new(); pl.size = Vector2(26, 26); plinth_mi.mesh = pl; plinth_mi.position = Vector3(0, 0, 0)
		pm.albedo_color = Color("384a2a") if ground_mode == 1 else Color("3d3328")
	plinth_mi.material_override = pm

func _on_preview_input(ev: InputEvent) -> void:
	if ev is InputEventMouseButton:
		if ev.button_index == MOUSE_BUTTON_LEFT: drag_mode = 1 if ev.pressed else 0
		elif ev.button_index == MOUSE_BUTTON_RIGHT: drag_mode = 2 if ev.pressed else 0
		elif ev.button_index == MOUSE_BUTTON_WHEEL_UP: cam_dist = maxf(2.2, cam_dist - 0.35)
		elif ev.button_index == MOUSE_BUTTON_WHEEL_DOWN: cam_dist = minf(16.0, cam_dist + 0.35)
	elif ev is InputEventMouseMotion:
		if drag_mode == 1:
			cam_yaw += ev.relative.x * 0.012
			cam_pitch = clampf(cam_pitch + ev.relative.y * 0.01, 0.06, 1.35)
		elif drag_mode == 2:
			cam_pan_y = clampf(cam_pan_y - ev.relative.y * 0.008, -0.8, 1.6)

func _process(dt: float) -> void:
	if DisplayServer.get_name() == "headless" or preview_mi == null or preview_mi.multimesh == null: return
	if not anim_paused: preview_t += dt * anim_speed
	if drag_mode == 0: cam_yaw += dt * 0.22
	var f0 := preview_clip.x; var cnt := maxf(1.0, preview_clip.y); var spd := maxf(0.1, preview_clip.w)
	var ph := fmod(preview_t * spd, 1.0) * cnt
	var a := f0 + floorf(ph); var b := f0 + fmod(floorf(ph) + 1.0, cnt)
	var mm := preview_mi.multimesh
	for idx in mm.instance_count:
		var p_i := fmod(ph + idx * 1.37, cnt)
		mm.set_instance_custom_data(idx, Color(f0 + floorf(p_i), f0 + fmod(floorf(p_i) + 1.0, cnt), p_i - floorf(p_i), 0.0))
	# Caméra orbitale 3D
	var horse: bool = str(COSTUMES[controls.costume.selected]).begins_with("cav_") if "costume" in controls else false
	var focus := Vector3(0, (1.25 if horse else 0.92) + cam_pan_y, 0)
	var d := cam_dist * (1.45 if show_squad else 1.0) * (1.25 if horse else 1.0)
	var pos := focus + Vector3(sin(cam_yaw) * cos(cam_pitch), sin(cam_pitch), cos(cam_yaw) * cos(cam_pitch)) * d
	preview_cam.look_at_from_position(pos, focus)
	# Mise à jour des effets 3D (tir / sort)
	for i in range(fx_list.size() - 1, -1, -1):
		var fx: Dictionary = fx_list[i]; fx.t += dt
		var p: float = fx.t / fx.dur
		if p >= 1.0:
			fx.node.queue_free(); fx_list.remove_at(i); continue
		if fx.kind == "ring":
			var s := lerpf(0.2, fx.max_r, p); fx.node.scale = Vector3(s, 1.0, s)
			fx.mat.albedo_color.a = (1.0 - p) * 0.85
		elif fx.kind == "bolt":
			fx.node.position = fx.a.lerp(fx.b, p)
			fx.mat.albedo_color.a = 1.0 - p * 0.6

func _trigger_3d_fire() -> void:
	if DisplayServer.get_name() == "headless" or fx_root == null: return
	var col: Color = controls.vfx_muzzle.color if "vfx_muzzle" in controls else Color("ffd27a")
	for k in 3:
		var mi := MeshInstance3D.new(); var bm := BoxMesh.new(); bm.size = Vector3(0.06, 0.06, 0.55); mi.mesh = bm
		var mat := StandardMaterial3D.new(); mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; mat.albedo_color = col; mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		mi.material_override = mat; fx_root.add_child(mi)
		fx_list.append({"kind": "bolt", "node": mi, "mat": mat, "a": Vector3(0, 1.25, 0.4), "b": Vector3((k - 1) * 0.45, 1.15, 7.5), "t": -k * 0.08, "dur": 0.35})

func _trigger_3d_cast() -> void:
	if DisplayServer.get_name() == "headless" or fx_root == null: return
	var col: Color = controls.vfx_magic.color if "vfx_magic" in controls else Color("a78bfa")
	for k in 2:
		var mi := MeshInstance3D.new(); var tm := TorusMesh.new(); tm.inner_radius = 0.78; tm.outer_radius = 1.0; tm.rings = 40; mi.mesh = tm; mi.position = Vector3(0, 0.15 + k * 0.55, 0)
		var mat := StandardMaterial3D.new(); mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; mat.albedo_color = col; mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		mi.material_override = mat; fx_root.add_child(mi)
		fx_list.append({"kind": "ring", "node": mi, "mat": mat, "max_r": 3.5 + k * 1.4, "t": 0.0, "dur": 0.9 + k * 0.25})

func _update_3d_rings() -> void:
	if DisplayServer.get_name() == "headless" or ring_nodes.is_empty() or not ("w1" in controls): return
	var w1 := _resolved_weapon(1)
	var scale_m := 0.12 # échelle visuelle sur le plateau 3D
	var set_r := func(k: String, r_m: float, col: Color) -> void:
		var mi: MeshInstance3D = ring_nodes[k]
		mi.visible = show_ranges and r_m > 0.1
		if mi.visible:
			var rad := clampf(r_m * scale_m, 0.8, 11.0)
			mi.scale = Vector3(rad, 1.0, rad)
			(mi.material_override as StandardMaterial3D).albedo_color = Color(col, 0.75)
	set_r.call("w1", float(w1.range) / 100.0, controls.vfx_muzzle.color)
	set_r.call("aura", float(controls.aura.value), controls.vfx_aura.color)
	set_r.call("heal", 14.0 if int(controls.heal.value) > 0 else 0.0, Color("52d17a"))
	set_r.call("magic", 60.0 if magic_unlocked and magic_opt.selected > 0 else 0.0, controls.vfx_magic.color)

func _update_preview_mesh() -> void:
	if DisplayServer.get_name() == "headless" or preview_mi == null or not ("costume" in controls): return
	var cost: String = COSTUMES[controls.costume.selected]
	var hcode := "r" if controls.helmet.selected == 1 else "b"
	var mname := cost + "_" + hcode
	var horse := cost.begins_with("cav_")
	var ms: ArrayMesh = Assets.mesh(mname)[0][0]
	var n := int(controls.squad.value) if show_squad else 1
	var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.use_custom_data = true; mm.mesh = ms; mm.instance_count = n
	var base := Color(0.62, 0.22, 0.20, 0.0) if hcode == "r" else Color(0.16, 0.34, 0.78, 0.0)
	if controls.tint_on.button_pressed:
		var tc: Color = controls.tint_col.color; var ts := clampf(float(controls.tint_strength.value), 0.1, 1.0)
		base = Color(lerpf(base.r, tc.r, ts), lerpf(base.g, tc.g, ts), lerpf(base.b, tc.b, ts), clampf(float(controls.wear.value), 0.0, 0.65))
	else:
		base.a = clampf(float(controls.wear.value), 0.0, 0.65)
	var sc := clampf(float(controls.scale.value), 0.75, 1.45)
	var svec := Vector3(sc * float(controls.scale_x.value), sc * float(controls.scale_y.value), sc * float(controls.scale_z.value))
	var cols := n if squad_form == 1 else ((1 if n <= 6 else 2) if squad_form == 2 else maxi(1, int(ceil(sqrt(float(n))))))
	var sp := 1.65 if horse else 1.05
	for i in n:
		var pos := Vector3.ZERO
		if n > 1:
			var c_i := i % cols; var r_i := i / cols
			var lat := (float(c_i) - float(cols - 1) * 0.5) * sp
			var dep := (float(r_i) - float((n - 1) / cols) * 0.5) * sp
			if squad_form == 3: dep = -float(r_i) * sp - absf(lat) * 0.75
			pos = Vector3(lat, 0.0, dep)
		mm.set_instance_transform(i, Transform3D(Basis().scaled(svec), pos))
		mm.set_instance_color(i, base)
	preview_mi.multimesh = mm; preview_mi.material_override = Assets.material(mname, 0)
	var clips: Dictionary = Assets.info.horse.clips if horse else Assets.info.foot.clips
	var cname := "ridle" if horse else "idle"
	if horse:
		cname = "rgallop" if preview_anim == "run" else ("sstrike" if preview_anim == "strike" else ("raim" if preview_anim == "aim" else "ridle"))
	else:
		match preview_anim:
			"run": cname = "run"
			"aim": cname = "aim"
			"kneel": cname = "kneel" if clips.has("kneel") else "aim"
			"strike": cname = "sstrike" if clips.has("sstrike") else "aim"
			"salute": cname = "salute" if clips.has("salute") else "idle"
			_: cname = "idle"
	var c: Array = clips.get(cname, clips.values()[0])
	preview_clip = Vector4(float(c[0]), float(c[1]), float(c[2]), float(c[3]) / maxf(1.0, float(c[1])))
	_update_3d_rings()

# ---------------------------------------------------------------- DONNÉES & BANC D'ESSAI
func _resolved_weapon(n: int) -> Dictionary:
	if n == 1:
		var base: Dictionary = weapons[controls.w1.selected].w.duplicate(true)
		if controls.w1_custom.button_pressed:
			base.range = int(controls.w1_range.value); base.dmg = int(controls.w1_dmg.value); base.pen = int(controls.w1_pen.value)
			base.reload = int(controls.w1_reload.value); base.acc = int(controls.w1_acc.value); base.supp = int(controls.w1_supp.value); base.splash = int(controls.w1_splash.value)
		return base
	if controls.w2.selected <= 0: return {}
	var b2: Dictionary = weapons[controls.w2.selected - 1].w.duplicate(true)
	if controls.w2_custom.button_pressed:
		b2.range = int(controls.w2_range.value); b2.dmg = int(controls.w2_dmg.value); b2.pen = int(controls.w2_pen.value)
		b2.reload = int(controls.w2_reload.value); b2.acc = int(controls.w2_acc.value)
	return b2

func _fill_w_tune(n: int) -> void:
	if n == 1:
		var w: Dictionary = weapons[controls.w1.selected].w
		controls.w1_range.value = int(w.range); controls.w1_dmg.value = int(w.dmg); controls.w1_pen.value = int(w.pen)
		controls.w1_reload.value = int(w.reload); controls.w1_acc.value = int(w.acc); controls.w1_supp.value = int(w.get("supp", 0)); controls.w1_splash.value = int(w.get("splash", 0))
	elif controls.w2.selected > 0:
		var w2: Dictionary = weapons[controls.w2.selected - 1].w
		controls.w2_range.value = int(w2.range); controls.w2_dmg.value = int(w2.dmg); controls.w2_pen.value = int(w2.pen)
		controls.w2_reload.value = int(w2.reload); controls.w2_acc.value = int(w2.acc)

func _suggested_cost() -> int:
	var w1 := _resolved_weapon(1); var w2 := _resolved_weapon(2)
	var dps1 := float(w1.dmg) * (float(w1.acc) / 100.0) / maxf(0.1, float(w1.reload) / 10.0)
	var dps2 := 0.0 if w2.is_empty() else float(w2.dmg) * (float(w2.acc) / 100.0) / maxf(0.1, float(w2.reload) / 10.0)
	var sq := int(controls.squad.value); var hp := int(controls.hp.value); var arm := int(controls.armor.value)
	var sq_dps := (dps1 + dps2 * 0.35) * sq
	var sq_hp := float(hp * sq) * (1.0 + float(arm) / 80.0)
	var util := (25.0 if int(controls.aura.value) > 0 else 0.0) + float(controls.heal.value) * 4.0 + float(controls.mines.value) * 4.0 + float(controls.smoke.value) * 6.0 + (45.0 if magic_unlocked and magic_opt.selected > 0 else 0.0)
	return maxi(40, int(round((sq_dps * 1.7 + sq_hp / 22.0 + (float(controls.speed.value) - 250.0) / 12.0 + util) / 5.0)) * 5)

func _apply_suggested_cost() -> void:
	controls.cost_s.value = _suggested_cost(); _on_edit()
	note.modulate = Color("86efac"); note.text = "Coût équilibré appliqué : %d vivres" % int(controls.cost_s.value)

func _on_edit() -> void:
	_update_preview_mesh(); _update_summary()
	if json_edit: json_edit.text = JSON.stringify(_collect_form(), "\t")

func _update_summary() -> void:
	if not ("w1" in controls): return
	var w1 := _resolved_weapon(1)
	var dps1 := float(w1.dmg) * (float(w1.acc) / 100.0) / maxf(0.1, float(w1.reload) / 10.0)
	var sq := int(controls.squad.value); var hp := int(controls.hp.value); var arm := int(controls.armor.value)
	var sq_dps := dps1 * sq; var sug := _suggested_cost()
	var mg_txt := ""
	if magic_unlocked and magic_opt.selected > 0:
		var p: Dictionary = magic_opt.get_item_metadata(magic_opt.selected)
		mg_txt = "  ·  ✦ %s" % str(p.get(_lang(), p.id))
	if "btn_cast_3d" in controls: controls.btn_cast_3d.visible = magic_unlocked and magic_opt.selected > 0
	summary_lbl.text = "Escouade ×%d (%d PV tot.) · %.1f DPS · Portée %d m · Coût %d vivres (suggéré %d)%s" % [sq, sq * hp, sq_dps, int(w1.range / 100), int(controls.cost_s.value), sug, mg_txt]
	# Banc d'essai contre unités officielles
	var lines := PackedStringArray()
	for uid in ["rifle", "sniper", "lmg", "officer", "ltank"]:
		for u in Rules.units:
			if str(u.id) != uid: continue
			var bw: Dictionary = u.w[0]
			var b_dps := float(bw.dmg) * (float(bw.acc) / 100.0) / maxf(0.1, float(bw.reload) / 10.0) * int(u.squad)
			var my_eff := sq_dps if int(w1.pen) >= int(u.armor) else sq_dps * 0.18
			var foe_eff := b_dps if int(bw.pen) >= arm else b_dps * 0.18
			var ttk_f := "%.1fs" % (float(int(u.hp) * int(u.squad)) / my_eff) if my_eff > 0.1 else "∞"
			var ttk_m := "%.1fs" % (float(hp * sq) / foe_eff) if foe_eff > 0.1 else "∞"
			lines.append("vs %s (×%d) : tue en %s · survit %s" % [Rules.unit_name(u), int(u.squad), ttk_f, ttk_m])
			break
	bench_lbl.text = "\n".join(lines)

func _fill_magic_opt(select_id := "") -> void:
	magic_opt.clear(); magic_opt.add_item(tr("UC_NONE")); magic_opt.set_item_metadata(0, "")
	var idx := 1; var pick := 0
	for p in powers:
		if school_filter != "all" and str(p.school) != school_filter: continue
		magic_opt.add_item("[%s] %s" % [str(p.school), str(p.get(_lang(), p.id))])
		magic_opt.set_item_metadata(idx, p)
		if str(p.id) == select_id: pick = idx
		idx += 1
	magic_opt.selected = pick; _update_magic_desc()

func _on_magic_selected() -> void:
	_update_magic_desc()
	if magic_opt.selected > 0:
		var p: Dictionary = magic_opt.get_item_metadata(magic_opt.selected)
		controls.cp_id.text = str(p.id); controls.cp_fr.text = str(p.get("fr", p.id)); controls.cp_en.text = str(p.get("en", p.id))
		controls.cp_school.selected = maxi(0, SCHOOLS.slice(1).find(str(p.school)))
		controls.cp_effect.selected = maxi(0, EFFECTS.find(str(p.effect)))
		controls.cp_cd.value = int(p.cooldown); controls.cp_pow.value = int(p.power); controls.cp_range.value = int(p.range); controls.cp_rad.value = int(p.radius)
		var col_hex: String = str(p.get("color", "")) if str(p.get("color", "")).length() >= 6 else SCHOOL_COL.get(str(p.school), "a78bfa")
		controls.vfx_magic.color = Color(col_hex)
		_trigger_3d_cast()
	_on_edit()

func _update_magic_desc() -> void:
	if magic_opt.selected <= 0: magic_desc.text = ""; return
	var p: Dictionary = magic_opt.get_item_metadata(magic_opt.selected)
	var dkey := "desc_" + _lang()
	magic_desc.text = "%s — Recharge %.1f s · Portée %d m · Rayon %.1f m · Puissance %d" % [str(p.get(dkey, "")), float(p.cooldown) / 10.0, int(p.range / 100), float(p.radius) / 100.0, int(p.power)]

func _save_custom_power() -> void:
	var pid := App.clean(controls.cp_id.text).to_lower().replace(" ", "_")
	if pid == "": note.modulate = Color("ff8a5a"); note.text = "ID de pouvoir requis"; return
	var entry := {
		"id": pid, "fr": controls.cp_fr.text.strip_edges() if controls.cp_fr.text.strip_edges() != "" else pid,
		"en": controls.cp_en.text.strip_edges() if controls.cp_en.text.strip_edges() != "" else pid,
		"desc_fr": "Pouvoir personnalisé.", "desc_en": "Custom arcane power.",
		"school": SCHOOLS[controls.cp_school.selected + 1], "effect": EFFECTS[controls.cp_effect.selected],
		"cooldown": int(controls.cp_cd.value), "power": int(controls.cp_pow.value),
		"range": int(controls.cp_range.value), "radius": int(controls.cp_rad.value),
		"color": "#" + controls.vfx_magic.color.to_html(false),
	}
	var custom_list: Array = []
	if FileAccess.file_exists(_custom_powers_path()):
		var prev: Variant = JSON.parse_string(FileAccess.get_file_as_string(_custom_powers_path()))
		if prev is Array:
			for x in prev:
				if x is Dictionary and str(x.get("id", "")) != pid: custom_list.append(x)
	custom_list.append(entry)
	var f := FileAccess.open(_custom_powers_path(), FileAccess.WRITE)
	if f: f.store_string(JSON.stringify(custom_list, "\t")); f.close()
	_load_custom_powers(); school_filter = "all"; _fill_magic_opt(pid); _on_edit(); _trigger_3d_cast()
	note.modulate = Color("d8b4fe"); note.text = "Pouvoir personnalisé enregistré : %s" % entry.fr

func _refresh_list() -> void:
	for c in list_box.get_children(): c.queue_free()
	var q := search_edit.text.strip_edges().to_lower() if search_edit else ""
	for path in App.files(Rules.units_dir(), ".json"):
		if path.get_file().begins_with("_"): continue
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if not (parsed is Dictionary): continue
		var nm: String = str(parsed.get("name", {}).get(_lang(), parsed.get("id", path.get_file())))
		if q != "" and not nm.to_lower().contains(q) and not str(parsed.get("id", "")).to_lower().contains(q): continue
		var b := App.button(nm, func(): cur = parsed; _sync_form(), 200); b.custom_minimum_size.y = 32
		list_box.add_child(b)

func _load_template(k: String) -> void:
	_reset_cur()
	match k:
		"chasseur":
			cur.id = "chasseur_alpin"; cur.name = {"fr": "Chasseur Alpin", "en": "Alpine Chasseur"}
			cur.appearance.costume = "rifle"; cur.appearance.tint = "#3e4f39"; cur.stats.speed = 360; cur.stats.sight = 68; cur.stats.smoke = 1; cur.weapon1 = "carbine"; cur.weapon2 = "bayonet"; cur.cost = [115, 0]
		"sniper":
			cur.id = "tireur_precision"; cur.name = {"fr": "Tireur de Précision", "en": "Marksman"}; cur.squad = 2
			cur.appearance.costume = "sniper"; cur.appearance.tint = "#47593c"; cur.stats.hp = 190; cur.stats.sight = 85; cur.weapon1 = "sniper_rifle"; cur.weapon2 = "revolver"; cur.cost = [145, 0]
		"hussard":
			cur.id = "hussard_elite"; cur.name = {"fr": "Hussard d'Élite", "en": "Elite Hussar"}; cur.at = "stable"; cur.squad = 4
			cur.appearance.costume = "cav_sabre"; cur.appearance.tint = "#5b7fa6"; cur.stats.hp = 320; cur.stats.armor = 8; cur.stats.speed = 820; cur.stats.aura = 1200; cur.weapon1 = "sabre"; cur.weapon2 = "carbine"; cur.cost = [165, 0]
		"assaut":
			cur.id = "sapeur_assaut"; cur.name = {"fr": "Sapeur d'Assaut", "en": "Storm Sapper"}; cur.squad = 5
			cur.appearance.costume = "sapper"; cur.appearance.helmet = "stahlhelm"; cur.appearance.tint = "#555b52"; cur.stats.hp = 280; cur.stats.armor = 14; cur.stats.mines = 6; cur.stats.smoke = 2; cur.weapon1 = "smg_std"; cur.weapon2 = "dynamite"; cur.cost = [140, 0]
	_sync_form(); note.modulate = App.GOLD; note.text = "Modèle chargé : %s" % str(cur.name.fr)

func _duplicate_cur() -> void:
	cur = _collect_form(); cur.id = str(cur.id) + "_copie"; cur.name.fr = str(cur.name.fr) + " (copie)"
	_sync_form(); note.modulate = App.GOLD; note.text = "Unité dupliquée — cliquez sur Enregistrer"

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
	controls.wear.value = float(ap.get("wear", 0.0))
	controls.scale.value = float(ap.get("scale", 1.0))
	var sxyz: Array = ap.get("scale_xyz", [1.0, 1.0, 1.0])
	controls.scale_x.value = float(sxyz[0]) if sxyz.size() > 0 else 1.0
	controls.scale_y.value = float(sxyz[1]) if sxyz.size() > 1 else 1.0
	controls.scale_z.value = float(sxyz[2]) if sxyz.size() > 2 else 1.0
	var vfx: Dictionary = ap.get("vfx", {})
	if str(vfx.get("muzzle_color", "")).length() >= 6: controls.vfx_muzzle.color = Color(str(vfx.muzzle_color))
	if str(vfx.get("aura_color", "")).length() >= 6: controls.vfx_aura.color = Color(str(vfx.aura_color))
	if str(vfx.get("magic_color", "")).length() >= 6: controls.vfx_magic.color = Color(str(vfx.magic_color))

	var w1v: Variant = cur.get("weapon1", "rifle_std")
	var w2v: Variant = cur.get("weapon2", null)
	var w1_id := str(w1v) if w1v is String else str(w1v.get("preset", "rifle_std"))
	var w2_id := "none" if w2v == null else (str(w2v) if w2v is String else str(w2v.get("preset", "none")))
	var i1 := 0; var i2 := 0
	for i in weapons.size():
		if weapons[i].id == w1_id: i1 = i
		if weapons[i].id == w2_id: i2 = i + 1
	controls.w1.selected = i1; controls.w2.selected = i2
	_fill_w_tune(1); _fill_w_tune(2)
	controls.w1_custom.button_pressed = w1v is Dictionary; controls.w1_box.visible = w1v is Dictionary
	if w1v is Dictionary:
		for k in [["w1_range", "range"], ["w1_dmg", "dmg"], ["w1_pen", "pen"], ["w1_reload", "reload"], ["w1_acc", "acc"], ["w1_supp", "supp"], ["w1_splash", "splash"]]:
			if w1v.has(k[1]): controls[k[0]].value = int(w1v[k[1]])
	controls.w2_custom.button_pressed = w2v is Dictionary; controls.w2_box.visible = w2v is Dictionary
	if w2v is Dictionary:
		for k in [["w2_range", "range"], ["w2_dmg", "dmg"], ["w2_pen", "pen"], ["w2_reload", "reload"], ["w2_acc", "acc"]]:
			if w2v.has(k[1]): controls[k[0]].value = int(w2v[k[1]])

	controls.at.selected = maxi(0, BUILDINGS.find(str(cur.get("at", "barracks"))))
	controls.squad.value = int(cur.get("squad", 6)); controls.time.value = int(cur.get("time", 180))
	var st: Dictionary = cur.get("stats", {})
	controls.hp.value = int(st.get("hp", 240)); controls.armor.value = int(st.get("armor", 4))
	controls.speed.value = int(st.get("speed", 300)); controls.sight.value = int(st.get("sight", 58))
	controls.aura.value = int(st.get("aura", 0)) / 100; controls.heal.value = int(st.get("heal", 0))
	controls.mines.value = int(st.get("mines", 0)); controls.smoke.value = int(st.get("smoke", 0))
	controls.aa.value = int(st.get("aa", 0)); controls.aa_range.value = int(st.get("aa_range", 0)) / 100
	var cost: Array = cur.get("cost", [100, 0])
	controls.cost_s.value = int(cost[0]); controls.cost_f.value = int(cost[1]) if cost.size() > 1 else 0
	var mg: Variant = cur.get("magic")
	var mid: String = str(mg.get("id", "")) if mg is Dictionary else ""
	if mid != "": magic_unlocked = true; magic_box.visible = true
	_fill_magic_opt(mid)
	_on_edit()

func _collect_form() -> Dictionary:
	var id := App.clean(controls.id.text).to_lower().replace(" ", "_")
	if id == "": id = "unite_" + str(int(Time.get_unix_time_from_system()) % 10000)
	var w1_id: String = weapons[controls.w1.selected].id
	var w1_out: Variant = w1_id if not controls.w1_custom.button_pressed else {
		"preset": w1_id, "range": int(controls.w1_range.value), "dmg": int(controls.w1_dmg.value),
		"pen": int(controls.w1_pen.value), "reload": int(controls.w1_reload.value),
		"acc": int(controls.w1_acc.value), "supp": int(controls.w1_supp.value), "splash": int(controls.w1_splash.value),
	}
	var w2_out: Variant = null
	if controls.w2.selected > 0:
		var w2_id: String = weapons[controls.w2.selected - 1].id
		w2_out = w2_id if not controls.w2_custom.button_pressed else {
			"preset": w2_id, "range": int(controls.w2_range.value), "dmg": int(controls.w2_dmg.value),
			"pen": int(controls.w2_pen.value), "reload": int(controls.w2_reload.value), "acc": int(controls.w2_acc.value),
		}
	var mg: Variant = null
	if magic_unlocked and magic_opt.selected > 0:
		var p: Dictionary = magic_opt.get_item_metadata(magic_opt.selected)
		mg = {
			"id": p.id, "school": p.school, "effect": p.effect, "cooldown": int(p.cooldown),
			"range": int(p.range), "radius": int(p.radius), "power": int(p.power),
			"color": "#" + controls.vfx_magic.color.to_html(false), "fr": p.get("fr", p.id), "en": p.get("en", p.id),
		}
	return {
		"format": "escarmouche-unit-v1", "id": id,
		"name": {"fr": controls.name_fr.text.strip_edges(), "en": controls.name_en.text.strip_edges()},
		"description": {"fr": controls.desc_fr.text.strip_edges(), "en": controls.desc_en.text.strip_edges()},
		"at": BUILDINGS[controls.at.selected], "squad": int(controls.squad.value),
		"cost": [int(controls.cost_s.value), int(controls.cost_f.value)], "time": int(controls.time.value),
		"appearance": {
			"costume": COSTUMES[controls.costume.selected], "helmet": HELMETS[controls.helmet.selected],
			"tint": "#" + controls.tint_col.color.to_html(false) if controls.tint_on.button_pressed else "",
			"tint_strength": snappedf(float(controls.tint_strength.value), 0.05),
			"wear": snappedf(float(controls.wear.value), 0.05),
			"scale": snappedf(float(controls.scale.value), 0.05),
			"scale_xyz": [snappedf(float(controls.scale_x.value), 0.05), snappedf(float(controls.scale_y.value), 0.05), snappedf(float(controls.scale_z.value), 0.05)],
			"vfx": {"muzzle_color": "#" + controls.vfx_muzzle.color.to_html(false), "aura_color": "#" + controls.vfx_aura.color.to_html(false), "magic_color": "#" + controls.vfx_magic.color.to_html(false)},
		},
		"stats": {
			"hp": int(controls.hp.value), "armor": int(controls.armor.value),
			"speed": int(controls.speed.value), "sight": int(controls.sight.value),
			"aura": int(controls.aura.value) * 100, "heal": int(controls.heal.value),
			"mines": int(controls.mines.value), "smoke": int(controls.smoke.value),
			"aa": int(controls.aa.value), "aa_range": int(controls.aa_range.value) * 100,
		},
		"weapon1": w1_out, "weapon2": w2_out, "magic": mg,
	}

func _apply_json_text() -> void:
	var parsed: Variant = JSON.parse_string(json_edit.text)
	if parsed is Dictionary and parsed.has("id"):
		cur = parsed; _sync_form(); note.modulate = Color("86efac"); note.text = "JSON appliqué"
	else:
		note.modulate = Color("ff8a5a"); note.text = "JSON invalide (champ id requis)"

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
	var fd := FileDialog.new(); fd.file_mode = FileDialog.FILE_MODE_OPEN_FILE; fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.json ; Unit JSON"])
	fd.file_selected.connect(func(p: String):
		var raw := FileAccess.get_file_as_string(p); var parsed: Variant = JSON.parse_string(raw)
		if parsed is Dictionary and parsed.has("id"):
			var dst := Rules.units_dir().path_join(App.clean(str(parsed.id)) + ".json")
			var f := FileAccess.open(dst, FileAccess.WRITE); if f: f.store_string(raw); f.close()
			cur = parsed; Rules.reload(); _refresh_list(); _sync_form()
			note.modulate = Color("86efac"); note.text = tr("UC_IMPORTED") % str(parsed.id)
		else:
			note.modulate = Color("ff8a5a"); note.text = tr("UC_ERR")
		fd.queue_free()
	)
	add_child(fd); fd.popup_centered(Vector2i(720, 460))

func _export_dialog() -> void:
	var fd := FileDialog.new(); fd.file_mode = FileDialog.FILE_MODE_SAVE_FILE; fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.json ; Unit JSON"]); fd.current_file = str(_collect_form().id) + ".json"
	fd.file_selected.connect(func(p: String):
		var f := FileAccess.open(p, FileAccess.WRITE)
		if f: f.store_string(JSON.stringify(_collect_form(), "\t")); f.close(); note.modulate = Color("86efac"); note.text = "Exporté : %s" % p.get_file()
		fd.queue_free()
	)
	add_child(fd); fd.popup_centered(Vector2i(720, 460))
