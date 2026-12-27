class_name Drill
extends Tuto
## Leçon d'une unité : consignes, solution montrée à la demande, bilan. Le déroulement vient de `sim/lecons.json`.
var kind: int; var part: int; var st := {}; var ring := MeshInstance3D.new(); var show_me := App.button("TUTO_SHOW", _solve); var again := App.button("TUTO_AGAIN", func(): g.main.drill(kind, part)); var t := 0.; var over := false
func _init(p: Game, k: int, n: int) -> void: super(p); kind = k; part = n
func _ready() -> void:
	_panel(); set_anchors_and_offsets_preset(PRESET_BOTTOM_LEFT); grow_vertical = GROW_DIRECTION_BEGIN; position.x = 16; offset_bottom = -240; offset_top = -240; var v := head.get_parent(); var h := HBoxContainer.new(); h.add_child(Game._pic(kind, "", 0., 52, func(): pass)); v.add_child(h); v.move_child(h, 0); head.reparent(h); head.size_flags_horizontal = SIZE_EXPAND_FILL; head.add_theme_color_override("font_color", App.GOLD); head.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var r := HBoxContainer.new(); v.add_child(r); r.add_child(show_me); r.add_child(again); for b: Button in [show_me, again, next]: b.focus_mode = FOCUS_NONE; b.size_flags_horizontal = SIZE_EXPAND_FILL
	ring.mesh = g.flash.mesh; ring.material_override = g.flash.material_override.duplicate(); ring.visible = false; g.w.add_child(ring)
	await _poll(true); if st: g.w.dist = clampf(st.view[2] * 1.6, 55., 125.); g.w.yaw = 0.; g.w.snap_cam(Vector3(st.view[0] - g.w.dist * .1, 0, st.view[1]))  # le panneau couvre la gauche
func _process(dt: float) -> void:
	t += dt; if ring.visible: ring.scale = Vector3.ONE * st.mark[2] * (1. + .08 * sin(t * 4.))
	if t > .1 and Engine.get_process_frames() % 6 == 0 and not over: _poll()
func _poll(force := false) -> void:
	var s: String = g.core.drill_poll(); while force and not s and is_inside_tree(): await get_tree().process_frame; s = g.core.drill_poll()
	if not s: return
	var o := st; st = JSON.parse_string(s); if o and [o.step, o.fail] == [st.step, st.fail]: return
	if o: Snd.ui("click")
	_show()
func _loc(a: Array) -> String: return a[0 if App.opt.lang == "fr" else 1]
func _show() -> void:
	var won: bool = st.text == null; var keys := {}; for i in Game.CARD.size(): keys["k_" + Game.CARD[i]] = App.label("c%d" % i)
	head.text = "%s\n%s" % [tr("U_" + Rules.units[kind].id), _loc(st.title)]; next.text = "TUTO_SKIP"; if won: _won(); return
	head.text += "\n" + tr("TUTO_STEP") % [part + 1, st.parts, st.step + 1, st.steps]
	body.text = tr("TUTO_LOST") if st.fail else _loc(st.text).format(keys); body.add_theme_color_override("font_color", Tip.WARN if st.fail else App.INK); show_me.disabled = st.fail
	ring.visible = st.mark != null; if ring.visible: ring.position = Vector3(st.mark[0], g.core.ground_y(st.mark[0], st.mark[1]) + .15, st.mark[1]); ring.material_override.set_shader_parameter("c", App.GOLD)
func _won() -> void:
	over = true; ring.visible = false; show_me.hide(); body.text = "TUTO_WELL"; body.add_theme_color_override("font_color", Tip.GOOD); next.text = "TUTO_NEXT"; if part + 1 < st.parts: return
	var id: String = Rules.units[kind].id; if id not in App.opt.learnt: App.opt.learnt.append(id); App.store()
	head.text = "%s\n%s" % [tr("U_" + id), tr("TUTO_SUM")]; body.hide(); next.text = "TUTO_UNIT"; var v := body.get_parent(); var i := body.get_index()
	for q in [["TUTO_PLUS", st.plus, Tip.GOOD], ["TUTO_MINUS", st.minus, Tip.WARN]]:
		for l in [App.text(q[0], 16, q[2], true)] + q[1].map(func(x): return App.text("• " + _loc(x), 15)): i += 1; l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; v.add_child(l); v.move_child(l, i)
	v.add_child(App.button("TUTO_ALL", g.main.drills))
## Exercice suivant, ou première leçon de l'unité suivante.
func _next() -> void: var more: bool = part + 1 < st.get("parts", 0); g.main.drill(kind if more else (kind + 1) % Rules.units.size(), part + 1 if more else 0)
func _solve() -> void:
	for o in JSON.parse_string(g.core.drill_solve()): g._set_sel(PackedInt64Array(o[0]), false); g._flash(Vector3(o[1], 0, o[2]), App.GOLD)
