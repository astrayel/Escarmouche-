extends Control
## Préparation des deux camps. Seul le moteur valide et applique les positions.
const PITCH := [80,100,125,150,175,200,250,300,350,400,450,500,600]
const STRIDE := 9
const KINDS := [1,0,2,3,4,5,6,17,18,19,7,8,10,20,9,21,13,14,15,16,23,22]
const NAMES := ["U_rifle","U_sabre","U_smg","U_lmg","U_sniper","U_grenadier","U_sapper","U_flamer","U_officer","U_medic",
	"U_cav_sabre","U_cav_rifle","U_acar","U_ltank","U_tank","U_htank","U_mortar","U_gun","U_atgun","U_hmg","U_flak","U_sidecar"]
const COLORS := [Color("64c7ff"),Color("ff8870")]
var core: Object
var world: World3
var plans: Array
var history := []
var team: OptionButton
var spacing: OptionButton
var flip: CheckButton
var order: OptionButton
var kind: OptionButton
var totals: PackedInt32Array
var strength: SpinBox
var partner: OptionButton
var transfer: HBoxContainer
var undo: Button
var reset: Button
var info: Label
var panel := PanelContainer.new()
var start := Vector3.INF
var end := Vector3.INF
var preview := {}
var saved := [[],[]]
var active := [0,0]
var division: OptionButton
var group: OptionButton
var scenario: int
var camera_last := Transform3D()

func setup(engine: Object, scene: World3, orders: Array, mode: int) -> void:
	core = engine
	world = scene
	plans = orders
	scenario = mode
	totals = core.mass_counts()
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
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.add_child(team)
	row.add_child(App.text("MASS_GROUPS",15,App.DIM))
	division = App.choice(range(1,9),0,_split,70)
	division.tooltip_text = "MASS_SPLIT_HELP"
	row.add_child(division)
	group = App.choice(["A1"],0,_pick,180)
	row.add_child(group)
	undo = App.button("MASS_UNDO",_undo)
	row.add_child(undo)
	reset = App.button("MASS_DEFAULT",_reset)
	row.add_child(reset)
	row = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	box.add_child(row)
	row.add_child(App.text("MASS_SPACING",15,App.DIM))
	spacing = App.choice(PITCH.map(func(cm): return "%.2f m" % (cm*.01)),3,_change,105)
	row.add_child(spacing)
	flip = App.check("MASS_FLIP",false,_change)
	row.add_child(flip)
	kind = App.choice(NAMES,0,_change,220)
	row.add_child(kind)
	order = App.choice(["MASS_AUTO","MASS_ADVANCE","MASS_MOVE","MASS_HOLD"],0,_change,220)
	row.add_child(order)
	transfer = HBoxContainer.new()
	transfer.alignment = BoxContainer.ALIGNMENT_CENTER
	box.add_child(transfer)
	transfer.add_child(App.text("MASS_STRENGTH",15,App.DIM))
	strength = SpinBox.new()
	strength.min_value = 1
	strength.max_value = maxi(totals[0],totals[1])
	strength.custom_minimum_size.x = 115
	transfer.add_child(strength)
	transfer.add_child(App.text("MASS_PAIR",15,App.DIM))
	partner = App.choice(["A2"],0,_limit,155)
	transfer.add_child(partner)
	transfer.add_child(App.button("MASS_APPLY",_transfer))
	info = App.text("",15,App.INK)
	info.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(info)
	for i in 2: _refresh(i)
	_select()

func _outline(spec: PackedInt32Array, index: int) -> Dictionary:
	return JSON.parse_string(core.mass_outline(spec,index))

func _refresh(t: int) -> void:
	saved[t] = []
	for i in range((plans[t].size()-1)/STRIDE):
		saved[t].append(_outline(plans[t],i))

func _pick(index: int) -> void:
	active[team.selected] = index
	_select()

func _split(index: int) -> void:
	var t := team.selected
	if index == 0:
		_reset()
		return
	var spec := _defaults(t,index+1)
	if not _commit(spec,0):
		_select()
		_message("MASS_OUT",true)

