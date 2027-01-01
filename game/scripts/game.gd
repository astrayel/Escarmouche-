class_name Game
extends Node
## Partie en cours : sélection, ordres, interface, sauvegarde, fin de partie.
enum O { IDLE, MOVE, AMOVE, ATTACK, ATTACKB, GROUND, HOLD, PATROL, GARRISON, BOARD, UNLOAD, MINE, BRIDGE, CHARGE, RETREAT, SMOKE, DIG }
const CARD := ["amove", "stop", "hold", "patrol", "ground", "unload", "mine", "charge", "detonate", "bridge", "form", "air", "retreat", "smoke", "dig", "mute"]
const ORD := {"amove": O.AMOVE, "move": O.MOVE, "patrol": O.PATROL, "ground": O.GROUND, "mine": O.MINE, "bridge": O.BRIDGE, "hold": O.HOLD, "charge": O.CHARGE, "garrison": O.GARRISON, "attack": O.ATTACK, "retreat": O.RETREAT, "smoke": O.SMOKE, "dig": O.DIG}  # ordres visant un point
const FORMS := ["box", "line", "column", "wedge"]
const ANY: Array[Plane] = []
const SELF := [O.HOLD, O.RETREAT]  # ordres sans point visé
const AUTO := 3  # sauvegardes automatiques conservées
signal ordered(k: int)
var main: Node; var core: Object; var w: World3; var marks: PackedByteArray
var sel := PackedInt64Array(); var bld := 0; var groups := {}; var form := 0; var mode := ""; var ghost: Ghost; var flash := MeshInstance3D.new(); var rot := 0.
var hud := {}; var det := {}; var t_hud := 0.; var t_det := 0.; var frozen := false; var ended := false; var alert := Vector3.INF; var last_alert := -99.; var last_click := [0., "", -1]; var last_group := [0., -1]
var press := Vector2.INF; var rpress := Vector2.INF; var rground := Vector3.ZERO; var lground := Vector3.ZERO; var pan := false; var over := false; var speed := 1.; var playing := false
var commands: Control
var ui := Control.new(); var box := Control.new(); var mm: Minimap; var cards := []; var log_box := VBoxContainer.new(); var chat := LineEdit.new(); var info := HBoxContainer.new(); var top := HBoxContainer.new(); var lab := {}; var veil: Control; var score: Control; var wait := Label.new(); var info_sig := ""; var bar_build: Button; var wheel := Wheel.new(); var rpick := {}; var rtime := 0.; var ready_box: VBoxContainer; var ready_btn: Button; var ready_txt: Label; var held := PackedFloat32Array(); var t_held := 0.; var hints := false; var take := PackedInt64Array(); var grab := false; var spin := 0.; var t_place := 0.; var t_auto := 0.; var n_auto := 0; var task := -1; var last_rout := -99.; var crew := HBoxContainer.new(); var troops := GridContainer.new(); var army := []; var face := 0; var tip := Tip.new(); var tip_key := ""; var tip_o := {}; var t_tip := 0.; var bar_solo: Button; var shop: GridContainer; var purse: Label; var fire: Button  # pose libre : troupe visée, saisie en cours, rotation

func _init(m: Node, k: PackedByteArray) -> void: main = m; core = m.core; marks = k
func drill() -> bool: return hud.get("mode", 0) == 254  # exercice d'entraînement : ni sauvegarde, ni replay
func econ() -> bool: return hud.get("has_econ", hud.get("mode", 0) == 1) and (int(hud.get("mode", 0)) != 5 or int(hud.get("team", 0)) == 0)
func participant() -> bool: return hud.get("me", 255) < 8 and not core.watching()
func mine() -> bool: return participant() and hud.alive and hud.winner == 255

func _ready() -> void:
	w = World3.new(core); add_child(w); w.rebuild(marks); hud = JSON.parse_string(core.hud()); w.dist = 48.; w.snap_cam(core.home()); var mid := Vector3(w.size.x / 2., 0, w.size.y / 2.); var d := mid - w.focus; if d.length() > 5: w.yaw = snappedf(atan2(-d.x, -d.z), PI / 2)
	w.snap_cam(w.focus); ghost = Ghost.new(core); flash.visible = false; for g in [ghost, flash]: w.add_child(g)
	var rm := PlaneMesh.new(); rm.size = Vector2(2, 2); flash.mesh = rm; flash.material_override = ShaderMaterial.new(); flash.material_override.shader = Shader.new(); flash.material_override.shader.code = "shader_type spatial; render_mode unshaded, depth_test_disabled, cull_disabled; uniform vec4 c : source_color; void fragment(){ float r = length(UV*2.0-1.0); ALBEDO = c.rgb; ALPHA = c.a * smoothstep(1.0,0.95,r) * smoothstep(0.72,0.8,r); }"
	_build_ui(); Snd.music("jeu"); playing = core.watching(); wait.visible = not playing

# ---------------------------------------------------------------- interface
func _build_ui() -> void:
	var cl := CanvasLayer.new(); add_child(cl); ui.theme = App.theme; ui.set_anchors_preset(Control.PRESET_FULL_RECT); ui.mouse_filter = Control.MOUSE_FILTER_IGNORE; cl.add_child(ui); ui.add_child(wheel)
	box.set_anchors_preset(Control.PRESET_FULL_RECT); box.mouse_filter = Control.MOUSE_FILTER_IGNORE; ui.add_child(box); box.draw.connect(_draw_box)
	var tp := _panel(Control.PRESET_CENTER_TOP); tp.add_child(top); top.add_theme_constant_override("separation", 18); top.alignment = BoxContainer.ALIGNMENT_CENTER
	for k in (["supply", "fuel"] if econ() else []) + ["pop", "air", "zone", "time"]:
		var h := HBoxContainer.new(); h.add_theme_constant_override("separation", 4); h.add_child(Glyph.new(k, 22)); lab[k] = App.text("0", 17); lab[k].custom_minimum_size.x = 58; h.add_child(lab[k]); h.tooltip_text = "TIP_" + k.to_upper(); h.mouse_filter = Control.MOUSE_FILTER_STOP; top.add_child(h)
	top.add_child(App.button("MENU", _menu)); mm = Minimap.new(w); var mp := _panel(Control.PRESET_BOTTOM_LEFT, 6); var mv := HBoxContainer.new(); mp.add_child(mv); mv.add_child(mm); var tb := VBoxContainer.new(); mv.add_child(tb)
	for r in [["turn", "rot_l", func(): w.yaw += PI / 4], ["north", "", func(): w.yaw = 0.; w.tilt = 0.], ["turn_r", "rot_r", func(): w.yaw -= PI / 4]]: var b := App.button("", r[2], 38); b.focus_mode = Control.FOCUS_NONE; b.tooltip_text = tr("TURN_TIP") + ("  [%s]" % App.label(r[1]) if r[1] else ""); var g := Glyph.new(r[0], 24); g.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 6); b.add_child(g); tb.add_child(b)
	mm.go.connect(func(p): w.focus = p); mm.act.connect(func(p): if sel and mine(): _order(O.AMOVE if mode == "amove" else O.MOVE, p); mode = "")
	var ip := _panel(Control.PRESET_CENTER_BOTTOM); var ir := HBoxContainer.new(); ip.add_child(ir); ir.add_child(crew); ir.add_child(troops); ir.add_child(info); troops.columns = 10; troops.size_flags_vertical = Control.SIZE_SHRINK_CENTER; for n in ["h_separation", "v_separation"]: troops.add_theme_constant_override(n, 4)
	crew.add_theme_constant_override("separation", 4); crew.size_flags_vertical = Control.SIZE_SHRINK_CENTER; info.custom_minimum_size = Vector2(470, 104); info.alignment = BoxContainer.ALIGNMENT_CENTER
	if not core.watching():
		commands = _panel(Control.PRESET_BOTTOM_RIGHT, 6); commands.visible = mine(); var v := VBoxContainer.new(); commands.add_child(v); var g := GridContainer.new(); g.columns = 4; g.add_theme_constant_override("h_separation", 4); g.add_theme_constant_override("v_separation", 4)
		bar_build = App.button("", func(): _build_menu()); bar_build.toggle_mode = true; bar_build.focus_mode = Control.FOCUS_NONE; v.add_child(bar_build); bar_solo = Tip.Btn.new("SOLO"); bar_solo.toggle_mode = true; bar_solo.custom_minimum_size.y = 34; bar_solo.pressed.connect(func(): _solo_mode(bar_solo.button_pressed)); v.add_child(bar_solo); _solo_mode(App.opt.solo)
		if hud.players.filter(func(p): return p.team == hud.team).size() > 1: v.add_child(App.button("ALLIES", _allies))
		v.add_child(g)
		for i in CARD.size():
			var b := Tip.Btn.new(); b.custom_minimum_size = Vector2(84, 70); b.clip_contents = true; b.pressed.connect(func(): _card(i)); b.gui_input.connect(func(e): if e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_RIGHT and bld: core.cmd(JSON.stringify({"Cancel": {"b": bld}})))
			var gl := Glyph.new("", 36); gl.set_anchors_preset(Control.PRESET_FULL_RECT); gl.offset_top = 8; gl.offset_bottom = -20; var ic := TextureRect.new(); ic.set_anchors_preset(Control.PRESET_FULL_RECT); ic.offset_bottom = -16; ic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; ic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED; ic.mouse_filter = Control.MOUSE_FILTER_IGNORE
			var l := App.text("", 12, App.GOLD, true); l.position = Vector2(5, 2); var c := App.text("", 12, App.INK, true); c.set_anchors_preset(Control.PRESET_TOP_WIDE); c.offset_top = 2; c.offset_right = -5; c.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT; var nm := App.text("", 12, App.INK, true); nm.set_anchors_preset(Control.PRESET_BOTTOM_WIDE); nm.offset_top = -19; nm.offset_left = 3; nm.offset_right = -3; nm.clip_text = true; nm.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS; nm.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; nm.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
			for n in [ic, gl, l, c, nm]: b.add_child(n)
			g.add_child(b); cards.append({"b": b, "g": gl, "i": ic, "k": l, "c": c, "n": nm, "f": "", "s": ""})
	else: _replay_bar()
	_ready_ui()
	log_box.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT); log_box.position += Vector2(16, -290); log_box.grow_vertical = Control.GROW_DIRECTION_BEGIN; log_box.mouse_filter = Control.MOUSE_FILTER_IGNORE; ui.add_child(log_box)
	chat.set_anchors_and_offsets_preset(Control.PRESET_CENTER); chat.custom_minimum_size = Vector2(460, 38); chat.position -= Vector2(230, -120); chat.placeholder_text = "CHAT_HINT"; chat.max_length = 200; chat.visible = false; ui.add_child(chat); chat.text_submitted.connect(func(t): core.chat(t); chat.clear(); chat.hide())
	wait = App.text("WAITING", 30, App.GOLD, true); wait.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP); wait.position.y = 150; wait.grow_horizontal = Control.GROW_DIRECTION_BOTH; ui.add_child(wait); ui.add_child(tip)
