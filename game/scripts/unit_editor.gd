class_name UnitEditor
extends PanelContainer
## Studio 3D natif d'édition d'unités (application Windows autonome via EscarmoucheUnitEditor.exe
## et atelier intégré au jeu). Modèles 3D .msh, animations .bones, export/import Blender (.glb/.gltf),
## édition simple de modèle 3D, d'animations et de textures.
signal closed

const COSTUMES := ["rifle", "sabre", "smg", "lmg", "sniper", "grenadier", "sapper", "flamer", "officer", "medic", "cav_sabre", "cav_rifle"]
const HELMETS := ["adrian", "stahlhelm"]
const BUILDINGS := ["barracks", "stable", "hq", "factory", "shipyard", "airfield"]
const SCHOOLS := ["all", "fire", "ice", "storm", "earth", "light", "shadow"]
const EFFECTS := ["blast", "chain", "frost", "heal", "shield", "haste", "stealth", "blink", "fear", "drain", "smoke", "transmute", "quake", "barricade"]
const SWATCHES := [["Bleu", "5b7fa6"], ["Feld.", "6d7664"], ["Kaki", "7d714f"], ["Forêt", "3e4f39"], ["Garde", "7a2e2e"], ["Nuit", "2e3038"], ["Or", "c9a24c"], ["Sépia", "7c5c3e"]]
const SCHOOL_COL := {"fire": "ff6b35", "ice": "67e8f9", "storm": "facc15", "earth": "d97706", "light": "fef08a", "shadow": "a855f7"}

# Toutes les animations (label, clé interne, clip fantassin, clip cavalier)
const ANIMS := [
	["Repos", "idle", "idle", "ridle"],
	["Repos Alt", "idle_alt", "rest", "rpat"],
	["Marche", "walk", "walk", "rglow"],
	["Course", "run", "run", "rgallop"],
	["Course Alt", "run_alt", "sprint", "rglow"],
	["Visée", "aim", "aim", "raim"],
	["Genou", "kneel", "kneel", "raim"],
	["Rechargement", "reload", "reload", "raim"],
	["Assaut", "strike", "sstrike", "sstrike"],
	["Assaut Alt", "strike_alt", "slunge", "spierce"],
	["Salut", "salute", "salute", "rglance"],
	["Mort", "death", "deathb", "death"],
	["Mort Alt", "death_alt", "deathf", "deathl"],
]

var standalone := false
var weapons: Array = []
var powers: Array = []
var magic_unlocked := false
var secret_buf := ""
var tabs: TabContainer
var arc_tab_idx := -1
var cur := {}
var list_box := VBoxContainer.new()
var search_edit: LineEdit
var note := Label.new()
var summary_lbl := Label.new()
var bench_lbl := Label.new()
var magic_opt: OptionButton
var magic_desc := Label.new()
var json_edit: TextEdit
var school_filter := "all"
var controls := {}

# Scène 3D temps réel
var vp: SubViewport
var preview_mi: MultiMeshInstance3D
var custom_root: Node3D
var custom_mesh: Mesh = null
var custom_glb_path := ""
var custom_mesh_file := ""
var custom_anim_players: Array = []
var preview_cam: Camera3D
var preview_sun: DirectionalLight3D
var preview_rim: DirectionalLight3D
var preview_env: Environment
var plinth_mi: MeshInstance3D
var ring_nodes := {}
var fx_root: Node3D
var fx_list: Array = []

# Éditeur simple de textures
var tex_base_img: Image = null
var tex_work_img: Image = null
var tex_dirty := false
var custom_tex_file := ""
var tex_rect: TextureRect
var tex_paint_down := false
var tex_model_key := ""

var cam_yaw := 0.52
var cam_pitch := 0.34
var cam_dist := 4.4
var cam_pan_y := 0.0
var drag_mode := 0
var show_squad := false
var squad_form := 0
var show_ranges := false
var ground_mode := 0
var light_mode := 0
var preview_anim := "idle"
var anim_paused := false
var anim_loop := true
var anim_speed := 1.0
var preview_t := 0.0
var preview_clip := Vector4(0, 1, 0, 1)
var timeline_slider: HSlider
var timeline_lbl: Label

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

# Écouteur silencieux du code secret : rien n'est affiché tant que le code n'est pas tapé au clavier
func _input(ev: InputEvent) -> void:
	if magic_unlocked or not (ev is InputEventKey) or not ev.pressed or ev.echo: return
	var foc := get_viewport().gui_get_focus_owner()
	if foc is LineEdit or foc is TextEdit or foc is SpinBox: return
	var u: int = ev.unicode
	if u >= 32 and u < 127:
		secret_buf = (secret_buf + char(u).to_upper()).right(24)
		for l in [10, 12, 8]:
			if secret_buf.length() >= l and ClassDB.class_call_static("Core", "check_secret", secret_buf.right(l)):
				_reveal_secret_tab(); break

func _reveal_secret_tab() -> void:
	if magic_unlocked: return
	magic_unlocked = true
	if tabs and arc_tab_idx >= 0: tabs.set_tab_hidden(arc_tab_idx, false)
	if "vfx_magic_row" in controls: controls.vfx_magic_row.visible = true
	if "btn_cast_3d" in controls: controls.btn_cast_3d.visible = true
	Snd.ui("click")
	_update_summary()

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
	custom_mesh = null; custom_mesh_file = ""; custom_tex_file = ""; tex_dirty = false; tex_model_key = ""
	cur = {
		"format": "escarmouche-unit-v1",
		"id": "unite_" + str(int(Time.get_unix_time_from_system()) % 10000),
		"name": {"fr": "Soldat d'élite", "en": "Elite Trooper"},
		"description": {"fr": "Unité personnalisée.", "en": "Custom unit."},
		"at": "barracks", "squad": 6, "cost": [100, 0], "time": 180,
		"appearance": {
			"costume": "rifle", "helmet": "adrian", "tint": "", "tint_strength": 0.65,
			"wear": 0.0, "roughness": 0.78, "metallic": 0.05,
			"scale": 1.0, "scale_xyz": [1.0, 1.0, 1.0], "offset_y": 0.0, "pitch": 0.0, "roll": 0.0,
			"anim_speed": 1.0, "custom_mesh": "", "custom_texture": "",
			"vfx": {"muzzle_color": "#ffd27a", "aura_color": "#e0a94a", "magic_color": "#a78bfa"},
		},
		"stats": {"hp": 240, "armor": 4, "speed": 300, "sight": 58, "aura": 0, "heal": 0, "mines": 0, "smoke": 0, "aa": 0, "aa_range": 0},
		"weapon1": "rifle_std", "weapon2": null, "magic": null,
	}

func _lang() -> String: return "en" if str(App.opt.lang) == "en" else "fr"

