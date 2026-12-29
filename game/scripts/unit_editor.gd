class_name UnitEditor
extends PanelContainer
## Atelier de création d'unités intégré : costumes, 2 armes, caractéristiques, import JSON et 54 pouvoirs magiques (code secret).
signal closed

const COSTUMES := ["rifle", "sabre", "smg", "lmg", "sniper", "grenadier", "sapper", "flamer", "officer", "medic", "cav_sabre", "cav_rifle"]
const HELMETS := ["adrian", "stahlhelm"]
const BUILDINGS := ["barracks", "stable", "hq"]
const SCHOOLS := ["all", "fire", "ice", "storm", "earth", "light", "shadow"]

var weapons: Array = []
var powers: Array = []
var magic_unlocked := false
var cur := {}
var list_box := VBoxContainer.new()
var note := Label.new()
var magic_box := VBoxContainer.new()
var magic_opt: OptionButton
var magic_desc := Label.new()
var school_filter := "all"
var controls := {}

func _ready() -> void:
	weapons = JSON.parse_string(ClassDB.class_call_static("Core", "weapon_catalog"))
	powers = JSON.parse_string(ClassDB.class_call_static("Core", "magic_catalog"))
	set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	grow_horizontal = Control.GROW_DIRECTION_BOTH; grow_vertical = Control.GROW_DIRECTION_BOTH
	custom_minimum_size = Vector2(920, 600)
	_reset_cur()
	_build()
	_refresh_list()

func _reset_cur() -> void:
	cur = {
		"format": "escarmouche-unit-v1",
		"id": "custom_" + str(int(Time.get_unix_time_from_system()) % 10000),
		"name": {"fr": "Soldat d'élite", "en": "Elite Trooper"},
		"description": {"fr": "Unité personnalisée.", "en": "Custom unit."},
		"at": "barracks", "squad": 6, "cost": [100, 0], "time": 180,
		"appearance": {"costume": "rifle", "helmet": "adrian", "tint": "", "scale": 1.0},
		"stats": {"hp": 240, "armor": 4, "speed": 300, "sight": 58, "aura": 0, "heal": 0, "mines": 0, "smoke": 0},
		"weapon1": "rifle_std", "weapon2": "none", "magic": null,
	}

func _lang() -> String: return "en" if App.opt.lang == "en" else "fr"

