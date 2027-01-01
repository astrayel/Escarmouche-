class_name EdPreview
extends Control
## Aperçu temps réel (3D pour les objets posables, 2D pour sols, routes, relief, règles et façades).

const SOIL_FILES := {
	0: "grass", 1: "dry", 2: "mud", 3: "road", 6: "rock",
	7: "field", 8: "cobble", 9: "sand", 10: "marsh", 11: "path"
}
const SOIL_COLORS := {
	0: Color("4f7432"), 1: Color("8d8347"), 2: Color("5b4734"), 3: Color("7d6b52"),
	4: Color("4d8696"), 5: Color("1f4f6e"), 6: Color("6f6c66"), 7: Color("998648"),
	8: Color("7a736b"), 9: Color("c9b47f"), 10: Color("475d42"), 11: Color("937d5c")
}

var core: Object
var mode := "2d"  # "3d" | "soil" | "road" | "relief" | "rules" | "glyph"
var tool := ["RELIEF", 0, "RAISE"]
var opt := {}
var skin_color := Color.WHITE
var has_skin := false
var last_key := []

# 3D SubViewport
var vpc: SubViewportContainer
var vp: SubViewport
var cam: Camera3D
var pivot: Node3D
var model_root: Node3D
var plinth: MeshInstance3D
var yaw := 0.55
var cam_dist := 10.0
var cam_center := Vector3.ZERO
var dragging := false
var last_mx := 0.0

# 2D fallback / swatches
var soil_tex := {}
var glyph_node: Glyph

func _init(c: Object) -> void:
	core = c
	clip_contents = true
	custom_minimum_size = Vector2(174, 124)
	mouse_filter = Control.MOUSE_FILTER_STOP

func _ready() -> void:
	if DisplayServer.get_name() != "headless":
		vpc = SubViewportContainer.new()
		vpc.stretch = true
		vpc.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		vpc.mouse_filter = Control.MOUSE_FILTER_IGNORE
		vpc.visible = false
		add_child(vpc)

		vp = SubViewport.new()
		vp.own_world_3d = true
		vp.transparent_bg = false
		vp.msaa_3d = Viewport.MSAA_4X
		vp.size = Vector2i(174, 124)
		vp.render_target_update_mode = SubViewport.UPDATE_WHEN_VISIBLE
		vpc.add_child(vp)

		var env := Environment.new()
		env.background_mode = Environment.BG_COLOR
		env.background_color = Color("18130f")
		env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
		env.ambient_light_color = Color("b6c0ce")
		env.ambient_light_energy = 0.85
		env.tonemap_mode = Environment.TONE_MAPPER_ACES

		cam = Camera3D.new()
		cam.fov = 30.0
		cam.near = 0.1
		cam.far = 400.0
		cam.environment = env
		vp.add_child(cam)

		var sun := DirectionalLight3D.new()
		sun.rotation_degrees = Vector3(-42, 48, 0)
		sun.light_color = Color("ffe6be")
		sun.light_energy = 1.6
		vp.add_child(sun)

		var fill := DirectionalLight3D.new()
		fill.rotation_degrees = Vector3(-20, -135, 0)
		fill.light_color = Color("9ab8dc")
		fill.light_energy = 0.45
		vp.add_child(fill)

		pivot = Node3D.new()
		vp.add_child(pivot)

		plinth = MeshInstance3D.new()
		var pm := CylinderMesh.new()
		pm.top_radius = 1.0
		pm.bottom_radius = 1.08
		pm.height = 0.12
		pm.radial_segments = 28
		plinth.mesh = pm
		var pmat := StandardMaterial3D.new()
		pmat.albedo_color = Color("2b2219")
		pmat.roughness = 0.92
		plinth.material_override = pmat
		pivot.add_child(plinth)

		model_root = Node3D.new()
		pivot.add_child(model_root)

func _gui_input(e: InputEvent) -> void:
	if mode != "3d": return
	if e is InputEventMouseButton and e.button_index == MOUSE_BUTTON_LEFT:
		dragging = e.pressed
		last_mx = e.position.x
	elif e is InputEventMouseMotion and dragging:
		yaw += (e.position.x - last_mx) * 0.015
		last_mx = e.position.x
		if is_instance_valid(pivot): pivot.rotation.y = yaw

func _process(dt: float) -> void:
	if mode == "3d" and is_instance_valid(pivot) and not dragging:
		yaw = fmod(yaw + dt * 0.42, TAU)
		pivot.rotation.y = yaw