func _build() -> void:
	var root := VBoxContainer.new(); root.add_theme_constant_override("separation", 8); add_child(root)

	# --- BARRE SUPÉRIEURE ---
	var hdr := HBoxContainer.new(); hdr.add_theme_constant_override("separation", 6); root.add_child(hdr)
	hdr.add_child(App.text("ESCARMOUCHE · STUDIO D'UNITÉS 3D" if standalone else tr("UNIT_CREATOR"), 21, App.GOLD, true))
	var sp := Control.new(); sp.size_flags_horizontal = Control.SIZE_EXPAND_FILL; hdr.add_child(sp)
	hdr.add_child(App.button("Dupliquer", _duplicate_cur))
	hdr.add_child(App.button("Exporter 3D (.glb)", _export_glb_dialog))
	hdr.add_child(App.button("Importer 3D (.glb)", _import_glb_dialog))
	hdr.add_child(App.button("UC_IMPORT", _import_dialog))
	hdr.add_child(App.button("UC_FOLDER", func(): OS.shell_open(Rules.units_dir())))
	hdr.add_child(App.button("UC_SAVE", _save_cur, 140))
	hdr.add_child(App.button("Quitter" if standalone else "BACK", func():
		if standalone: get_tree().quit()
		else: closed.emit()
	))

	var body := HBoxContainer.new(); body.size_flags_vertical = Control.SIZE_EXPAND_FILL; body.add_theme_constant_override("separation", 10); root.add_child(body)

	# --- 1. BIBLIOTHÈQUE D'UNITÉS (GAUCHE) ---
	var left := VBoxContainer.new(); left.custom_minimum_size.x = 220; left.add_theme_constant_override("separation", 6); body.add_child(left)
	left.add_child(App.button("UC_NEW", func(): _reset_cur(); _sync_form()))
	search_edit = LineEdit.new(); search_edit.placeholder_text = "Rechercher…"; search_edit.text_changed.connect(func(_s): _refresh_list()); left.add_child(search_edit)
	var lsc := ScrollContainer.new(); lsc.size_flags_vertical = Control.SIZE_EXPAND_FILL; lsc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; left.add_child(lsc)
	list_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL; lsc.add_child(list_box)
	left.add_child(App.text("Modèles rapides", 13, App.DIM, true))
	var tpl_g := GridContainer.new(); tpl_g.columns = 2; left.add_child(tpl_g)
	for tpl in [["Chasseur", "chasseur"], ["Sniper", "sniper"], ["Hussard", "hussard"], ["Assaut", "assaut"]]:
		var tb := App.button(tpl[0], func(): _load_template(tpl[1]), 100); tb.custom_minimum_size.y = 30; tpl_g.add_child(tb)
	left.add_child(App.button("UC_DELETE", _delete_cur))

	# --- 2. SCÈNE 3D INTERACTIVE (CENTRE) ---
	var mid := VBoxContainer.new(); mid.size_flags_horizontal = Control.SIZE_EXPAND_FILL; mid.size_flags_vertical = Control.SIZE_EXPAND_FILL; mid.custom_minimum_size.x = 460; mid.add_theme_constant_override("separation", 6); body.add_child(mid)

	var vp_top := HBoxContainer.new(); vp_top.add_theme_constant_override("separation", 6); mid.add_child(vp_top)
	var sq_btn := CheckButton.new(); sq_btn.text = "Escouade 3D"; sq_btn.toggled.connect(func(v): show_squad = v; _update_preview_mesh()); vp_top.add_child(sq_btn)
	var fm_opt := App.choice(["Carré", "Ligne", "Colonne", "Coin"], 0, func(i): squad_form = i; _update_preview_mesh(), 92); vp_top.add_child(fm_opt)
	var rg_btn := CheckButton.new(); rg_btn.text = "Portées"; rg_btn.toggled.connect(func(v): show_ranges = v; _update_3d_rings()); vp_top.add_child(rg_btn)
	var lt_opt := App.choice(["Atelier", "Jour", "Crépuscule", "Nuit"], 0, func(i): light_mode = i; _apply_lighting(), 100); vp_top.add_child(lt_opt)
	var gr_opt := App.choice(["Socle", "Herbe", "Tranchée"], 0, func(i): ground_mode = i; _apply_ground(), 92); vp_top.add_child(gr_opt)
	var rst := App.button("Recentrer", func(): cam_yaw = 0.52; cam_pitch = 0.34; cam_dist = 4.4; cam_pan_y = 0.0, 86); rst.custom_minimum_size.y = 32; vp_top.add_child(rst)

	var vp_panel := PanelContainer.new(); vp_panel.size_flags_vertical = Control.SIZE_EXPAND_FILL; mid.add_child(vp_panel)
	var vpc := SubViewportContainer.new(); vpc.stretch = true; vpc.size_flags_horizontal = Control.SIZE_EXPAND_FILL; vpc.size_flags_vertical = Control.SIZE_EXPAND_FILL
	vpc.gui_input.connect(_on_preview_input); vp_panel.add_child(vpc)
	vp = SubViewport.new(); vp.own_world_3d = true; vp.msaa_3d = Viewport.MSAA_4X; vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS; vpc.add_child(vp)
	_init_3d_stage()

	# Barre rapide d'animations (sélecteur des 13 animations + lecture/pause + VFX)
	var anim_row := HBoxContainer.new(); anim_row.add_theme_constant_override("separation", 5); mid.add_child(anim_row)
	var anim_opt := App.choice(ANIMS.map(func(a): return a[0]), 0, func(i): preview_anim = ANIMS[i][1]; anim_paused = false; _update_preview_mesh(), 155)
	anim_row.add_child(anim_opt); controls["anim_opt"] = anim_opt
	for qa in [["Repos", 0], ["Marche", 2], ["Course", 3], ["Visée", 5], ["Rech.", 7], ["Assaut", 8], ["Mort", 11]]:
		var b := App.button(qa[0], func(): anim_opt.selected = qa[1]; preview_anim = ANIMS[qa[1]][1]; anim_paused = false; _update_preview_mesh(), 60)
		b.custom_minimum_size.y = 32; anim_row.add_child(b)
	var pause_b := App.button("❚❚", func(): anim_paused = not anim_paused, 34); pause_b.custom_minimum_size.y = 32; anim_row.add_child(pause_b)
	var sp_v := Control.new(); sp_v.size_flags_horizontal = Control.SIZE_EXPAND_FILL; anim_row.add_child(sp_v)
	var fire_b := App.button("Tester tir", _trigger_3d_fire, 88); fire_b.custom_minimum_size.y = 32; anim_row.add_child(fire_b)
	var cast_b := App.button("Tester sort", _trigger_3d_cast, 92); cast_b.custom_minimum_size.y = 32; cast_b.visible = false; anim_row.add_child(cast_b); controls["btn_cast_3d"] = cast_b

	# Bandeau résumé tactique
	var sum_bar := PanelContainer.new(); mid.add_child(sum_bar)
	var sum_h := HBoxContainer.new(); sum_bar.add_child(sum_h)
	summary_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL; summary_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	summary_lbl.add_theme_font_size_override("font_size", 14); summary_lbl.add_theme_color_override("font_color", App.INK); sum_h.add_child(summary_lbl)
	sum_h.add_child(App.button("Coût équilibré", _apply_suggested_cost, 130))

	# --- 3. INSPECTEUR PAR ONGLETS (DROITE) ---
	tabs = TabContainer.new(); tabs.custom_minimum_size.x = 465; tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL; body.add_child(tabs)
	var make_tab := func(title: String) -> VBoxContainer:
		var sc := ScrollContainer.new(); sc.name = title; sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; tabs.add_child(sc)
		var vb := VBoxContainer.new(); vb.size_flags_horizontal = Control.SIZE_EXPAND_FILL; vb.add_theme_constant_override("separation", 7); sc.add_child(vb); return vb

	var t_id: VBoxContainer = make_tab.call("Identité")
	var t_gfx: VBoxContainer = make_tab.call("Modèle 3D")
	var t_tex: VBoxContainer = make_tab.call("Textures")
	var t_anim: VBoxContainer = make_tab.call("Animations")
	var t_wep: VBoxContainer = make_tab.call("Armes")
	var t_stat: VBoxContainer = make_tab.call("Stats")
	var t_json: VBoxContainer = make_tab.call("JSON")
	var t_arc: VBoxContainer = make_tab.call("Arcanes")
	arc_tab_idx = tabs.get_tab_count() - 1
	tabs.set_tab_hidden(arc_tab_idx, true) # Totalement invisible tant que le code secret n'est pas saisi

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

	# Onglet 2 : Modèle 3D, Proportions, Posture & Blender
	var c_opt := App.choice(COSTUMES.map(func(c): return tr("U_" + c)), 0, func(_i): _on_costume_changed(), 230)
	t_gfx.add_child(App.row("UC_COSTUME", c_opt)); controls["costume"] = c_opt
	var h_opt := App.choice(["Adrian (Bleu)", "Stahlhelm (Rouge)"], 0, func(_i): _on_costume_changed(), 230)
	t_gfx.add_child(App.row("UC_HELMET", h_opt)); controls["helmet"] = h_opt
	var mesh_row := HBoxContainer.new(); t_gfx.add_child(mesh_row)
	mesh_row.add_child(App.button("Exporter .glb (Blender)", _export_glb_dialog))
	mesh_row.add_child(App.button("Importer .glb/.gltf", _import_glb_dialog))
	mesh_row.add_child(App.button("Origine", _clear_custom_mesh))
	var mesh_lbl := App.text("Modèle natif du jeu", 12, App.DIM); t_gfx.add_child(mesh_lbl); controls["mesh_lbl"] = mesh_lbl

	t_gfx.add_child(HSeparator.new()); t_gfx.add_child(App.text("Proportions & Posture 3D", 14, App.GOLD, true))
	add_spin.call(t_gfx, "scale", "UC_SCALE", 0.75, 1.45, 0.05, 1.0)
	add_spin.call(t_gfx, "scale_x", "Carrure (X)", 0.75, 1.45, 0.05, 1.0)
	add_spin.call(t_gfx, "scale_y", "Hauteur (Y)", 0.75, 1.45, 0.05, 1.0)
	add_spin.call(t_gfx, "scale_z", "Profondeur (Z)", 0.75, 1.45, 0.05, 1.0)
	add_spin.call(t_gfx, "offset_y", "Décalage sol (Y)", -0.4, 0.8, 0.05, 0.0)
	add_spin.call(t_gfx, "pitch", "Inclinaison avant (°)", -25.0, 25.0, 1.0, 0.0)
	add_spin.call(t_gfx, "roll", "Penché latéral (°)", -25.0, 25.0, 1.0, 0.0)

	t_gfx.add_child(HSeparator.new()); t_gfx.add_child(App.text("Matériau & Effets", 14, App.GOLD, true))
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
	add_spin.call(t_gfx, "roughness", "Rugosité PBR (custom)", 0.1, 1.0, 0.05, 0.78)
	add_spin.call(t_gfx, "metallic", "Métallicité (custom)", 0.0, 1.0, 0.05, 0.05)
	for vc in [["vfx_muzzle", "Flash de tir", "ffd27a"], ["vfx_aura", "Cercle d'aura", "e0a94a"]]:
		var cp := ColorPickerButton.new(); cp.custom_minimum_size = Vector2(90, 28); cp.color = Color(vc[2]); cp.color_changed.connect(func(_c): _on_edit())
		t_gfx.add_child(App.row(vc[1], cp)); controls[vc[0]] = cp
	var mg_cp := ColorPickerButton.new(); mg_cp.custom_minimum_size = Vector2(90, 28); mg_cp.color = Color("a78bfa"); mg_cp.color_changed.connect(func(_c): _on_edit())
	var mg_row := App.row("Énergie sort", mg_cp); mg_row.visible = false; t_gfx.add_child(mg_row); controls["vfx_magic"] = mg_cp; controls["vfx_magic_row"] = mg_row

	# Onglet 3 : Éditeur simple de Textures (retouche directe + pinceau + PNG)
	t_tex.add_child(App.text("Peinture directe (clic-glisser sur la texture)", 13, App.DIM))
	var tex_frame := PanelContainer.new(); t_tex.add_child(tex_frame)
	tex_rect = TextureRect.new(); tex_rect.custom_minimum_size = Vector2(280, 280); tex_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; tex_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	tex_rect.mouse_filter = Control.MOUSE_FILTER_STOP; tex_rect.gui_input.connect(_on_tex_paint); tex_frame.add_child(tex_rect)
	var brush_row := HBoxContainer.new(); t_tex.add_child(brush_row)
	var bcol := ColorPickerButton.new(); bcol.custom_minimum_size = Vector2(70, 28); bcol.color = Color("c9a24c"); controls["brush_col"] = bcol; brush_row.add_child(App.row("Pinceau", bcol))
	var bsz := SpinBox.new(); bsz.min_value = 2; bsz.max_value = 32; bsz.step = 1; bsz.value = 8; controls["brush_size"] = bsz; brush_row.add_child(App.row("Rayon", bsz))
	t_tex.add_child(App.text("Réglages colorimétriques", 14, App.GOLD, true))
	var add_tex_sl := func(key: String, lbl: String, mn: float, mx: float, val: float) -> void:
		var sl := HSlider.new(); sl.min_value = mn; sl.max_value = mx; sl.step = 0.02; sl.value = val; sl.custom_minimum_size.x = 200
		sl.value_changed.connect(func(_v): _apply_tex_adjustments())
		t_tex.add_child(App.row(lbl, sl)); controls[key] = sl
	add_tex_sl.call("tex_hue", "Teinte (Hue)", -0.5, 0.5, 0.0)
	add_tex_sl.call("tex_sat", "Saturation", 0.0, 2.0, 1.0)
	add_tex_sl.call("tex_val", "Luminosité", 0.4, 1.6, 1.0)
	var tex_btns := HBoxContainer.new(); t_tex.add_child(tex_btns)
	tex_btns.add_child(App.button("Exporter PNG", _export_png_dialog))
	tex_btns.add_child(App.button("Importer PNG", _import_png_dialog))
	tex_btns.add_child(App.button("Réinitialiser", _reset_texture))

	# Onglet 4 : Éditeur simple d'Animations (13 animations + timeline + vitesse)
	t_anim.add_child(App.text("Bibliothèque d'animations", 14, App.GOLD, true))
	var ag := GridContainer.new(); ag.columns = 3; t_anim.add_child(ag)
	for i in ANIMS.size():
		var ab := App.button(ANIMS[i][0], func():
			controls.anim_opt.selected = i; preview_anim = ANIMS[i][1]; anim_paused = false; _update_preview_mesh()
		, 132); ab.custom_minimum_size.y = 32; ag.add_child(ab)
	t_anim.add_child(HSeparator.new()); t_anim.add_child(App.text("Contrôle & Timeline", 14, App.GOLD, true))
	timeline_lbl = App.text("Image : 0 / 1", 13, App.DIM); t_anim.add_child(timeline_lbl)
	timeline_slider = HSlider.new(); timeline_slider.min_value = 0; timeline_slider.max_value = 1; timeline_slider.step = 1
	timeline_slider.value_changed.connect(func(v):
		if anim_paused:
			var cnt := maxf(1.0, preview_clip.y)
			preview_t = (v / cnt) / maxf(0.1, preview_clip.w)
	)
	t_anim.add_child(timeline_slider)
	var aspd := SpinBox.new(); aspd.min_value = 0.25; aspd.max_value = 2.5; aspd.step = 0.05; aspd.value = 1.0; aspd.custom_minimum_size.x = 110
	aspd.value_changed.connect(func(v): anim_speed = float(v); _on_edit())
	t_anim.add_child(App.row("Vitesse d'animation (×)", aspd)); controls["anim_speed"] = aspd
	var aloop := CheckButton.new(); aloop.text = "Lecture en boucle"; aloop.button_pressed = true; aloop.toggled.connect(func(v): anim_loop = v); t_anim.add_child(aloop)
	var apause := CheckButton.new(); apause.text = "Mode image par image (Pause)"; apause.toggled.connect(func(v): anim_paused = v); t_anim.add_child(apause)

	# Onglet 5 : Armes + Réglage fin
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

	# Onglet 6 : Stats + Banc d'Essai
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

	# Onglet 7 : JSON
	json_edit = TextEdit.new(); json_edit.custom_minimum_size.y = 460; json_edit.size_flags_vertical = Control.SIZE_EXPAND_FILL; t_json.add_child(json_edit)
	t_json.add_child(App.button("Appliquer ce JSON", _apply_json_text))

	# Onglet 8 (CACHÉ par défaut — révélé uniquement si le code secret est saisi au clavier)
	var sch := App.choice(SCHOOLS, 0, func(i): school_filter = SCHOOLS[i]; _fill_magic_opt(), 230)
	t_arc.add_child(App.row("UC_MAGIC_SCHOOL", sch))
	magic_opt = OptionButton.new(); magic_opt.custom_minimum_size.x = 260; magic_opt.item_selected.connect(func(_i): _on_magic_selected())
	t_arc.add_child(App.row("UC_MAGIC_POWER", magic_opt))
	magic_desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; magic_desc.add_theme_color_override("font_color", Color("d8b4fe")); t_arc.add_child(magic_desc)
	t_arc.add_child(HSeparator.new())
	t_arc.add_child(App.text("Créer / Modifier un pouvoir personnalisé", 14, Color("c77dff"), true))
	add_line.call(t_arc, "cp_id", "ID pouvoir")
	add_line.call(t_arc, "cp_fr", "Nom (FR)")
	add_line.call(t_arc, "cp_en", "Nom (EN)")
	var cp_sch := App.choice(SCHOOLS.slice(1), 0, func(_i): pass, 220); t_arc.add_child(App.row("École", cp_sch)); controls["cp_school"] = cp_sch
	var cp_eff := App.choice(EFFECTS, 0, func(_i): pass, 220); t_arc.add_child(App.row("Effet", cp_eff)); controls["cp_effect"] = cp_eff
	add_spin.call(t_arc, "cp_cd", "Recharge (tics)", 40, 1200, 10, 220)
	add_spin.call(t_arc, "cp_pow", "Puissance", 10, 1000, 10, 200)
	add_spin.call(t_arc, "cp_range", "Portée (cm)", 500, 12000, 250, 6000)
	add_spin.call(t_arc, "cp_rad", "Rayon (cm)", 150, 1200, 50, 450)
	t_arc.add_child(App.button("Enregistrer & équiper ce pouvoir", _save_custom_power))
	_fill_magic_opt()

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
	custom_root = Node3D.new(); vp.add_child(custom_root)
	fx_root = Node3D.new(); vp.add_child(fx_root)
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
		1:
			preview_sun.rotation_degrees = Vector3(-48, 42, 0); preview_sun.light_color = Color("fff3dc"); preview_sun.light_energy = 2.1
			preview_rim.rotation_degrees = Vector3(-20, -135, 0); preview_rim.light_color = Color("9cc4f0"); preview_rim.light_energy = 0.65
			preview_env.background_color = Color("3a4754"); preview_env.ambient_light_color = Color("b9cce0"); preview_env.ambient_light_energy = 0.85
		2:
			preview_sun.rotation_degrees = Vector3(-16, 70, 0); preview_sun.light_color = Color("ff9e5e"); preview_sun.light_energy = 2.0
			preview_rim.rotation_degrees = Vector3(-25, -110, 0); preview_rim.light_color = Color("6b6fa8"); preview_rim.light_energy = 0.75
			preview_env.background_color = Color("241a24"); preview_env.ambient_light_color = Color("9c7c8e"); preview_env.ambient_light_energy = 0.65
		3:
			preview_sun.rotation_degrees = Vector3(-40, -30, 0); preview_sun.light_color = Color("7ea4d8"); preview_sun.light_energy = 1.1
			preview_rim.rotation_degrees = Vector3(-18, 130, 0); preview_rim.light_color = Color("e0a94a"); preview_rim.light_energy = 0.9
			preview_env.background_color = Color("0e1118"); preview_env.ambient_light_color = Color("435570"); preview_env.ambient_light_energy = 0.5
		_:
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
		elif ev.button_index == MOUSE_BUTTON_WHEEL_UP: cam_dist = maxf(2.0, cam_dist - 0.35)
		elif ev.button_index == MOUSE_BUTTON_WHEEL_DOWN: cam_dist = minf(16.0, cam_dist + 0.35)
	elif ev is InputEventMouseMotion:
		if drag_mode == 1:
			cam_yaw += ev.relative.x * 0.012
			cam_pitch = clampf(cam_pitch + ev.relative.y * 0.01, 0.06, 1.35)
		elif drag_mode == 2:
			cam_pan_y = clampf(cam_pan_y - ev.relative.y * 0.008, -0.8, 1.6)

