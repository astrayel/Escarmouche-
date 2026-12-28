class_name Place
extends PanelContainer
## Carte d'un lieu réel : recherche (Nominatim), données (Overpass, et IGN en France) et relief (Terrarium). Services réglables dans options.json ; une adresse vide désactive le service.
signal closed
signal made(map: PackedByteArray)
const AGENT := "User-Agent: Escarmouche/%s (jeu de strategie Godot, import a la demande)"
const SIZES := [256, 384, 512, 640, 768, 1024, 1536, 2304]
var find := LineEdit.new(); var hits := VBoxContainer.new(); var note := App.text("", 15, App.GOLD); var go: Button; var back: Button; var search: Button; var house: Button; var at := Vector2i.ZERO; var label := ""; var size_i := 1; var players := 2; var busy := false
func _ready() -> void:
	set_anchors_and_offsets_preset(PRESET_CENTER); grow_horizontal = GROW_DIRECTION_BOTH; grow_vertical = GROW_DIRECTION_BOTH; var v := VBoxContainer.new(); v.custom_minimum_size.x = 760; add_child(v); v.add_child(App.text("OSM_TITLE", 28, App.GOLD, true))
	var h := HBoxContainer.new(); v.add_child(h); find.placeholder_text = "OSM_HINT"; find.size_flags_horizontal = SIZE_EXPAND_FILL; find.text_submitted.connect(func(_t): _search()); h.add_child(find); search = App.button("OSM_SEARCH", _search); h.add_child(search)
	hits.custom_minimum_size.y = 220; v.add_child(hits); v.add_child(App.row("MAP_SIZE", App.choice(SIZES.map(func(x): return "%d m" % x), size_i, func(i): size_i = i, 200))); v.add_child(App.row("MAP_PLAYERS", App.choice(range(2, 9), players - 2, func(i): players = i + 2, 200)))
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; v.add_child(note); go = App.button("OSM_IMPORT", _import); v.add_child(go); house = App.button("", _house); v.add_child(house); v.add_child(App.credit("OSM_NOTE")); back = App.button("BACK", func(): closed.emit()); v.add_child(back); _lock(false); find.grab_focus.call_deferred()
func _lock(on: bool) -> void: busy = on; go.disabled = on or label == ""; search.disabled = on; back.disabled = on; house.disabled = on or label == "" and App.opt.immeuble == ""; house.text = "OSM_HOUSE" if App.opt.immeuble == "" else "OSM_HOUSE_OFF"
## Pose l'immeuble mansardé au lieu choisi, pour toutes les cartes qui le contiennent, ou l'enlève. L'emplacement reste dans options.json.
func _house() -> void:
	App.opt.immeuble = "%d %d" % [at.x, at.y] if App.opt.immeuble == "" else ""; App.store(); note.text = "OSM_HOUSE_ON" if App.opt.immeuble else ""; _lock(false)
func _pick(p: Vector2i, n: String) -> void: at = p; label = n; note.text = tr("OSM_PICK") % n; _lock(false)
## Coordonnées saisies ou contenues dans un lien collé, sinon {}.
static func coords(t: String) -> Dictionary:
	var m := RegEx.create_from_string("(-?\\d{1,2}\\.\\d+)\\s*[,;/ ]\\s*(-?\\d{1,3}\\.\\d+)").search(t); if not m: return {}
	var a := float(m.get_string(1)); var o := float(m.get_string(2)); return {"lat": a, "lon": o} if absf(a) < 80. and absf(o) <= 180. else {}
static func micro(a: float, o: float) -> Vector2i: return Vector2i(roundi(a * 1e6), roundi(o * 1e6))
func _search() -> void:
	var t := find.text.strip_edges(); if busy or t == "": return
	for c in hits.get_children(): c.queue_free()
	var c := coords(t); if c: _pick(micro(c.lat, c.lon), tr("OSM_AT") % [c.lat, c.lon]); return
	_lock(true); note.text = "SEARCHING"; var r := await _http([App.opt.geocoder + "?format=jsonv2&limit=6&accept-language=%s&q=%s" % [App.opt.lang, t.uri_encode()]]); var l: Variant = JSON.parse_string(r.get_string_from_utf8()) if r else null
	await get_tree().create_timer(1.).timeout; _lock(false)  # une requête par seconde au plus
	if not l is Array: note.text = "OSM_NET"; return
	note.text = "" if l else "OSM_NONE"
	for q: Dictionary in l: var n: String = q.get("name", "") if q.get("name", "") else q.display_name.get_slice(",", 0); var b := App.button(q.display_name, _pick.bind(micro(float(q.lat), float(q.lon)), n.left(40))); b.clip_text = true; b.alignment = HORIZONTAL_ALIGNMENT_LEFT; hits.add_child(b)
