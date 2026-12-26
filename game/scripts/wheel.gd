class_name Wheel
extends Control
## Roue d'actions : maintien du clic droit (ou de la touche dédiée), relâchement sur un secteur pour agir au point visé.
var items := []; var at := Vector2.ZERO; var spot := Vector3.ZERO; var hit := -1; var t := 0.
const R0 := 50.
var R1 := 140.  # s'élargit avec le nombre d'actions pour garder la place des libellés
func _init() -> void: set_anchors_preset(PRESET_FULL_RECT); mouse_filter = MOUSE_FILTER_IGNORE; visible = false
## `l` : [identifiant, glyphe, actif]
func open(l: Array, p: Vector2, g: Vector3) -> void: R1 = maxf(140., l.size() * 13.); var s := get_viewport_rect().size; var m := Vector2.ONE * (R1 + 34.); items = l; at = p.clamp(m, s - m); spot = g; hit = -1; t = 0.; visible = true
## Ferme la roue et rend l'action survolée.
func close() -> String: visible = false; return items[hit][0] if hit >= 0 and items[hit][2] else ""
func _process(dt: float) -> void:
	if not visible: return
	t = minf(1., t + dt * 7.); var d := get_viewport().get_mouse_position() - at; hit = -1 if d.length() < R0 * .8 else posmod(roundi((d.angle() + PI / 2) / TAU * items.size()), items.size()); queue_redraw()
func _draw() -> void:
	var n := items.size(); var f := load("res://fonts/InterDisplay-Bold.otf") as Font; var k := 1. - pow(1. - t, 3.); draw_circle(at, (R1 + 10.) * k, Color(0, 0, 0, .28))
	for i in n:
		var c := i * TAU / n - PI / 2; var h := PI / n - .022; var on: bool = i == hit and items[i][2]; var r1 := (R1 + (10. if on else 0.)) * k; var p := PackedVector2Array()
		for j in 13: p.append(at + Vector2.from_angle(c - h + h * j / 6.) * r1)
		for j in 13: p.append(at + Vector2.from_angle(c + h - h * j / 6.) * R0 * k)
		draw_colored_polygon(p, Color("7a5a2af2") if on else Color("2a211aea")); p.append(p[0]); draw_polyline(p, App.GOLD if on else Color("6d573a"), 2.5 if on else 1.2, true)
		Glyph.paint(self, items[i][1], at + Vector2.from_angle(c) * (R0 + R1 + 12.) / 2. * k + Vector2(0, -7), 38. if on else 33., 1. if items[i][2] else .3)
		var n_ := Tip.title("O_" + items[i][0]); draw_string(f, at + Vector2.from_angle(c) * (R0 + R1 + 12.) / 2. * k + Vector2(-f.get_string_size(n_, 0, -1, 11).x / 2., 21), n_, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color(App.GOLD if on else App.INK, 1. if items[i][2] else .35))
	draw_circle(at, (R0 - 5.) * k, Color("1d1712f0")); draw_arc(at, (R0 - 5.) * k, 0, TAU, 40, Color("6d573a"), 1.5, true)
	var s: String = tr("O_" + items[hit][0]).replace("\n", " : ") if hit >= 0 else tr("WHEEL"); var w := f.get_string_size(s, 0, -1, 17).x; var q := at + Vector2(-w / 2., R1 + 34.); draw_rect(Rect2(q + Vector2(-9, -19), Vector2(w + 18, 26)), Color("1d1712e0")); draw_string(f, q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, 17, App.INK)