## Bandeau de déploiement : compte à rebours, état des joueurs, bouton PRÊT.
func _ready_ui() -> void:
	var p := _panel(Control.PRESET_CENTER_TOP, 14); p.offset_top = 74; p.offset_bottom = 74; ready_box = VBoxContainer.new(); p.add_child(ready_box); var t := App.text("DEPLOY", 24, App.GOLD, true); t.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; ready_box.add_child(t); var d := App.text("DEPLOY_TIP" if hud.recruit == null else "RECRUIT_TIP", 15); d.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; ready_box.add_child(d)
	ready_txt = App.text("", 15, App.DIM); ready_txt.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; ready_box.add_child(ready_txt); ready_btn = App.button("BE_READY", func(): core.cmd(JSON.stringify({"Ready": {"on": not hud.ready}}))); ready_btn.custom_minimum_size = Vector2(300, 52); ready_btn.add_theme_font_size_override("font_size", 24); ready_btn.focus_mode = Control.FOCUS_NONE; ready_btn.size_flags_horizontal = Control.SIZE_SHRINK_CENTER; ready_box.add_child(ready_btn)
	if hud.recruit != null: _shop_ui()
## Recrutement libre : un type d'unité par vignette, avec son prix et l'effectif recruté.
func _shop_ui() -> void:
	var p := _panel(Control.PRESET_TOP_LEFT); p.position = Vector2(8, 8); p.grow_horizontal = Control.GROW_DIRECTION_END; p.grow_vertical = Control.GROW_DIRECTION_END; var v := VBoxContainer.new(); p.add_child(v); v.add_child(App.text("RECRUIT", 20, App.GOLD, true)); purse = App.text("", 15); v.add_child(purse); shop = GridContainer.new(); shop.columns = 6; v.add_child(shop)
	for n in ["h_separation", "v_separation"]: shop.add_theme_constant_override(n, 4)
	var h := HBoxContainer.new(); v.add_child(h); var m := App.choice(["FILL"] + range(Rules.RECRUIT).map(func(x): return "ARMY_%d" % x), 0, func(x): if x: core.cmd(JSON.stringify({"Muster": {"army": x - 1}}))); m.item_selected.connect(func(_x): m.select(0)); m.tooltip_text = "FILL_TIP"
	fire = App.button("DISMISS", func(): core.cmd(JSON.stringify({"Dismiss": {"units": sel}}))); fire.tooltip_text = "DISMISS_TIP"; for b in [m, fire]: b.focus_mode = Control.FOCUS_NONE; b.size_flags_horizontal = Control.SIZE_EXPAND_FILL; h.add_child(b)
func _shop() -> void:
	var r: Dictionary = hud.recruit; var ks := range(Rules.units.size()); var rank := ["foot", "support", "gun", "horse", "wheel", "track", "boat", "air"]; ks.sort_custom(func(a, b): return [rank.find(Tip.cat(Rules.units[a])), Rules.points[a], a] < [rank.find(Tip.cat(Rules.units[b])), Rules.points[b], b])
	purse.text = tr("PURSE") % [r.left, r.total, hud.pop, r.max]; fire.disabled = sel.is_empty(); var water: bool = hud.get("has_water", true)
	if _tiles(shop, ks.map(func(k): return [k, k, str(int(r.n[k])) if r.n[k] else " ", 0.]), 52, func(k): core.cmd(JSON.stringify({"Recruit": {"kind": k, "n": 5 if Input.is_key_pressed(KEY_SHIFT) else 1}}))):
		for i in ks.size():
			var b: Button = shop.get_child(i); var c := App.text(str(Rules.points[ks[i]]), 12, App.GOLD, true); c.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE); c.grow_vertical = Control.GROW_DIRECTION_BEGIN; c.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; b.get_child(0).offset_bottom = -16; b.add_child(c)
			b.gui_input.connect(func(e): if e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_RIGHT: var l: PackedInt64Array = core.of_kind(ks[i]); if l: core.cmd(JSON.stringify({"Dismiss": {"units": [l[-1]]}})))
	for i in ks.size():
		var u: Dictionary = Rules.units[ks[i]]; var ok_u: bool = (u["class"] != "boat" or water) and Rules.points[ks[i]] <= r.left and hud.pop + u.squad <= r.max
		shop.get_child(i).disabled = u["class"] == "boat" and not water
		for j in [0, 3]: shop.get_child(i).get_child(j).modulate.a = 1. if ok_u else .4
func _deploying() -> void:
	var on: bool = not hud.begun and mine(); ready_box.get_parent().visible = on; w.zone(Vector3(hud.zone[0], 0, hud.zone[1]), hud.zone[2] if on and mine() else 0., hud.edge); if shop: shop.get_parent().get_parent().visible = on
	if not on: return
	if shop and hud.recruit != null: _shop()
	ready_btn.visible = mine(); ready_btn.text = "NOT_READY" if hud.ready else "BE_READY"; var l: Array = hud.players.filter(func(p): return p.ai == 0).map(func(p): return p.name + ("  ✓" if p.ready else "  …")); ready_txt.text = "   ".join(l) + ("" if hud.left <= 0 else "     " + tr("DEPLOY_LEFT") % hud.left)
