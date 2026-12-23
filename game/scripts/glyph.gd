class_name Glyph
extends Control
## Pictogrammes vectoriels des ordres et ressources.
var kind := ""; var col := App.INK
func _init(k: String, s := 40.) -> void: kind = k; custom_minimum_size = Vector2(s, s); mouse_filter = MOUSE_FILTER_IGNORE
func set_kind(k: String) -> void:
	if k != kind: kind = k; queue_redraw()
func _draw() -> void:
	var u := minf(size.x, size.y) / 40.; draw_set_transform(size / 2. - Vector2(20, 20) * u, 0, Vector2.ONE * u)
	var l := func(p: Array, w := 3.) -> void: draw_polyline(PackedVector2Array(p.map(func(v): return Vector2(v[0], v[1]))), col, w, true)
	var f := func(p: Array) -> void: draw_colored_polygon(PackedVector2Array(p.map(func(v): return Vector2(v[0], v[1]))), col)
	match kind:
		"amove": l.call([[8, 32], [30, 10]]); f.call([[33, 7], [31, 18], [22, 9]]); l.call([[10, 10], [18, 18]]); l.call([[24, 24], [32, 32]])
		"stop": draw_rect(Rect2(11, 11, 18, 18), col)
		"hold": f.call([[20, 6], [32, 11], [30, 25], [20, 34], [10, 25], [8, 11]])
		"patrol": draw_arc(Vector2(20, 20), 11, .5, 5.2, 24, col, 3., true); f.call([[27, 4], [30, 16], [19, 12]])
		"ground": draw_arc(Vector2(20, 20), 10, 0, TAU, 32, col, 2.5, true); for a in 4: var d := Vector2.from_angle(a * PI / 2); draw_line(Vector2(20, 20) + d * 6, Vector2(20, 20) + d * 15, col, 2.5, true)
		"unload": draw_rect(Rect2(7, 9, 15, 22), col, false, 2.5); l.call([[16, 20], [33, 20]]); f.call([[36, 20], [28, 14], [28, 26]])
		"mine": draw_circle(Vector2(20, 24), 9, col); l.call([[20, 15], [20, 8]]); l.call([[13, 17], [9, 11]]); l.call([[27, 17], [31, 11]])
		"bridge": l.call([[5, 16], [35, 16]], 4.); draw_arc(Vector2(20, 31), 10, PI, TAU, 20, col, 3., true); l.call([[7, 16], [7, 31]]); l.call([[33, 16], [33, 31]])
		"line": for i in 5: draw_circle(Vector2(6 + i * 7, 20), 2.8, col)
		"column": for i in 5: for j in 2: draw_circle(Vector2(16 + j * 8, 6 + i * 7), 2.8, col)
		"box": for i in 3: for j in 4: draw_circle(Vector2(9.5 + j * 7, 12 + i * 8), 2.8, col)
		"air": f.call([[20, 5], [23, 14], [36, 20], [36, 23], [23, 21], [22, 30], [27, 34], [13, 34], [18, 30], [17, 21], [4, 23], [4, 20], [17, 14]])
		"build": l.call([[10, 32], [24, 14]], 4.); f.call([[16, 8], [24, 6], [33, 15], [29, 19]])
		"cancel": l.call([[11, 11], [29, 29]], 4.); l.call([[29, 11], [11, 29]], 4.)
		"b0": f.call([[6, 18], [20, 8], [34, 18]]); draw_rect(Rect2(8, 19, 24, 14), col); l.call([[20, 8], [20, 2], [28, 4]], 2.)
		"b1": f.call([[4, 20], [10, 13], [30, 13], [36, 20]]); draw_rect(Rect2(7, 21, 26, 10), col)
		"b2": f.call([[4, 18], [20, 9], [36, 18]]); draw_rect(Rect2(7, 19, 9, 13), col); draw_rect(Rect2(24, 19, 9, 13), col)
		"b3": draw_rect(Rect2(6, 19, 28, 13), col); f.call([[6, 18], [6, 11], [15, 18]]); f.call([[15, 18], [15, 11], [24, 18]]); draw_rect(Rect2(27, 6, 5, 12), col)
		"d0": l.call([[4, 24], [12, 15], [20, 24], [28, 15], [36, 24]], 2.); l.call([[4, 15], [12, 24], [20, 15], [28, 24], [36, 15]], 2.); l.call([[4, 10], [4, 31]]); l.call([[36, 10], [36, 31]])
		"d1": for r in [[4, 24], [15, 24], [26, 24], [9, 17], [20, 17], [15, 10]]: draw_rect(Rect2(r[0], r[1], 10, 6), col)
		"supply": draw_rect(Rect2(8, 13, 24, 19), col, false, 3.); l.call([[8, 13], [32, 32]], 2.5); l.call([[32, 13], [8, 32]], 2.5)
		"fuel": draw_rect(Rect2(11, 9, 18, 24), col); draw_line(Vector2(11, 17), Vector2(29, 17), App.DARK, 2.); draw_line(Vector2(11, 25), Vector2(29, 25), App.DARK, 2.)
		"pop": draw_circle(Vector2(20, 13), 6, col); f.call([[8, 33], [10, 23], [30, 23], [32, 33]])
		"zone": l.call([[11, 5], [11, 35]]); f.call([[12, 6], [33, 12], [12, 20]])
		"time": draw_arc(Vector2(20, 20), 13, 0, TAU, 32, col, 3., true); l.call([[20, 12], [20, 21], [27, 24]], 2.5)
