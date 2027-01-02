class_name World3
extends Node3D
## Rendu du champ de bataille : relief, eau, herbe, lumière, brouillard de guerre, traces persistantes, caméra.
const CH := 32
const TOP := 100.  # altitude maximale du terrain
const FAR := 700.  # recul maximal de la caméra
const END := FAR * 2.3  # portée d'affichage : couvre les coins de l'image en 21:9 au recul maximal
var core: Object
var size := Vector2i.ZERO
var eye_view: Variant = null
var cam := Camera3D.new()
var focus := Vector3(96, 0, 96); var yaw := 0.; var dist := 46.
var _yaw := 0.; var _dist := 46.; var _focus := Vector3.ZERO; var shake := 0.; var _ground := 0.; var tilt := 0.  # inclinaison choisie, en degrés
var env := Environment.new(); var sun := DirectionalLight3D.new(); var lens := CanvasLayer.new()
var ponds: MeshInstance3D
var land := Node3D.new(); var vp := SubViewport.new(); var pen := Stamps.new(); var ground_mat: ShaderMaterial; var road_mat: ShaderMaterial; var ways := Node3D.new(); var signs_node := Node3D.new(); var _sign_sig := ""
var t_h: ImageTexture; var t_f: ImageTexture; var t_g: ImageTexture; var _fog_t := 0.; var _land_t := 0.; var _reach := 0.; var lawn: ShaderMaterial; var hover := 0; var planes := []; var _late := 0; var turf := {}

## Dessine les empreintes accumulées dans la texture de traces (rouge : ornières, vert : brûlé, bleu : pas).
class Stamps extends Node2D:
	var list := []; var img: Texture2D; var soft: GradientTexture2D; var k := 5.
	func _init() -> void:
		soft = GradientTexture2D.new(); soft.width = 64; soft.height = 64; soft.fill = GradientTexture2D.FILL_RADIAL; soft.fill_from = Vector2(.5, .5); soft.fill_to = Vector2(1., .5)
		var g := Gradient.new(); g.set_color(0, Color.WHITE); g.set_color(1, Color(1, 1, 1, 0)); g.add_point(.45, Color(1, 1, 1, .75)); soft.gradient = g
		var m := CanvasItemMaterial.new(); m.blend_mode = CanvasItemMaterial.BLEND_MODE_ADD; material = m
	func _draw() -> void:
		if img: draw_texture(img, Vector2.ZERO); img = null
		for s in list:
			draw_set_transform(Vector2(s[0], s[1]) * k, -s[2], Vector2.ONE)
			var c: Color = s[5]; var e := Vector2(s[3], s[4]) * k
			if s[6]: draw_texture_rect(soft, Rect2(-e, e * 2.), false, c)
			else: draw_rect(Rect2(-e, e * 2.), c)
		list.clear()

func _init(c: Object) -> void: core = c