func _process(dt: float) -> void:
	if DisplayServer.get_name() == "headless" or preview_cam == null: return
	if not anim_paused: preview_t += dt * anim_speed
	if drag_mode == 0: cam_yaw += dt * 0.20
	if preview_mi and preview_mi.visible and preview_mi.multimesh:
		var f0 := preview_clip.x; var cnt := maxf(1.0, preview_clip.y); var spd := maxf(0.1, preview_clip.w)
		var raw_ph := preview_t * spd
		var norm_ph := fmod(raw_ph, 1.0) if anim_loop else minf(raw_ph, 0.999)
		var ph := norm_ph * cnt
		if timeline_slider and not anim_paused:
			timeline_slider.set_value_no_signal(floorf(ph))
		if timeline_lbl:
			timeline_lbl.text = "Image : %d / %d" % [int(floorf(ph)) + 1, int(cnt)]
		var mm := preview_mi.multimesh
		for idx in mm.instance_count:
			var p_i := fmod(ph + idx * 1.37, cnt) if anim_loop else ph
			var next_i := fmod(floorf(p_i) + 1.0, cnt) if anim_loop else minf(floorf(p_i) + 1.0, cnt - 1.0)
			mm.set_instance_custom_data(idx, Color(f0 + floorf(p_i), f0 + next_i, p_i - floorf(p_i), 0.0))
	var horse: bool = str(COSTUMES[controls.costume.selected]).begins_with("cav_") if "costume" in controls else false
	var focus := Vector3(0, (1.25 if horse else 0.92) + cam_pan_y, 0)
	var d := cam_dist * (1.45 if show_squad else 1.0) * (1.25 if horse else 1.0)
	var pos := focus + Vector3(sin(cam_yaw) * cos(cam_pitch), sin(cam_pitch), cos(cam_yaw) * cos(cam_pitch)) * d
	preview_cam.look_at_from_position(pos, focus)
	for i in range(fx_list.size() - 1, -1, -1):
		var fx: Dictionary = fx_list[i]; fx.t += dt
		var p: float = fx.t / fx.dur
		if p >= 1.0: fx.node.queue_free(); fx_list.remove_at(i); continue
		if fx.kind == "ring":
			var s := lerpf(0.2, fx.max_r, p); fx.node.scale = Vector3(s, 1.0, s); fx.mat.albedo_color.a = (1.0 - p) * 0.85
		elif fx.kind == "bolt":
			fx.node.position = fx.a.lerp(fx.b, p); fx.mat.albedo_color.a = 1.0 - p * 0.6