func _defaults(t: int, count: int) -> PackedInt32Array:
	var total := totals[t]
	var spec := PackedInt32Array([t])
	var x := 38400 + (1 if t else -1) * ([1600,12000,12000][scenario] as int)
	if scenario == 2 and t == 0: x = 37400
	for i in count:
		var center := 4200+roundi((i+.5)*30000/count)
		var half := (floori(200.0/count)-1)*75
		spec.append_array(PackedInt32Array([x,center-half,x,center+half,150,0,0,1,total/count+int(i<total%count)]))
	return spec

func _editable(t: int) -> PackedInt32Array:
	return _defaults(t,1) if plans[t].size()==1 else plans[t].duplicate()

func _tag(t: int, i: int) -> String:
	return ("B" if t else "A")+str(i+1)

func _select() -> void:
	var t := team.selected
	var p: PackedInt32Array = plans[t]
	var count := maxi(1,saved[t].size())
	for i in division.item_count: division.set_item_disabled(i,i>=totals[t])
	division.select(count-1)
	group.clear()
	partner.clear()
	transfer.visible = count>1
	for i in count:
		var label := _tag(t,i)
		label += "  ·  "+str(p[i*STRIDE+9] if p.size()>1 else totals[t])
		if i!=active[t]: partner.add_item(label,i)
		group.add_item(label)
	group.select(active[t])
	group.disabled = count == 1
	var k: int = active[t]*STRIDE
	team.modulate = COLORS[t]
	spacing.select(PITCH.find(p[k+5]) if p.size()>1 else 3)
	flip.set_pressed_no_signal(p.size()>1 and p[k+6]!=0)
	order.select(p[k+7] if p.size()>1 else 0)
	kind.select(KINDS.find(p[k+8]) if p.size()>1 else 0)
	var min_pitch := _minimum()
	for i in PITCH.size(): spacing.set_item_disabled(i,PITCH[i]<min_pitch)
	if count>1:
		partner.select(0)
		_limit(0)
		strength.value = p[k+9]
	reset.disabled = p.size()==1
	undo.disabled = history.is_empty()
	cancel()

func _limit(_index: int) -> void:
	var t := team.selected
	var other := partner.get_selected_id()
	if other>=0:
		strength.max_value = plans[t][active[t]*STRIDE+9]+plans[t][other*STRIDE+9]-1

func _transfer() -> void:
	var t := team.selected
	var p := _editable(t)
	var other := partner.get_selected_id()
	if other<0 or other==active[t]: return
	strength.apply()
	var a: int = active[t]*STRIDE+9
	var b := other*STRIDE+9
	var delta := int(strength.value)-p[a]
	if delta==0: return
	p[a] += delta
	p[b] -= delta
	if not _commit(p):
		_select()
		_message("MASS_TRANSFER_ERROR",true)

func _minimum() -> int:
	return 2*int(Rules.units[KINDS[kind.selected]].radius)+4

func _change(_value: Variant) -> void:
	var minimum := _minimum()
	if PITCH[spacing.selected]<minimum:
		for i in PITCH.size():
			if PITCH[i]>=minimum:
				spacing.select(i)
				break
	var p := _editable(team.selected)
	var k: int = active[team.selected]*STRIDE
	p[k+5] = PITCH[spacing.selected]
	p[k+6] = int(flip.button_pressed)
	p[k+7] = order.selected
	p[k+8] = KINDS[kind.selected]
	if not _commit(p):
		_select()
		_message("MASS_CONFLICT" if _outline(p,active[p[0]]).get("conflict",false) else "MASS_FIT",true)

func _apply_plan(p: PackedInt32Array, index: int) -> void:
	var t := p[0]
	plans[t] = p
	active[t] = index
	team.select(t)
	_refresh(t)
	_select()