func _ready() -> void:
	add_child(land); add_child(cam); cam.fov = 34; cam.near = .5; cam.far = END * 1.5; lens.layer = -1; var r := ColorRect.new(); r.set_anchors_preset(Control.PRESET_FULL_RECT); r.mouse_filter = Control.MOUSE_FILTER_IGNORE; r.material = Assets.smat("tilt"); lens.add_child(r); add_child(lens)
	var we := WorldEnvironment.new(); we.environment = env; add_child(we)
	env.background_mode = Environment.BG_COLOR; env.background_color = Color("2b211a"); env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY; env.ambient_light_sky_contribution = 1.; env.ambient_light_energy = .75
	var sky := Sky.new(); var sm := ProceduralSkyMaterial.new(); sm.sky_top_color = Color("7f9bc0"); sm.sky_horizon_color = Color("e0cdb0"); sm.ground_bottom_color = Color("5a4630"); sm.ground_horizon_color = Color("b59a78"); sm.sun_angle_max = 20.; sky.sky_material = sm; sky.radiance_size = Sky.RADIANCE_SIZE_128; env.sky = sky; env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	env.tonemap_mode = Environment.TONE_MAPPER_ACES; env.tonemap_exposure = 1.0; env.tonemap_white = 6.; env.glow_enabled = true; env.glow_intensity = .5; env.glow_bloom = .02; env.glow_hdr_threshold = 1.3; env.ssao_radius = 1.4; env.ssao_intensity = 2.4; env.ssao_power = 1.4; env.adjustment_enabled = true; env.adjustment_saturation = 1.0; env.adjustment_contrast = 1.04
	sun.light_color = Color("ffdcae"); sun.light_energy = 1.9; sun.rotation_degrees = Vector3(-42, 128, 0); sun.shadow_enabled = true; sun.light_angular_distance = .6; sun.shadow_blur = 1.2; sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS; sun.directional_shadow_fade_start = 1.; sun.shadow_bias = .05; sun.shadow_normal_bias = 1.2; add_child(sun)
	vp.disable_3d = true; vp.transparent_bg = true; vp.render_target_update_mode = SubViewport.UPDATE_DISABLED; vp.render_target_clear_mode = SubViewport.CLEAR_MODE_ONCE; vp.add_child(pen); add_child(vp)
	ground_mat = Assets.smat("terrain", {"layers": Assets.soils(""), "reliefs": Assets.soils("_n")})
	apply_options(); App.options_changed.connect(apply_options)
	road_mat = Assets.smat("road", {"layers": Assets.soils(""), "reliefs": Assets.soils("_n")}); add_child(ways); add_child(signs_node)
	Assets.batches(core, self, [.7, 1., 1.6][App.opt.detail]); _yaw = yaw; _dist = dist

func apply_options() -> void:
	var o: Dictionary = App.opt; env.ssao_enabled = o.ssao; _reach = 0.; sun.shadow_enabled = o.shadows > 0
	lens.visible = o.dof; core.fx_quality([.35, .7, 1., 1.5][o.particles])

static func gset(n: StringName, v: Variant) -> void: RenderingServer.global_shader_parameter_set(n, v)

## (Re)construit le terrain pour la carte courante.
func rebuild(marks := PackedByteArray()) -> void:
	core.stage(); size = core.size(); for c in land.get_children(): c.queue_free()
	var w := float(size.x); var h := float(size.y); gset("g_size", Vector2(w, h)); t_h = null; _heights()
	t_g = ImageTexture.create_from_image(core.ground_image()); gset("g_ground", t_g)
	var fi := Image.create(4, 4, false, Image.FORMAT_R8); fi.fill(Color.WHITE); t_f = ImageTexture.create_from_image(fi); gset("g_fog", t_f); refresh_fog(1.)
	pen.k = minf(5., (2048. if maxf(w, h) <= 768. else 3072.) / maxf(w, h)); vp.size = Vector2i(size.x * pen.k, size.y * pen.k); pen.list.clear(); pen.img = null
	if marks: var im := Image.new(); if im.load_webp_from_buffer(marks) == OK: pen.img = ImageTexture.create_from_image(im)
	vp.render_target_clear_mode = SubViewport.CLEAR_MODE_ONCE; _print(); _late = 3
	var pm := PlaneMesh.new(); pm.size = Vector2(CH, CH); pm.subdivide_width = CH - 1; pm.subdivide_depth = CH - 1
	for y in ceili(h / CH): for x in ceili(w / CH): _part(pm, ground_mat, Vector3((x + .5) * CH, 0, (y + .5) * CH)).custom_aabb = AABB(Vector3(-CH / 2., -5, -CH / 2.), Vector3(CH, TOP + 5., CH))
	var water := Assets.smat("water", {"waves": Assets.tex("water_n")})
	var wm := PlaneMesh.new()
	wm.size = Vector2(w, h)
	_part(wm, water, Vector3(w / 2, -1.1, h / 2)).cast_shadow = 0
	ponds = _part(null, water, Vector3.ZERO)
	ponds.cast_shadow = 0
	_lakes()
	var em := Assets.smat("edge")
	for i in 4:
		var l := w if i % 2 == 0 else h; var q := PlaneMesh.new(); q.orientation = PlaneMesh.FACE_Z; q.size = Vector2(l, 1); q.subdivide_width = int(l) - 1
		var p := _part(q, em, [Vector3(w / 2, 0, h), Vector3(w, 0, h / 2), Vector3(w / 2, 0, 0), Vector3(0, 0, h / 2)][i]); p.rotation.y = [0, PI / 2, PI, -PI / 2][i]; p.custom_aabb = AABB(Vector3(-l / 2, -6, -1), Vector3(l, TOP + 6., 2)); p.cast_shadow = 0
	var tm := PlaneMesh.new(); tm.size = Vector2.ONE * maxf(5000., maxf(w, h) * 4.); var tb := StandardMaterial3D.new(); tb.albedo_color = Color("3a2a1e"); tb.roughness = .75; _part(tm, tb, Vector3(w / 2, -4.5, h / 2)).cast_shadow = 0
	_grass(); roads(); refresh_signs()
	focus = Vector3(w / 2, 0, h / 2)