func _trigger_3d_fire() -> void:
	if DisplayServer.get_name() == "headless" or fx_root == null: return
	var col: Color = controls.vfx_muzzle.color if "vfx_muzzle" in controls else Color("ffd27a")
	for k in 3:
		var mi := MeshInstance3D.new(); var bm := BoxMesh.new(); bm.size = Vector3(0.06, 0.06, 0.55); mi.mesh = bm
		var mat := StandardMaterial3D.new(); mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; mat.albedo_color = col; mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		mi.material_override = mat; fx_root.add_child(mi)
		fx_list.append({"kind": "bolt", "node": mi, "mat": mat, "a": Vector3(0, 1.25, 0.4), "b": Vector3((k - 1) * 0.45, 1.15, 7.5), "t": -k * 0.08, "dur": 0.35})

func _trigger_3d_cast() -> void:
	if DisplayServer.get_name() == "headless" or fx_root == null or not magic_unlocked: return
	var col: Color = controls.vfx_magic.color if "vfx_magic" in controls else Color("a78bfa")
	for k in 2:
		var mi := MeshInstance3D.new(); var tm := TorusMesh.new(); tm.inner_radius = 0.78; tm.outer_radius = 1.0; tm.rings = 40; mi.mesh = tm; mi.position = Vector3(0, 0.15 + k * 0.55, 0)
		var mat := StandardMaterial3D.new(); mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; mat.albedo_color = col; mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		mi.material_override = mat; fx_root.add_child(mi)
		fx_list.append({"kind": "ring", "node": mi, "mat": mat, "max_r": 3.5 + k * 1.4, "t": 0.0, "dur": 0.9 + k * 0.25})

func _update_3d_rings() -> void:
	if DisplayServer.get_name() == "headless" or ring_nodes.is_empty() or not ("w1" in controls): return
	var w1 := _resolved_weapon(1); var scale_m := 0.12
	var set_r := func(k: String, r_m: float, col: Color) -> void:
		var mi: MeshInstance3D = ring_nodes[k]
		mi.visible = show_ranges and r_m > 0.1
		if mi.visible:
			var rad := clampf(r_m * scale_m, 0.8, 11.0); mi.scale = Vector3(rad, 1.0, rad)
			(mi.material_override as StandardMaterial3D).albedo_color = Color(col, 0.75)
	set_r.call("w1", float(w1.range) / 100.0, controls.vfx_muzzle.color)
	set_r.call("aura", float(controls.aura.value), controls.vfx_aura.color)
	set_r.call("heal", 14.0 if int(controls.heal.value) > 0 else 0.0, Color("52d17a"))
	set_r.call("magic", 60.0 if magic_unlocked and magic_opt.selected > 0 else 0.0, controls.vfx_magic.color)