func _build() -> void:
	var root := VBoxContainer.new(); root.add_theme_constant_override("separation", 8); add_child(root)
	var hdr := HBoxContainer.new(); root.add_child(hdr)
	hdr.add_child(App.text("UNIT_CREATOR", 26, App.GOLD, true))
	var sp := Control.new(); sp.size_flags_horizontal = Control.SIZE_EXPAND_FILL; hdr.add_child(sp)
	hdr.add_child(App.button("UC_FOLDER", func(): OS.shell_open(Rules.units_dir())))
	hdr.add_child(App.button("UC_IMPORT", _import_dialog))
	hdr.add_child(App.button("BACK", func(): closed.emit()))

	var body := HBoxContainer.new(); body.size_flags_vertical = Control.SIZE_EXPAND_FILL; body.add_theme_constant_override("separation", 12); root.add_child(body)

	# Colonne gauche : liste des unités personnalisées dans units/
	var left := VBoxContainer.new(); left.custom_minimum_size.x = 220; body.add_child(left)
	left.add_child(App.button("UC_NEW", func(): _reset_cur(); _sync_form()))
	var lsc := ScrollContainer.new(); lsc.size_flags_vertical = Control.SIZE_EXPAND_FILL; lsc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; left.add_child(lsc)
	list_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL; lsc.add_child(list_box)
	left.add_child(App.button("UC_DELETE", _delete_cur))

	# Colonne droite : formulaire complet
	var rsc := ScrollContainer.new(); rsc.size_flags_horizontal = Control.SIZE_EXPAND_FILL; rsc.size_flags_vertical = Control.SIZE_EXPAND_FILL; rsc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; body.add_child(rsc)
	var form := VBoxContainer.new(); form.size_flags_horizontal = Control.SIZE_EXPAND_FILL; form.add_theme_constant_override("separation", 6); rsc.add_child(form)

	var add_line := func(key: String, label_k: String) -> LineEdit:
		var e := LineEdit.new(); e.custom_minimum_size.x = 260; form.add_child(App.row(label_k, e)); controls[key] = e; return e
	add_line.call("id", "ID")
	add_line.call("name_fr", "UC_NAME_FR")
	add_line.call("name_en", "UC_NAME_EN")
	add_line.call("desc_fr", "UC_DESC_FR")
	add_line.call("desc_en", "UC_DESC_EN")

	# Apparence
	var c_opt := App.choice(COSTUMES.map(func(c): return tr("U_" + c)), 0, func(_i): pass, 260)
	form.add_child(App.row("UC_COSTUME", c_opt)); controls["costume"] = c_opt
	var h_opt := App.choice(["Adrian (Bleu)", "Stahlhelm (Rouge)"], 0, func(_i): pass, 260)
	form.add_child(App.row("UC_HELMET", h_opt)); controls["helmet"] = h_opt
	var tint_row := HBoxContainer.new(); var tint_on := CheckBox.new(); var tint_col := ColorPickerButton.new(); tint_col.custom_minimum_size = Vector2(90, 28); tint_col.color = Color("5a7a4c"); tint_row.add_child(tint_on); tint_row.add_child(tint_col)
	form.add_child(App.row("UC_TINT", tint_row)); controls["tint_on"] = tint_on; controls["tint_col"] = tint_col
	var sc_sp := SpinBox.new(); sc_sp.min_value = 0.8; sc_sp.max_value = 1.35; sc_sp.step = 0.05; sc_sp.value = 1.0; form.add_child(App.row("UC_SCALE", sc_sp)); controls["scale"] = sc_sp

	# Armes 1 et 2
	var w_labels := weapons.map(func(w): return "%s (%d dmg, %d m)" % [w[_lang()], int(w.w.dmg), int(w.w.range / 100)])
	var w1 := App.choice(w_labels, 0, func(_i): pass, 300); form.add_child(App.row("UC_W1", w1)); controls["w1"] = w1
	var w2 := App.choice([tr("UC_NONE")] + w_labels, 0, func(_i): pass, 300); form.add_child(App.row("UC_W2", w2)); controls["w2"] = w2

	# Caractéristiques
	var at_opt := App.choice(BUILDINGS.map(func(b): return tr("B_" + b)), 0, func(_i): pass, 260); form.add_child(App.row("UC_AT", at_opt)); controls["at"] = at_opt
	var add_spin := func(key: String, lbl: String, mn: float, mx: float, st: float, val: float) -> void:
		var s := SpinBox.new(); s.min_value = mn; s.max_value = mx; s.step = st; s.value = val; form.add_child(App.row(lbl, s)); controls[key] = s
	add_spin.call("squad", "UC_SQUAD", 1, 12, 1, 6)
	add_spin.call("hp", "UC_HP", 60, 1500, 10, 240)
	add_spin.call("armor", "UC_ARMOR", 0, 90, 1, 4)
	add_spin.call("speed", "UC_SPEED", 120, 950, 10, 300)
	add_spin.call("sight", "UC_SIGHT", 30, 120, 5, 58)
	add_spin.call("aura", "UC_AURA", 0, 30, 2, 0)
	add_spin.call("heal", "UC_HEAL", 0, 20, 1, 0)
	add_spin.call("mines", "UC_MINES", 0, 10, 1, 0)
	add_spin.call("smoke", "UC_SMOKE", 0, 4, 1, 0)
	add_spin.call("cost_s", "UC_COST_S", 20, 1000, 10, 100)
	add_spin.call("cost_f", "UC_COST_F", 0, 500, 10, 0)

	# Code secret -> Pouvoirs magiques (54)
	form.add_child(HSeparator.new())
	var sec := LineEdit.new(); sec.placeholder_text = tr("UC_SECRET_PH"); sec.custom_minimum_size.x = 220
	sec.text_changed.connect(func(t: String):
		if not magic_unlocked and ClassDB.class_call_static("Core", "check_secret", t):
			magic_unlocked = true; magic_box.visible = true; note.modulate = Color("c77dff"); note.text = tr("UC_MAGIC_UNLOCKED")
	)
	form.add_child(App.row("UC_SECRET", sec))

	magic_box.visible = false; magic_box.add_theme_constant_override("separation", 4); form.add_child(magic_box)
	var sch := App.choice(SCHOOLS, 0, func(i): school_filter = SCHOOLS[i]; _fill_magic_opt(), 220)
	magic_box.add_child(App.row("UC_MAGIC_SCHOOL", sch))
	magic_opt = OptionButton.new(); magic_opt.custom_minimum_size.x = 300; magic_opt.item_selected.connect(func(_i): _update_magic_desc())
	magic_box.add_child(App.row("UC_MAGIC_POWER", magic_opt))
	magic_desc = App.text("", 13, Color("d8b4fe")); magic_desc.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; magic_box.add_child(magic_desc)
	_fill_magic_opt()

	# Pied de page : enregistrer + retour
	var foot := HBoxContainer.new(); root.add_child(foot)
	foot.add_child(App.button("UC_SAVE", _save_cur))
	note = App.text("", 14, Color("9fe08a")); note.size_flags_horizontal = Control.SIZE_EXPAND_FILL; foot.add_child(note)
	_sync_form()

