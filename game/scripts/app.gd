extends Node
## Options, touches, traductions, thème et fichiers utilisateur.
signal options_changed
const FILE := "user://options.json"
const V := 2  # version des réglages d'image : une version antérieure est remplacée par les défauts
const DEF := {"v": 0, "lang": "", "name": "", "full": true, "vsync": true, "fps": 0, "msaa": 0, "upscale": 2, "scale": .67, "adapt": true, "target": 144, "shadows": 2, "ssao": true, "dof": true, "grass": 2, "detail": 1, "particles": 2, "shake": .6, "ui": 1.0, "master": .9, "music": .55, "sfx": .85, "edge": true, "scroll": 1.0, "port": 47800, "addr": "", "auto": 3, "solo": false, "magnet": true, "back": "", "learnt": [], "keys": {},
	"geocoder": "https://nominatim.openstreetmap.org/search", "overpass": "https://overpass-api.de/api/interpreter https://overpass.private.coffee/api/interpreter", "ign": "https://data.geopf.fr", "immeuble": "", "elevation": "https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png"}
const PRESETS := [{"upscale": 2, "msaa": 0, "scale": .5, "shadows": 1, "ssao": false, "dof": false, "grass": 1, "detail": 0, "particles": 0}, {"upscale": 2, "msaa": 0, "scale": .59, "shadows": 2, "ssao": false, "dof": false, "grass": 1, "detail": 1, "particles": 1}, {"upscale": 2, "msaa": 0, "scale": .67, "shadows": 2, "ssao": true, "dof": true, "grass": 2, "detail": 1, "particles": 2}, {"upscale": 2, "msaa": 0, "scale": 1., "shadows": 3, "ssao": true, "dof": true, "grass": 3, "detail": 2, "particles": 3}]
## Codes physiques (position QWERTY) ; l'interface affiche la lettre réelle du clavier.
const KEYS := {"c0": KEY_Q, "c1": KEY_W, "c2": KEY_E, "c3": KEY_R, "c4": KEY_A, "c5": KEY_S, "c6": KEY_D, "c7": KEY_F, "c8": KEY_Z, "c9": KEY_X, "c10": KEY_C, "c11": KEY_V, "c12": KEY_Y, "c13": KEY_U, "c14": KEY_J, "c15": KEY_K, "build": KEY_B, "squad": KEY_G, "solo": KEY_L, "wheel": KEY_T, "idle": KEY_F1, "army": KEY_F2, "event": KEY_SPACE, "home": KEY_H, "pause": KEY_P, "score": KEY_TAB, "chat": KEY_ENTER, "save": KEY_F5, "hide": KEY_F10, "shot": KEY_F12, "left": KEY_LEFT, "right": KEY_RIGHT, "up": KEY_UP, "down": KEY_DOWN, "rot_l": KEY_COMMA, "rot_r": KEY_PERIOD, "north": KEY_N, "magnet": KEY_M, "zoom_in": KEY_PAGEUP, "zoom_out": KEY_PAGEDOWN, "ready": KEY_F4}
const INK := Color("efe3c8"); const DIM := Color("b3a383"); const GOLD := Color("e0a94a"); const DARK := Color("1d1712"); const PANEL := Color("2a211aee")
var opt := DEF.duplicate(true)
var theme := Theme.new()

func _ready() -> void:
	_migrate()
	var o: Variant = JSON.parse_string(FileAccess.get_file_as_string(FILE)) if FileAccess.file_exists(FILE) else null
	if o is Dictionary:
		if o.get("v", 0) < V: for k in PRESETS[0]: o.erase(k)
		for k in DEF:
			if k in o and (typeof(o[k]) == typeof(DEF[k]) or (o[k] is float and DEF[k] is int)): opt[k] = int(o[k]) if DEF[k] is int else o[k]
	for r in [["msaa", 3], ["upscale", 2], ["shadows", 3], ["grass", 3], ["detail", 2], ["particles", 3]]: opt[r[0]] = clampi(opt[r[0]], 0, r[1])
	opt.v = V; if opt.lang == "": opt.lang = "fr" if OS.get_locale_language() == "fr" else "en"
	if opt.name == "": opt.name = "Commandant" if opt.lang == "fr" else "Commander"
	var ts := [Translation.new(), Translation.new()]; ts[0].locale = "fr"; ts[1].locale = "en"
	for l in FileAccess.get_file_as_string("res://lang.txt").split("\n"):
		var c := l.split("|")
		if c.size() == 3: ts[0].add_message(c[0], c[1].c_unescape()); ts[1].add_message(c[0], c[2].c_unescape())
	for t in ts: TranslationServer.add_translation(t)
	for d in ["maps", "saves", "replays", "sons", "captures", "lieux", "units"]: DirAccess.make_dir_recursive_absolute("user://" + d)
	_theme(); apply()