func _current_model_name() -> String:
	var cost: String = COSTUMES[controls.costume.selected]
	var hcode := "r" if controls.helmet.selected == 1 else "b"
	return cost + "_" + hcode

func _on_costume_changed() -> void:
	tex_model_key = ""; _ensure_texture_loaded(); _on_edit()

# ---------------------------------------------------------------- ÉDITEUR SIMPLE DE TEXTURES
func _ensure_texture_loaded() -> void:
	if DisplayServer.get_name() == "headless" or not ("costume" in controls): return
	var mname := _current_model_name()
	if tex_model_key == mname and tex_base_img != null: return
	tex_model_key = mname
	var img: Image = null
	if custom_tex_file != "":
		var full := Rules.units_dir().path_join(custom_tex_file)
		if FileAccess.file_exists(full): img = Image.load_from_file(full)
	if img == null:
		var t: Texture2D = load(Assets.DIR + mname + "_a.png")
		if t: img = t.get_image()
	if img == null: return
	img = img.duplicate()
	if img.is_compressed(): img.decompress()
	img.convert(Image.FORMAT_RGBA8)
	tex_base_img = img.duplicate()
	tex_work_img = img.duplicate()
	tex_dirty = custom_tex_file != ""
	if tex_rect: tex_rect.texture = ImageTexture.create_from_image(tex_work_img)

func _apply_tex_adjustments() -> void:
	if tex_base_img == null: return
	var hue := float(controls.tex_hue.value); var sat := float(controls.tex_sat.value); var val := float(controls.tex_val.value)
	var src: Image = tex_base_img.duplicate()
	if absf(hue) < 0.005 and absf(sat - 1.0) < 0.01 and absf(val - 1.0) < 0.01:
		tex_work_img = src
	else:
		var w: int = src.get_width(); var h: int = src.get_height()
		# Échantillonnage rapide sur une copie 256×256 pour fluidité temps réel
		if w > 256: src.resize(256, 256, Image.INTERPOLATE_BILINEAR); w = 256; h = 256
		for y in h:
			for x in w:
				var c: Color = src.get_pixel(x, y)
				var nh := fposmod(c.h + hue, 1.0)
				src.set_pixel(x, y, Color.from_hsv(nh, clampf(c.s * sat, 0.0, 1.0), clampf(c.v * val, 0.0, 1.0), c.a))
		tex_work_img = src; tex_dirty = true
	if tex_rect: tex_rect.texture = ImageTexture.create_from_image(tex_work_img)
	_update_preview_mesh()

func _on_tex_paint(ev: InputEvent) -> void:
	if tex_work_img == null: return
	if ev is InputEventMouseButton and ev.button_index == MOUSE_BUTTON_LEFT:
		tex_paint_down = ev.pressed
		if ev.pressed: _paint_at(ev.position)
	elif ev is InputEventMouseMotion and tex_paint_down:
		_paint_at(ev.position)

func _paint_at(local_pos: Vector2) -> void:
	var sz := tex_rect.size
	if sz.x <= 1 or sz.y <= 1: return
	if tex_work_img.get_width() > 512: tex_work_img.resize(512, 512, Image.INTERPOLATE_BILINEAR)
	var iw := tex_work_img.get_width(); var ih := tex_work_img.get_height()
	var px := int(clampf(local_pos.x / sz.x, 0.0, 1.0) * (iw - 1))
	var py := int(clampf(local_pos.y / sz.y, 0.0, 1.0) * (ih - 1))
	var r := int(controls.brush_size.value); var col: Color = controls.brush_col.color
	for dy in range(-r, r + 1):
		for dx in range(-r, r + 1):
			if dx * dx + dy * dy > r * r: continue
			var xx := px + dx; var yy := py + dy
			if xx >= 0 and xx < iw and yy >= 0 and yy < ih: tex_work_img.set_pixel(xx, yy, col)
	tex_dirty = true
	tex_rect.texture = ImageTexture.create_from_image(tex_work_img)
	_update_preview_mesh()

func _reset_texture() -> void:
	custom_tex_file = ""; tex_dirty = false; tex_model_key = ""
	controls.tex_hue.set_value_no_signal(0.0); controls.tex_sat.set_value_no_signal(1.0); controls.tex_val.set_value_no_signal(1.0)
	_ensure_texture_loaded(); _update_preview_mesh()
	note.modulate = App.DIM; note.text = "Texture d'origine restaurée"

func _export_png_dialog() -> void:
	_ensure_texture_loaded()
	if tex_work_img == null: return
	var fd := FileDialog.new(); fd.file_mode = FileDialog.FILE_MODE_SAVE_FILE; fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.png ; Texture PNG"]); fd.current_file = str(_collect_form().id) + "_albedo.png"
	fd.file_selected.connect(func(p: String):
		tex_work_img.save_png(p); note.modulate = Color("86efac"); note.text = "Texture exportée : %s" % p.get_file(); fd.queue_free()
	)
	add_child(fd); fd.popup_centered(Vector2i(720, 460))

func _import_png_dialog() -> void:
	var fd := FileDialog.new(); fd.file_mode = FileDialog.FILE_MODE_OPEN_FILE; fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.png, *.jpg, *.webp ; Image texture"])
	fd.file_selected.connect(func(p: String):
		var img := Image.load_from_file(p)
		if img:
			img.convert(Image.FORMAT_RGBA8); tex_base_img = img.duplicate(); tex_work_img = img.duplicate(); tex_dirty = true
			if tex_rect: tex_rect.texture = ImageTexture.create_from_image(tex_work_img)
			_update_preview_mesh(); note.modulate = Color("86efac"); note.text = "Texture importée : %s" % p.get_file()
		fd.queue_free()
	)
	add_child(fd); fd.popup_centered(Vector2i(720, 460))

# ---------------------------------------------------------------- EXPORT / IMPORT 3D BLENDER (.GLB / .GLTF + SQUELETTE & ANIMATIONS)
static func _bone_xform(bones_img: Image, b: int, frame: int) -> Transform3D:
	var a: Color = bones_img.get_pixel(b * 3, frame)
	var c: Color = bones_img.get_pixel(b * 3 + 1, frame)
	var d: Color = bones_img.get_pixel(b * 3 + 2, frame)
	var basis := Basis(Vector3(a.r, c.r, d.r), Vector3(a.g, c.g, d.g), Vector3(a.b, c.b, d.b))
	return Transform3D(basis, Vector3(a.a, c.a, d.a))

static func _skinned_mesh_from_msh(src_mesh: ArrayMesh) -> ArrayMesh:
	var src: Array = src_mesh.surface_get_arrays(0)
	var verts: PackedVector3Array = src[Mesh.ARRAY_VERTEX]
	var nv := verts.size()
	var c0: PackedByteArray = src[Mesh.ARRAY_CUSTOM0]
	var arr := []; arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_NORMAL] = src[Mesh.ARRAY_NORMAL]
	arr[Mesh.ARRAY_TEX_UV] = src[Mesh.ARRAY_TEX_UV]
	arr[Mesh.ARRAY_INDEX] = src[Mesh.ARRAY_INDEX]
	if c0.size() == nv * 4:
		var bi := PackedInt32Array(); bi.resize(nv * 4)
		var bw := PackedFloat32Array(); bw.resize(nv * 4)
		for i in nv:
			var b0 := int(c0[i * 4])
			var b1 := int(c0[i * 4 + 1])
			var w0 := float(c0[i * 4 + 2]) / 255.0
			var w1 := 1.0 - w0
			bi[i * 4] = b0; bi[i * 4 + 1] = b1; bi[i * 4 + 2] = 0; bi[i * 4 + 3] = 0
			bw[i * 4] = w0; bw[i * 4 + 1] = w1; bw[i * 4 + 2] = 0.0; bw[i * 4 + 3] = 0.0
		arr[Mesh.ARRAY_BONES] = bi
		arr[Mesh.ARRAY_WEIGHTS] = bw
	var out := ArrayMesh.new()
	out.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	return out