func _allies() -> void:
	var v := _window("ALLIES", 720); v.add_child(App.text("ALLIES_TIP", 14, App.DIM))
	for i in hud.players.size():
		var p: Dictionary = hud.players[i]; if p.team != hud.team or i == int(hud.me) or not p.alive: continue
		var h := HBoxContainer.new(); v.add_child(h); var n := App.text(p.name, 18, core.color_of(int(p.color)).lightened(.35), true); n.size_flags_horizontal = Control.SIZE_EXPAND_FILL; h.add_child(n); var u := App.button(tr("GIVE_UNITS") % sel.size(), func(): core.cmd(JSON.stringify({"GiveUnits": {"units": sel, "to": i}})); _set_sel(PackedInt64Array(), false); _close()); u.disabled = sel.is_empty(); h.add_child(u)
		if econ(): for r in 2: h.add_child(App.button("+100 " + tr(["RES_0", "RES_1"][r]), func(): core.cmd(JSON.stringify({"Give": {"to": i, "res": [100 * (1 - r), 100 * r]}}))))
	v.add_child(App.button("BACK", _close))
func _panel(p: int, m := 10) -> PanelContainer:
	var c := PanelContainer.new(); ui.add_child(c); c.set_anchors_and_offsets_preset(p); c.grow_horizontal = [Control.GROW_DIRECTION_END, Control.GROW_DIRECTION_BOTH, Control.GROW_DIRECTION_BEGIN][0 if p == Control.PRESET_BOTTOM_LEFT else (2 if p == Control.PRESET_BOTTOM_RIGHT else 1)]; c.grow_vertical = Control.GROW_DIRECTION_END if p == Control.PRESET_CENTER_TOP else Control.GROW_DIRECTION_BEGIN; c.add_theme_stylebox_override("panel", App._box(App.PANEL, Color("6d573a"), 6, m)); return c
func _replay_bar() -> void:
	var p := _panel(Control.PRESET_BOTTOM_RIGHT); var h := HBoxContainer.new(); p.add_child(h)
	for s in [0., 1., 2., 4., 8.]: h.add_child(App.button("❚❚" if s == 0. else "×%d" % s, func(): frozen = s == 0.; if s: core.set_speed(s)))
func say(t: String, c := App.INK) -> void:
	var l := App.text(t, 16, c); l.add_theme_constant_override("outline_size", 5); l.add_theme_color_override("font_outline_color", Color(0, 0, 0, .8)); log_box.add_child(l); if log_box.get_child_count() > 7: log_box.get_child(0).queue_free()
	var tw := l.create_tween(); tw.tween_interval(7.); tw.tween_property(l, "modulate:a", 0., 1.); tw.tween_callback(l.queue_free)

func _refresh() -> void:
	var h: Dictionary = JSON.parse_string(core.hud()); if h.is_empty(): return
	var controlled := mine()
	hud = h; mm.zones = hud.zones; mm.flags = hud.get("ctf_flags", []); mm.active_zone = int(hud.get("assault_zone", 255)); mm.blips = core.blips(); var s := int(hud.tick) / 20; var me := mine(); var ec := econ()
	if controlled and not me:
		sel = PackedInt64Array()
		bld = 0
		mode = ""
		_drop()
		press = Vector2.INF
		rpress = Vector2.INF
		wheel.hide()
		ghost.hide()
		commands.hide()
		_detail()
	lab.time.text = "%d:%02d" % [s / 60, s % 60] + ("" if hud.minutes == 0 else " / %d" % hud.minutes); lab.pop.text = ("%d / %d" % [hud.pop, hud.popmax] if ec else str(int(hud.pop))) if me else str(int(hud.players.reduce(func(a, p): return a + p.pop, 0)))
	if ec and lab.has("supply"): for r in 2: lab[["supply", "fuel"][r]].text = str(int(hud.res[r])) + (" (%d)" % hud.funds[r] if int(hud.share) & 2 and hud.funds[r] != hud.res[r] else "")
	_deploying()
	lab.air.text = "—" if not me or drill() else ("%d s" % hud.air_in if hud.air_in > 0 else (tr("READY") if ec else "×%d" % maxi(0, hud.air_left)))
	var md := int(hud.mode); var ml := int(hud.get("mode_left", 0))
	if md == 2:
		lab.zone.text = tr("HUD_SIEGE") % [tr("SIEGE_DEF" if int(hud.team) == 0 else "SIEGE_ATK"), "%d:%02d" % [ml / 60, ml % 60]]
		lab.zone.add_theme_color_override("font_color", Color("7ddc6a") if int(hud.team) == 0 else Color("ffd76a"))
	elif md == 3:
		var cs: Array = hud.get("ctf_score", [0, 0]); lab.zone.text = tr("HUD_CTF") % [int(cs[0]), int(cs[1]), int(hud.get("ctf_goal", 3))]
		lab.zone.add_theme_color_override("font_color", App.GOLD)
	elif md == 4:
		var st := int(hud.get("assault_stage", 0)); var tot := maxi(1, int(hud.get("assault_total", 1)))
		lab.zone.text = tr("HUD_ASSAULT") % [mini(st + 1, tot), tot, "%d:%02d" % [ml / 60, ml % 60]]
		lab.zone.add_theme_color_override("font_color", Color("ffd76a"))
	elif md == 5:
		var wl := int(hud.get("wave_left", 0)); var wi := int(hud.get("wave_in", 0))
		lab.zone.text = tr("HUD_WAVE") % [int(hud.get("wave", 0)), int(hud.get("wave_max", 10))] + (" · %d" % wl if wl > 0 else (" · %ds" % wi if wi > 0 else ""))
		lab.zone.add_theme_color_override("font_color", Color("ff9a6a") if wl > 0 else Color("7ddc6a"))
	else:
		var own: int = hud.zones.filter(func(z): return z[3] == hud.team and me).size(); lab.zone.text = "%d / %d" % [own, hud.zones.size()]
		if hud.hold[0] != 255 and hud.hold[1] > 0: lab.zone.text += "  %d s" % maxi(0, 180 - int(hud.hold[1]))
		lab.zone.add_theme_color_override("font_color", App.INK if hud.hold[0] == 255 or hud.hold[1] == 0 else (Color("7ddc6a") if hud.hold[0] == hud.team else Color("ff6a4a")))
	if hud.winner != 255 and not ended: _end()
	if score: _fill_score(score.get_meta("grid"))
func _detail() -> void:
	if not mine():
		core.select(PackedInt64Array())
		det = {}
		army = []
		crew.hide()
		troops.hide()
		_info()
		return
	sel = core.alive(sel); det = JSON.parse_string(core.detail(sel, bld)); if bld and (det.get("b") == null or not (det.b.own or det.b.mine)): bld = 0
	var men: Array = det.get("men", []); det.erase("men"); army = det.get("army", []); det.erase("army"); if bld: men = []; army = []
	core.select(sel); _crew(men); _troops([] if bld or men.size() > 1 else (det.get("kinds", []) if sel else army)); info.custom_minimum_size.x = 170 if crew.visible or troops.visible else 470; _info(men.size()); if cards and mine(): _cards()
## Vignettes [clé, type d'unité, texte, santé], recréées seulement si leur liste change : un clic ou une infobulle survit aux rafraîchissements. Rend vrai si elles viennent d'être recréées.
func _tiles(g: Container, l: Array, s: int, f: Callable) -> bool:
	var k := str(l.map(func(e): return [e[0], e[1]]), s); g.visible = not l.is_empty(); var anew: bool = g.get_meta("k", "") != k
	if anew: g.set_meta("k", k); for c in g.get_children(): g.remove_child(c); c.queue_free()
	if anew: for e in l: g.add_child(_pic(e[1], " ", 1., s, f.bind(e[0])))
	for i in l.size(): var b := g.get_child(i); b.get_child(1).text = l[i][2]; _gauge(b.get_child(2), l[i][3], s, Tip.health(l[i][3]))
	return anew