func _part(m: Mesh, mat: Material, p: Vector3) -> MeshInstance3D: var i := MeshInstance3D.new(); i.mesh = m; i.material_override = mat; i.position = p; land.add_child(i); return i

func _grass() -> void:
	turf = {}; var q: float = [0., .45, 1., 1.8][App.opt.grass]; if q == 0.: return
	var r := RandomNumberGenerator.new(); r.seed = 5; var g := 16.; var ms := []; var far: float = [70., 90., 130.][App.opt.detail]; lawn = Assets.smat("grass", {"reach": far})
	for k in 6:
		var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.mesh = Assets.mesh("grass%d" % (k % 3))[0][0]; mm.instance_count = int(330 * q)
		for i in mm.instance_count: mm.set_instance_transform(i, Transform3D(Basis(Vector3.UP, r.randf() * TAU).scaled(Vector3.ONE * r.randf_range(.7, 1.25)), Vector3(r.randf() * g - g / 2, 0, r.randf() * g - g / 2))); mm.set_instance_color(i, Color(1, 1, 1, r.randf()))
		ms.append(mm)
	turf = {"g": g, "ms": ms, "n": Vector2i(mini(ceili(size.x / g), ceili((far + g) * 2. / g) + 1), mini(ceili(size.y / g), ceili((far + g) * 2. / g) + 1)), "at": Vector2i.MAX, "l": []}
	for i in turf.n.x * turf.n.y * 2:
		var m := MultiMeshInstance3D.new(); m.material_override = lawn; m.cast_shadow = 0; m.visible = false; m.set_meta("c", Vector2i.MAX)
		m.custom_aabb = AABB(Vector3(-g / 2, -4, -g / 2), Vector3(g, TOP + 4., g)); m.visibility_range_end = far + g; land.add_child(m); turf.l.append(m)
	_sow()
## Pose les touffes autour de la caméra : un nombre fixe de carrés, recyclés quand la vue avance.
func _sow() -> void:
	if turf.is_empty(): return
	var g: float = turf.g; var n: Vector2i = turf.n; var last := Vector2i(ceili(size.x / g), ceili(size.y / g)) - n; var at := Vector2i(clampi(roundi(cam.position.x / g) - n.x / 2, 0, last.x), clampi(roundi(cam.position.z / g) - n.y / 2, 0, last.y)); if at == turf.at: return
	turf.at = at
	for y in range(at.y, at.y + n.y): for x in range(at.x, at.x + n.x): for k in 2:
		var i: MultiMeshInstance3D = turf.l[((y % n.y) * n.x + x % n.x) * 2 + k]; var c := Vector2i(x, y); if i.get_meta("c") == c: continue
		i.set_meta("c", c); i.multimesh = turf.ms[(x * 7 + y * 3 + k * 3) % 6]; i.position = Vector3((x + .5) * g, 0, (y + .5) * g); i.rotation.y = ((x * 5 + y) % 4) * PI / 2; i.visible = true