func _fill_magic_opt(select_id := "") -> void:
	magic_opt.clear()
	magic_opt.add_item(tr("UC_NONE"), 0)
	var idx := 1; var pick := 0
	for p in powers:
		if school_filter != "all" and p.school != school_filter: continue
		magic_opt.add_item("[%s] %s" % [p.school.to_upper(), p[_lang()]], idx)
		magic_opt.set_item_metadata(idx, p)
		if p.id == select_id: pick = idx
		idx += 1
	magic_opt.selected = pick
	_update_magic_desc()

func _update_magic_desc() -> void:
	var p: Variant = magic_opt.get_item_metadata(magic_opt.selected) if magic_opt.selected > 0 else null
	magic_desc.text = (p["desc_" + _lang()] + " (cd %.1fs)" % [p.cooldown / 20.]) if p else ""

func _sync_form() -> void:
	controls.id.text = cur.get("id", "custom_unit")
	controls.name_fr.text = cur.get("name", {}).get("fr", "")
	controls.name_en.text = cur.get("name", {}).get("en", "")
	controls.desc_fr.text = cur.get("description", {}).get("fr", "")
	controls.desc_en.text = cur.get("description", {}).get("en", "")
	var ap: Dictionary = cur.get("appearance", {})
	controls.costume.selected = maxi(0, COSTUMES.find(ap.get("costume", "rifle")))
	controls.helmet.selected = 1 if ap.get("helmet", "adrian") == "stahlhelm" else 0
	var tn: String = ap.get("tint", "")
	controls.tint_on.button_pressed = tn != ""
	if tn != "": controls.tint_col.color = Color(tn)
	controls.scale.value = float(ap.get("scale", 1.0))
	var w_ids := weapons.map(func(w): return w.id)
	var w1_v: Variant = cur.get("weapon1", "rifle_std")
	var w2_v: Variant = cur.get("weapon2", "none")
	controls.w1.selected = maxi(0, w_ids.find(w1_v if w1_v is String else w1_v.get("preset", "rifle_std")))
	var w2_id: String = w2_v if w2_v is String else (w2_v.get("preset", "none") if w2_v is Dictionary else "none")
	controls.w2.selected = (w_ids.find(w2_id) + 1) if w2_id in w_ids else 0
	controls.at.selected = maxi(0, BUILDINGS.find(cur.get("at", "barracks")))
	controls.squad.value = int(cur.get("squad", 6))
	var st: Dictionary = cur.get("stats", {})
	controls.hp.value = int(st.get("hp", 240))
	controls.armor.value = int(st.get("armor", 0))
	controls.speed.value = int(st.get("speed", 290))
	controls.sight.value = int(st.get("sight", 55))
	controls.aura.value = int(st.get("aura", 0)) / 100
	controls.heal.value = int(st.get("heal", 0))
	controls.mines.value = int(st.get("mines", 0))
	controls.smoke.value = int(st.get("smoke", 0))
	var co: Array = cur.get("cost", [100, 0])
	controls.cost_s.value = int(co[0]); controls.cost_f.value = int(co[1])
	var mg: Variant = cur.get("magic")
	var mid: String = mg.get("id", "") if mg is Dictionary else ""
	if mid != "": magic_unlocked = true; magic_box.visible = true
	_fill_magic_opt(mid)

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
			"tint": ("#" + controls.tint_col.color.to_html(false)) if controls.tint_on.button_pressed else "",
			"scale": snappedf(controls.scale.value, 0.05),
		},
		"stats": {
			"hp": int(controls.hp.value), "armor": int(controls.armor.value),
			"speed": int(controls.speed.value), "sight": int(controls.sight.value),
			"aura": int(controls.aura.value) * 100, "heal": int(controls.heal.value),
			"mines": int(controls.mines.value), "smoke": int(controls.smoke.value),
		},
		"weapon1": w1_id,
		"weapon2": null if w2_id == "none" else w2_id,
		"magic": mg,
	}

