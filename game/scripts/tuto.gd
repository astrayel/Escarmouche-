class_name Tuto
extends PanelContainer
## Entraînement : une consigne à la fois, validée par l'action du joueur.
var g: Game; var i := -1; var done := {}; var from := []; var head := App.text("", 14, App.DIM); var body := App.text("", 17); var next := App.button("TUTO_SKIP", func(): _next())
## [clé, condition]
var steps := [
	["CAM", func(): return g.w.focus.distance_to(from[0]) > 12. and absf(g.w.dist - from[1]) > 6.],
	["PLACE", func(): return done.has("grab") and not g.grab or g.hud.begun],
	["READY", func(): return g.hud.begun],
	["SELECT", func(): return not g.sel.is_empty()],
	["MOVE", _did.bind([Game.O.MOVE])],
	["AMOVE", _did.bind([Game.O.AMOVE])],
	["WHEEL", func(): return g.wheel.visible],
	["GARRISON", func(): return g.det.get("inside", 0) > 0],
	["GROUND", _did.bind([Game.O.GROUND])],
	["SMOKE", _did.bind([Game.O.SMOKE])],
	["DIG", _did.bind([Game.O.DIG])],
	["RETREAT", _did.bind([Game.O.RETREAT])],
	["ZONE", func(): return g.hud.zones.any(func(z): return z[3] == g.hud.team)],
	["END", func(): return false]]
func _init(p: Game) -> void: g = p; g.ordered.connect(func(k): done[k] = true)
func _did(l: Array) -> bool: return l.any(func(k): return done.has(k))
func _ready() -> void: _panel(); next.focus_mode = FOCUS_NONE; _next()
func _panel() -> void:
	set_anchors_and_offsets_preset(PRESET_CENTER_LEFT); position.x = 16; grow_vertical = GROW_DIRECTION_BOTH; add_theme_stylebox_override("panel", App._box(App.PANEL, App.GOLD, 6, 14)); var v := VBoxContainer.new(); v.custom_minimum_size.x = 330; add_child(v); body.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	for n in [head, body, next]: v.add_child(n)
func _next() -> void:
	i += 1; if i >= steps.size(): queue_free(); return
	done.clear(); from = [g.w.focus, g.w.dist]; head.text = tr("TUTORIAL") + "  %d / %d" % [i + 1, steps.size()]
	body.text = tr("TUTO_" + steps[i][0]).format({"smoke": App.label("c13"), "dig": App.label("c14"), "retreat": App.label("c12"), "ground": App.label("c4"), "wheel": App.label("wheel"), "ready": App.label("ready")}); next.text = "CLOSE" if i == steps.size() - 1 else "TUTO_SKIP"
func _process(_dt: float) -> void:
	if g.grab: done.grab = true
	if g.hud and steps[i][1].call(): Snd.ui("click"); _next()