## Rubans des routes ; à rappeler quand leur tracé change.
func roads() -> void: ribbon(ways, core.road_parts(), road_mat)
## Écriteaux libres saisis sur les façades : panneau 3D et texte net.
func refresh_signs() -> void:
	var raw: String = core.custom_signs()
	if raw == _sign_sig: return
	_sign_sig = raw
	for c in signs_node.get_children(): c.queue_free()
	var list = JSON.parse_string(raw)
	if not list is Array: return
	var font: Font = load("res://fonts/Inter-Bold.otf")
	var box := BoxMesh.new(); box.size = Vector3(3.6, .46, .08)
	for s: Dictionary in list:
		var m: Array = s.m; var c: Array = s.col
		var root := Node3D.new()
		root.transform = Transform3D(Basis(Vector3(m[0], m[4], m[8]), Vector3(m[1], m[5], m[9]), Vector3(m[2], m[6], m[10])), Vector3(m[3], m[7], m[11]))
		var mi := MeshInstance3D.new(); mi.mesh = box
		var mat := StandardMaterial3D.new(); mat.albedo_color = Color(c[0], c[1], c[2]); mat.roughness = .72; mi.material_override = mat; mi.cast_shadow = 0
		root.add_child(mi)
		var lb := Label3D.new(); lb.text = str(s.text); lb.font = font; lb.font_size = 64; lb.outline_size = 8; lb.outline_modulate = Color(.08, .06, .04)
		lb.modulate = Color(.95, .90, .74); lb.shaded = true; lb.pixel_size = .0042; lb.position = Vector3(0, 0, .046)
		var nlen := maxf(1., float(lb.text.length()))
		if nlen > 14.: lb.scale = Vector3.ONE * clampf(14. / nlen, .45, 1.)
		root.add_child(lb); signs_node.add_child(root)
static func ribbon(root: Node3D, l: Array, mat: Material) -> void:
	for c in root.get_children(): c.queue_free()
	for a in l:
		var m := ArrayMesh.new(); m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a); var i := MeshInstance3D.new(); i.mesh = m; i.material_override = mat; i.cast_shadow = 0
		var b := m.get_aabb(); i.custom_aabb = AABB(b.position - Vector3(1, 5, 1), b.size + Vector3(2, TOP + 5., 2)); root.add_child(i)

func _heights() -> void:
	var im: Image = core.height_image()
	if im == null: return
	if t_h == null: t_h = ImageTexture.create_from_image(im); gset("g_height", t_h)
	else: t_h.update(im)

func _lakes() -> void:
	var vertices: PackedVector3Array = core.lake_surface()
	if vertices.is_empty():
		ponds.mesh = null
		return
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	var surface := ArrayMesh.new()
	surface.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	ponds.mesh = surface

func refresh_ground() -> void:
	t_g.update(core.ground_image())
	_lakes()
func refresh_fog(k := .3) -> void:
	var f: Image = core.fog_image(k)
	if f == null:
		# La carte et la minicarte partagent la dernière texture du brouillard.
		if t_f.get_width() == 4: return
		f = Image.create(4, 4, false, Image.FORMAT_R8)
		f.fill(Color.WHITE)
	if t_f.get_size() != Vector2(f.get_size()): t_f = ImageTexture.create_from_image(f); gset("g_fog", t_f)
	else: t_f.update(f)
