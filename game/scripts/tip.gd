class_name Tip
extends PanelContainer
## Fiches d'information : infobulles de l'interface et survol du champ de bataille.
const SIDE := [Color("8aff6a"), Color("7fc4ff"), Color("ff7a5a"), Color("cfc4ac")]  # moi, allié, ennemi, neutre
const CAT := {"foot": "d6c08a", "support": "7fd0a8", "gun": "e59a5c", "horse": "d39ae0", "track": "9db8d6", "wheel": "b9cc7a", "boat": "5eb8d8", "air": "b8c6e8", "building": "d8a98a", "zone": "ffd76a", "ground": "a9b48c"}
const WARN := Color("ff9a6a"); const GOOD := Color("a8dc8a")
const PROPS := {5: "LOGS", 6: "PLANKS", 7: "COAL", 8: "CASTINGS", 9: "STALL", 10: "WIRE", 11: "SANDBAG", 12: "WALL", 13: "HEDGEHOG", 60: "QUAY", 61: "PIER", 62: "CRANE", 63: "BOLLARD", 64: "CARGO", 65: "BARGE", 66: "BUOY", 67: "LIGHTHOUSE"}  # rangs de sim::map::o
const ORDERS := ["", "move", "amove", "attack", "attack", "ground", "hold", "patrol", "garrison", "", "unload", "mine", "bridge", "charge", "retreat", "smoke", "dig"]  # rangs de Game.O

## Bouton dont l'infobulle est une fiche ; `tooltip_text` porte sa référence (voir `of`).
class Btn extends Button:
	func _init(ref := "") -> void: tooltip_text = ref; tooltip_auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED; focus_mode = Control.FOCUS_NONE
	func _make_custom_tooltip(ref: String) -> Object: return Tip.of(ref)

static func t(k: String) -> String: return TranslationServer.translate(k)
static func title(ref: String) -> String: var k := ref.get_slice("|", 0); return (Rules.unit_name(Rules.units[int(k.trim_prefix("unit:"))]) if k.begins_with("unit:") else t(k)).get_slice("\n", 0)
static func cat(u: Dictionary) -> String: return "support" if u.id in ["officer", "medic"] else ("gun" if u.get("crew", 0) > 0 else u["class"])
static func pill(k: String, c: Color) -> Array: return [t(k), c]
## Fiche d'une référence : « unit:rang » ou clé de texte « titre\ndétail », suivie de « |touche ».
static func of(ref: String) -> Control:
	var k := ref.get_slice("|", 0); var key := [[ref.get_slice("|", 1), App.INK]] if "|" in ref else []
	if k.begins_with("unit:"): return unit(int(k.trim_prefix("unit:")), key)
	var g := k.trim_prefix("O_"); var c := Color(Glyph.TONE.get(g, "e0a94a")) if k.begins_with("O_") else App.GOLD; var d := t(k.replace("B_", "BD_") if k.begins_with("B_") else k)
	return card({"title": title(k), "col": c, "pills": key, "lines": [[d.get_slice("\n", 1 if "\n" in d else 0), App.INK]]})
static func unit(k: int, key := []) -> Control:
	var u: Dictionary = Rules.units[k]; var c := cat(u)
	var ls := [[Rules.unit_desc(u), App.INK], [t("TIP_UNIT") % [int(u.squad), int(u.hp), int(u.armor), u.speed / 100.], App.DIM]] + arms(u)
	if u.get("magic", "") != "": ls.append(["✦ " + str(u.magic), Color("c77dff")])
	return card({"pic": Icons.tex.get(k), "title": Rules.unit_name(u), "col": App.GOLD, "pills": [pill("CAT_" + c, Color(CAT[c]))] + key, "lines": ls})
static func arms(u: Dictionary) -> Array: return u.w.map(func(w): return [t("W_" + w.k) + " : " + t("TIP_WEAPON") % [int(w.dmg), int(w.pen), w.range / 100.], Color("e8c98a")])