## Reprend réglages, cartes et sauvegardes de l'ancien dossier utilisateur « diorama-de-guerre ».
func _migrate() -> void:
	var old := OS.get_user_data_dir().get_base_dir().path_join("diorama-de-guerre"); if FileAccess.file_exists(FILE) or not DirAccess.dir_exists_absolute(old): return
	for d in ["", "maps", "replays", "saves", "sons", "captures"]:
		DirAccess.make_dir_recursive_absolute("user://" + d)
		for f in DirAccess.get_files_at(old.path_join(d)): DirAccess.copy_absolute(old.path_join(d).path_join(f), ("user://" + d).path_join(f))
func apply() -> void:
	TranslationServer.set_locale(opt.lang); var w := get_window()
	if DisplayServer.get_name() != "headless" and not OS.has_feature("editor_hint") and not ("--fenetre" in OS.get_cmdline_user_args()):
		var m := Window.MODE_FULLSCREEN if opt.full else Window.MODE_WINDOWED
		if w.mode != m and not (m == Window.MODE_WINDOWED and w.mode == Window.MODE_MAXIMIZED): w.mode = m
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if opt.vsync else DisplayServer.VSYNC_DISABLED); Engine.max_fps = opt.fps
	w.msaa_3d = (0 if opt.upscale == 2 else opt.msaa) as Viewport.MSAA; _scale(opt.scale if opt.upscale else 1.); w.scaling_3d_mode = [Viewport.SCALING_3D_MODE_BILINEAR, Viewport.SCALING_3D_MODE_FSR, Viewport.SCALING_3D_MODE_FSR2][opt.upscale]; w.content_scale_factor = opt.ui; RenderingServer.viewport_set_measure_render_time(w.get_viewport_rid(), true)
	RenderingServer.directional_shadow_atlas_set_size([1024, 2048, 4096, 8192][opt.shadows], true)
	for b in [["Master", "master"], ["Music", "music"], ["Sfx", "sfx"]]: var i := AudioServer.get_bus_index(b[0]); if i >= 0: AudioServer.set_bus_volume_db(i, linear_to_db(maxf(opt[b[1]], .0001)))
	options_changed.emit()

## Résolution de rendu adaptative : par paliers espacés, car chaque changement recrée les tampons et l'historique temporel.
const STEPS := [.5, .59, .67, .77, .88, 1.]
var gpu := 0.; var _over := 0.; var _under := 0.
func _scale(s: float) -> void: get_window().scaling_3d_scale = s; _over = 0.; _under = 0.
func _process(dt: float) -> void:
	var w := get_window(); gpu = lerpf(gpu, RenderingServer.viewport_get_measured_render_time_gpu(w.get_viewport_rid()), .1); if not (opt.adapt and opt.upscale) or gpu <= 0. or not w.has_focus(): return
	var goal: float = 1000. / opt.target; var s := w.scaling_3d_scale; var lo := STEPS.filter(func(x): return x < s - .01); var hi := STEPS.filter(func(x): return x > s + .01 and x <= opt.scale + .01)
	_over = _over + dt if gpu > goal * .97 and lo else 0.; _under = _under + dt if hi and gpu * pow(hi[0] / s, 1.6) < goal * .86 else 0.
	if _over > 1.5: _scale(lo[-1])
	elif _under > 6.: _scale(hi[0])

func store() -> void: var f := FileAccess.open(FILE, FileAccess.WRITE); f.store_string(JSON.stringify(opt, "\t"))
func key(a: String) -> int: return int(opt.keys.get(a, KEYS[a]))
func label(a: String) -> String: return key_name(key(a))
func key_name(k: int) -> String:
	if k == 0: return "—"
	var l := DisplayServer.keyboard_get_label_from_physical(k) if k > KEY_SPACE and k < 127 and DisplayServer.get_name() != "headless" else k; l = l if l else k; return char(l) if l > KEY_SPACE and l < 127 else OS.get_keycode_string(l)  # « ; » plutôt que « Semicolon »
func action(e: InputEventKey) -> String:
	for a in KEYS:
		if key(a) == e.physical_keycode: return a
	return ""

func files(dir: String, ext: String) -> Array:
	var l := []
	for f in DirAccess.get_files_at(dir) if DirAccess.dir_exists_absolute(dir) else PackedStringArray():
		if f.ends_with(ext): l.append(dir.path_join(f))
	return l
## Sauvegardes et replays : taille d'origine (u32) puis données zstd.
func write(path: String, b: PackedByteArray) -> bool:
	var f := FileAccess.open(path, FileAccess.WRITE); if f == null: return false
	f.store_32(b.size()); f.store_buffer(b.compress(FileAccess.COMPRESSION_ZSTD)); return f.get_error() == OK
func read(path: String) -> PackedByteArray:
	var b := FileAccess.get_file_as_bytes(path); if b.size() < 5 or b.decode_u32(0) > 1 << 28: return PackedByteArray()
	return b.slice(4).decompress(b.decode_u32(0), FileAccess.COMPRESSION_ZSTD)
func clean(n: String) -> String: var s := n.validate_filename().strip_edges().left(40); return s if s else "sans-nom"
func stamp() -> String: return Time.get_datetime_string_from_system().replace("T", " ").replace(":", "-")