func _build_rigged_export_scene(data: Dictionary, mname: String) -> Node3D:
	var root_3d := Node3D.new(); root_3d.name = str(data.id); root_3d.set_meta("extras", {"escarmouche_unit": data})
	var place := func(n: Node3D) -> void:
		n.scale = float(controls.scale.value) * Vector3(float(controls.scale_x.value), float(controls.scale_y.value), float(controls.scale_z.value)); n.position.y = float(controls.offset_y.value); n.rotation_degrees = Vector3(float(controls.pitch.value), 0.0, float(controls.roll.value)); root_3d.add_child(n); n.owner = root_3d
	var mat := StandardMaterial3D.new(); mat.roughness = float(controls.roughness.value); mat.metallic = float(controls.metallic.value); _ensure_texture_loaded()
	var mi := MeshInstance3D.new(); mi.name = "UnitMesh"; mi.material_override = mat
	if custom_mesh != null:
		if tex_work_img != null: mat.albedo_texture = ImageTexture.create_from_image(tex_work_img)
		if controls.tint_on.button_pressed: mat.albedo_color = controls.tint_col.color
		mi.mesh = custom_mesh; place.call(mi); return root_3d

	var st := SurfaceTool.new(); st.create_from(_skinned_mesh_from_msh(Assets.mesh(mname)[0][0]), 0); st.generate_tangents(); mi.mesh = st.commit()
	_export_textures(mat, mi.mesh.surface_get_arrays(0), mname)

	# Vrai squelette : hiérarchie et repères de repos d'anims.json, poses tirées des matrices de .bones
	var horse := mname.begins_with("cav_"); var rig_name := "horse" if horse else "foot"
	var table := Assets.bones(rig_name).get_image(); var inf: Dictionary = Assets.info[rig_name]; var nb := int(inf.bones); var par: Array = inf.rig.parents
	var skel := Skeleton3D.new(); skel.name = "Armature"; place.call(skel); var skin := Skin.new(); var rest: Array[Transform3D] = []
	for b in nb:
		rest.append(Assets.rest(inf, b)); skel.add_bone(inf.rig.names[b]); skin.add_bind(b, rest[b].affine_inverse())
	for b in nb: skel.set_bone_parent(b, int(par[b])); skel.set_bone_rest(b, Assets.local(rest, par, b)); skel.set_bone_pose(b, Assets.local(rest, par, b))
	skel.add_child(mi); mi.owner = root_3d; mi.skin = skin; mi.skeleton = NodePath("..")

	var ap := AnimationPlayer.new(); ap.name = "AnimationPlayer"; root_3d.add_child(ap); ap.owner = root_3d; var lib := AnimationLibrary.new()
	for a in ANIMS:
		var cname: String = a[3] if horse else a[2]
		if not inf.clips.has(cname): continue
		var cl: Array = inf.clips[cname]; var f0 := int(cl[0]); var n := int(cl[1]); var fps := Assets.rate(rig_name, cname); var cyc := int(cl[2]) == n
		var anim := Animation.new(); anim.step = 1.0 / fps; anim.length = maxf(1, n if cyc else n - 1) / fps; anim.loop_mode = Animation.LOOP_LINEAR if cyc else Animation.LOOP_NONE
		var poses := range(n + int(cyc)).map(func(k): return range(nb).map(func(b): return _bone_xform(table, b, f0 + k % n) * rest[b]))  # un cycle finit sur sa première image
		for b in nb:
			var path := NodePath("Armature:" + str(inf.rig.names[b])); var tr := [anim.add_track(Animation.TYPE_POSITION_3D), anim.add_track(Animation.TYPE_ROTATION_3D)]; var sized := poses.any(func(g): return absf(g[b].basis.x.length() - 1.) > .01)
			if sized: tr.append(anim.add_track(Animation.TYPE_SCALE_3D))
			for t in tr: anim.track_set_path(t, path)
			for k in poses.size():
				var x: Transform3D = Assets.local(poses[k], par, b); var at := k / fps; anim.position_track_insert_key(tr[0], at, x.origin); anim.rotation_track_insert_key(tr[1], at, x.basis.orthonormalized().get_rotation_quaternion())
				if sized: anim.scale_track_insert_key(tr[2], at, x.basis.get_scale())
		lib.add_animation(_anim_name(a), anim)
	ap.add_animation_library("", lib)
	return root_3d

static func _anim_name(a: Array) -> String: return str(a[0]).replace(" ", "_").replace("é", "e").replace("è", "e")

## Couleur avec le masque d'équipe en alpha, comme le jeu la relit ; normales tangentes et rugosité pour les logiciels 3D.
func _export_textures(mat: StandardMaterial3D, arr: Array, mname: String) -> void:
	var nrm := Assets.image(load(Assets.DIR + mname + "_n.png")); var side := nrm.get_width(); mat.albedo_texture = ImageTexture.create_from_image(tex_work_img) if tex_work_img != null else load(Assets.DIR + mname + "_a.png")
	var maps: Array = ClassDB.class_call_static("Core", "convert_normals", arr[Mesh.ARRAY_NORMAL], arr[Mesh.ARRAY_TANGENT], arr[Mesh.ARRAY_TEX_UV], arr[Mesh.ARRAY_INDEX], nrm.get_data(), PackedByteArray(), side); var tex := func(i: int) -> ImageTexture: return ImageTexture.create_from_image(Image.create_from_data(side, side, false, Image.FORMAT_RGBA8, maps[i]))
	mat.normal_enabled = true; mat.normal_texture = tex.call(0); mat.roughness = 1.; mat.roughness_texture = tex.call(1); mat.roughness_texture_channel = BaseMaterial3D.TEXTURE_CHANNEL_GREEN

## Couleur d'équipe de l'aperçu, mêlée à la teinte choisie.
func _tint_color() -> Color:
	var base := Color(0.62, 0.22, 0.20) if controls.helmet.selected == 1 else Color(0.16, 0.34, 0.78)
	return base.lerp(controls.tint_col.color, clampf(float(controls.tint_strength.value), 0.1, 1.0)) if controls.tint_on.button_pressed else base

func _export_glb_dialog() -> void:
	if DisplayServer.get_name() == "headless": return
	var fd := FileDialog.new(); fd.file_mode = FileDialog.FILE_MODE_SAVE_FILE; fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.glb ; Modèle 3D riggé + animations (Blender)", "*.gltf ; Modèle 3D glTF JSON"])
	fd.current_file = str(_collect_form().id) + ".glb"
	fd.file_selected.connect(func(p: String):
		var data := _collect_form()
		var root_3d := _build_rigged_export_scene(data, _current_model_name())
		var doc := GLTFDocument.new(); var st := GLTFState.new()
		var err := doc.append_from_scene(root_3d, st)
		if err == OK: err = doc.write_to_filesystem(st, p)
		root_3d.free()
		var json_path := p.get_basename() + ".json"
		var jf := FileAccess.open(json_path, FileAccess.WRITE)
		if jf: jf.store_string(JSON.stringify(data, "\t")); jf.close()
		if err == OK:
			note.modulate = Color("86efac"); note.text = "Export 3D riggé + %d animations réussi : %s + %s" % [ANIMS.size(), p.get_file(), json_path.get_file()]
		else:
			note.modulate = Color("ff8a5a"); note.text = "Erreur export 3D (code %d)" % err
		fd.queue_free()
	)
	add_child(fd); fd.popup_centered(Vector2i(740, 480))

