extends VBoxContainer
## Vue UV et gestes partagés avec le panneau 3D.
signal edited
const Paint := preload("res://scripts/studio_paint.gd")
var doc := Paint.new()
var gpu: Array[ImageTexture] = []
var board := Control.new()
var flat := TextureRect.new()
var overlay := Control.new()
var pick := ColorPickerButton.new()
var scalar := HSlider.new()
var channel: OptionButton
var tools := ButtonGroup.new()
var tool := 0
var brush := SpinBox.new()
var grid := CheckButton.new()
var stats := Label.new()
var back: Button
var forward: Button
var zoom := 1.0
var pan := Vector2.ZERO
var painting := false
var moving := false
var cursor := Vector2.INF
var last_screen := Vector2.INF
var uv_mesh: Mesh
var sliders := {}

func _ready() -> void:
	add_theme_constant_override("separation", 6)
	var row := line()
	channel = App.choice(["Couleur", "Masque équipe", "Rugosité"], 0, select_channel, 160)
	row.add_child(channel)
	back = App.button("Annuler", func(): restore(false))
	forward = App.button("Rétablir", func(): restore(true))
	row.add_child(back)
	row.add_child(forward)
	grid.text = "UV"
	grid.toggled.connect(func(_v): overlay.queue_redraw())
	row.add_child(grid)
	row = line()
	for k in ["Pinceau", "Gomme", "Pipette", "Pot"]:
		var i := row.get_child_count()
		var b := App.button(k, func(): tool = i)
		b.toggle_mode = true
		b.button_group = tools
		b.button_pressed = i == 0
		b.size_flags_horizontal = SIZE_EXPAND_FILL
		row.add_child(b)
	board.custom_minimum_size = Vector2(280, 316)
	board.clip_contents = true
	board.mouse_filter = MOUSE_FILTER_STOP
	board.mouse_force_pass_scroll_events = false
	add_child(board)
	board.draw.connect(func(): board.draw_rect(Rect2(Vector2.ZERO,board.size), Color("10181e")))
	flat.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	flat.mouse_filter = MOUSE_FILTER_IGNORE
	flat.texture_filter = TEXTURE_FILTER_NEAREST
	var mat := ShaderMaterial.new()
	mat.shader = Shader.new()
	mat.shader.code = "shader_type canvas_item; uniform bool scalar; void fragment(){vec4 c=texture(TEXTURE,UV); COLOR=vec4(scalar ? vec3(c.a) : c.rgb,1.0);}"
	flat.material = mat
	board.add_child(flat)
	overlay.mouse_filter = MOUSE_FILTER_IGNORE
	board.add_child(overlay)
	overlay.set_anchors_and_offsets_preset(PRESET_FULL_RECT)
	overlay.draw.connect(draw_guides)
	board.resized.connect(layout)
	board.gui_input.connect(uv_input)
	board.mouse_exited.connect(func(): cursor = Vector2.INF; overlay.queue_redraw())
	row = line()
	stats.size_flags_horizontal = SIZE_EXPAND_FILL
	row.add_child(stats)
	row.add_child(App.button("Cadrer", fit))
	row.add_child(App.button("Restaurer le canal", reset))
	row = line()
	pick.color = doc.color
	pick.edit_alpha = false
	pick.custom_minimum_size.x = 78
	pick.color_changed.connect(func(c): doc.color = c)
	row.add_child(pick)
	configure(scalar, 0, 1, .01, .5)
	scalar.value_changed.connect(func(v): doc.value = v)
	row.add_child(scalar)
	scalar.hide()
	brush.min_value = 1
	brush.max_value = 128
	brush.value = doc.radius
	brush.suffix = "px"
	brush.value_changed.connect(func(v): doc.radius = v; overlay.queue_redraw())
	row.add_child(brush)
	for col in ["252a2d", "666b46", "ad9266", "774636", "cba288", "e0dfd4"]:
		var b := Button.new()
		b.custom_minimum_size = Vector2(26,26)
		var style := StyleBoxFlat.new()
		style.bg_color = Color(col)
		style.set_corner_radius_all(4)
		b.add_theme_stylebox_override("normal",style)
		b.pressed.connect(func(): set_color(Color(col)))
		row.add_child(b)
	slider("Opacité", "opacity", 0, 1, 1)
	slider("Dureté", "hardness", 0, 1, .7)
	slider("Tolérance du pot", "tolerance", 0, 1, .1)
	var help := App.text("Clic pour peindre sur le modèle ou à plat. Alt + clic pour prélever. Molette pour zoomer. Clic milieu pour déplacer la texture ou tourner le modèle. Ctrl + Z / Y pour annuler et rétablir.", 13, App.DIM)
	help.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(help)
	add_child(App.text("Correction de couleur", 15, App.GOLD, true))
	slider("Teinte", "hue", -.5, .5, 0)
	slider("Saturation", "sat", 0, 2, 1)
	slider("Luminosité", "val", 0, 2, 1)
	add_child(App.button("Appliquer à la couleur", adjust))
	refresh()

func configure(s: HSlider, lo: float, hi: float, step_size: float, v: float) -> void:
	s.min_value = lo
	s.max_value = hi
	s.step = step_size
	s.value = v
	s.size_flags_horizontal = SIZE_EXPAND_FILL
	s.scrollable = false