## Escouade sélectionnée, homme par homme : un clic ne garde que lui, Maj l'ajoute ou le retire.
func _crew(men: Array) -> void:
	if _tiles(crew, men.map(func(m): return [int(m[0]), int(m[1]), " ", m[2]]) if men.size() > 1 else [], 50, func(id): _set_sel(PackedInt64Array([id]), Input.is_key_pressed(KEY_SHIFT))):
		face = 0; for i in crew.get_child_count(): var b: Button = crew.get_child(i); var id := int(men[i][0]); b.toggle_mode = true; b.mouse_entered.connect(func(): face = id); b.mouse_exited.connect(func(): if face == id: face = 0)
	for i in crew.get_child_count(): var b: Button = crew.get_child(i); b.set_pressed_no_signal(int(men[i][0]) in sel); b.modulate.a = 1. if b.button_pressed else .6
## Types d'unités de la sélection ou, sans sélection, de toute l'armée : effectif et santé moyenne. Un clic ne garde que ce type.
func _troops(l: Array) -> void:
	_tiles(troops, l.map(func(k): return [int(k[0]), int(k[0]), str(int(k[1])), k[2]]), 66 if l.size() < 8 else 50, _keep)
func _info(men := 0) -> void:
	var sig := JSON.stringify([mine(), det, App.opt.lang, men, army.map(func(k): return k[1])]); if sig == info_sig: return
	info_sig = sig; for c in info.get_children(): c.queue_free()
	if det.get("b") != null:
		var b: Dictionary = det.b; var v := VBoxContainer.new(); info.add_child(v); v.alignment = BoxContainer.ALIGNMENT_CENTER; v.add_child(App.text("B_" + Rules.builds[int(b.def)].id if b.def != 255 else "HELD", 20, App.GOLD, true)); v.add_child(App.text(tr("INTEGRITY") + " %d %%" % b.hp if b.done >= 1. else tr("BUILDING") + " %d %%" % (b.done * 100), 15, App.DIM)); if b.cap > 0: v.add_child(App.text(tr("INSIDE") + " %d / %d" % [b.inside, b.cap], 15, Color("7fb8ea") if b.inside else App.DIM))
		if b.queue:
			var h := HBoxContainer.new(); info.add_child(h)
			for i in b.queue.size(): h.add_child(_pic(int(b.queue[i]), "", b.prog if i == 0 else 0., 52, func(): core.cmd(JSON.stringify({"Cancel": {"b": bld}}))))
		return
	if det.get("kinds"):
		var v := VBoxContainer.new(); v.alignment = BoxContainer.ALIGNMENT_CENTER; info.add_child(v)
		if det.kinds.size() == 1: v.add_child(App.text("U_" + Rules.units[int(det.kinds[0][0])].id, 18, App.GOLD, true))
		if men > sel.size(): v.add_child(App.text(tr("ONE_OF") % [sel.size(), men], 14, Tip.SIDE[0]))
		for r in [["SUPP", det.supp, det.supp > 25], ["COVER", det.cover, det.cover > 10], ["INSIDE", det.inside, det.inside > 0], ["MINES", det.mines, det.mines > 0], ["MORALE", det.mor, det.mor < 75], ["ROUTED", det.rout, det.rout > 0], ["MUTED", det.mute, det.mute > 0]]:
			if r[2]: v.add_child(App.text(tr(r[0]) + " %d" % r[1], 14, Color("ff9a6a") if r[0] in ["SUPP", "MORALE", "ROUTED"] else App.DIM))
		if det.cap > 0: v.add_child(App.text(tr("CARGO") + " %d / %d" % [det.cargo, det.cap], 14, App.DIM))
	elif army:
		var v := VBoxContainer.new(); v.alignment = BoxContainer.ALIGNMENT_CENTER; info.add_child(v); v.add_child(App.text("K_ARMY", 18, App.GOLD, true)); v.add_child(App.text(tr("ARMY_N") % army.reduce(func(a, k): return a + k[1], 0), 14, App.DIM))
	else: info.add_child(App.text("NO_SEL" if mine() else "SPECTATE", 16, App.DIM))
static func _pic(k: int, t: String, hp: float, s: int, f: Callable) -> Button:
	var b := Tip.Btn.new("unit:%d" % k); b.custom_minimum_size = Vector2(s, s + 8); b.pressed.connect(f); var i := TextureRect.new(); i.texture = Icons.tex.get(k); i.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; i.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED; i.set_anchors_preset(Control.PRESET_FULL_RECT); i.offset_bottom = -6; i.mouse_filter = Control.MOUSE_FILTER_IGNORE; b.add_child(i)
	var l := App.text(t, 15, Color.WHITE, true); l.position = Vector2(5, 1); l.add_theme_constant_override("outline_size", 4); l.add_theme_color_override("font_outline_color", Color.BLACK); b.add_child(l); var c := ColorRect.new(); _gauge(c, hp, s, Tip.health(hp) if t else App.GOLD); c.mouse_filter = Control.MOUSE_FILTER_IGNORE; b.add_child(c); return b
static func _gauge(c: ColorRect, k: float, s: int, col: Color) -> void: c.color = col; c.position = Vector2(4, s + 1); c.size = Vector2((s - 8) * k, 4)
func _keep(k: int) -> void:
	if sel.is_empty(): _set_sel(core.of_kind(k), false); return
	var l := core.gather(ANY, 1, k) as PackedInt64Array; var o := PackedInt64Array(); var other := Input.is_key_pressed(KEY_CTRL)
	for i in sel:
		if (i in l) != other: o.append(i)
	sel = o; _detail()

## Contenu de la grille : [identifiant, glyphe, unité, coût, actif, référence de la fiche (voir Tip.of)]
func _cards() -> void:
	var l := []; var tail := []; var b: Variant = det.get("b"); var ks: Array = det.get("kinds", []).map(func(k): return int(k[0])); var ec := econ(); var water: bool = hud.get("has_water", true)
	var cost := func(c: Array) -> String: return str(int(c[0])) + ("+%d" % c[1] if c[1] > 0 else "")
	if mode.begins_with("bmenu"):
		if ec: for i in Rules.builds.size(): l.append(["build:%d" % i, "b%d" % i, -1, cost.call(Rules.builds[i].cost), i != 5 or water, "B_" + Rules.builds[i].id])
		for i in 2: l.append(["def:%d" % i, "d%d" % i, -1, "×%d" % hud.kit if hud.kit > 0 else cost.call(Rules.defs[i].cost), hud.kit > 0 or ec, "D_" + Rules.defs[i].id])
	elif b != null:
		if b.own and b.def != 255 and b.done >= 1.:
			for k in Rules.made_at(int(b.def)): l.append(["make:%d" % k, "", k, cost.call(Rules.units[k].cost), true, "unit:%d" % k])
		tail = [["", "", -1, "", false, ""], ["", "", -1, "", false, ""], 		["evict", "unload", -1, "", b.mine, "O_unload"], ["cancel", "cancel", -1, "", not b.queue.is_empty(), "O_cancel"]]
	else:
		for i in 11: var k: String = CARD[i]; l.append([k, "form_" + FORMS[form] if k == "form" else k, -1, tr("FORM_%d" % form) if k == "form" else ("%d" % hud.charges.size() if k == "detonate" and hud.charges else ""), not sel.is_empty() and (k not in ["mine", "charge"] or 6 in ks) and (k != "detonate" or not hud.charges.is_empty()) and (k != "bridge" or ks.any(func(i): return i in [6, 12] or Rules.units[i].get("costume", "") in ["bridger", "sapper"])) and (k != "unload" or det.cap > 0 or det.inside > 0), "O_" + k])
		tail = [["retreat", "retreat", -1, "", not sel.is_empty(), "O_retreat"], ["smoke", "smoke", -1, "×%d" % det.smk if det.get("smk", 0) > 0 else "", det.get("smk", 0) > 0, "O_smoke"], ["dig", "dig", -1, "", ks.any(func(k): return Rules.units[k]["class"] == "foot"), "O_dig"], ["mute", "mute", -1, "", not sel.is_empty(), "O_mute"]]
	while l.size() < 11: l.append(["", "", -1, "", false, ""])
	l.append(["air", "air", -1, cost.call(Rules.all.airstrike.cost) if ec else "", hud.air_in <= 0 and (ec or hud.air_left > 0), "O_air"]); l.append_array(tail)
	while l.size() < cards.size(): l.append(["", "", -1, "", false, ""])
	for i in cards.size():
		var c: Dictionary = cards[i]; var e: Array = l[i]; var on: bool = e[0] != "" and (mode == e[0] or e[0] == "mute" and det.get("mute", 0) > 0); var s := str(e) + str(on) + App.label("c%d" % i); if s == c.s: continue
		c.s = s; c.f = e[0] if e[4] else ""; c.g.set_kind(e[1]); c.g.col = App.GOLD if on else App.INK; c.g.queue_redraw(); c.i.texture = Icons.tex.get(e[2]); c.c.text = e[3]; c.k.text = App.label("c%d" % i) if e[0] else ""; c.b.disabled = not e[4]; c.b.modulate.a = 1. if e[4] else (.45 if e[0] else .2); c.n.text = Tip.title(e[5]) if e[5] else ""; c.n.add_theme_color_override("font_color", Color(Glyph.TONE.get(e[1], "efe3c8")).lightened(.25)); c.b.tooltip_text = e[5] + "|" + c.k.text if e[5] else ""
	if bar_build: bar_build.visible = ec or hud.kit > 0; bar_build.text = tr("BUILD" if ec else "OBSTACLES") + " (" + App.label("build") + ")"; bar_build.set_pressed_no_signal(mode.begins_with("bmenu") or mode.begins_with("build") or mode.begins_with("def"))