func _import_glb_dialog() -> void:
	if DisplayServer.get_name() == "headless": return
	var fd := FileDialog.new(); fd.file_mode = FileDialog.FILE_MODE_OPEN_FILE; fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.glb, *.gltf ; Modèle 3D Blender / glTF 2.0"])
	fd.file_selected.connect(func(p: String):
		if _load_custom_glb(p, true):
			var jpath := p.get_basename() + ".json"
			if FileAccess.file_exists(jpath):
				var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(jpath))
				if parsed is Dictionary and parsed.has("id"):
					cur = parsed; cur.appearance.custom_mesh = custom_mesh_file; _sync_form()
			var fits := not Assets.bake_glb_to_game_mesh(p, _current_model_name()).is_empty()
			note.modulate = Color("86efac" if fits else "ff8a5a"); note.text = ("Modèle 3D importé : %s" if fits else "%s : squelette différent de celui du jeu, la bataille gardera le modèle d'origine. Repartir d'un nouvel export.") % p.get_file()
		else:
			note.modulate = Color("ff8a5a"); note.text = "Impossible de lire ce fichier 3D glTF/GLB"
		fd.queue_free()
	)
	add_child(fd); fd.popup_centered(Vector2i(740, 480))

func _find_first_mesh_node(n: Node) -> MeshInstance3D:
	if n is MeshInstance3D and n.mesh != null: return n
	for c in n.get_children():
		var r := _find_first_mesh_node(c)
		if r != null: return r
	return null

func _find_anim_player(n: Node) -> AnimationPlayer:
	if n is AnimationPlayer: return n
	for c in n.get_children():
		var r := _find_anim_player(c)
		if r != null: return r
	return null

func _load_custom_glb(path: String, copy_to_units: bool) -> bool:
	var doc := GLTFDocument.new(); var st := GLTFState.new()
	if doc.append_from_file(path, st) != OK: return false
	var sc := doc.generate_scene(st)
	if sc == null: return false
	var found := _find_first_mesh_node(sc)
	if found == null: sc.free(); return false
	custom_mesh = found.mesh.duplicate()
	var smat := found.get_active_material(0)
	if smat is BaseMaterial3D and smat.albedo_texture != null:
		var img: Image = smat.albedo_texture.get_image()
		if img:
			img = img.duplicate()
			if img.is_compressed(): img.decompress()
			img.convert(Image.FORMAT_RGBA8)
			tex_base_img = img.duplicate(); tex_work_img = img.duplicate(); tex_dirty = true
			if tex_rect: tex_rect.texture = ImageTexture.create_from_image(tex_work_img)
	sc.free()
	if copy_to_units:
		var id := App.clean(controls.id.text).to_lower().replace(" ", "_")
		if id == "": id = "custom_mesh"
		var ext := path.get_extension().to_lower()
		custom_mesh_file = id + "." + (ext if ext in ["glb", "gltf"] else "glb")
		custom_glb_path = Rules.units_dir().path_join(custom_mesh_file)
		DirAccess.copy_absolute(path, custom_glb_path)
	else:
		custom_mesh_file = path.get_file()
		custom_glb_path = path
	if "mesh_lbl" in controls: controls.mesh_lbl.text = "Modèle 3D personnalisé : " + custom_mesh_file
	_update_preview_mesh()
	return true

func _clear_custom_mesh() -> void:
	custom_mesh = null; custom_mesh_file = ""; custom_glb_path = ""; custom_anim_players.clear()
	if "mesh_lbl" in controls: controls.mesh_lbl.text = "Modèle natif du jeu"
	tex_model_key = ""; _ensure_texture_loaded(); _update_preview_mesh()

# ---------------------------------------------------------------- RENDU 3D PREVIEW
func _update_preview_mesh() -> void:
	if DisplayServer.get_name() == "headless" or preview_mi == null or not ("costume" in controls): return
	_ensure_texture_loaded()
	var mname := _current_model_name()
	var horse: bool = str(COSTUMES[controls.costume.selected]).begins_with("cav_")
	var n := int(controls.squad.value) if show_squad else 1
	var sc := clampf(float(controls.scale.value), 0.75, 1.45)
	var svec := Vector3(sc * float(controls.scale_x.value), sc * float(controls.scale_y.value), sc * float(controls.scale_z.value))
	var off_y := float(controls.offset_y.value)
	var rot_b := Basis.from_euler(Vector3(deg_to_rad(float(controls.pitch.value)), 0.0, deg_to_rad(float(controls.roll.value)))).scaled(svec)
	var cols := n if squad_form == 1 else ((1 if n <= 6 else 2) if squad_form == 2 else maxi(1, int(ceil(sqrt(float(n))))))
	var sp := 1.65 if horse else 1.05

	var calc_pos := func(i: int) -> Vector3:
		if n <= 1: return Vector3(0.0, off_y, 0.0)
		var c_i := i % cols; var r_i := i / cols
		var lat := (float(c_i) - float(cols - 1) * 0.5) * sp
		var dep := (float(r_i) - float((n - 1) / cols) * 0.5) * sp
		if squad_form == 3: dep = -float(r_i) * sp - absf(lat) * 0.75
		return Vector3(lat, off_y, dep)

	for ch in custom_root.get_children(): ch.queue_free()
	custom_anim_players.clear()
	if custom_mesh != null:
		preview_mi.visible = false
		var mat := StandardMaterial3D.new()
		mat.roughness = float(controls.roughness.value); mat.metallic = float(controls.metallic.value)
		if tex_work_img != null: mat.albedo_texture = ImageTexture.create_from_image(tex_work_img)
		if controls.tint_on.button_pressed: mat.albedo_color = controls.tint_col.color
		var dyed: ImageTexture = null
		if tex_work_img != null: dyed = ImageTexture.create_from_image(Image.create_from_data(tex_work_img.get_width(), tex_work_img.get_height(), false, Image.FORMAT_RGBA8, ClassDB.class_call_static("Core", "dyed", Assets.masked(tex_work_img.duplicate()).get_data(), tex_work_img.get_width(), _tint_color())))
		for i in n:
			var inst: Node3D = null
			if custom_glb_path != "" and FileAccess.file_exists(custom_glb_path):
				var doc := GLTFDocument.new(); var st := GLTFState.new()
				if doc.append_from_file(custom_glb_path, st) == OK:
					inst = doc.generate_scene(st) as Node3D
			if inst != null:
				inst.transform = Transform3D(rot_b, calc_pos.call(i)); custom_root.add_child(inst); var shown := _find_first_mesh_node(inst); var own := shown.get_active_material(0) as BaseMaterial3D
				if dyed and own: own = own.duplicate(); own.albedo_texture = dyed; shown.set_surface_override_material(0, own)
				var ap := _find_anim_player(inst)
				if ap != null:
					custom_anim_players.append(ap)
					var al := ap.get_animation_list()
					if al.size() > 0:
						var wanted := ""
						for a in ANIMS:
							if a[1] == preview_anim: wanted = _anim_name(a)
							var cl: Array = Assets.info["horse" if horse else "foot"].clips[a[3] if horse else a[2]]  # glTF ne transporte pas les boucles : celles du jeu font foi
							if _anim_name(a) in al and int(cl[2]) == int(cl[1]): ap.get_animation(_anim_name(a)).loop_mode = Animation.LOOP_LINEAR
						ap.speed_scale = anim_speed
						ap.play(wanted if wanted in al else al[0])
			else:
				var mi := MeshInstance3D.new(); mi.mesh = custom_mesh; mi.material_override = mat
				mi.transform = Transform3D(rot_b, calc_pos.call(i)); custom_root.add_child(mi)
	else:
		preview_mi.visible = true
		var ms: ArrayMesh = Assets.mesh(mname)[0][0]
		var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.use_custom_data = true; mm.mesh = ms; mm.instance_count = n
		var base := _tint_color(); base.a = clampf(float(controls.wear.value), 0.0, 0.65)
		for i in n:
			mm.set_instance_transform(i, Transform3D(rot_b, calc_pos.call(i)))
			mm.set_instance_color(i, base)
		preview_mi.multimesh = mm
		var mat := Assets.material(mname, 0).duplicate() as ShaderMaterial
		if tex_dirty and tex_work_img != null:
			mat.set_shader_parameter("tex_a", ImageTexture.create_from_image(tex_work_img))
		preview_mi.material_override = mat

	var clips: Dictionary = Assets.info.horse.clips if horse else Assets.info.foot.clips
	var cname := "ridle" if horse else "idle"
	for a in ANIMS:
		if a[1] == preview_anim:
			var wanted: String = a[3] if horse else a[2]
			if clips.has(wanted): cname = wanted
			break
	var c: Array = clips.get(cname, clips.values()[0])
	preview_clip = Vector4(float(c[0]), float(c[1]), float(c[2]), Assets.rate("horse" if horse else "foot", cname) / maxf(1.0, float(c[1])))
	if timeline_slider:
		timeline_slider.max_value = maxf(0.0, float(c[1]) - 1.0)
	_update_3d_rings()

