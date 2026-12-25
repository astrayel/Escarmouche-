class_name Glyph
extends Control
## Pictogrammes vectoriels des ordres et ressources : ombre portée, deux tons par famille d'action.
const TONE := {"amove": "ff8a5c", "ground": "ff8a5c", "air": "ff8a5c", "detonate": "ff8a5c", "attack": "ff8a5c", "stop": "f0635a", "cancel": "f0635a", "hold": "7fb8ea", "garrison": "7fb8ea", "unload": "7fb8ea", "patrol": "93d37a", "move": "93d37a", "ready": "93d37a", "mine": "f1c04f", "charge": "f1c04f", "bridge": "f1c04f", "build": "f1c04f", "dig": "f1c04f", "smoke": "cfd6dc", "retreat": "7fb8ea", "mute": "f0635a", "d0": "f1c04f", "d1": "f1c04f", "fuel": "e59a45", "zone": "ffd76a"}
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
	match k:
		"amove": l.call([[6, 9], [27, 30]], 3.4); l.call([[34, 9], [13, 30]], 3.4); l.call([[22, 32], [30, 25]], 3.2, t); l.call([[18, 32], [10, 25]], 3.2, t); l.call([[29, 31], [34, 36]], 4., t); l.call([[11, 31], [6, 36]], 4., t)
		"attack": f.call([[20, 3], [25, 14], [37, 12], [29, 21], [34, 33], [21, 28], [10, 36], [12, 24], [3, 16], [15, 14]], t); o.call(20, 20, 5)
		"move": f.call([[20, 4], [34, 20], [25, 20], [25, 35], [15, 35], [15, 20], [6, 20]], t); l.call([[20, 9], [20, 31]], 2.)
		"stop": f.call([[13, 4], [27, 4], [36, 13], [36, 27], [27, 36], [13, 36], [4, 27], [4, 13]], t); for i in 4: b.call(12.2 + i * 4.1, 10. + absf(i - 1.4) * 1.6, 3.1, 14); f.call([[12, 19], [28.4, 19], [28, 27], [24, 31], [16, 31], [8.5, 22], [10.5, 20.5]])
		"hold": f.call([[20, 3], [34, 8], [32, 24], [20, 37], [8, 24], [6, 8]], t); l.call([[12, 17], [20, 11], [28, 17]], 3.4); l.call([[12, 25], [20, 19], [28, 25]], 3.4)
		"patrol": ci.draw_arc(Vector2(20, 20), 13, .35, 2.6, 24, t, 3.6, true); ci.draw_arc(Vector2(20, 20), 13, 3.5, 5.75, 24, t, 3.6, true); f.call([[30, 5], [35, 18], [23, 15]], t); f.call([[10, 35], [5, 22], [17, 25]], t); man.call(20, 14, 1.)
		"ground":
			ci.draw_arc(Vector2(20, 20), 12, 0, TAU, 40, t, 3., true); for i in 4: var d := Vector2.from_angle(i * PI / 2); ci.draw_line(Vector2(20, 20) + d * 8, Vector2(20, 20) + d * 18, c, 3., true)
			o.call(20, 20, 3.4, t)
		"garrison": f.call([[4, 17], [20, 4], [36, 17], [36, 20], [4, 20]], t); b.call(7, 20, 26, 16); b.call(13, 22, 14, 11, Color(0, 0, 0, c.a * .8)); man.call(20, 25, .75, t)
		"unload": b.call(5, 6, 17, 28, t); b.call(8.5, 9.5, 10, 24.5, Color(0, 0, 0, c.a * .8)); l.call([[16, 21], [29, 21]], 4.); f.call([[37, 21], [27, 13], [27, 29]])
		"mine": f.call([[5, 27], [10, 20], [30, 20], [35, 27], [30, 33], [10, 33]], t); b.call(15, 16, 10, 5); for i in 3: l.call([[14 + i * 6, 16], [11 + i * 9, 7]], 2.2)
		"charge":
			for i in 3: b.call(7. + i * 8.6, 15, 7.6, 21, t)
			b.call(6, 22, 27, 4.4); l.call([[20, 15], [21, 9], [27, 7], [31, 10]], 2.4); o.call(32.5, 10.5, 3.2, Color(1, .95, .6, c.a))
		"detonate": b.call(8, 21, 24, 15, t); b.call(18, 9, 4, 12); b.call(10, 5, 20, 5); l.call([[12, 28], [28, 28]], 2.4, Color(0, 0, 0, c.a * .6))
		"bridge": l.call([[3, 17], [37, 17]], 4.6, t); ci.draw_arc(Vector2(20, 33), 11, PI, TAU, 24, c, 3.4, true); l.call([[5, 17], [5, 33]], 3.4); l.call([[35, 17], [35, 33]], 3.4); for i in 4: l.call([[9 + i * 7.3, 10], [9 + i * 7.3, 16]], 2., t)
		"form_box": for i in 3: for j in 3: man.call(9 + j * 11, 5 + i * 11, .72, t if i == 0 else c)
		"form_line": for i in 5: man.call(5 + i * 7.5, 15, .85, t if i == 2 else c)
		"form_column": for i in 3: for j in 2: man.call(14 + j * 12, 5 + i * 11, .72, t if i == 0 else c)
		"air": f.call([[20, 2], [23, 12], [38, 17], [38, 21], [23, 20], [22, 27], [27, 30], [27, 32], [13, 32], [13, 30], [18, 27], [17, 20], [2, 21], [2, 17], [17, 12]]); for i in 3: f.call([[12 + i * 7, 33], [15 + i * 7, 33], [14.6 + i * 7, 39], [12.4 + i * 7, 39]], t)
		"retreat": f.call([[4, 18], [18, 6], [18, 13], [34, 13], [34, 23], [18, 23], [18, 30]], t); l.call([[34, 28], [34, 36], [10, 36]], 3.)
		"smoke": for q in [[13, 25, 8, t], [27, 25, 8, t], [20, 17, 9, t], [12, 14, 5, c], [29, 13, 4, c]]: o.call(q[0], q[1], q[2], Color(q[3], q[3].a * .8))
		"dig": l.call([[3, 17], [11, 17], [14, 31], [26, 31], [29, 17], [37, 17]], 3.6, t); man.call(20, 12, 1.)
		"mute": o.call(20, 20, 13, Color(c, c.a * .25)); l.call([[8, 22], [24, 22], [32, 19], [32, 16], [8, 16]], 3.); l.call([[13, 23], [11, 30]], 3.4); l.call([[7, 33], [33, 7]], 4., t)
		"build": l.call([[9, 34], [23, 16]], 5.); f.call([[12, 9], [21, 3], [35, 15], [30, 22], [24, 17], [20, 18]], t)
		"ready": l.call([[7, 21], [16, 31], [34, 9]], 6., t)
		"turn": ci.draw_arc(Vector2(20, 20), 12, -2.4, 2.2, 30, c, 3.6, true); f.call([[5, 7], [17, 8], [9, 18]])
		"turn_r": ci.draw_arc(Vector2(20, 20), 12, PI - 2.2, PI + 2.4, 30, c, 3.6, true); f.call([[35, 7], [23, 8], [31, 18]])
		"north": f.call([[20, 3], [28, 22], [20, 18], [12, 22]], Color("ff7a5a", c.a)); l.call([[14, 37], [14, 26], [26, 37], [26, 26]], 2.8)
		"ally": man.call(12, 12, 1.15); man.call(28, 12, 1.15, t); l.call([[12, 31], [28, 31]], 3.)
		"cancel": l.call([[10, 10], [30, 30]], 5., t); l.call([[30, 10], [10, 30]], 5., t)
		"b0":
			f.call([[4, 18], [20, 7], [36, 18]], Color("8a93a8", c.a)); b.call(7, 19, 26, 15); for i in 3: b.call(10 + i * 8, 23, 4, 5, Color(0, 0, 0, c.a * .7))
			l.call([[20, 8], [20, 1]], 2.); f.call([[20, 1], [29, 3.5], [20, 6]], Color("ff8a5c", c.a))
		"b1": f.call([[3, 21], [9, 12], [31, 12], [37, 21]], Color("c4573c", c.a)); b.call(6, 21, 28, 12); for i in 4: b.call(9 + i * 6.3, 24, 3.4, 5, Color(0, 0, 0, c.a * .7))
		"b2": f.call([[3, 19], [20, 8], [37, 19]], Color("a87545", c.a)); b.call(6, 19, 28, 14); b.call(14, 22, 12, 11, Color(0, 0, 0, c.a * .7)); l.call([[14, 22], [26, 33]], 2.); l.call([[26, 22], [14, 33]], 2.)
		"b3":
			b.call(5, 20, 30, 14); for i in 3: f.call([[5 + i * 7.5, 20], [5 + i * 7.5, 11], [12.5 + i * 7.5, 20]], Color("8a93a8", c.a))
			b.call(29, 4, 5, 16, Color("c4573c", c.a)); for i in 4: b.call(8 + i * 6.6, 24, 4, 5, Color(0, 0, 0, c.a * .7))
		"b4": f.call([[4, 33], [8, 15], [32, 15], [36, 33]]); b.call(10, 20, 20, 4.5, Color(0, 0, 0, c.a * .85)); l.call([[20, 22], [37, 20]], 2.6, Color("8a93a8", c.a))
		"d0": l.call([[4, 27], [12, 15], [20, 27], [28, 15], [36, 27]], 2.4, t); l.call([[4, 15], [12, 27], [20, 15], [28, 27], [36, 15]], 2.4, t); l.call([[4, 8], [4, 34]], 3.4); l.call([[36, 8], [36, 34]], 3.4)
		"d1": for r in [[3, 25, c], [14.5, 25, t], [26, 25, c], [8.5, 17, t], [20.5, 17, c], [14.5, 9, t]]: ci.draw_style_box(_bag(r[2]), Rect2(r[0], r[1], 11, 7.4))
		"supply": b.call(6, 12, 28, 22, Color("b98a52", c.a)); ci.draw_rect(Rect2(6, 12, 28, 22), c, false, 2.6); l.call([[6, 12], [34, 34]], 2.4); l.call([[34, 12], [6, 34]], 2.4)
		"fuel": ci.draw_style_box(_bag(t), Rect2(9, 5, 22, 31)); for y in [13, 21, 29]: b.call(9, y, 22, 2, Color(0, 0, 0, c.a * .55))
		"pop": man.call(20, 9, 1.5); man.call(8, 15, 1.05, Color(c, c.a * .7)); man.call(32, 15, 1.05, Color(c, c.a * .7))
		"zone": l.call([[10, 3], [10, 37]], 3.4); f.call([[12, 4], [35, 10], [12, 21]], t)
		"time": o.call(20, 20, 15, Color(c, c.a * .25)); ci.draw_arc(Vector2(20, 20), 15, 0, TAU, 40, c, 3., true); l.call([[20, 11], [20, 21], [28, 25]], 3.)
static func _bag(c: Color) -> StyleBoxFlat: var s := StyleBoxFlat.new(); s.bg_color = c; s.set_corner_radius_all(4); return s