# ---------------------------------------------------------------- interface
func _box(c: Color, b := Color.TRANSPARENT, r := 4, m := 10, w := 1) -> StyleBoxFlat:
	var s := StyleBoxFlat.new(); s.bg_color = c; s.border_color = b; s.set_border_width_all(w if b.a > 0 else 0); s.set_corner_radius_all(r); s.set_content_margin_all(m); s.content_margin_top = m * .6; s.content_margin_bottom = m * .6; return s
func _theme() -> void:
	theme.default_font = load("res://fonts/Inter-Regular.otf"); theme.default_font_size = 17
	for t in ["Button", "OptionButton", "CheckButton", "MenuButton"]:
		for s in [["normal", "3b2e22", "6d573a"], ["hover", "584428", "e0a94a"], ["pressed", "7a5a2a", "e0a94a"], ["disabled", "2a221b", "3c3226"], ["hover_pressed", "8a6630", "e0a94a"]]: theme.set_stylebox(s[0], t, _box(Color(s[1]), Color(s[2])))
		theme.set_stylebox("focus", t, _box(Color.TRANSPARENT, Color("e0a94a"), 4, 10, 2))
		for c in [["font_color", INK], ["font_hover_color", Color.WHITE], ["font_pressed_color", Color.WHITE], ["font_focus_color", INK], ["font_disabled_color", Color("7b6d57")], ["font_hover_pressed_color", Color.WHITE]]: theme.set_color(c[0], t, c[1])
	theme.set_stylebox("panel", "PanelContainer", _box(PANEL, Color("6d573a"), 6, 16)); theme.set_stylebox("panel", "PopupMenu", _box(Color("2a211a"), Color("6d573a"))); theme.set_stylebox("panel", "TooltipPanel", _box(Color("1d1712f4"), Color("6d573a")))
	for t in ["LineEdit", "TextEdit"]: theme.set_stylebox("normal", t, _box(Color("191410"), Color("6d573a"))); theme.set_stylebox("focus", t, _box(Color.TRANSPARENT, GOLD)); theme.set_color("font_color", t, INK)
	theme.set_stylebox("panel", "ItemList", _box(Color("191410"), Color("6d573a"))); theme.set_color("font_color", "ItemList", INK); theme.set_color("font_selected_color", "ItemList", Color.WHITE); theme.set_stylebox("selected", "ItemList", _box(Color("7a5a2a"))); theme.set_stylebox("selected_focus", "ItemList", _box(Color("7a5a2a")))
	theme.set_color("font_color", "Label", INK); theme.set_color("font_color", "TooltipLabel", INK); theme.set_color("font_color", "PopupMenu", INK); theme.set_stylebox("hover", "PopupMenu", _box(Color("584428")))
	theme.set_stylebox("background", "ProgressBar", _box(Color("191410"), Color("6d573a"), 3, 0)); theme.set_stylebox("fill", "ProgressBar", _box(GOLD, Color.TRANSPARENT, 3, 0)); theme.set_color("font_color", "ProgressBar", INK); theme.set_constant("separation", "HBoxContainer", 8); theme.set_constant("separation", "VBoxContainer", 8)

func text(t: String, s := 17, c := INK, bold := false) -> Label:
	var l := Label.new(); l.text = t; l.add_theme_font_size_override("font_size", s); l.add_theme_color_override("font_color", c); if bold: l.add_theme_font_override("font", load("res://fonts/InterDisplay-Bold.otf"))
	return l
## Mention des sources, repliée sur la largeur disponible.
func credit(t: String) -> Label: var l := text(t, 12, DIM); l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; return l
func button(t: String, f: Callable, w := 0) -> Button:
	var b := Button.new(); b.text = t; b.custom_minimum_size = Vector2(w, 38); b.pressed.connect(func(): Snd.ui("click"); f.call()); return b
func choice(items: Array, sel: int, f: Callable, w := 0) -> OptionButton:
	var b := OptionButton.new(); for i in items: b.add_item(str(i))
	b.selected = clampi(sel, 0, items.size() - 1); b.custom_minimum_size.x = w; b.item_selected.connect(func(i): Snd.ui("click"); f.call(i)); return b
func check(t: String, on: bool, f: Callable) -> CheckButton:
	var b := CheckButton.new(); b.text = t; b.button_pressed = on; b.toggled.connect(func(v): Snd.ui("click"); f.call(v)); return b
func slider(a: float, b: float, step: float, v: float, f: Callable, fmt := "%d", mul := 1.) -> HBoxContainer:
	var h := HBoxContainer.new(); var s := HSlider.new(); s.min_value = a; s.max_value = b; s.step = step; s.value = v; s.custom_minimum_size = Vector2(230, 26); s.size_flags_vertical = Control.SIZE_SHRINK_CENTER; var l := text(fmt % (v * mul), 15, DIM); l.custom_minimum_size.x = 60; s.value_changed.connect(func(x): l.text = fmt % (x * mul); f.call(x)); h.add_child(s); h.add_child(l); return h
func row(t: String, c: Control) -> HBoxContainer:
	var h := HBoxContainer.new(); var l := text(t); l.size_flags_horizontal = Control.SIZE_EXPAND_FILL; h.add_child(l); h.add_child(c); return h