# ---------------------------------------------------------------- DONNÉES, BANC D'ESSAI & FORMULAIRE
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
	note.modulate = Color("d8b4fe"); note.text = "Pouvoir enregistré : %s" % entry.fr

func _refresh_list() -> void:
	for c in list_box.get_children(): c.queue_free()
	var q := search_edit.text.strip_edges().to_lower() if search_edit else ""
	for path in App.files(Rules.units_dir(), ".json"):
		if path.get_file().begins_with("_"): continue
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if not (parsed is Dictionary): continue
		var nm: String = str(parsed.get("name", {}).get(_lang(), parsed.get("id", path.get_file())))
		if q != "" and not nm.to_lower().contains(q) and not str(parsed.get("id", "")).to_lower().contains(q): continue
		var b := App.button(nm, func(): cur = parsed; _sync_form(), 196); b.custom_minimum_size.y = 32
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
	controls.roughness.value = float(ap.get("roughness", 0.78))
	controls.metallic.value = float(ap.get("metallic", 0.05))
	controls.scale.value = float(ap.get("scale", 1.0))
	var sxyz: Array = ap.get("scale_xyz", [1.0, 1.0, 1.0])
	controls.scale_x.value = float(sxyz[0]) if sxyz.size() > 0 else 1.0
	controls.scale_y.value = float(sxyz[1]) if sxyz.size() > 1 else 1.0
	controls.scale_z.value = float(sxyz[2]) if sxyz.size() > 2 else 1.0
	controls.offset_y.value = float(ap.get("offset_y", 0.0))
	controls.pitch.value = float(ap.get("pitch", 0.0))
	controls.roll.value = float(ap.get("roll", 0.0))
	anim_speed = float(ap.get("anim_speed", 1.0)); controls.anim_speed.value = anim_speed
	var vfx: Dictionary = ap.get("vfx", {})
	if str(vfx.get("muzzle_color", "")).length() >= 6: controls.vfx_muzzle.color = Color(str(vfx.muzzle_color))
	if str(vfx.get("aura_color", "")).length() >= 6: controls.vfx_aura.color = Color(str(vfx.aura_color))
	if str(vfx.get("magic_color", "")).length() >= 6: controls.vfx_magic.color = Color(str(vfx.magic_color))

	custom_mesh = null; custom_mesh_file = str(ap.get("custom_mesh", ""))
	if custom_mesh_file != "" and FileAccess.file_exists(Rules.units_dir().path_join(custom_mesh_file)):
		_load_custom_glb(Rules.units_dir().path_join(custom_mesh_file), false)
	else:
		custom_mesh_file = ""; controls.mesh_lbl.text = "Modèle natif du jeu"
	custom_tex_file = str(ap.get("custom_texture", "")); tex_model_key = ""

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
	var mg: Variant = cur.get("magic", null)
	if magic_unlocked:
		if magic_opt.selected > 0:
			var p: Dictionary = magic_opt.get_item_metadata(magic_opt.selected)
			mg = {
				"id": p.id, "school": p.school, "effect": p.effect, "cooldown": int(p.cooldown),
				"range": int(p.range), "radius": int(p.radius), "power": int(p.power),
				"color": "#" + controls.vfx_magic.color.to_html(false), "fr": p.get("fr", p.id), "en": p.get("en", p.id),
			}
		else:
			mg = null
	var out := {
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
			"roughness": snappedf(float(controls.roughness.value), 0.05),
			"metallic": snappedf(float(controls.metallic.value), 0.05),
			"scale": snappedf(float(controls.scale.value), 0.05),
			"scale_xyz": [snappedf(float(controls.scale_x.value), 0.05), snappedf(float(controls.scale_y.value), 0.05), snappedf(float(controls.scale_z.value), 0.05)],
			"offset_y": snappedf(float(controls.offset_y.value), 0.05),
			"pitch": snappedf(float(controls.pitch.value), 1.0),
			"roll": snappedf(float(controls.roll.value), 1.0),
			"anim_speed": snappedf(float(controls.anim_speed.value), 0.05),
			"custom_mesh": custom_mesh_file,
			"custom_texture": custom_tex_file,
			"vfx": {"muzzle_color": "#" + controls.vfx_muzzle.color.to_html(false), "aura_color": "#" + controls.vfx_aura.color.to_html(false)},
		},
		"stats": {
			"hp": int(controls.hp.value), "armor": int(controls.armor.value),
			"speed": int(controls.speed.value), "sight": int(controls.sight.value),
			"aura": int(controls.aura.value) * 100, "heal": int(controls.heal.value),
			"mines": int(controls.mines.value), "smoke": int(controls.smoke.value),
			"aa": int(controls.aa.value), "aa_range": int(controls.aa_range.value) * 100,
		},
		"weapon1": w1_out, "weapon2": w2_out,
	}
	if mg != null:
		out.appearance.vfx["magic_color"] = "#" + controls.vfx_magic.color.to_html(false)
		out["magic"] = mg
	return out

func _apply_json_text() -> void:
	var parsed: Variant = JSON.parse_string(json_edit.text)
	if parsed is Dictionary and parsed.has("id"):
		cur = parsed; _sync_form(); note.modulate = Color("86efac"); note.text = "JSON appliqué"
	else:
		note.modulate = Color("ff8a5a"); note.text = "JSON invalide (champ id requis)"

func _save_cur() -> void:
	var data := _collect_form()
	if tex_dirty and tex_work_img != null:
		custom_tex_file = str(data.id) + "_albedo.png"
		tex_work_img.save_png(Rules.units_dir().path_join(custom_tex_file))
		data.appearance.custom_texture = custom_tex_file
	var path := Rules.units_dir().path_join(str(data.id) + ".json")
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null: note.modulate = Color("ff8a5a"); note.text = tr("UC_ERR"); return
	f.store_string(JSON.stringify(data, "\t")); f.close()
	cur = data
	Assets.drop_custom_cache("custom_" + str(data.id))
	Icons.tex.clear(); Icons.gray.clear()
	var main := get_tree().root.get_node_or_null("Main")
	if main and main.has_method("reload_units"): main.reload_units()
	else: Rules.refresh()
	_refresh_list()
	note.modulate = Color("86efac"); note.text = tr("UC_SAVED") % str(data.id)

func _delete_cur() -> void:
	var id := str(cur.get("id", ""))
	if id == "": return
	var path := Rules.units_dir().path_join(id + ".json")
	if FileAccess.file_exists(path): DirAccess.remove_absolute(path)
	Rules.refresh(); _reset_cur(); _refresh_list(); _sync_form()
	note.modulate = App.DIM; note.text = tr("UC_DELETED")

func _import_dialog() -> void:
	var fd := FileDialog.new(); fd.file_mode = FileDialog.FILE_MODE_OPEN_FILE; fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.json ; Unit JSON"])
	fd.file_selected.connect(func(p: String):
		var raw := FileAccess.get_file_as_string(p); var parsed: Variant = JSON.parse_string(raw)
		if parsed is Dictionary and parsed.has("id"):
			var dst := Rules.units_dir().path_join(App.clean(str(parsed.id)) + ".json")
			var f := FileAccess.open(dst, FileAccess.WRITE); if f: f.store_string(raw); f.close()
			cur = parsed; Rules.refresh(); _refresh_list(); _sync_form()
			note.modulate = Color("86efac"); note.text = tr("UC_IMPORTED") % str(parsed.id)
		else:
			note.modulate = Color("ff8a5a"); note.text = tr("UC_ERR")
		fd.queue_free()
	)
	add_child(fd); fd.popup_centered(Vector2i(720, 460))