func _save_cur() -> void:
	var d := _collect_form()
	var path := Rules.units_dir().path_join(d.id + ".json")
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null: note.modulate = Color("ff8a5a"); note.text = "Erreur d'écriture : " + path; return
	f.store_string(JSON.stringify(d, "  ")); f.close()
	cur = d
	_reload_all()
	_refresh_list()
	note.modulate = Color("9fe08a"); note.text = tr("UC_SAVED") % d.id

func _delete_cur() -> void:
	var id := App.clean(controls.id.text).to_lower().replace(" ", "_")
	if id == "": return
	var path := Rules.units_dir().path_join(id + ".json")
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(path)
		_reload_all(); _reset_cur(); _sync_form(); _refresh_list()
		note.modulate = Color("ffb08a"); note.text = tr("UC_DELETED")

func _import_dialog() -> void:
	var fd := FileDialog.new()
	fd.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.json ; Escarmouche Unit JSON"])
	fd.file_selected.connect(func(p: String):
		var txt := FileAccess.get_file_as_string(p)
		var parsed: Variant = JSON.parse_string(txt)
		if not parsed is Dictionary or not parsed.has("id"):
			note.modulate = Color("ff8a5a"); note.text = "JSON invalide"; fd.queue_free(); return
		var dest := Rules.units_dir().path_join(str(parsed.id) + ".json")
		var out := FileAccess.open(dest, FileAccess.WRITE)
		if out: out.store_string(txt); out.close()
		cur = parsed; _sync_form(); _reload_all(); _refresh_list()
		note.modulate = Color("9fe08a"); note.text = tr("UC_IMPORTED") % str(parsed.id)
		fd.queue_free()
	)
	fd.canceled.connect(fd.queue_free)
	add_child(fd); fd.popup_centered(Vector2i(700, 480))

func _refresh_list() -> void:
	for c in list_box.get_children(): c.queue_free()
	var dir := Rules.units_dir()
	if not DirAccess.dir_exists_absolute(dir): return
	for fn in DirAccess.get_files_at(dir):
		if not fn.ends_with(".json"): continue
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(dir.path_join(fn)))
		if not parsed is Dictionary: continue
		var label: String = parsed.get("name", {}).get(_lang(), parsed.get("id", fn))
		list_box.add_child(App.button(label, func(): cur = parsed; _sync_form()))

func _reload_all() -> void:
	var m := get_tree().root.get_node_or_null("Main")
	if m and m.has_method("reload_units"): m.reload_units()
	else: Rules.reload()
