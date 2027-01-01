extends Control
## Préparation des deux camps. Seul le moteur valide et applique les positions.
const PITCH := [80,100,125,150,175,200,250,300]
const COLORS := [Color("64c7ff"),Color("ff8870")]
var core: Object
var world: World3
var plans: Array
var history := []
var team: OptionButton
var spacing: OptionButton
var flip: CheckButton
var attack: CheckButton
var undo: Button
var reset: Button
var info: Label
var panel := PanelContainer.new()
var start := Vector3.INF
var end := Vector3.INF
var preview := {}
var saved := [{},{}]
var camera_last := Transform3D()

func setup(engine: Object, scene: World3, orders: Array, front: bool) -> void:
	core = engine
	world = scene
	plans = orders
	theme = App.theme
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(panel)
	panel.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
	panel.grow_vertical = Control.GROW_DIRECTION_BEGIN
	panel.offset_top = -16
	panel.offset_bottom = -16
	var box := VBoxContainer.new()
	panel.add_child(box)
	var row := HBoxContainer.new()
	box.add_child(row)
	team = App.choice(["MASS_A","MASS_B"],0,func(_i): _select(),128)
	row.add_child(team)
	row.add_child(App.text("MASS_SPACING",15,App.DIM))
	spacing = App.choice(PITCH.map(func(cm): return "%.2f m" % (cm*.01)),3,_change,105)
	row.add_child(spacing)
	flip = App.check("MASS_FLIP",false,_change)
	row.add_child(flip)
	attack = App.check("MASS_ADVANCE",false,_change)
	row.add_child(attack)
	attack.visible = front
	undo = App.button("MASS_UNDO",_undo)
	row.add_child(undo)
	reset = App.button("MASS_DEFAULT",_reset)
	row.add_child(reset)
	info = App.text("",15,App.INK)
	info.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(info)
	for i in 2:
		if plans[i].size() > 1: saved[i] = _outline(plans[i])
	_select()

func _outline(spec: PackedInt32Array) -> Dictionary:
	return JSON.parse_string(core.mass_outline(spec))

func _select() -> void:
	var p: PackedInt32Array = plans[team.selected]
	team.modulate = COLORS[team.selected]
	spacing.select(PITCH.find(p[5]) if p.size()>1 else 3)
	flip.set_pressed_no_signal(p.size()>1 and p[6]!=0)
	attack.set_pressed_no_signal(p.size()>1 and p[7]!=0)
	reset.disabled = p.size()==1
	undo.disabled = history.is_empty()
	cancel()

func _change(_value: Variant) -> void:
	var p: PackedInt32Array = plans[team.selected].duplicate()
	if p.size() == 1: return
	p[5] = PITCH[spacing.selected]
	p[6] = int(flip.button_pressed)
	p[7] = int(attack.button_pressed)
	if not _commit(p):
		_select()
		_message("MASS_OUT",true)

func _commit(p: PackedInt32Array) -> bool:
	if not core.mass_place(p): return false
	history.append(plans[p[0]])
	if history.size() > 64: history.pop_front()
	plans[p[0]] = p
	saved[p[0]] = _outline(p) if p.size()>1 else {}
	_select()
	return true

func _reset() -> void:
	_commit(PackedInt32Array([team.selected]))

func _undo() -> void:
	if history.is_empty(): return
	var p: PackedInt32Array = history.back()
	if core.mass_place(p):
		history.pop_back()
		team.select(p[0])
		plans[p[0]] = p
		saved[p[0]] = _outline(p) if p.size()>1 else {}
		_select()

func _message(label: String, error := false) -> void:
	info.text = label
	info.modulate = Color("ff9c82") if error else Color.WHITE

func _details(p: Dictionary) -> String:
	return tr("MASS_RANKS") % [int(p.cols),int(p.rows)]

func cancel() -> void:
	start = Vector3.INF
	end = Vector3.INF
	preview = {}
	var p: Dictionary = saved[team.selected]
	_message(tr("MASS_DRAW") if p.is_empty() else _details(p)+"    ·    "+tr("MASS_REDRAW"))
	queue_redraw()