func _import() -> void:
	if busy: return
	_lock(true); note.text = "OSM_LOAD"; var sz: int = SIZES[size_i]; var txt: String = ClassDB.class_call_static("Core", "osm_plan", at.x / 1e6, at.y / 1e6, sz); var plan: Dictionary = JSON.parse_string(txt)
	var file := "user://lieux/%d_%d_%d.json" % [at.x, at.y, sz]; var data := await _http(Array(App.opt.overpass.split(" ", false)), file, "data=" + String(plan.query).uri_encode()); if data.is_empty(): _lock(false); note.text = "OSM_NET"; return
	note.text = "OSM_DEM"; var im := Image.create_empty(int(plan.nx) * 256, int(plan.ny) * 256, false, Image.FORMAT_RGB8); var full := true
	for j in int(plan.ny):
		for i in int(plan.nx):
			var k := {"z": int(plan.z), "x": int(plan.x) + i, "y": int(plan.y) + j}; var t := Image.new(); var b := await _http([App.opt.elevation.format(k)], "user://lieux/{z}_{x}_{y}.png".format(k))
			if b.is_empty() or t.load_png_from_buffer(b) != OK or t.get_width() != 256: full = false; continue
			t.convert(Image.FORMAT_RGB8); im.blit_rect(t, Rect2i(0, 0, 256, 256), Vector2i(i, j) * 256)
	var fr := {}
	if plan.ign and App.opt.ign:
		note.text = "OSM_IGN"; var key := "user://lieux/%d_%d_%d_" % [at.x, at.y, sz]; var side: float = plan.ign.n
		for k: String in ["bati", "routes"]:
			var l := []; fr[k] = l
			for i in plan.ign[k].size():
				var b := await _http([App.opt.ign + plan.ign[k][i]], "%s%s%d.json" % [key, k, i], "", func(r): return r.slice(0, 200).get_string_from_utf8().contains("FeatureCollection"))
				if b: l.append(b)
				if b.get_string_from_utf8().count("\"type\":\"Feature\"") < 1000: break  # dernière page
		var bil := func(r): return r.size() == side * side * 4
		for k: String in ["sol", "sol2", "sursol"]:
			if k == "sol2" and fr.sol: continue
			var b := await _http([App.opt.ign + plan.ign[k]], key + k + ".bil", "", bil); fr.get_or_add("sol" if k == "sol2" else k, []).append_array([b] if b else [])
	note.text = "OSM_MAKE"; for i in 2: await get_tree().process_frame  # affiche le message avant une seconde de calcul environ
	var out: Variant = ClassDB.class_call_static("Core", "osm_build", label, at, sz, players, txt, data, im.get_data() if full else PackedByteArray(), fr, Vector2i(int(App.opt.immeuble.get_slice(" ", 0)), int(App.opt.immeuble.get_slice(" ", 1)))); _lock(false); if out is PackedByteArray: made.emit(out); return
	note.text = out; if out == "OSM_BUSY": DirAccess.remove_absolute(file)
## Première réponse valide parmi les adresses, conservée dans `file` pour ne pas solliciter de nouveau le service. `ok` : contrôle du contenu, une erreur pouvant arriver avec le code 200.
func _http(urls: Array, file := "", body := "", ok := Callable()) -> PackedByteArray:
	if file and FileAccess.file_exists(file): return FileAccess.get_file_as_bytes(file)
	for u: String in urls:
		if not u.begins_with("http"): continue
		var q := HTTPRequest.new(); q.use_threads = true; q.timeout = 90.; q.body_size_limit = 1 << 27; add_child(q); var head := [AGENT % ProjectSettings.get_setting("application/config/version")]; if body: head.append("Content-Type: application/x-www-form-urlencoded")
		if q.request(u, head, HTTPClient.METHOD_POST if body else HTTPClient.METHOD_GET, body) == OK:
			var r: Array = await q.request_completed; q.queue_free()
			if r[0] == HTTPRequest.RESULT_SUCCESS and r[1] == 200 and (not ok.is_valid() or ok.call(r[3])):
				if file: var f := FileAccess.open(file, FileAccess.WRITE); if f: f.store_buffer(r[3])
				return r[3]
		else: q.queue_free()
	return PackedByteArray()
func _input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and e.keycode == KEY_ESCAPE and not busy: closed.emit(); get_viewport().set_input_as_handled()
