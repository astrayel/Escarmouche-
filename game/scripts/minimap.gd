class_name Minimap
extends Control
## Carte réduite : relief, brouillard, unités, zones, cadre de la caméra, alertes.
signal go(p: Vector3); signal act(p: Vector3)
var w: World3; var bg: Texture2D; var fog := ShaderMaterial.new(); var blips := PackedFloat32Array(); var zones := []; var flags := []; var active_zone := 255; var pings := []; var cols := []; var drag := false; var turn := []
func _init(world: World3) -> void:
	w = world; custom_minimum_size = Vector2(280, 280); clip_contents = true
	for i in 8: cols.append(w.core.color_of(i))
	var im: Image = w.core.preview(PackedByteArray()); if im: bg = ImageTexture.create_from_image(im)
	var f := ColorRect.new(); var s := Shader.new(); s.code = "shader_type canvas_item; global uniform sampler2D g_fog; void fragment(){ COLOR = vec4(0.05, 0.04, 0.03, 0.72 * (1.0 - texture(g_fog, UV).r)); }"; fog.shader = s; f.material = fog; f.set_anchors_preset(PRESET_FULL_RECT); f.mouse_filter = MOUSE_FILTER_IGNORE; f.show_behind_parent = true; add_child(f)
	var t := TextureRect.new(); t.texture = bg; t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; t.set_anchors_preset(PRESET_FULL_RECT); t.show_behind_parent = true; t.mouse_filter = MOUSE_FILTER_IGNORE; add_child(t); move_child(t, 0); turn = [t, f]
func ping(p: Vector3, c := Color("ff5a3c")) -> void: pings.append([p, 0., c])
func _k() -> Vector2: return size / Vector2(w.size)
## Carte orientée comme la caméra, réduite pour tenir dans le cadre.
func _spin() -> Transform2D: var a := w._yaw; var s := 1. / (absf(cos(a)) + absf(sin(a))); return Transform2D(a, Vector2(s, s), 0., size / 2.) * Transform2D(0., -size / 2.)
func _process(dt: float) -> void:
	for p in pings: p[1] += dt
	pings = pings.filter(func(p): return p[1] < 3.); queue_redraw()
func _draw() -> void:
	var k := _k(); var m := _spin(); draw_set_transform_matrix(m)
	for t: Control in turn: t.pivot_offset = size / 2.; t.rotation = m.get_rotation(); t.scale = m.get_scale()
	var pulse := .5 + .5 * sin(Time.get_ticks_msec() / 220.)
	for zi in zones.size():
		var z: Array = zones[zi]
		var p := Vector2(z[1], z[2]) * k; var c: Color = Color("cfc4ac") if z[4] == 255 else cols[int(z[6])]; draw_circle(p, 6., Color(c, .85)); draw_arc(p, 6., 0, TAU, 20, Color.BLACK, 1.5, true)
		if z[0] > 0: draw_circle(p, 2.4, Color.BLACK if z[0] == 2 else Color("6b4a22"))
		if zi == active_zone: draw_arc(p, 9. + pulse * 3.5, 0, TAU, 24, Color("ffd76a"), 2., true)
	for fl in flags:
		var c: Color = cols[int(fl[0]) % cols.size()].lightened(.3)
		var hp := Vector2(fl[3], fl[4]) * k; draw_arc(hp, 5.5, 0, TAU, 16, Color(c, .6), 1.5, true)
		var fp := Vector2(fl[1], fl[2]) * k; var r := 5.5
		draw_colored_polygon(PackedVector2Array([fp + Vector2(0, -r), fp + Vector2(r, 0), fp + Vector2(0, r), fp + Vector2(-r, 0)]), c)
		draw_polyline(PackedVector2Array([fp + Vector2(0, -r), fp + Vector2(r, 0), fp + Vector2(0, r), fp + Vector2(-r, 0), fp + Vector2(0, -r)]), Color.BLACK, 1.5, true)
		if fl[5]: draw_arc(fp, 8. + pulse * 3., 0, TAU, 20, Color("ffd76a"), 1.8, true)
	var u := 1. / m.get_scale().x  # points de taille constante à l'écran ; les unités du joueur, cernées de noir puis éclaircies, passent au-dessus
	for pass_ in 3:
		for i in range(0, blips.size(), 4):
			var own := blips[i + 3] < 0.; if own == (pass_ == 0): continue
			var s := (absf(blips[i + 3]) * 1.9 + (2.4 if own else 1.2) + (2. if pass_ == 1 else 0.)) * u; var c: Color = cols[int(blips[i + 2])]
			draw_rect(Rect2(Vector2(blips[i], blips[i + 1]) * k - Vector2(s, s) / 2, Vector2(s, s)), Color(.04, .04, .05) if pass_ == 1 else (c.lightened(.45) if own else c))
	var v := get_viewport().get_visible_rect().size; var q := PackedVector2Array()
	for c in [Vector2.ZERO, Vector2(v.x, 0), v, Vector2(0, v.y), Vector2.ZERO]: var o := w.cam.project_ray_origin(c); var d := w.cam.project_ray_normal(c); var g := o + d * (o.y / maxf(-d.y, .05)); q.append(Vector2(g.x, g.z) * k)
	draw_polyline(q, Color(1, 1, 1, .85), 1.5, true)
	for p in pings: draw_arc(Vector2(p[0].x, p[0].z) * k, 4 + fmod(p[1], 1.) * 16, 0, TAU, 24, Color(p[2], 1. - fmod(p[1], 1.)), 2., true)
	draw_set_transform_matrix(Transform2D()); draw_rect(Rect2(Vector2.ZERO, size), Color("6d573a"), false, 2.)
func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouse:
		var l: Vector2 = _spin().affine_inverse() * e.position / _k(); var p := Vector3(l.x, 0, l.y)
		if e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_RIGHT: act.emit(p)
		if e is InputEventMouseButton and e.button_index == MOUSE_BUTTON_LEFT: drag = e.pressed
		if drag: go.emit(p)
		accept_event()
