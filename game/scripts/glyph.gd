class_name Glyph
extends Control
## Pictogrammes vectoriels des ordres et ressources : ombre portée, deux tons par famille d'action.
const TONE := {"amove": "ff8a5c", "ground": "ff8a5c", "air": "ff8a5c", "detonate": "ff8a5c", "attack": "ff8a5c", "stop": "f0635a", "cancel": "f0635a", "hold": "7fb8ea", "garrison": "7fb8ea", "unload": "7fb8ea", "patrol": "93d37a", "move": "93d37a", "ready": "93d37a", "mine": "f1c04f", "charge": "f1c04f", "bridge": "f1c04f", "build": "f1c04f", "dig": "f1c04f", "smoke": "cfd6dc", "retreat": "7fb8ea", "mute": "f0635a", "d0": "f1c04f", "d1": "f1c04f", "fuel": "e59a45", "zone": "ffd76a", "form_box": "93d37a", "form_line": "93d37a", "form_column": "93d37a", "form_wedge": "93d37a", "form": "93d37a", "magic": "c77dff", "ed_terrain": "c2a36b", "ed_roads": "cfd6dc", "ed_nature": "8cc665", "ed_build": "e0a94a", "ed_town": "d99559", "ed_works": "f1c04f", "ed_port": "6ec1e4", "ed_rules": "ffd76a", "ed_eraser": "f0635a"}
var kind := ""; var col := App.INK
func _init(k: String, s := 40.) -> void: kind = k; custom_minimum_size = Vector2(s, s); mouse_filter = MOUSE_FILTER_IGNORE
func set_kind(k: String) -> void:
	if k != kind: kind = k; queue_redraw()
func _draw() -> void: paint(self, kind, size / 2., minf(size.x, size.y), 1., col)
## Dessine le pictogramme `k` centré en `p` sur n'importe quel élément.
static func paint(ci: CanvasItem, k: String, p: Vector2, s: float, a := 1., ink := App.INK) -> void:
	if k == "": return
	var u := s / 40.; var tone := Color(TONE.get(k, "e9dcc0"))
	for pass_ in 2: ci.draw_set_transform(p - Vector2(20, 20) * u + (Vector2.ONE * 1.6 * u if pass_ == 0 else Vector2.ZERO), 0, Vector2.ONE * u); _shape(ci, k, Color(0, 0, 0, .55 * a) if pass_ == 0 else Color(ink, a), Color(0, 0, 0, .55 * a) if pass_ == 0 else Color(tone, a))
	ci.draw_set_transform(Vector2.ZERO)