func _build_menu() -> void: mode = "" if mode == "bmenu" else "bmenu"; if not econ() and hud.kit <= 0: mode = ""
func _card(i: int) -> void:
	if i >= cards.size() or cards[i].f == "": return
	var k: String = cards[i].f; Snd.ui("click"); var q := Input.is_key_pressed(KEY_SHIFT)
	match k:
		"stop": core.cmd(JSON.stringify({"Stop": {"units": sel}}))
		"hold": _order(O.HOLD, core.centroid(sel), 0, q)
		"form": form = (form + 1) % FORMS.size(); say(tr("FORM_SET") % tr("FORM_%d" % form), Color("93d37a")); if sel.size() > 1: _order(O.MOVE, core.centroid(sel), 0, q)
		"retreat": _order(O.RETREAT, core.centroid(sel), 0, q)
		"mute": core.cmd(JSON.stringify({"Mute": {"units": sel, "on": det.get("mute", 0) * 2 < sel.size()}})); t_det = .1
		"detonate": core.cmd("\"Detonate\"")
		"evict": core.cmd(JSON.stringify({"Eject": {"id": bld}}))
		"cancel": core.cmd(JSON.stringify({"Cancel": {"b": bld}}))
		"unload":
			for u in sel: core.cmd(JSON.stringify({"Eject": {"id": u}}))
			if det.inside > 0: _order(O.HOLD, core.centroid(sel))
		_:
			if k.begins_with("make:"):
				for n in 5 if q else 1: core.cmd(JSON.stringify({"Produce": {"b": bld, "kind": int(k.get_slice(":", 1))}}))
			else: mode = "" if mode == k else k; rot = 0.
	_cards()

# ---------------------------------------------------------------- boucle
func _process(dt: float) -> void:
	for n: Array in core.advance(0. if frozen else dt): _net(n)
	if not is_inside_tree(): return
	t_hud -= dt; t_det -= dt; _autosave(dt)
	if t_hud < 0.: t_hud = .15; _refresh()
	if t_det < 0.: t_det = .2; _detail()
	_scroll(dt); over = ui.get_viewport().gui_get_hovered_control() != null; var mp := w.get_viewport().get_mouse_position(); var pk := {}
	if not over and press == Vector2.INF and not wheel.visible: pk = _pick(mp, not sel.is_empty())
	if grab or take and press != Vector2.INF and press.distance_to(mp) > 7.: _carry(dt, mp)
	_inspect(dt, pk, mp); _hint(mp, pk); if rpress != Vector2.INF and not wheel.visible and sel and mine() and rpress.distance_to(mp) < 10. and Time.get_ticks_msec() / 1000. - rtime > .26: _wheel(rpress, rground); rpress = Vector2.INF
	t_held -= dt; if t_held < 0.: t_held = .1; held = core.garrisons()
	w.hover = pk.get("id", 0) if pk.get("t", "") == "unit" else face; _cursor(pk); _ghost(mp); box.queue_redraw()
	var evs: Array = core.events(); w.frame(0. if frozen else dt, evs); Snd.battle(core, w._focus + Vector3.UP * w._dist * .5, evs, int(hud.get("hot", 0))); _react(evs)
func _pick(p: Vector2, foe := false) -> Dictionary: return core.pick(w.cam.project_ray_origin(p), w.cam.project_ray_normal(p), foe)
## Déploiement : la troupe saisie suit le curseur, la molette la fait pivoter.
func _carry(dt: float, m: Vector2) -> void:
	if not grab: grab = true; press = Vector2.INF; spin = 0.; t_place = 0.; _set_sel(take, false); core.grab(take, lground)
	if hud.begun: _drop(); return
	t_place -= dt; var g := ground(m); if t_place < 0. and ok(g): t_place = .1; core.place(g, spin)
func _drop() -> void: grab = false; take = PackedInt64Array()
## Fiche de l'objet survolé, après un court arrêt du curseur ; rafraîchie cinq fois par seconde.
func _inspect(dt: float, p: Dictionary, m: Vector2) -> void:
	var on: bool = p.get("t", "") in ["unit", "building", "ground"] and not ghost.visible and not grab and not pan and rpress == Vector2.INF and veil == null
	var k: String = "" if not on else (p.t + str(p.id) if p.id else "%d,%d" % [p.x, p.z]); if k != tip_key: tip_key = k; tip_o = {}; t_tip = .12 if on and p.id else .3
	t_tip -= dt; if on and t_tip < 0.: t_tip = .2; var o := Tip.world(self, p); if not o.has("busy"): tip_o = o
	tip.show_at(tip_o, m)
func _solo_mode(on: bool) -> void: App.opt.solo = on; bar_solo.set_pressed_no_signal(on); bar_solo.text = tr("SOLO_%d" % int(on)) + " (" + App.label("solo") + ")"; bar_solo.tooltip_text = "SOLO|" + App.label("solo")
## Complète les escouades, sauf en sélection par soldat ; `alt` inverse le mode.
func _whole(l: PackedInt64Array, alt: bool) -> PackedInt64Array: return l if App.opt.solo != alt else core.squad_of(l)
## Met en évidence ce qu'un clic ou le cadre en cours sélectionnerait.
func _hint(m: Vector2, p: Dictionary) -> void:
	var l := PackedInt64Array(); var alone := Input.is_key_pressed(KEY_ALT)
	if mine() and mode in ["", "bmenu"] and not grab:
		if press != Vector2.INF and press.distance_to(m) > 7.: l = core.gather(planes(Rect2(press, Vector2.ZERO).expand(m)), 0, 0)
		elif p.get("t", "") == "unit" and p.own: l = PackedInt64Array([p.id])
		if l: l = _whole(l, alone)
	if l or hints: core.hint(l)
	hints = not l.is_empty()
func _wheel(p: Vector2, g: Vector3) -> void:
	if not ok(g): return
	var ks: Array = det.get("kinds", []).map(func(k): return int(k[0])); var q := rpick; var bat: bool = q.get("t", "") == "building"; var l := [["move", "move", true], ["amove", "amove", true], ["attack", "attack", q.get("foe", false)], ["ground", "ground", true], ["garrison", "garrison", bat and not q.get("foe", false) and q.get("cap", 0) > 0], ["hold", "hold", true], ["patrol", "patrol", true], ["stop", "stop", true]]
	if 6 in ks: l.append_array([["mine", "mine", true], ["charge", "charge", true]])
	if hud.charges: l.append(["detonate", "detonate", true])
	if ks.any(func(i): return i in [6, 12] or Rules.units[i].get("costume", "") in ["bridger", "sapper"]): l.append(["bridge", "bridge", true])
	if det.get("inside", 0) > 0 or det.get("cap", 0) > 0: l.append(["unload", "unload", true])
	if det.get("smk", 0) > 0: l.append(["smoke", "smoke", true])
	l.append(["retreat", "retreat", true]); l.append(["form", "form_" + FORMS[(form + 1) % 3], true]); wheel.open(l, p, g); Snd.ui("click", -14.)
