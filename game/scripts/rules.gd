class_name Rules
## Règles partagées avec la simulation (sim/rules.json embarqué dans la bibliothèque).
static var all: Dictionary = JSON.parse_string(ClassDB.class_call_static("Core", "rules"))
static var units: Array = all.units
static var builds: Array = all.buildings
static var defs: Array = all.defenses
static func made_at(b: int) -> Array:
	var l := []
	for i in units.size():
		if units[i].at == builds[b].id or b == 0 and i < 2: l.append(i)
	return l
static func tip(k: int) -> String:
	var u: Dictionary = units[k]; var s: String = TranslationServer.translate("U_" + u.id) + "\n" + TranslationServer.translate("UD_" + u.id) + "\n" + TranslationServer.translate("TIP_UNIT") % [int(u.squad), int(u.hp), int(u.armor), u.speed / 100.]
	for w in u.w: s += "\n" + TranslationServer.translate("W_" + w.k) + " : " + TranslationServer.translate("TIP_WEAPON") % [int(w.dmg), int(w.pen), w.range / 100.]
	return s