## Limite de déploiement tracée au sol, étendue `edge` pour 64 caps ; rayon nul : effacée.
func zone(c: Vector3, r: float, edge: Array) -> void:
	ground_mat.set_shader_parameter("zone", Vector4(c.x, c.z, r if edge.size() == 64 else 0., 0)); if edge.size() == 64: ground_mat.set_shader_parameter("edge", PackedFloat32Array(edge))

func _print() -> void: pen.queue_redraw(); vp.render_target_update_mode = SubViewport.UPDATE_ONCE
func marks_bytes() -> PackedByteArray: return PackedByteArray() if DisplayServer.get_name() == "headless" else vp.get_texture().get_image().save_webp_to_buffer(false)
func stamp(x: float, z: float, a: float, hx: float, hz: float, c: Color, soft := true) -> void: pen.list.append([x, z, a, hx, hz, c, soft])

## Avance le rendu d'une image ; `evs` : événements de la simulation.
func frame(dt: float, evs: Array) -> void:
	_fog_t += dt; _land_t -= dt
	if _land_t < 0.: _land_t = maxf(.12, size.x * size.y * 1e-7); _heights()  # la texture entière est renvoyée à la carte graphique
	if _late > 0: _late -= 1; gset("g_marks", vp.get_texture())
	if _fog_t > .07: _fog_t = 0.; refresh_fog()
	for e: PackedFloat32Array in evs:
		match int(e[0]):
			1:
				if e[1] != 5:
					var mark_radius := float(e[5]) * .85
					stamp(e[2], e[4], randf() * TAU, mark_radius * 1.15, mark_radius * 1.15, Color(0, .62, 0, 1))
					for i in 7:
						var a := randf() * TAU
						var r := mark_radius * randf_range(.7, 1.7)
						stamp(e[2] + sin(a) * r, e[4] + cos(a) * r, a, .16 * mark_radius, mark_radius * .42, Color(0, .3, 0, 1))
				if e[6] > 0: shake = maxf(shake, clampf(e[5] * 9. / maxf(8., cam.position.distance_to(Vector3(e[2], e[3], e[4]))) - .25, 0., 1.4) * App.opt.shake)
			3: refresh_signs()
			7: _strike(e)
			13: if e[1]: _shot_down(e)
			16: refresh_ground()
			4: stamp(e[2], e[4], 0, e[5] * 1.7, e[5] * 1.5, Color(0, .3, .3, 1))
	_fly(dt); var t: PackedFloat32Array = core.trails()
	for i in range(0, t.size(), 5):
		var k := int(t[i]); var x := t[i + 1]; var z := t[i + 3]; var a := t[i + 4]; var s := Vector2(cos(a), -sin(a))
		if k >= 2:
			var g := .82 if k == 3 else .72; var hw := .24 if k == 3 else .14
			for q in [-g, g]: stamp(x + s.x * q, z + s.y * q, a, hw, .15, Color(.17 if k == 3 else .10, 0, 0, 1), false); stamp(x + s.x * q, z + s.y * q, a, hw * 1.5, .42, Color(.05, 0, .03, 1))
		else: var o := .13 * (1 if randf() > .5 else -1); stamp(x + s.x * o, z + s.y * o, a, .11 if k < 1 else .2, .2, Color(0, 0, .10 if k < 1 else .16, 1))
	if pen.list: _print()
	var f := 1. - exp(-dt * 11.); _dist = lerpf(_dist, dist, f); _yaw = lerp_angle(_yaw, yaw, f); focus = Vector3(clampf(focus.x, 0, size.x), 0, clampf(focus.z, 0, size.y)); _focus = _focus.lerp(focus, 1. - exp(-dt * 16.))
	var g := Vector3(_focus.x, maxf(0., core.ground_y(_focus.x, _focus.z)), _focus.z); g.y = lerpf(_ground, g.y, 1. - exp(-dt * 6.)); _ground = g.y; var pitch := deg_to_rad(lerpf(33., 62., smoothstep(12., 95., _dist)) + tilt)
	var d := Vector3(sin(_yaw) * cos(pitch), sin(pitch), cos(_yaw) * cos(pitch)); shake = maxf(0., shake - dt * 2.2); var j := Vector3(randf() - .5, randf() - .5, randf() - .5) * shake * shake * .6
	if eye_view != null:
		cam.transform = eye_view
	else:
		cam.look_at_from_position(g + d * _dist + j, g + j * .5)
		cam.position.y = maxf(cam.position.y, core.ground_y(cam.position.x, cam.position.z) + 3.)
	_shade(pitch); _sow()
	core.render(dt, cam.global_position, cam.get_frustum(), cam.global_basis.x, cam.global_basis.y, hover)