func _wheel_done() -> void:
	var k := wheel.close(); var p := wheel.spot; if k == "": return
	match k:
		"attack": _order(O.ATTACK if rpick.t == "unit" else O.ATTACKB, p, rpick.id)
		"garrison", "charge": _order(ORD[k], p, rpick.get("id", 0) if rpick.get("t", "") == "building" else 0)
		"stop", "form", "detonate", "unload":
			for i in cards.size(): if cards[i].f == k: _card(i); return
		_: _order(ORD[k], p, 0, Input.is_key_pressed(KEY_SHIFT))
func _net(n: Array) -> void:
	match n[0]:
		"go": playing = true; wait.hide(); App.opt.back = "" if hosting() else str(core.token()); App.store()
		"start": _resume()
		"seek": wait.text = "SEEKING"; wait.show()
		"back": say(tr("BACK_IN") % n[1], Color("a8dc8a")); wait.visible = not playing
		"chat": say(n[1] + " : " + n[2], App.GOLD)
		"left": say(tr("LEFT") % n[1], Color("ff9a6a"))
		"pause": wait.text = "PAUSED"; wait.visible = n[1] != "" and veil == null
		"desync": say(tr("DESYNC") % n[1], Color("ff5a3c"))
		"lost", "kicked": main.menu("ERR_LOST")
func _react(evs: Array) -> void:
	var t := Time.get_ticks_msec() / 1000.
	for e: PackedFloat32Array in evs:
		match int(e[0]):
			2:
				if e[5] != hud.me: continue
				alert = Vector3(e[2], 0, e[4])
				if t - last_alert > 12.: last_alert = t; mm.ping(alert); if mine(): say(tr("UNDER_ATTACK"), Color("ff9a6a"))
			8:
				if e.size() >= 6 and int(e[5]) == 250: say(tr("CTF_SCORED_OWN" if e[1] == 1 else "CTF_SCORED_FOE"), Color("a8dc8a") if e[1] == 1 else Color("ff9a6a"))
				elif e.size() >= 6 and int(e[5]) == 251: say(tr("WAVE_CLEAR"), App.GOLD)
				else: say(tr(["ZONE_LOST", "ZONE_WON", "ZONE_NEUTRAL"][int(e[1])]), Color("ff9a6a") if e[1] == 0 else Color("a8dc8a")); mm.ping(Vector3(e[2], 0, e[4]), Color("ffd76a")); alert = Vector3(e[2], 0, e[4])
			9: if e[1]: say(tr("BUILT"), Color("a8dc8a"))
			10: say(tr("MSG_%d" % e[1]), Color("a8dc8a") if e[1] == 5 else Color("ffb08a"))
			13: if e[1]: say(tr("PLANE_DOWN"), App.GOLD)
			15: if t - last_rout > 8.: last_rout = t; alert = Vector3(e[2], 0, e[4]); mm.ping(alert); say(tr("ROUTING") % tr("U_" + Rules.units[int(e[1])].id), Color("ff9a6a"))
			11: say(tr("DEFEATED") % hud.players[int(e[1])].name, Color("ff9a6a"))
func _cursor(p: Dictionary) -> void:
	var c := Input.CURSOR_ARROW
	if mode and not mode.begins_with("bmenu"): c = Input.CURSOR_CROSS
	elif sel and p.get("foe", false): c = Input.CURSOR_CROSS
	elif sel and (p.get("cap", 0) > 0 and not p.get("full", false) or p.get("kind", -1) >= 0 and Rules.units[int(p.kind)].get("cargo", 0) > 0 and p.get("own", false)): c = Input.CURSOR_POINTING_HAND
	Input.set_default_cursor_shape(c)

func _scroll(dt: float) -> void:
	if chat.visible or veil: return
	w.steer(dt, not placing(), press == Vector2.INF)
func ground(p: Vector2) -> Vector3: return w.ground(p)
func ok(p: Vector3) -> bool: return p.y > -100.
func planes(r: Rect2) -> Array[Plane]:
	var o := w.cam.global_position; var c := w.cam.project_ray_normal(r.get_center()); var d := [r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)].map(func(p): return w.cam.project_ray_normal(p)); var out: Array[Plane] = []
	for i in 4:
		var n: Vector3 = d[i].cross(d[(i + 1) % 4]).normalized(); if n.dot(c) > 0.: n = -n
		out.append(Plane(n, n.dot(o)))
	return out

func _order(k: int, p: Vector3, id := 0, q := false, face := -999.) -> void:
	if sel.is_empty() or not mine(): return
	core.order(sel, k, p, id, q, form, face); ordered.emit(k); if k == O.IDLE: return
	Snd.ui(("attack" if k in [O.ATTACK, O.ATTACKB, O.AMOVE, O.GROUND] else "order") + str(randi() % 3), -13.); if ok(p) and k not in SELF: _flash(p, Color("ff5a3c") if k in [O.ATTACK, O.ATTACKB, O.AMOVE, O.GROUND] else Color("8aff6a"))
func _flash(p: Vector3, c: Color) -> void:
	flash.visible = true; flash.position = Vector3(p.x, core.ground_y(p.x, p.z) + .15, p.z); var m: ShaderMaterial = flash.material_override; m.set_shader_parameter("c", c); flash.scale = Vector3.ONE * 1.6; var t := create_tween().set_parallel(); t.tween_property(flash, "scale", Vector3.ONE * .4, .4); t.tween_method(func(a): m.set_shader_parameter("c", Color(c, a)), 1., 0., .45)

func _unhandled_input(e: InputEvent) -> void:
	if e is InputEventMouseMotion:
		if pan: w.drag(e, e.shift_pressed)
	elif e is InputEventMouseButton:
		match e.button_index:
			MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN: if e.pressed: _zoom(e)
			MOUSE_BUTTON_MIDDLE: pan = e.pressed
			MOUSE_BUTTON_LEFT: _left(e)
			MOUSE_BUTTON_RIGHT: _right(e)
	elif e is InputEventKey and e.physical_keycode == App.key("wheel") and not chat.visible:
		if e.pressed and not e.echo and sel and mine() and not wheel.visible: var m := w.get_viewport().get_mouse_position(); rpick = _pick(m, true); _wheel(m, ground(m))
		elif not e.pressed and wheel.visible: _wheel_done()
	elif e is InputEventKey and e.pressed: _key(e)
## Une construction ou un obstacle attend sa place.
func placing() -> bool: return mode.begins_with("build") or mode.begins_with("def")
func _zoom(e: InputEventMouseButton) -> void:
	if grab: spin += PI / 12 * (1 if e.button_index == MOUSE_BUTTON_WHEEL_UP else -1); t_place = 0.; return
	if placing(): rot = Ghost.turn(rot, 1 if e.button_index == MOUSE_BUTTON_WHEEL_UP else -1, e.ctrl_pressed); return
	w.wheel(e)