## Met à jour l'aperçu selon l'outil actif et ses paramètres.
func show_tool(t: Array, o: Dictionary, item_args: Array, skin_rgb := Color.WHITE, skin_set := false) -> void:
	tool = t.duplicate()
	opt = o.duplicate()
	skin_color = skin_rgb
	has_skin = skin_set
	if is_instance_valid(glyph_node):
		glyph_node.queue_free()
		glyph_node = null

	var cat_id: String = tool[0]
	var kind: int = int(tool[1])

	if cat_id in ["BUILDINGS", "TOWN", "WORKS", "PORT", "NATURE"] and not (cat_id == "WORKS" and kind == 50):
		var gk: int = int(item_args[0]) if item_args.size() >= 6 else kind
		var gv: int = int(item_args[4]) if item_args.size() >= 6 else 0
		var gw: int = int(item_args[5]) if item_args.size() >= 6 else 0
		if cat_id == "NATURE":
			gk = kind; gv = 0; gw = 0
		var key := [gk, gv, gw, skin_color if has_skin else Color.TRANSPARENT]
		mode = "3d"
		if is_instance_valid(vpc):
			vpc.visible = true
			if key != last_key:
				last_key = key
				_rebuild_3d(gk, gv, gw)
		queue_redraw()
		return

	if is_instance_valid(vpc):
		vpc.visible = false
	last_key = []

	if cat_id == "SOIL":
		mode = "soil"
	elif cat_id == "ROADS":
		mode = "road"
	elif cat_id == "RELIEF" or (cat_id == "WORKS" and kind == 50):
		mode = "relief"
	elif cat_id == "RULES":
		mode = "rules"
	else:
		mode = "glyph"
		var gk_name := "ed_eraser" if cat_id == "ERASE" else "ed_build"
		glyph_node = Glyph.new(gk_name, 56)
		glyph_node.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 28)
		add_child(glyph_node)
	queue_redraw()

func _rebuild_3d(k: int, v: int, w: int) -> void:
	if not is_instance_valid(model_root): return
	for c in model_root.get_children():
		c.free()
	var d: Dictionary = core.ghost(k, v, w)
	if d.is_empty():
		plinth.visible = false
		return

	var has_box := false
	var aabb := AABB()
	for n: String in d:
		if n in ["flag", "sails"]: continue
		var buf: PackedFloat32Array = d[n]
		var count: int = buf.size() / 12
		if count <= 0: continue
		var m_arr: Array = Assets.mesh(n)[0]
		if m_arr.is_empty(): continue
		var ms: ArrayMesh = m_arr[0]
		var ma := ms.get_aabb()
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.use_colors = true
		mm.use_custom_data = true
		mm.mesh = ms
		mm.instance_count = count
		var inst_col := Color(skin_color.r, skin_color.g, skin_color.b, 0.0) if has_skin else Color(0.76, 0.72, 0.66, 0.0)
		for idx in count:
			var o := idx * 12
			var xf := Transform3D(
				Basis(
					Vector3(buf[o], buf[o + 4], buf[o + 8]),
					Vector3(buf[o + 1], buf[o + 5], buf[o + 9]),
					Vector3(buf[o + 2], buf[o + 6], buf[o + 10])
				),
				Vector3(buf[o + 3], buf[o + 7], buf[o + 11])
			)
			mm.set_instance_transform(idx, xf)
			mm.set_instance_color(idx, inst_col)
			mm.set_instance_custom_data(idx, Color(0.0, 0.0, 0.0, 0.5))
			var tb := xf * ma
			if not has_box:
				aabb = tb
				has_box = true
			else:
				aabb = aabb.merge(tb)
		var mi := MultiMeshInstance3D.new()
		mi.multimesh = mm
		mi.material_override = Assets.material(n, 0)
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		model_root.add_child(mi)

	if not has_box:
		plinth.visible = false
		return

	var center := aabb.get_center()
	var base_y := aabb.position.y
	# Centre horizontalement sur le socle, posé à y = 0
	model_root.position = Vector3(-center.x, -base_y, -center.z)
	var span_xz := maxf(aabb.size.x, aabb.size.z)
	var radius := maxf(0.8, span_xz * 0.62)
	plinth.visible = true
	plinth.scale = Vector3(radius, 1.0, radius)
	plinth.position = Vector3(0.0, -0.06, 0.0)

	var h := aabb.size.y
	cam_center = Vector3(0.0, h * 0.45, 0.0)
	var diag := maxf(1.4, aabb.size.length())
	cam_dist = diag * 1.48
	cam.look_at_from_position(cam_center + Vector3(0.75, 0.52, 0.85).normalized() * cam_dist, cam_center)
	pivot.rotation.y = yaw

func _soil_texture(idx: int) -> Texture2D:
	if idx in soil_tex: return soil_tex[idx]
	if idx in SOIL_FILES:
		var path := "res://assets/ground/%s.webp" % SOIL_FILES[idx]
		if ResourceLoader.exists(path):
			soil_tex[idx] = load(path)
			return soil_tex[idx]
	return null