## Mise en page commune : vignette, titre, étiquettes, jauge, lignes [texte, couleur].
static func card(o: Dictionary) -> Control:
	var h := HBoxContainer.new()
	if o.get("pic"): var i := TextureRect.new(); i.texture = o.pic; i.custom_minimum_size = Vector2(58, 58); i.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; i.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED; i.size_flags_vertical = SIZE_SHRINK_BEGIN; h.add_child(i)
	var v := VBoxContainer.new(); v.add_theme_constant_override("separation", 5); h.add_child(v); v.add_child(App.text(o.title, 18, o.col, true))
	if o.get("pills"):
		var r := HBoxContainer.new(); r.add_theme_constant_override("separation", 5); v.add_child(r)
		for p in o.pills: var l := App.text(p[0], 13, p[1], true); var b := App._box(Color(p[1], .16), Color(p[1], .7), 4, 7); b.content_margin_top = 1; b.content_margin_bottom = 1; l.add_theme_stylebox_override("normal", b); r.add_child(l)
	if o.has("hp"):
		var r := HBoxContainer.new(); v.add_child(r); var b := ProgressBar.new(); b.show_percentage = false; b.max_value = 1.; b.value = o.hp; b.custom_minimum_size = Vector2(150, 9); b.size_flags_vertical = SIZE_SHRINK_CENTER; b.add_theme_stylebox_override("fill", App._box(health(o.hp), Color.TRANSPARENT, 3, 0)); r.add_child(b); r.add_child(App.text("%d %%" % ceili(o.hp * 100.), 14, health(o.hp), true))
	for q in o.lines:
		var l := App.text(q[0], 14, q[1]); v.add_child(l); if l.get_theme_font("font").get_string_size(q[0], 0, -1, 14).x > 350.: l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; l.custom_minimum_size.x = 350
	return h
static func health(k: float) -> Color: return Color("ff5a3c").lerp(Color("ffd24a"), k * 2.) if k < .5 else Color("ffd24a").lerp(Color("76c94f"), k * 2. - 1.)

var sig := ""
func _init() -> void: visible = false; mouse_filter = MOUSE_FILTER_IGNORE; z_index = 5
## Affiche la fiche `o` près du point `p` de l'écran ; vide : masquée.
func show_at(o: Dictionary, p: Vector2) -> void:
	visible = not o.is_empty(); if not visible: sig = ""; return
	var s := str(o); if s != sig:
		sig = s; for c in get_children(): remove_child(c); c.queue_free()
		var c := card(o); add_child(c); for n in [c] + c.find_children("*", "Control", true, false): n.mouse_filter = MOUSE_FILTER_IGNORE
		var b := App._box(Color("1d1712f2"), o.col, 6, 12); b.border_width_top = 0; b.border_width_right = 0; b.border_width_bottom = 0; b.border_width_left = 4; add_theme_stylebox_override("panel", b); reset_size()
	var v := get_viewport_rect().size; var q := p + Vector2(22, 18); if q.x + size.x > v.x - 8.: q.x = p.x - size.x - 14.
	if q.y + size.y > v.y - 8.: q.y = p.y - size.y - 10.
	position = q.max(Vector2(8, 8))

## Fiche de l'objet visé `p` (voir Core.pick), ou vide.
static func world(g: Game, p: Dictionary) -> Dictionary:
	if p.is_empty(): return {}
	var s: String = g.core.inspect(p.t, p.id, p.x, p.z); if s == "": return {"busy": true}
	var d: Dictionary = JSON.parse_string(s); if d.is_empty(): return {}
	return _unit(g, p, d) if p.t == "unit" else (_building(g, p, d) if p.t == "building" else _ground(g, p, d))
static func _side(g: Game, o: int) -> Array:
	if o >= g.hud.players.size(): return [t("SIDE_3"), SIDE[3]]
	var q: Dictionary = g.hud.players[o]; if not g.mine(): return [q.name, g.core.color_of(int(q.color)).lightened(.35)]
	var i := 0 if o == int(g.hud.me) else (1 if q.team == g.hud.team else 2); return [t("SIDE_%d" % i) + ("" if i == 0 else " · " + q.name), SIDE[i]]
static func _unit(g: Game, p: Dictionary, d: Dictionary) -> Dictionary:
	var u: Dictionary = Rules.units[int(d.kind)]; var c := cat(u); var s := _side(g, int(d.owner)); var l := []; var add := func(on: bool, x: String, col := App.DIM) -> void: if on: l.append([x, col])
	add.call(d.rout, t("H_ROUT"), WARN); var o: Dictionary = d.get("own", {})
	if o:
		add.call(o.supp > 60, t("H_PINNED"), WARN); add.call(o.mor < 75 and not d.rout, t("H_MORALE") % o.mor, WARN); add.call(o.mute, t("H_MUTE"), WARN); add.call(ORDERS[int(o.ord)] != "", t("H_ORDER") % title("O_" + ORDERS[int(o.ord)]), App.INK)
		add.call(u.squad > 1, t("H_SQUAD") % [o.men, u.squad]); add.call(o.cover > 10, t("H_COVER") % o.cover, GOOD); add.call(u.get("cargo", 0) > 0, t("CARGO") + " %d / %d" % [o.cargo, u.get("cargo", 0)])
	add.call(d.inside, t("H_INSIDE")); add.call(u.armor > 0, t("H_ARMOR") % u.armor); l.append_array(arms(u))
	if g.mine():
		add.call(p.foe and not g.sel.is_empty(), t("H_ATTACK"), SIDE[2]); add.call(p.own and u.get("cargo", 0) > 0 and not g.sel.is_empty() and p.id not in g.sel, t("H_BOARD"), SIDE[0]); add.call(p.own and u.squad > 1, t("H_PICK_%d" % int(App.opt.solo)))
	return {"pic": (Icons.tex if int(d.owner) == int(g.hud.me) else Icons.gray).get(int(d.kind)), "title": t("U_" + u.id), "col": s[1], "pills": [pill("CAT_" + c, Color(CAT[c])), s], "hp": d.hp, "lines": l}