func slider(title: String, key: String, lo: float, hi: float, initial: float) -> void:
	var row := line()
	var label := App.text(title, 14)
	label.custom_minimum_size.x = 135
	row.add_child(label)
	var s := HSlider.new()
	configure(s, lo, hi, .01, initial)
	var readout := App.text("%.2f" % initial, 13, App.DIM)
	readout.custom_minimum_size.x = 46
	row.add_child(s)
	row.add_child(readout)
	s.value_changed.connect(func(v):
		readout.text = "%.2f" % v
		if key in ["opacity","hardness","tolerance"]: doc.set(key,v)
	)
	sliders[key] = s

func line() -> HBoxContainer:
	var row := HBoxContainer.new()
	add_child(row)
	return row

func set_maps(albedo: Image, surface: Image, mesh: Mesh) -> void:
	doc.setup(albedo, surface)
	painting = false
	if mesh != uv_mesh:
		uv_mesh = mesh
		doc.bind_mesh(mesh)
	gpu.clear()
	for img in doc.images: gpu.append(ImageTexture.create_from_image(img))
	select_channel(0)
	fit()

func select_channel(i: int) -> void:
	doc.channel = i
	channel.selected = i
	pick.visible = i == 0
	scalar.visible = i != 0
	flat.material.set_shader_parameter("scalar", i != 0)
	refresh()

func refresh() -> void:
	back.disabled = doc.history.is_empty()
	forward.disabled = doc.future.is_empty()
	if gpu.is_empty(): return
	flat.texture = gpu[doc.index()]
	layout()

func flush(i: int) -> void:
	gpu[i].update(doc.images[i])
	refresh()
	edited.emit()

func restore(redo: bool) -> void:
	if doc.undo(redo):
		select_channel(doc.channel)
		flush(doc.index())

func adjust() -> void:
	if gpu.is_empty(): return
	doc.adjust(sliders.hue.value, sliders.sat.value, sliders.val.value)
	sliders.hue.value = 0
	sliders.sat.value = 1
	sliders.val.value = 1
	select_channel(0)
	flush(0)

func reset() -> void:
	if gpu.is_empty(): return
	doc.reset_channel()
	flush(doc.index())

func fit() -> void:
	pan = Vector2.ZERO
	zoom = 1
	layout()

func layout() -> void:
	if gpu.is_empty() or board.size.y < 1: return
	var s := Vector2(doc.image().get_size())
	flat.size = s * minf(board.size.x/s.x,board.size.y/s.y) * zoom
	var limit := (flat.size-board.size).max(Vector2.ZERO)*.5
	pan = pan.clamp(-limit,limit)
	flat.position = (board.size-flat.size)*.5 + pan
	stats.text = "%d × %d   ·   %d %%" % [s.x, s.y, roundi(zoom*100)]
	overlay.queue_redraw()

func draw_guides() -> void:
	if gpu.is_empty(): return
	if grid.button_pressed and not doc.lines.is_empty():
		overlay.draw_set_transform(flat.position, 0, flat.size)
		overlay.draw_multiline(doc.lines, Color(1,.86,.54,.42), -1)
		overlay.draw_set_transform(Vector2.ZERO)
	if cursor.is_finite():
		var p := flat.position + cursor * flat.size
		var r := maxf(2, doc.radius * flat.size.x/doc.image().get_width())
		overlay.draw_arc(p,r,0,TAU,48,Color.BLACK,3)
		overlay.draw_arc(p,r,0,TAU,48,Color.WHITE,1)

func set_color(c: Color) -> void:
	if doc.channel == 0:
		pick.color = c
		doc.color = c
	else: scalar.value = c.v

func uv_input(e: InputEvent) -> void:
	if gpu.is_empty(): return
	if e is InputEventMouseButton:
		if e.button_index == MOUSE_BUTTON_MIDDLE: moving = e.pressed
		if e.pressed and e.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			var anchor: Vector2 = (e.position-flat.position)/flat.size
			zoom = clampf(zoom * (1.25 if e.button_index == MOUSE_BUTTON_WHEEL_UP else .8),1,32)
			layout()
			pan += e.position-flat.position-anchor*flat.size
			layout()
			board.accept_event()
			return
	if e is InputEventMouseMotion and moving:
		pan += e.relative
		layout()
		return
	if e is InputEventMouse:
		pointer(e, func(p): return (p-flat.position)/flat.size, false)

func pointer(e: InputEventMouse, uv_at: Callable, projected: bool) -> void:
	if gpu.is_empty(): return
	var uv: Vector2 = uv_at.call(e.position)
	if not Rect2(0,0,1,1).has_point(uv): uv = Vector2.INF
	cursor = uv
	overlay.queue_redraw()
	if e is InputEventMouseButton:
		if e.button_index != MOUSE_BUTTON_LEFT: return
		painting = false
		if not e.pressed or not uv.is_finite(): return
		if tool == 2 or e.alt_pressed:
			set_color(doc.sample(uv))
			return
		doc.mark()
		if tool == 3: doc.fill(uv)
		else:
			painting = true
			doc.stroke(uv,tool == 1,projected)
		last_screen = e.position
		flush(doc.index())
	elif e is InputEventMouseMotion and painting:
		if not e.button_mask & MOUSE_BUTTON_MASK_LEFT:
			painting = false
			return
		if projected:
			# Reprojeter les points intermédiaires pour franchir les coutures sans tracer à travers l’atlas.
			var count := clampi(ceili(last_screen.distance_to(e.position)/2.0),1,96)
			for i in range(1,count):
				doc.stroke(uv_at.call(last_screen.lerp(e.position,float(i)/count)),tool == 1,true)
		doc.stroke(uv,tool == 1,projected)
		last_screen = e.position
		flush(doc.index())