func _left(e: InputEventMouseButton) -> void:
	if not mine(): return
	if wheel.visible:
		if not e.pressed: _wheel_done()
		return
	if e.pressed:
		press = e.position; lground = ground(e.position); take = PackedInt64Array(); if hud.begun or not mine() or mode: return
		var u := _pick(press); if u.t == "unit" and u.own: take = sel if u.id in sel else _whole(PackedInt64Array([u.id]), e.alt_pressed)
		return
	if grab:
		var g := ground(e.position); if ok(g): core.place(g, spin)
		_drop(); return
	take = PackedInt64Array()
	if press == Vector2.INF: return
	var from := press; press = Vector2.INF; var g := ground(e.position); var q := e.shift_pressed
	if mode and mode != "bmenu":
		if not ok(lground): mode = ""; return
		var face := atan2(g.x - lground.x, g.z - lground.z) if ok(g) and g.distance_to(lground) > 2. else -999.
		match mode.get_slice(":", 0):
			"amove":
				var p := _pick(e.position, true)
				if p.get("foe", false): _order(O.ATTACK if p.t == "unit" else O.ATTACKB, lground, p.id, q)
				else: _order(O.AMOVE, lground, 0, q, face)
			"patrol", "ground", "mine", "bridge", "smoke", "dig": _order(ORD[mode], lground, 0, q, face if mode in ["patrol", "mine", "dig"] else -999.)
			"charge": var p := _pick(e.position); _order(O.CHARGE, lground, p.id if p.t == "building" else 0, q)
			"air": core.cmd(JSON.stringify({"Air": {"x": lground.x, "y": lground.z, "dir": Ghost.cap(face if face > -100. else w.yaw + PI)}}))
			"build": var s := _site(lground); core.cmd(JSON.stringify({"Build": {"def": int(mode.get_slice(":", 1)), "x": s.x, "y": s.z, "rot": Ghost.cap(rot)}}))
			"def": for p in _line(g): core.cmd(JSON.stringify({"Defense": {"k": int(mode.get_slice(":", 1)), "x": p[0].x, "y": p[0].z, "rot": Ghost.cap(p[1])}}))
		if not q: mode = ""
		return
	if not mine(): return
	if from.distance_to(e.position) > 7.: var l: PackedInt64Array = core.gather(planes(Rect2(from, Vector2.ZERO).expand(e.position)), 0, 0); _set_sel(_whole(l, e.alt_pressed), q); return
	var p := _pick(e.position); var t := Time.get_ticks_msec() / 1000.; var dbl: bool = t - last_click[0] < .35 and p.get("kind", -2) == last_click[2]; last_click = [t, p.t, p.get("kind", -1)]
	if p.t == "unit" and p.own:
		if dbl: _set_sel(_whole(core.gather(planes(w.get_viewport().get_visible_rect()), 1, p.kind), e.alt_pressed), q)
		else: _set_sel(_whole(PackedInt64Array([p.id]), e.alt_pressed), q)
	elif p.t == "building" and (p.own and p.def != 255 or p.held): sel.clear(); bld = p.id; mode = ""; _detail()
	elif not q: _set_sel(PackedInt64Array(), false)
func _set_sel(l: PackedInt64Array, add: bool) -> void:
	if l and l == sel and add: return
	if add:
		var all := true
		for i in l:
			if i not in sel: sel.append(i); all = false
		if all: for i in l: sel.remove_at(sel.find(i))
	else: sel = l
	bld = 0; if mode == "bmenu" and l: mode = ""
	if l: Snd.ui("click", -14.)
	_detail()
func _right(e: InputEventMouseButton) -> void:
	if e.pressed:
		if mode: mode = ""; return
		rpress = e.position; rground = ground(e.position); rpick = _pick(e.position, true); rtime = Time.get_ticks_msec() / 1000.; return  # cible figée à l'appui : elle peut bouger avant le relâchement
	if wheel.visible: _wheel_done(); return
	if rpress == Vector2.INF: return
	var g := ground(e.position); var drag := rpress.distance_to(e.position) > 14. and ok(g) and ok(rground); rpress = Vector2.INF; var q := e.shift_pressed; if not mine(): return
	if bld:
		if ok(g): core.cmd(JSON.stringify({"Rally": {"b": bld, "x": g.x, "y": g.z}})); _flash(g, Color("ffd76a"))
		return
	if drag: _order(O.MOVE, rground, 0, q, atan2(g.x - rground.x, g.z - rground.z)); return
	var p := rpick; var pos := Vector3(p.x, p.y, p.z)
	if p.t == "unit" and p.foe: _order(O.ATTACK, pos, p.id, q)
	elif p.t == "unit" and p.own and p.get("kind", -1) >= 0 and Rules.units[int(p.kind)].get("cargo", 0) > 0: _order(O.BOARD, pos, p.id, q)
	elif p.t == "building" and p.foe: _order(O.ATTACKB, pos, p.id, q)
	elif p.t == "building" and p.get("cap", 0) > 0: _order(O.GARRISON, pos, p.id, q)
	elif ok(pos): _order((O.GROUND if det.get("inside", 0) >= sel.size() else O.AMOVE) if e.ctrl_pressed else O.MOVE, pos, 0, q)
## Emplacements d'une ligne de défenses entre l'appui et le relâchement.
func _line(g: Vector3, from := lground) -> Array:
	var d := g - from; d.y = 0; if not ok(g) or d.length() < 1.5: return [[from, w.yaw + rot]]
	var n := mini(24, int(d.length() / 2.) + 1); return range(n).map(func(i): return [from + d.normalized() * i * 2., atan2(d.x, d.z)])
## Emplacement visé, collé aux bâtiments voisins si le collage est actif.
func _site(g: Vector3) -> Vector3: return core.snug(int(mode.get_slice(":", 1)), g, rot) if App.opt.magnet else g
func _ghost(mp: Vector2) -> void:
	var k := mode.get_slice(":", 0); var g := ground(mp); ghost.visible = k in ["build", "def", "air"] and not over and ok(g); if not ghost.visible: return
	var d := int(mode.get_slice(":", 1)); var good := true; var l := []
	match k:
		"build": var b: Dictionary = Rules.builds[d]; ghost.pick(20 + int(b.get("shape", 0)), int(b.len) | int(b.floors) << 4, int(b.skin) | int(b.roof) << 4); g = _site(g); good = core.can_place(d, g.x, g.z, rot); l = [[Ghost.snap(g, rot), rot]]
		"air": var f := g if press == Vector2.INF else lground; ghost.block(Vector3(9, .3, 46)); l = [[f, atan2(g.x - f.x, g.z - f.z) if f.distance_to(g) > 2. else w.yaw + PI]]
		_: ghost.pick([10, 11][d], 0, 0); l = _line(g, g if press == Vector2.INF else lground); good = l.all(func(s): return core.can_defend(s[0].x, s[0].z))
	ghost.put(l.map(func(s): return [Vector3(s[0].x, core.ground_y(s[0].x, s[0].z), s[0].z), s[1]]), good)
func _draw_box() -> void:
	var f := load("res://fonts/InterDisplay-Bold.otf") as Font
	for i in range(0, held.size(), 8):  # occupation des bâtiments
		var p := Vector3(held[i + 1], held[i + 2] + 1., held[i + 3]); if w.cam.is_position_behind(p): continue
		var s := w.cam.unproject_position(p); var z := box.size; if not Rect2(-80, -160, z.x + 160, z.y + 160).has_point(s): continue
		s = s.clamp(Vector2(36, 92), Vector2(z.x - 36, z.y)); var c := Tip.SIDE[int(held[i + 7])] as Color; var r := Rect2(s - Vector2(33, 34), Vector2(66, 26)); box.draw_rect(r, Color("1d1712d8")); box.draw_rect(r, c, false, 1.6); Glyph.paint(box, "garrison", r.position + Vector2(14, 13), 21.); box.draw_string(f, r.position + Vector2(28, 18), "%d/%d" % [held[i + 4], held[i + 5]], HORIZONTAL_ALIGNMENT_LEFT, -1, 13, c); box.draw_line(s - Vector2(0, 8), s, c, 1.6)
	for q in hud.get("charges", []): var p := Vector3(q[0], q[1] + 1.4, q[2]); if not w.cam.is_position_behind(p): Glyph.paint(box, "charge", w.cam.unproject_position(p), 24. if q[3] or fmod(Time.get_ticks_msec() / 1000., .5) > .25 else 30.)
	var m := w.get_viewport().get_mouse_position()
	if ghost.visible and placing(): var p := m + Vector2(22, 30); var t := tr("PLACE_TIP").format({"rl": App.label("rot_l"), "rr": App.label("rot_r"), "a": roundi(rad_to_deg(rot)) % 360}) + ("   " + "%s [%s] : %s" % [tr("MAGNET"), App.label("magnet"), tr("Q_ON" if App.opt.magnet else "Q_OFF")] if mode.begins_with("build") else ""); box.draw_string_outline(f, p, t, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, 5, Color(0, 0, 0, .8)); box.draw_string(f, p, t, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, App.INK)
	if press != Vector2.INF and mode in ["", "bmenu"] and press.distance_to(m) > 7.: var r := Rect2(press, Vector2.ZERO).expand(m); box.draw_rect(r, Color(.55, 1, .4, .12)); box.draw_rect(r, Color(.65, 1, .5, .9), false, 1.5)
	for a in [[press, mode not in ["", "bmenu"] and not mode.begins_with("def") and not mode.begins_with("build")], [rpress, sel.size() > 0 and not wheel.visible]]:
		if a[0] != Vector2.INF and a[1] and a[0].distance_to(m) > 14.: var d: Vector2 = (m - a[0]).normalized(); box.draw_line(a[0], m, Color(1, .85, .4, .9), 3., true); box.draw_colored_polygon(PackedVector2Array([m + d * 10, m + d.orthogonal() * 8, m - d.orthogonal() * 8]), Color(1, .85, .4, .9))