func _draw() -> void:
	var r := Rect2(Vector2.ZERO, size)
	draw_rect(r, Color("18130f"), true)
	if mode == "3d":
		if DisplayServer.get_name() == "headless":
			draw_rect(r.grow(-12), Color("282018"), true)
		return
	elif mode == "soil":
		_draw_soil(r)
	elif mode == "road":
		_draw_road(r)
	elif mode == "relief":
		_draw_relief(r)
	elif mode == "rules":
		_draw_rules(r)
	# Cadre subtil intérieur
	draw_rect(r.grow(-0.5), Color("4a3a26"), false, 1.0)

func _draw_soil(r: Rect2) -> void:
	var idx: int = int(tool[1])
	var inner := r.grow(-10)
	var tex: Texture2D = _soil_texture(idx)
	if tex != null:
		draw_texture_rect(tex, inner, false)
	else:
		var c: Color = SOIL_COLORS.get(idx, Color("3c6b82"))
		draw_rect(inner, c, true)
		# Ondes d'eau pour gué / eau profonde
		var wave_c := c.lightened(0.22)
		for row in 4:
			var y := inner.position.y + inner.size.y * (0.2 + row * 0.2)
			var pts := PackedVector2Array()
			for i in 17:
				var t := float(i) / 16.0
				pts.append(Vector2(inner.position.x + 8 + t * (inner.size.x - 16), y + sin(t * TAU * 2.0 + row) * 3.0))
			draw_polyline(pts, wave_c, 1.6, true)
	draw_rect(inner, Color("8a7048"), false, 1.5)

func _draw_road(r: Rect2) -> void:
	var kind: int = int(tool[1])
	var wide: float = float(opt.get("wide", 6.0))
	var kerb: bool = bool(opt.get("kerb", false))
	var mark: int = int(opt.get("mark", 0))
	# Fond herbe
	draw_rect(r.grow(-4), Color("3c5229"), true)
	var cx := r.size.x * 0.5
	var rw := clampf(wide / 12.0 * (r.size.x * 0.64), 26.0, r.size.x * 0.68)
	var kw := 8.0 if kerb else 0.0
	if kerb:
		draw_rect(Rect2(cx - rw * 0.5 - kw, 4, rw + kw * 2.0, r.size.y - 8), Color("a89e8e"), true)
		draw_line(Vector2(cx - rw * 0.5 - kw, 4), Vector2(cx - rw * 0.5 - kw, r.size.y - 4), Color("686054"), 1.5)
		draw_line(Vector2(cx + rw * 0.5 + kw, 4), Vector2(cx + rw * 0.5 + kw, r.size.y - 4), Color("686054"), 1.5)
	var surf := Color("3b3c40") if kind == 0 else (Color("6f675d") if kind == 1 else Color("8b7d65"))
	var road_rect := Rect2(cx - rw * 0.5, 4, rw, r.size.y - 8)
	draw_rect(road_rect, surf, true)
	if kind == 1:
		# Motif pavés discret
		var cob := surf.darkened(0.18)
		for y in range(10, int(r.size.y - 6), 10):
			draw_line(Vector2(road_rect.position.x + 2, y), Vector2(road_rect.end.x - 2, y), cob, 1.0)
	if kerb:
		draw_line(Vector2(road_rect.position.x, 4), Vector2(road_rect.position.x, r.size.y - 4), Color("d5ccb8"), 1.5)
		draw_line(Vector2(road_rect.end.x, 4), Vector2(road_rect.end.x, r.size.y - 4), Color("d5ccb8"), 1.5)
	# Marquages horizontaux (0..5)
	var mc := Color("efe9d6")
	if mark == 1 or mark == 4:
		for y in range(10, int(r.size.y - 8), 18):
			draw_line(Vector2(cx, y), Vector2(cx, minf(y + 10, r.size.y - 8)), mc, 2.0)
	elif mark == 2:
		draw_line(Vector2(cx, 8), Vector2(cx, r.size.y - 8), mc, 2.0)
	elif mark == 3:
		draw_line(Vector2(cx - 2.5, 8), Vector2(cx - 2.5, r.size.y - 8), mc, 1.8)
		draw_line(Vector2(cx + 2.5, 8), Vector2(cx + 2.5, r.size.y - 8), mc, 1.8)
	elif mark == 5:
		var sy := r.size.y * 0.5 - 12.0
		var stripes := maxi(3, int(rw / 11.0))
		var step := (rw - 8.0) / float(stripes)
		for i in stripes:
			draw_rect(Rect2(road_rect.position.x + 4.0 + i * step + 1.5, sy, maxf(3.0, step - 4.0), 24.0), mc, true)
	if mark == 4:
		draw_line(Vector2(road_rect.position.x + 4, 8), Vector2(road_rect.position.x + 4, r.size.y - 8), mc, 1.5)
		draw_line(Vector2(road_rect.end.x - 4, 8), Vector2(road_rect.end.x - 4, r.size.y - 8), mc, 1.5)