func _commit(p: PackedInt32Array, index := -1) -> bool:
	if not core.mass_place(p): return false
	var t := p[0]
	history.append([plans[t],active[t]])
	if history.size() > 64: history.pop_front()
	_apply_plan(p,active[t] if index<0 else index)
	return true

func _reset() -> void:
	_commit(PackedInt32Array([team.selected]),0)

func _undo() -> void:
	if history.is_empty(): return
	var entry: Array = history.back()
	if core.mass_place(entry[0]):
		history.pop_back()
		_apply_plan(entry[0],entry[1])

func _message(label: String, error := false) -> void:
	info.text = label
	info.modulate = Color("ff9c82") if error else Color.WHITE

func _details(p: Dictionary) -> String:
	return tr("MASS_RANKS") % [int(p.cols),int(p.rows)] + ("  ·  "+tr("MASS_DEPTH") % (p.depth*.01) if p.rows>1 and p.depth>150 else "")

func cancel() -> void:
	start = Vector3.INF
	end = Vector3.INF
	preview = {}
	var t := team.selected
	var p: Dictionary = {} if saved[t].is_empty() else saved[t][active[t]]
	_message(tr("MASS_DRAW") if p.is_empty() else _details(p)+"    ·    "+tr("MASS_REDRAW"))
	queue_redraw()

func _spec() -> PackedInt32Array:
	var t := team.selected
	var spec := _editable(t)
	var segment := [roundi(start.x*100),roundi(start.z*100),
		roundi(end.x*100),roundi(end.z*100),PITCH[spacing.selected],int(flip.button_pressed),order.selected,KINDS[kind.selected]]
	for j in 8: spec[1+active[t]*STRIDE+j] = segment[j]
	return spec

func _drag(pos: Vector2, release: bool) -> void:
	end = world.ground(pos)
	preview = {} if end.y < -100 else _outline(_spec(),active[team.selected])
	var error := ""
	if end.y < -100 or get_viewport().gui_get_hovered_control() != null:
		error = "MASS_OUT"
	elif preview.is_empty(): error = "MASS_SHORT"
	elif preview.conflict: error = "MASS_CONFLICT"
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
		for t in 2:
			for i in saved[t].size():
				var rect := _badge(saved[t][i])
				if rect.has_point(e.position):
					team.select(t)
					_pick(i)
					get_viewport().set_input_as_handled()
					return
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

func _badge(p: Dictionary) -> Rect2:
	var a := _project(p.corners[0])
	var b := _project(p.corners[2])
	if not a.is_finite() or not b.is_finite(): return Rect2()
	return Rect2((a+b)*.5-Vector2(27,21),Vector2(54,42))

func _shape(p: Dictionary, color: Color, label: String, selected: bool) -> void:
	if p.is_empty(): return
	var points := PackedVector2Array()
	for corner in p.corners:
		var q := _project(corner)
		if not q.is_finite(): return
		points.append(q)
	if not p.valid: color = Color("ff4136")
	elif not selected: color = Color(color,.65)
	if p.rows>1 and absf((points[1]-points[0]).cross(points[3]-points[0])) > 1:
		draw_colored_polygon(points,Color(color,.16))
	points.append(points[0])
	draw_polyline(points,color,1.5,true)
	draw_line(points[0],points[1],color,5 if selected else 2,true)
	var rect := _badge(p)
	draw_rect(rect,Color("101823"))
	draw_rect(rect,color,false,2 if selected else 1)
	draw_string(ThemeDB.fallback_font,rect.position+Vector2(0,18),label,HORIZONTAL_ALIGNMENT_CENTER,54,16,color)
	draw_string(ThemeDB.fallback_font,rect.position+Vector2(0,35),str(int(p.size)),HORIZONTAL_ALIGNMENT_CENTER,54,14,Color.WHITE)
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
		for j in maxi(1,saved[i].size()):
			var selected: bool = i==team.selected and j==active[i]
			if selected and start.is_finite():
				_shape(preview,COLORS[i],_tag(i,j),true)
			elif j<saved[i].size():
				_shape(saved[i][j],COLORS[i],_tag(i,j),selected)