static func _building(g: Game, p: Dictionary, d: Dictionary) -> Dictionary:
	var s := _side(g, int(d.owner)); var l := []; var k := int(d.shape); var plan := int(d.plan); var n := t("ED_HOUSE")
	if d.def != 255: n = t("B_" + Rules.builds[int(d.def)].id)
	elif d.name != null: n = d.name[0 if App.opt.lang == "fr" else 1]
	elif k == 12: n = t({5: "ED_NAVE", 6: "ED_TOWER"}.get(plan, "PLAN_%d" % plan if plan else "ED_HOUSE"))
	elif k > 0: n = t({1: "ED_NAVE", 2: "ED_TOWER", 4: "B_bunker"}.get(k, "SHAPE_%d" % k))
	if d.burn: l.append([t("H_BURN"), WARN])
	if d.done < 1.: l.append([t("BUILDING") + " %d %%" % (d.done * 100.), App.GOLD])
	if d.men > 0: l.append([t("H_CAP") % [d.men, d.cap], s[1]])
	elif d.cap > 0: l.append([t("H_ROOM") % d.cap, App.DIM])
	if not g.sel.is_empty() and g.mine():
		if p.foe: l.append([t("H_ATTACK"), SIDE[2]])
		elif d.cap > 0 and d.done >= 1. and g.det.get("kinds", []).any(func(k): return Rules.units[int(k[0])]["class"] == "foot"): l.append([t("H_FULL"), WARN] if d.men >= d.cap else [t("H_ENTER"), SIDE[0]])
	return {"title": n, "col": s[1], "pills": [pill("CAT_building", Color(CAT.building)), s], "hp": d.hp, "lines": l}
static func _ground(g: Game, p: Dictionary, d: Dictionary) -> Dictionary:
	var o := func(n: String, x := "", c := App.DIM) -> Dictionary: return {"title": n, "col": Color(CAT.ground), "pills": [pill("CAT_ground", Color(CAT.ground))], "lines": [[x, c]] if x else []}
	for z in g.hud.zones:
		if Vector2(z[1] - p.x, z[2] - p.z).length() < 4.5:
			var s := _side(g, int(z[4])); var k := int(z[0]); var prog := int(z[5])
			var ls := ([[t("H_ZONE%d" % k), GOOD]] if k else []) + [[t("H_ZONE_PROG") % prog, App.GOLD if prog < 100 else s[1]], [t("H_ZONE"), App.DIM]]
			return {"title": t("ED_ZONE%d" % k), "col": s[1], "pills": [pill("CAT_zone", Color(CAT.zone)), s], "lines": ls}
	for fl in g.hud.get("ctf_flags", []):
		if Vector2(fl[1] - p.x, fl[2] - p.z).length() < 4.5:
			var mine_f: bool = int(fl[0]) == int(g.hud.team)
			var col := SIDE[0] if mine_f else SIDE[2]
			var st := t("H_CTF_CARRIED") if fl[5] else t("H_CTF_BASE")
			return {"title": t("H_CTF_FLAG"), "col": col, "pills": [pill("CAT_zone", Color(CAT.zone)), [t("S_OWN" if mine_f else "S_FOE"), col]], "lines": [[st, App.GOLD], [t("H_CTF_DESC"), App.DIM]]}
	if d.get("spans") != null: return o.call(t("ED_BRIDGE"), t("H_BRIDGE") % d.spans, GOOD if d.spans[0] == d.spans[1] else WARN)
	if d.get("wet", 0) > 0: return o.call(t("ED_FORD"), t("H_FORD"), WARN) if d.wet == 1 else o.call(t("ED_DEEP"), t("H_DEEP"), WARN)
	if d.get("prop") != null and int(d.prop) in PROPS: var k: String = PROPS[int(d.prop)]; return o.call(t("ED_" + k), t("H_" + k if k in ["WIRE", "HEDGEHOG"] else "H_SHELTER"), WARN if k in ["WIRE", "HEDGEHOG"] else GOOD)
	if d.get("trench"): return o.call(t("H_TRENCH"), t("H_SHELTER"), GOOD)
	if d.get("tree") != null: return o.call(t("ED_TREE%d" % d.tree), t("H_SHELTER"), GOOD)
	return {}