func _spec() -> PackedInt32Array:
	return PackedInt32Array([team.selected,roundi(start.x*100),roundi(start.z*100),
		roundi(end.x*100),roundi(end.z*100),PITCH[spacing.selected],int(flip.button_pressed),int(attack.button_pressed)])

func _drag(pos: Vector2, release: bool) -> void:
	end = world.ground(pos)
	preview = {} if end.y < -100 else _outline(_spec())
	var error := ""
	if end.y < -100 or get_viewport().gui_get_hovered_control() != null:
		error = "MASS_OUT"
	elif preview.is_empty(): error = "MASS_SHORT"
	elif not preview.valid: error = "MASS_OUT"
	if release:
		if error.is_empty() and _commit(_spec()): return
		cancel()
		_message(error if error else "MASS_OUT",true)
	else:
		_message(error if error else _details(preview),not error.is_empty())
		queue_redraw()

func _input(e: InputEvent) -> void:
	if not visible: return
	if e is InputEventKey and e.pressed and not e.echo and e.ctrl_pressed and e.keycode == KEY_Z:
		_undo()
		get_viewport().set_input_as_handled()
	if not start.is_finite(): return
	if e is InputEventMouseMotion:
		_drag(e.position,false)
	elif e is InputEventMouseButton:
		if e.button_index == MOUSE_BUTTON_LEFT and not e.pressed: _drag(e.position,true)
		elif e.button_index == MOUSE_BUTTON_RIGHT and e.pressed: cancel()
	else: return
	get_viewport().set_input_as_handled()

func _unhandled_input(e: InputEvent) -> void:
	if visible and e is InputEventMouseButton and e.button_index == MOUSE_BUTTON_LEFT and e.pressed:
		var hit := world.ground(e.position)
		if hit.y < -100:
			_message("MASS_OUT",true)
			return
		start = hit
		end = hit
		get_viewport().set_input_as_handled()

func _process(_dt: float) -> void:
	if visible and world.cam.global_transform != camera_last:
		camera_last = world.cam.global_transform
		queue_redraw()

func _project(p: Array) -> Vector2:
	var point := Vector3(p[0]*.01,0,p[1]*.01)
	if world.cam.is_position_behind(point): return Vector2.INF
	return world.cam.unproject_position(point)

func _shape(p: Dictionary, color: Color) -> void:
	if p.is_empty(): return
	var points := PackedVector2Array()
	for corner in p.corners:
		var q := _project(corner)
		if not q.is_finite(): return
		points.append(q)
	if not p.valid: color = Color("ff4136")
	if p.rows>1 and absf((points[1]-points[0]).cross(points[3]-points[0])) > 1:
		draw_colored_polygon(points,Color(color,.16))
	points.append(points[0])
	draw_polyline(points,color,1.5,true)
	draw_line(points[0],points[1],color,4,true)
	var a: Array = p.corners[0]
	var b: Array = p.corners[1]
	var mid := Vector2(a[0]+b[0],a[1]+b[1])*.5
	var ahead := mid + Vector2(p.forward[0],p.forward[1]).normalized()*500
	var anchor := _project([mid.x,mid.y])
	var target := _project([ahead.x,ahead.y])
	if not target.is_finite() or not anchor.is_finite(): return
	var d := (target-anchor).normalized()
	var tip := anchor+d*38
	draw_line(anchor,tip,color,4,true)
	draw_colored_polygon(PackedVector2Array([tip+d*6,tip-d*8+d.orthogonal()*8,tip-d*8-d.orthogonal()*8]),color)

func _draw() -> void:
	if not team: return
	var a := _project([38400,0])
	var b := _project([38400,38400])
	if a.is_finite() and b.is_finite(): draw_dashed_line(a,b,Color(1,1,1,.6),1.5,9)
	for i in 2:
		_shape(preview if i==team.selected and start.is_finite() else saved[i],COLORS[i])