## Cascades d'ombre calées sur la bande de terrain réellement vue : ni coupure au loin, ni résolution perdue devant la caméra.
func _shade(pitch: float) -> void:
	var half := deg_to_rad(cam.fov / 2.); var s := _dist * sin(pitch); var near := s / sin(minf(pitch + half, PI / 2)); var far := s / sin(maxf(pitch - half, .16)) * 1.12 + 14.; far = pow(1.12, ceilf(log(far) / log(1.12)))
	# vue de haut : la profondeur varie peu, une seule cascade suffit et chaque objet n'est dessiné qu'une fois dans les ombres
	if _dist > 130. or _dist < 110.: var one := DirectionalLight3D.SHADOW_ORTHOGONAL if _dist > 120. else DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS; if sun.directional_shadow_mode != one: sun.directional_shadow_mode = one
	if far != _reach: _reach = far; sun.directional_shadow_max_distance = far; sun.directional_shadow_split_1 = clampf((near * .8 + far) / 2. / far, .2, .8)
# Commandes de la vue, communes à la bataille et à l'éditeur ; touches réglées dans les options.
static func held(a: String) -> int: return int(Input.is_physical_key_pressed(App.key(a)))
func ground(p: Vector2) -> Vector3: return core.hit_ground(cam.project_ray_origin(p), cam.project_ray_normal(p))
func zoom(k: float) -> void: dist = clampf(dist * exp(k), 10., FAR)
## Touches maintenues et bords de l'écran. `turn` : les touches de rotation font pivoter la vue, et non l'objet à poser.
func steer(dt: float, turn: bool, edge: bool) -> void:
	var win := get_window(); if win.gui_get_focus_owner() is LineEdit: return
	var v := Vector2(held("right") - held("left"), held("down") - held("up"))
	if edge and App.opt.edge and win.has_focus():
		var m := win.get_mouse_position(); var s := win.get_visible_rect().size
		if Rect2(Vector2(-2, -2), s + Vector2(4, 4)).has_point(m): v += Vector2(int(m.x > s.x - 4) - int(m.x < 4), int(m.y > s.y - 4) - int(m.y < 4))
	if turn: yaw += (held("rot_l") - held("rot_r")) * dt * 1.8
	zoom((held("zoom_out") - held("zoom_in")) * dt * 1.6)
	if v: _slide(v.normalized() * dt * (12. + dist * .95) * App.opt.scroll)
func _slide(d: Vector2) -> void: focus += Vector3(d.x, 0, d.y).rotated(Vector3.UP, yaw)
## Glissement de la souris : déplace la vue, ou la pivote et l'incline.
func drag(e: InputEventMouseMotion, move: bool) -> void:
	if move: _slide(-e.relative * dist * .0011)
	else: yaw -= e.relative.x * .005; tilt = clampf(tilt + e.relative.y * .12, -14., 16.)
## Molette : recul, vers le curseur en approchant ; Ctrl : pivoter.
func wheel(e: InputEventMouseButton) -> void:
	var up := e.button_index == MOUSE_BUTTON_WHEEL_UP; if e.ctrl_pressed: yaw += PI / 12 * (1 if up else -1); return
	var a := ground(e.position); zoom(-.14 if up else .14); if up and a.y > -100.: focus = focus.lerp(Vector3(a.x, 0, a.z), .12)