func _draw_relief(r: Rect2) -> void:
	var kind: int = int(tool[1])
	var w := r.size.x
	var h := r.size.y
	var base_y := h * 0.68
	if kind in [6, 7, 8]:
		# Bassin d'eau au curseur
		var water_y := h * (0.73 if kind == 8 else 0.50)
		var poly := PackedVector2Array([Vector2(10, h - 10)])
		var pts := PackedVector2Array()
		for i in 29:
			var t := float(i) / 28.0
			var x := 10.0 + t * (w - 20.0)
			var g := exp(-pow((t - 0.5) * 3.8, 2.0))
			var y := h * 0.44 + g * (h * 0.34)
			pts.append(Vector2(x, y))
			poly.append(Vector2(x, y))
		poly.append(Vector2(w - 10, h - 10))
		draw_rect(Rect2(10, water_y, w - 20, h - 10 - water_y), Color("1f4f6e"), true)
		draw_colored_polygon(poly, Color("3c4f2b"))
		draw_polyline(pts, App.GOLD, 2.0, true)
		var wave := PackedVector2Array()
		for i in 25:
			var t := float(i) / 24.0
			wave.append(Vector2(12.0 + t * (w - 24.0), water_y + sin(t * TAU * 3.0) * 2.0))
		draw_polyline(wave, Color("7cc4e4"), 2.0, true)
		return
	var pts := PackedVector2Array()
	var poly := PackedVector2Array()
	poly.append(Vector2(10, h - 10))
	for i in 29:
		var t := float(i) / 28.0
		var x := 10.0 + t * (w - 20.0)
		var g := exp(-pow((t - 0.5) * 4.5, 2.0))
		var y := base_y
		if kind == 0: y = base_y - g * (h * 0.38)
		elif kind == 1: y = base_y - 12.0 + g * (h * 0.24)
		elif kind == 2: y = base_y - 10.0 - sin(t * PI) * 14.0
		elif kind == 50:
			var rim := exp(-pow((absf(t - 0.5) - 0.24) * 10.0, 2.0))
			y = base_y - 14.0 + g * (h * 0.28) - rim * (h * 0.08)
		else: y = base_y - 18.0
		pts.append(Vector2(x, y))
		poly.append(Vector2(x, y))
	poly.append(Vector2(w - 10, h - 10))
	draw_colored_polygon(poly, Color("5b4734") if kind == 50 else Color("3c4f2b"))
	draw_polyline(pts, App.GOLD, 2.5, true)
	# Flèche directionnelle
	var cx := w * 0.5
	if kind == 0:
		draw_line(Vector2(cx, h * 0.42), Vector2(cx, h * 0.16), App.INK, 2.0)
		draw_polyline(PackedVector2Array([Vector2(cx - 6, h * 0.24), Vector2(cx, h * 0.16), Vector2(cx + 6, h * 0.24)]), App.INK, 2.0, true)
	elif kind == 1 or kind == 50:
		draw_line(Vector2(cx, h * 0.20), Vector2(cx, h * 0.48), App.INK, 2.0)
		draw_polyline(PackedVector2Array([Vector2(cx - 6, h * 0.40), Vector2(cx, h * 0.48), Vector2(cx + 6, h * 0.40)]), App.INK, 2.0, true)

func _draw_rules(r: Rect2) -> void:
	var kind: int = int(tool[1])
	var c := r.size * 0.5
	if kind == 110:
		draw_circle(c, 28.0, Color(App.GOLD.r, App.GOLD.g, App.GOLD.b, 0.22))
		draw_arc(c, 28.0, 0, TAU, 32, App.GOLD, 2.2, true)
		var pts := PackedVector2Array()
		for i in 10:
			var a := -PI * 0.5 + i * TAU / 10.0
			var rad := 16.0 if i % 2 == 0 else 7.0
			pts.append(c + Vector2(cos(a), sin(a)) * rad)
		draw_colored_polygon(pts, App.GOLD)
	else:
		var col := Color("7ca4d8") if kind == 100 else (Color("8ec872") if kind == 101 else Color("e0914a"))
		draw_circle(c, 32.0, Color(col.r, col.g, col.b, 0.22))
		draw_arc(c, 32.0, 0, TAU, 36, col, 2.2, true)
		draw_line(c + Vector2(-4, 16), c + Vector2(-4, -18), App.INK, 2.2)
		draw_colored_polygon(PackedVector2Array([c + Vector2(-3, -18), c + Vector2(18, -10), c + Vector2(-3, -2)]), col)