static func _shape(ci: CanvasItem, k: String, c: Color, t: Color) -> void:
	var v := func(q: Array) -> PackedVector2Array: return PackedVector2Array(q.map(func(e): return Vector2(e[0], e[1])))
	var l := func(q: Array, w := 3., h := c) -> void: ci.draw_polyline(v.call(q), h, w, true)
	var f := func(q: Array, h := c) -> void: ci.draw_colored_polygon(v.call(q), h)
	var o := func(x: float, y: float, r: float, h := c) -> void: ci.draw_circle(Vector2(x, y), r, h, true, -1., true)
	var b := func(x: float, y: float, w: float, h: float, e := c) -> void: ci.draw_rect(Rect2(x, y, w, h), e)
	var man := func(x: float, y: float, z: float, h := c) -> void: ci.draw_circle(Vector2(x, y), 3.2 * z, h, true, -1., true); ci.draw_colored_polygon(PackedVector2Array([Vector2(x - 4.6 * z, y + 12 * z), Vector2(x - 3.6 * z, y + 4.4 * z), Vector2(x + 3.6 * z, y + 4.4 * z), Vector2(x + 4.6 * z, y + 12 * z)]), h)
	var reticle := func(x: float, y: float, r: float) -> void: ci.draw_arc(Vector2(x, y), r, 0, TAU, 40, t, 3., true); for i in 4: var d := Vector2.from_angle(i * PI / 2); ci.draw_line(Vector2(x, y) + d * (r - 4.), Vector2(x, y) + d * (r + 5.), t, 3., true)
	match k:
		"amove": l.call([[6, 9], [27, 30]], 3.4); l.call([[34, 9], [13, 30]], 3.4); l.call([[22, 32], [30, 25]], 3.2, t); l.call([[18, 32], [10, 25]], 3.2, t); l.call([[29, 31], [34, 36]], 4., t); l.call([[11, 31], [6, 36]], 4., t)
		"attack": man.call(20, 13, 1.25); reticle.call(20, 20, 13.)
		"move": f.call([[20, 4], [34, 20], [25, 20], [25, 35], [15, 35], [15, 20], [6, 20]], t); l.call([[20, 9], [20, 31]], 2.)
		"stop": f.call([[13, 4], [27, 4], [36, 13], [36, 27], [27, 36], [13, 36], [4, 27], [4, 13]], t); for i in 4: b.call(12.2 + i * 4.1, 10. + absf(i - 1.4) * 1.6, 3.1, 14); f.call([[12, 19], [28.4, 19], [28, 27], [24, 31], [16, 31], [8.5, 22], [10.5, 20.5]])
		"hold": f.call([[20, 3], [34, 8], [32, 24], [20, 37], [8, 24], [6, 8]], t); l.call([[12, 17], [20, 11], [28, 17]], 3.4); l.call([[12, 25], [20, 19], [28, 25]], 3.4)
		"patrol": l.call([[4, 13], [27, 13]], 4., t); f.call([[37, 13], [26, 5], [26, 21]], t); l.call([[36, 28], [13, 28]], 4.); f.call([[3, 28], [14, 20], [14, 36]])
		"ground":
			for r in [[2, 31, 11], [15, 31, 11], [28, 31, 10], [2, 23, 5], [9, 23, 11], [22, 23, 11], [2, 15, 10], [30, 15, 8]]: b.call(r[0], r[1], r[2], 6.4)
			reticle.call(21, 16, 10.)
		"garrison": f.call([[4, 17], [20, 4], [36, 17], [36, 20], [4, 20]], t); b.call(7, 20, 26, 16); b.call(13, 22, 14, 11, Color(0, 0, 0, c.a * .8)); man.call(20, 25, .75, t)
		"unload": b.call(3, 4, 17, 32, t); b.call(6.5, 7.5, 10, 28.5, Color(0, 0, 0, c.a * .8)); man.call(16, 15, 1.35); l.call([[23, 20], [31, 20]], 4., t); f.call([[38, 20], [29, 12.5], [29, 27.5]], t)
		"mine":
			for i in 5: var d := Vector2.from_angle(PI + i * PI / 4); ci.draw_line(Vector2(20, 24) + d * 9, Vector2(20, 24) + d * 18, c, 3.6, true); ci.draw_circle(Vector2(20, 24) + d * 18, 2.6, c, true, -1., true)
			o.call(20, 24, 12, t); b.call(18, 16.5, 4, 9, Color(0, 0, 0, c.a * .8)); o.call(20, 30, 2.3, Color(0, 0, 0, c.a * .8))
		"charge":
			for i in 3: b.call(7. + i * 8.6, 15, 7.6, 21, t)
			b.call(6, 22, 27, 4.4); l.call([[20, 15], [21, 9], [27, 7], [31, 10]], 2.4); o.call(32.5, 10.5, 3.2, Color(1, .95, .6, c.a))
		"detonate": b.call(8, 21, 24, 15, t); b.call(18, 9, 4, 12); b.call(10, 5, 20, 5); l.call([[12, 28], [28, 28]], 2.4, Color(0, 0, 0, c.a * .6))
		"bridge": l.call([[3, 17], [37, 17]], 4.6, t); ci.draw_arc(Vector2(20, 33), 11, PI, TAU, 24, c, 3.4, true); l.call([[5, 17], [5, 33]], 3.4); l.call([[35, 17], [35, 33]], 3.4); for i in 4: l.call([[9 + i * 7.3, 10], [9 + i * 7.3, 16]], 2., t)
		"form_box": for i in 9: o.call(8 + i % 3 * 12, 14 + i / 3 * 10.5, 4., t if i < 3 else c); f.call([[20, 1], [26, 7], [14, 7]], t)
		"form_line": for i in 4: o.call(5.5 + i * 9.7, 26, 4.2, t); l.call([[20, 17], [20, 10]], 3.4); f.call([[20, 2], [27, 11], [13, 11]])
		"form_column": for i in 3: o.call(20, 16 + i * 10., 4.2, t if i == 0 else c); f.call([[20, 1], [27, 9], [13, 9]], t)
		"form_wedge": o.call(20, 14, 4.2, t); o.call(12, 23, 4., c); o.call(28, 23, 4., c); o.call(6, 32, 3.8, c); o.call(34, 32, 3.8, c); f.call([[20, 1], [26, 8], [14, 8]], t)
		"magic": f.call([[20, 3], [24, 15], [37, 20], [24, 25], [20, 37], [16, 25], [3, 20], [16, 15]], t); o.call(20, 20, 4.5, c)
		"air": f.call([[20, 2], [23, 12], [38, 17], [38, 21], [23, 20], [22, 27], [27, 30], [27, 32], [13, 32], [13, 30], [18, 27], [17, 20], [2, 21], [2, 17], [17, 12]]); for i in 3: f.call([[12 + i * 7, 33], [15 + i * 7, 33], [14.6 + i * 7, 39], [12.4 + i * 7, 39]], t)
		"retreat": l.call([[5, 4], [5, 37]], 3.4); f.call([[6, 5], [19, 9.5], [6, 14]]); f.call([[9, 25], [21, 15], [21, 21], [37, 21], [37, 29], [21, 29], [21, 35]], t)
		"smoke":
			for q in [[10, 20, 7.5], [20, 12, 10], [31, 19, 7]]: o.call(q[0], q[1], q[2], t)
			b.call(10, 18, 21, 9.5, t); l.call([[4, 32], [27, 32]], 3.); l.call([[14, 37.5], [36, 37.5]], 3.)
		"dig": l.call([[2, 20], [9, 20], [12, 35], [28, 35], [31, 20], [38, 20]], 3.8, t); l.call([[31, 3], [21, 18]], 3.4); l.call([[27, 1.5], [35, 5.5]], 3.); f.call([[17, 14.5], [25, 20], [19, 31], [13, 27]])
		"mute": for i in 3: b.call(10.5 + i * 7, 18, 5, 14); f.call([[10.5 + i * 7, 17], [10.5 + i * 7, 13], [13 + i * 7, 8], [15.5 + i * 7, 13], [15.5 + i * 7, 17]], Color("e0a94a", c.a)); ci.draw_arc(Vector2(20, 20), 16.5, 0, TAU, 40, t, 3.4, true); l.call([[8.5, 31.5], [31.5, 8.5]], 3.8, t)
		"build": l.call([[9, 34], [23, 16]], 5.); f.call([[12, 9], [21, 3], [35, 15], [30, 22], [24, 17], [20, 18]], t)
		"ready": l.call([[7, 21], [16, 31], [34, 9]], 6., t)
		"turn": ci.draw_arc(Vector2(20, 20), 12, -2.4, 2.2, 30, c, 3.6, true); f.call([[5, 7], [17, 8], [9, 18]])
		"turn_r": ci.draw_arc(Vector2(20, 20), 12, PI - 2.2, PI + 2.4, 30, c, 3.6, true); f.call([[35, 7], [23, 8], [31, 18]])
		"north": f.call([[20, 3], [28, 22], [20, 18], [12, 22]], Color("ff7a5a", c.a)); l.call([[14, 37], [14, 26], [26, 37], [26, 26]], 2.8)
		"ally": man.call(12, 12, 1.15); man.call(28, 12, 1.15, t); l.call([[12, 31], [28, 31]], 3.)
		"cancel": l.call([[10, 10], [30, 30]], 5., t); l.call([[30, 10], [10, 30]], 5., t)
		"ed_terrain": f.call([[3, 33], [15, 11], [24, 24], [30, 16], [37, 33]], t); l.call([[3, 33], [37, 33]], 2.6)
		"ed_roads": f.call([[13, 6], [27, 6], [36, 35], [4, 35]], c); l.call([[20, 9], [20, 15]], 2.6, t); l.call([[20, 19], [20, 26]], 2.8, t); l.call([[20, 30], [20, 34]], 3., t)
		"ed_nature": b.call(17.5, 25, 5, 11); o.call(20, 15, 9.5, t); o.call(13, 21, 6.5, t); o.call(27, 21, 6.5, t)
		"ed_build": f.call([[4, 18], [20, 5], [36, 18]], t); b.call(8, 18, 24, 17); b.call(16, 24, 8, 11, Color(0, 0, 0, c.a * .7)); b.call(11, 20, 4, 4, Color(0, 0, 0, c.a * .7)); b.call(25, 20, 4, 4, Color(0, 0, 0, c.a * .7))
		"ed_town": b.call(4, 17, 10, 19); b.call(15, 8, 11, 28, t); b.call(27, 14, 9, 22); for y in [12, 18, 24]: b.call(18, y, 5, 3.2, Color(0, 0, 0, c.a * .65))
		"ed_works": l.call([[4, 17], [36, 17]], 4.4, t); ci.draw_arc(Vector2(20, 33), 10, PI, TAU, 20, c, 3.2, true); l.call([[6, 17], [6, 33]], 3.2); l.call([[34, 17], [34, 33]], 3.2)
		"ed_port": o.call(20, 9, 3.8, t); l.call([[20, 12], [20, 33]], 3.4, t); l.call([[12, 17], [28, 17]], 3., c); ci.draw_arc(Vector2(20, 22), 11, 0.25, PI - 0.25, 20, t, 3.4, true)
		"ed_rules": l.call([[11, 6], [11, 35]], 3.4); f.call([[12, 7], [32, 13], [12, 19]], t); ci.draw_arc(Vector2(20, 33), 11, 0, TAU, 24, t, 2.4, true)
		"ed_eraser": f.call([[16, 8], [32, 19], [22, 33], [6, 22]], t); f.call([[10, 17], [26, 28], [22, 33], [6, 22]], c); l.call([[4, 34], [36, 34]], 2.6)
		"b0":
			f.call([[4, 18], [20, 7], [36, 18]], Color("8a93a8", c.a)); b.call(7, 19, 26, 15); for i in 3: b.call(10 + i * 8, 23, 4, 5, Color(0, 0, 0, c.a * .7))
			l.call([[20, 8], [20, 1]], 2.); f.call([[20, 1], [29, 3.5], [20, 6]], Color("ff8a5c", c.a))
		"b1": f.call([[3, 21], [9, 12], [31, 12], [37, 21]], Color("c4573c", c.a)); b.call(6, 21, 28, 12); for i in 4: b.call(9 + i * 6.3, 24, 3.4, 5, Color(0, 0, 0, c.a * .7))
		"b2": f.call([[3, 19], [20, 8], [37, 19]], Color("a87545", c.a)); b.call(6, 19, 28, 14); b.call(14, 22, 12, 11, Color(0, 0, 0, c.a * .7)); l.call([[14, 22], [26, 33]], 2.); l.call([[26, 22], [14, 33]], 2.)
		"b3":
			b.call(5, 20, 30, 14); for i in 3: f.call([[5 + i * 7.5, 20], [5 + i * 7.5, 11], [12.5 + i * 7.5, 20]], Color("8a93a8", c.a))
			b.call(29, 4, 5, 16, Color("c4573c", c.a)); for i in 4: b.call(8 + i * 6.6, 24, 4, 5, Color(0, 0, 0, c.a * .7))
		"b4": f.call([[4, 33], [8, 15], [32, 15], [36, 33]]); b.call(10, 20, 20, 4.5, Color(0, 0, 0, c.a * .85)); l.call([[20, 22], [37, 20]], 2.6, Color("8a93a8", c.a))
		"b5":
			b.call(3, 25, 34, 8, Color("5eb8d8", c.a)); f.call([[7, 24], [12, 31], [28, 31], [33, 24]]); l.call([[20, 6], [20, 22]], 3.2, t); l.call([[13, 12], [27, 12]], 2.6, t); ci.draw_arc(Vector2(20, 17), 7, 0.25, PI - 0.25, 16, t, 2.8, true)
		"b6":
			ci.draw_arc(Vector2(20, 26), 15, PI, TAU, 24, Color("8a93a8", c.a), 4.5, true); b.call(5, 25, 30, 9); f.call([[20, 6], [22, 13], [35, 17], [35, 20], [22, 19], [21, 24], [19, 24], [18, 19], [5, 20], [5, 17], [18, 13]], t)
		"d0": l.call([[4, 27], [12, 15], [20, 27], [28, 15], [36, 27]], 2.4, t); l.call([[4, 15], [12, 27], [20, 15], [28, 27], [36, 15]], 2.4, t); l.call([[4, 8], [4, 34]], 3.4); l.call([[36, 8], [36, 34]], 3.4)
		"d1": for r in [[3, 25, c], [14.5, 25, t], [26, 25, c], [8.5, 17, t], [20.5, 17, c], [14.5, 9, t]]: ci.draw_style_box(_bag(r[2]), Rect2(r[0], r[1], 11, 7.4))
		"supply": b.call(6, 12, 28, 22, Color("b98a52", c.a)); ci.draw_rect(Rect2(6, 12, 28, 22), c, false, 2.6); l.call([[6, 12], [34, 34]], 2.4); l.call([[34, 12], [6, 34]], 2.4)
		"fuel": ci.draw_style_box(_bag(t), Rect2(9, 5, 22, 31)); for y in [13, 21, 29]: b.call(9, y, 22, 2, Color(0, 0, 0, c.a * .55))
		"pop": man.call(20, 9, 1.5); man.call(8, 15, 1.05, Color(c, c.a * .7)); man.call(32, 15, 1.05, Color(c, c.a * .7))
		"zone": l.call([[10, 3], [10, 37]], 3.4); f.call([[12, 4], [35, 10], [12, 21]], t)
		"time": o.call(20, 20, 15, Color(c, c.a * .25)); ci.draw_arc(Vector2(20, 20), 15, 0, TAU, 40, c, 3., true); l.call([[20, 11], [20, 21], [28, 25]], 3.)
static func _bag(c: Color) -> StyleBoxFlat: var s := StyleBoxFlat.new(); s.bg_color = c; s.set_corner_radius_all(4); return s
