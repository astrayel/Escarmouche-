class_name Rules
## Règles partagées avec la simulation (sim/rules.json + unités personnalisées dans units/*.json).
static var all: Dictionary = JSON.parse_string(ClassDB.class_call_static("Core", "rules"))
static var units: Array = all.units
static var builds: Array = all.buildings
static var defs: Array = all.defenses
static var points: PackedInt32Array = ClassDB.class_call_static("Core", "points")
const RECRUIT := 5  # choix d'armée « recrutement libre », voir sim::world::RECRUIT
const BASE_COUNT := 30

## Dossier principal des unités personnalisées : sous-répertoire `units/` du jeu (ou `user://units` en développement).
static func units_dir() -> String:
	if OS.has_feature("template"):
		var d := OS.get_executable_path().get_base_dir().path_join("units")
		if DirAccess.make_dir_recursive_absolute(d) == OK: return d
	var u := ProjectSettings.globalize_path("user://units")
	DirAccess.make_dir_recursive_absolute(u)
	return u

static func unit_dirs() -> Array[String]:
	var out: Array[String] = []
	var d1 := OS.get_executable_path().get_base_dir().path_join("units")
	if OS.has_feature("template") and DirAccess.dir_exists_absolute(d1): out.append(d1)
	var d2 := ProjectSettings.globalize_path("user://units")
	if DirAccess.dir_exists_absolute(d2) and d2 not in out: out.append(d2)
	var d3 := ProjectSettings.globalize_path("res://units")
	if DirAccess.dir_exists_absolute(d3) and d3 not in out: out.append(d3)
	return out

## Charge toutes les unités personnalisées (`units/*.json`) dans la simulation et rafraîchit le cache.
static func refresh() -> int:
	var jsons := PackedStringArray(); var seen := {}
	for dir in unit_dirs():
		for f in DirAccess.get_files_at(dir):
			if not f.ends_with(".json") or f in seen: continue
			seen[f] = true
			var txt := FileAccess.get_file_as_string(dir.path_join(f))
			if txt: jsons.append(txt)
	var n: int = ClassDB.class_call_static("Core", "load_custom_units", jsons)
	all = JSON.parse_string(ClassDB.class_call_static("Core", "rules"))
	units = all.units; builds = all.buildings; defs = all.defenses
	points = ClassDB.class_call_static("Core", "points")
	return n

static func unit_name(u: Dictionary, lang := "") -> String:
	if u.get("custom", false):
		var l: String = lang if lang else str(App.opt.lang)
		return str(u.get("name_en", u.id)) if l == "en" else str(u.get("name_fr", u.id))
	return TranslationServer.translate("U_" + str(u.id))

static func unit_desc(u: Dictionary, lang := "") -> String:
	if u.get("custom", false):
		var l: String = lang if lang else str(App.opt.lang)
		return str(u.get("desc_en", "")) if l == "en" else str(u.get("desc_fr", ""))
	return TranslationServer.translate("UD_" + str(u.id))

static func made_at(b: int) -> Array:
	var l := []
	for i in units.size():
		if units[i].at == builds[b].id or b == 0 and i < 2: l.append(i)
	return l