## Actions ponctuelles : nord, collage des bâtiments, interface masquée, capture. Renvoie le message à afficher.
func act(a: String, ui: Control) -> String:
	match a:
		"north": yaw = 0.; tilt = 0.
		"magnet": App.opt.magnet = not App.opt.magnet; App.store(); return tr("MAGNET") + " : " + tr("Q_ON" if App.opt.magnet else "Q_OFF")
		"hide": ui.visible = not ui.visible
		"shot": var p := "user://captures/%s.png" % App.stamp(); get_viewport().get_texture().get_image().save_png(p); return ProjectSettings.globalize_path(p)
	return ""
func snap_cam(p: Vector3) -> void: _ground = maxf(0., core.ground_y(p.x, p.z)); focus = p; _focus = p; _dist = dist; _yaw = yaw

## Avion et bombes : purement visuels, calés sur les impacts calculés par la simulation (9 bombes, 5 m et 3 ticks d'écart).
func _strike(e: PackedFloat32Array) -> void:
	var one := func(n: String) -> MultiMeshInstance3D:
		var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.use_colors = true; mm.use_custom_data = true; mm.mesh = Assets.mesh(n)[0][0]; mm.instance_count = 1; mm.set_instance_transform(0, Transform3D.IDENTITY); mm.set_instance_color(0, Color(.35, .33, .2, 0)); var i := MultiMeshInstance3D.new(); i.multimesh = mm; i.material_override = Assets.material(n, 0); add_child(i); return i
	planes.append({"n": one.call("plane"), "b": range(9).map(func(_i): return one.call("bomb")), "p": Vector3(e[2], e[3], e[4]), "a": e[5], "t": -e[6], "f": -1.})
## L'avion le plus proche du tir décroche et s'écrase 60 m plus loin (sim : FALL).
func _shot_down(e: PackedFloat32Array) -> void:
	var c := Vector2(e[2], e[4]); var l := planes.filter(func(q): return q.f < 0. and q.t < 3.); l.sort_custom(func(a, b): return Vector2(a.n.position.x, a.n.position.z).distance_to(c) < Vector2(b.n.position.x, b.n.position.z).distance_to(c)); if l: l[0].f = 0.; l[0].b.map(func(b): b.hide())
func _fly(dt: float) -> void:
	for q in planes:
		if q.f >= 0.:
			q.f += dt; var k: float = q.f / 1.8; if q.f == dt: q.o = q.n.position
			q.n.position = q.o + Vector3(sin(q.a), 0, cos(q.a)) * 33.33 * q.f; q.n.position.y = lerpf(q.o.y, core.ground_y(q.n.position.x, q.n.position.z), k * k); q.n.rotation = Vector3(k * .8, q.a, k * 2.6); core.burn(q.n.position); if k >= 1.: q.t = 99.
			continue
		q.t += dt; var d := Vector3(sin(q.a), 0, cos(q.a)); var o: float = q.t * 33.33 - 20.; var alt := 25. + maxf(0., absf(o) - 45.) * .12
		q.n.position = q.p + d * o + Vector3.UP * alt; q.n.rotation = Vector3(-.12 * signf(o) if absf(o) > 45. else 0., q.a, sin(q.t * 1.7) * .05)
		for i in 9:
			var k: float = i * .15 - q.t; var b: Node3D = q.b[i]; b.visible = k > 0. and k < 2.2; b.position = q.p + d * (i * 5. - 20. - k * 33.33) + Vector3.UP * (24. - 4.96 * (2.2 - k) * (2.2 - k)); b.rotation = Vector3(lerpf(1.35, .25, k / 2.2), q.a, 0)
	for q in planes.filter(func(q): return q.t > 9.): q.n.queue_free(); q.b.map(func(b): b.queue_free())
	planes = planes.filter(func(q): return q.t <= 9.)