func _key(e: InputEventKey) -> void:
	if e.keycode == KEY_ESCAPE:
		if wheel.visible: wheel.visible = false
		elif mode: mode = ""
		elif score: _score(false)
		else: _menu()
		return
	var n := e.physical_keycode - KEY_0
	if n >= 0 and n <= 9 and mine():
		if e.ctrl_pressed: groups[n] = sel.duplicate(); say(tr("GROUP") % [n, sel.size()], App.DIM); return
		if n in groups:
			var g: PackedInt64Array = core.alive(groups[n]); var t := Time.get_ticks_msec() / 1000.; if last_group[1] == n and t - last_group[0] < .4 and g: w.focus = core.centroid(g)
			last_group = [t, n]; _set_sel(g, e.shift_pressed); return
	var a := App.action(e); if e.echo and a not in ["rot_l", "rot_r"]: return
	if not mine() and a not in ["event", "home", "pause", "score", "chat", "save", "north", "hide", "shot"]: return
	if a.begins_with("c") and a.trim_prefix("c").is_valid_int(): _card(int(a.trim_prefix("c"))); return
	match a:
		"rot_l", "rot_r": if placing(): rot = Ghost.turn(rot, 1 if a == "rot_l" else -1, e.ctrl_pressed)
		"build": if cards: _build_menu(); _cards()
		"solo": if bar_solo: _solo_mode(not App.opt.solo)
		"squad": _set_sel(core.squad_of(sel), false)
		"idle": var l: PackedInt64Array = core.gather(ANY, 3, 0); if l: _set_sel(core.squad_of(PackedInt64Array([l[randi() % l.size()]])), false); w.focus = core.centroid(sel)
		"army": _set_sel(core.gather(ANY, 2, 0), false)
		"event": if alert != Vector3.INF: w.focus = alert
		"home": w.focus = core.home()
		"ready": if ready_btn.is_visible_in_tree(): ready_btn.pressed.emit()
		"pause":
			if core.watching(): frozen = not frozen
			else: core.pause(not wait.visible)
		"score": _score(score == null)
		"chat": chat.show(); chat.grab_focus()
		"save": _save()
		"north", "magnet", "hide", "shot": var m := w.act(a, ui); if m: say(m, App.DIM)

# ---------------------------------------------------------------- fenêtres
func _window(title: String, wd := 420) -> VBoxContainer:
	veil = ColorRect.new(); veil.color = Color(0, 0, 0, .5); veil.set_anchors_preset(Control.PRESET_FULL_RECT); ui.add_child(veil); var c := CenterContainer.new(); c.set_anchors_preset(Control.PRESET_FULL_RECT); veil.add_child(c); var p := PanelContainer.new(); p.custom_minimum_size.x = wd; c.add_child(p); var v := VBoxContainer.new(); p.add_child(v); var l := App.text(title, 28, App.GOLD, true); l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(l); return v
func _close() -> void:
	if veil: veil.queue_free(); veil = null
	if _solo(): core.pause(false)
func _solo() -> bool: var l: Dictionary = JSON.parse_string(core.lobby()); return l.get("host", false) and l.port == 0
func _menu() -> void:
	if veil: _close(); return
	if _solo(): core.pause(true)
	var v := _window("MENU"); v.add_child(App.button("RESUME", _close))
	if drill(): v.add_child(App.button("TUTO_ALL", main.drills))
	elif not core.watching():
		if hosting(): v.add_child(App.button("SAVE", func(): _save(); _close()))
		v.add_child(App.button("SAVE_REPLAY", func(): _replay(App.stamp()); _close()))
	v.add_child(App.button("OPTIONS", func(): veil.hide(); var o := Options.new(); o.closed.connect(func(): o.queue_free(); veil.show()); ui.add_child(o)))
	v.add_child(App.button("HELP", func(): veil.hide(); var o := Help.new(); o.closed.connect(func(): o.queue_free(); veil.show()); ui.add_child(o)))
	if mine() and hud.alive and not ended and not drill(): v.add_child(App.button("SURRENDER", func(): core.cmd("\"Surrender\""); _close()))
	v.add_child(App.button("QUIT_MENU", _quit))
func _quit() -> void:
	if not core.watching() and not drill(): _replay("dernière partie")
	Snd.quiet(); main.menu()
func hosting() -> bool: return JSON.parse_string(core.lobby()).get("host", false)
## Nouvel état reçu de l'hôte (relève ou resynchronisation) : même vue, même sol.
func _resume() -> void:
	var v := [w.focus, w.dist, w.yaw]; var m := w.marks_bytes(); if not core.begin(): main.menu("ERR_START"); return
	main.game(m); var g: World3 = main.screen.w; g.dist = v[1]; g.yaw = v[2]; g.snap_cam(v[0])
## Sauvegarde automatique tournante, compressée hors du fil de rendu.
func _autosave(dt: float) -> void:
	if App.opt.auto == 0 or drill() or core.watching() or ended or not hud.get("begun", false) or frozen: return
	t_auto += dt; if t_auto < App.opt.auto * 60. or not hosting(): return
	t_auto = 0.; var b: PackedByteArray = core.save(w.marks_bytes()); var p := "user://saves/%s %d.sauv" % [tr("AUTOSAVE"), n_auto % AUTO + 1]; n_auto += 1; _written(); task = WorkerThreadPool.add_task(func(): App.write(p, b))
func _written() -> void:
	if task >= 0: WorkerThreadPool.wait_for_task_completion(task); task = -1
func _exit_tree() -> void: _written()
func _save() -> void:
	if drill() or core.watching(): return
	var n: String = hud.players[int(hud.me)].name if hud.me < 8 else ""; var p := "user://saves/%s %s.sauv" % [App.clean(n), App.stamp()]; say(tr("SAVED") if App.write(p, core.save(w.marks_bytes())) else tr("SAVE_FAIL"), App.GOLD)
func _replay(n: String) -> void: var b: PackedByteArray = core.replay(); if b: App.write("user://replays/%s.replay" % App.clean(n), b); say(tr("SAVED"), App.GOLD)
func _score(on: bool) -> void:
	if score: score.queue_free(); score = null
	if on: score = _panel(Control.PRESET_CENTER_TOP); score.position.y = 90; score.mouse_filter = Control.MOUSE_FILTER_IGNORE; var g := _grid(); score.add_child(g); score.set_meta("grid", g); _fill_score(g)
func _grid() -> GridContainer: var g := GridContainer.new(); g.columns = 7; g.add_theme_constant_override("h_separation", 24); return g
func _fill_score(g: GridContainer) -> void:
	for c in g.get_children(): c.free()
	for h in ["PLAYER", "TEAM", "S_ALIVE", "S_MADE", "S_LOST", "S_KILLS", "S_RAZED"]: g.add_child(App.text(h, 14, App.DIM))
	for p in hud.players: var c: Color = core.color_of(int(p.color)).lightened(.35); for v in [p.name + ("" if p.alive else " ✝"), str(int(p.team) + 1), str(int(p.pop)), str(int(p.made)), str(int(p.lost)), str(int(p.kills)), str(int(p.razed))]: g.add_child(App.text(v, 17, c))
func _end() -> void:
	ended = true; App.opt.back = ""; App.store(); Snd.want = 0.; var won: bool = hud.winner == hud.team; if veil: veil.queue_free(); veil = null
	if not core.watching(): Snd.music("victoire" if won or not participant() else "defaite"); _replay("dernière partie")
	var v := _window(("VICTORY" if won else "DEFEAT") if participant() else "FINISHED", 760); var g := _grid(); _fill_score(g); v.add_child(g); v.add_child(App.button("CONTINUE", func(): _close(); Snd.music("jeu"))); v.add_child(App.button("QUIT_MENU", func(): Snd.quiet(); main.menu()))
