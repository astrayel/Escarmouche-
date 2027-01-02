extends Control
## Préparation des deux camps. Seul le moteur valide et applique les positions.
const PITCH := [80,100,125,150,175,200,250,300,350,400,450,500,600]
const STRIDE := 9
const KINDS := [1,0,2,3,4,5,6,17,18,19,7,8,10,20,9,21,13,14,15,16,23,22]
const NAMES := ["U_rifle","U_sabre","U_smg","U_lmg","U_sniper","U_grenadier","U_sapper","U_flamer","U_officer","U_medic",
	"U_cav_sabre","U_cav_rifle","U_acar","U_ltank","U_tank","U_htank","U_mortar","U_gun","U_atgun","U_hmg","U_flak","U_sidecar"]
var colors := [Color("64c7ff"),Color("ff8870")]
var journal: Array
var wide := false
var live := false
var tool: OptionButton
var edit_row: HBoxContainer
var command_row: HBoxContainer
var directive: OptionButton
var individual: OptionButton
var selected := -1
var target := Vector3.INF
var cursor := []
var last_marker := Vector3.INF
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

func setup(engine: Object, scene: World3, orders: Array, mode: int, free: bool, logbook: Array) -> void:
	core = engine
	world = scene
	plans = orders
	scenario = mode
	wide = free
	journal = logbook
	for i in plans.size():
		if i>=2:
			colors.append(core.color_of(i))
			saved.append([])
			active.append(0)
		cursor.append(0)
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
	team = App.choice(range(plans.size()).map(func(i): return tr("MASS_CAMP") % char(65+i)),0,func(_i): _select(),112)
	tool = App.choice(["MASS_FORM","MASS_SINGLE","MASS_UNIT_ORDER","MASS_GROUP_ORDER"],0,_mode,175)
	row.add_child(tool)
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.add_child(team)
	division = App.choice(range(1,9),0,_split,70)
	division.tooltip_text = "MASS_SPLIT_HELP"
	row.add_child(division)
	group = App.choice(["A1"],0,_pick,180)
	row.add_child(group)
	row.add_child(App.button("MASS_CENTER",_center))
	undo = App.button("MASS_UNDO",_undo)
	row.add_child(undo)
	reset = App.button("MASS_DEFAULT",_reset)
	row.add_child(reset)
	row = HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	box.add_child(row)
	edit_row = row
	row.add_child(App.text("MASS_SPACING",15,App.DIM))
	spacing = App.choice(PITCH.map(func(cm): return "%.2f m" % (cm*.01)),3,_change,105)
	row.add_child(spacing)
	flip = App.check("MASS_FLIP",false,_change)
	row.add_child(flip)
	kind = App.choice(NAMES,0,_change,220)
	row.add_child(kind)
	order = App.choice(["MASS_AUTO","MASS_ADVANCE","MASS_MOVE","MASS_HOLD","MASS_HUNT"],0,_change,220)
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
	command_row = HBoxContainer.new()
	command_row.alignment = BoxContainer.ALIGNMENT_CENTER
	box.add_child(command_row)
	individual = App.choice(NAMES,0,func(_i): pass,225)
	command_row.add_child(individual)
	directive = App.choice(["MASS_DEFEND","MASS_ASSAULT","MASS_GOTO","MASS_HUNT"],1,func(_i): _hint(),240)
	command_row.add_child(directive)
	info = App.text("",15,App.INK)
	info.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(info)
	for i in plans.size(): _refresh(i)
	_select()

func first_index() -> int:
	var t := team.selected
	var offset := 0
	for i in t: offset += totals[i]
	for i in active[t]: offset += plans[t][i*STRIDE+9]
	return offset

func _amount() -> int:
	var t := team.selected
	return totals[t] if plans[t].size()==1 else plans[t][active[t]*STRIDE+9]

func _center() -> void:
	var pos: Vector3 = core.mass_unit(selected if selected>=0 else first_index())
	if pos.x<0: return
	world.dist = 85.
	world.snap_cam(Vector3(pos.x,0,pos.z))

func begin() -> void:
	live = true
	tool.set_item_disabled(0,true)
	tool.set_item_disabled(1,true)
	tool.select(2)
	_mode(2)
	hide()

func _mode(index: int) -> void:
	tool.select(index)
	selected = -1
	target = Vector3.INF
	cancel()
	edit_row.visible = index==0
	transfer.visible = index==0 and saved[team.selected].size()>1
	command_row.visible = index!=0
	individual.visible = index==1
	directive.visible = index>=2
	division.visible = index==0
	division.tooltip_text = tr("MASS_GROUPS")+" · "+tr("MASS_SPLIT_HELP")
	undo.visible = not live
	reset.visible = not live
	group.visible = index!=2
	_hint()

func _hint() -> void:
	match tool.selected:
		1: _message(tr("MASS_PLACE_HELP") % [int(cursor[team.selected])%_amount()+1,_amount()])
		2: _message(tr("MASS_PICK") if selected<0 else tr("MASS_DEST") % (selected+1))
		3: _message(tr("MASS_GROUP_DEST") % _tag(team.selected,active[team.selected]))
	queue_redraw()

func _control(hit: Vector3) -> void:
	var t := team.selected
	var first := first_index()
	var limit := first+_amount()
	var op := -2-directive.selected
	if tool.selected==1:
		if selected<0:
			var picked: int = core.mass_nearest(hit,.65)
			if picked>=first and picked<limit:
				selected = picked
				var pos: Vector3 = core.mass_unit(selected)
				individual.select(KINDS.find(int(pos.y)))
				_message(tr("MASS_DEST") % (selected+1))
				queue_redraw()
				return
		first = selected if selected>=0 else first+int(cursor[t])%_amount()
		limit = first+1
		op = -1
	elif tool.selected==2:
		if selected<0:
			selected = core.mass_nearest(hit,clampf(world.dist*.012,1.,6.))
			if selected<0:
				_message("MASS_MISS",true)
				return
			var owner := 0
			var local := selected
			while local>=totals[owner]:
				local -= totals[owner]
				owner+=1
			var picked := selected
			team.select(owner)
			_select()
			selected = picked
			_hint()
			if op!=-5: return
		first = selected
		limit = first+1
	var spec := PackedInt32Array([op,first,limit,roundi(hit.x*100),roundi(hit.z*100),KINDS[individual.selected]])
	var ok: bool = core.mass_order(spec) if live else core.mass_place(spec)
	if not ok:
		_message("MASS_BLOCKED",true)
		return
	if not live:
		_record(spec,team.selected)
		undo.disabled = false
	target = hit
	if op==-1:
		if selected<0: cursor[t] = (int(cursor[t])+1)%_amount()
		selected = -1
		_hint()
	else:
		selected = -1
		_message("MASS_SENT")
	queue_redraw()

func _record(spec: PackedInt32Array,t: int) -> void:
	journal.append(spec)
	history.append([plans[t],active[t],cursor[t]])
	if history.size()>64: history.pop_front()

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
		if wide:
			spec.append_array(PackedInt32Array([0,0,0,0,150,0,0,1,total/count+int(i<total%count)]))
			continue
		var center := 4200+roundi((i+.5)*30000/count)
		var half := (floori(200.0/count)-1)*75
		spec.append_array(PackedInt32Array([x,center-half,x,center+half,150,0,0,1,total/count+int(i<total%count)]))
	return spec

func _editable(t: int) -> PackedInt32Array:
	return _defaults(t,1) if plans[t].size()==1 else plans[t].duplicate()

func _tag(t: int, i: int) -> String:
	return char(65+t)+str(i+1)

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
	team.modulate = colors[t]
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
	_mode(tool.selected)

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
	_record(p,t)
	cursor[t] = 0
	_apply_plan(p,active[t] if index<0 else index)
	return true

func _reset() -> void:
	_commit(PackedInt32Array([team.selected]),0)

func _undo() -> void:
	if live or history.is_empty(): return
	if not core.mass_place(PackedInt32Array()): return
	journal.pop_back()
	for action in journal:
		if not core.mass_place(action):
			_message("MASS_BLOCKED",true)
			return
	var entry: Array = history.pop_back()
	cursor[entry[0][0]] = entry[2]
	_apply_plan(entry[0],entry[1])

func _message(label: String, error := false) -> void:
	info.text = label
	info.modulate = Color("ff9c82") if error else Color.WHITE

func _details(p: Dictionary) -> String:
	if p.get("automatic",false): return tr("MASS_SCATTER")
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
		_message(error if error else "MASS_BLOCKED",true)
	else:
		_message(error if error else _details(preview),not error.is_empty())
		queue_redraw()

func _input(e: InputEvent) -> void:
	if not visible: return
	if tool.selected!=0 and e is InputEventMouseButton and e.pressed and e.button_index==MOUSE_BUTTON_RIGHT:
		selected = -1
		target = Vector3.INF
		_hint()
		get_viewport().set_input_as_handled()
		return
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
		if tool.selected!=0:
			var aim := world.ground(e.position)
			if aim.y>=-100: _control(aim)
			get_viewport().set_input_as_handled()
			return
		var idx := 0
		for t in plans.size():
			if wide and saved[t].is_empty():
				var home: Vector3 = core.mass_unit(idx)
				var screen := _project([home.x*100,home.z*100])
				if screen.is_finite() and Rect2(screen-Vector2(29,13),Vector2(58,26)).has_point(e.position):
					team.select(t)
					_pick(0)
					get_viewport().set_input_as_handled()
					return
			idx += totals[t]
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
	if visible and selected>=0:
		var marker: Vector3 = core.mass_unit(selected)
		if marker!=last_marker:
			last_marker = marker
			queue_redraw()
	if visible and world.cam.global_transform != camera_last:
		camera_last = world.cam.global_transform
		queue_redraw()

func _project(p: Array) -> Vector2:
	var point := Vector3(p[0]*.01,0,p[1]*.01)
	if wide: point.y = core.ground_y(point.x,point.z)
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
	if not p.automatic and p.size>1:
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
	if tool.selected!=0:
		var pos: Vector3 = core.mass_unit(selected) if selected>=0 else Vector3(-1,-1,-1)
		if pos.x>=0:
			var screen := _project([pos.x*100,pos.z*100])
			if screen.is_finite(): draw_arc(screen,16,0,TAU,32,Color.GOLD,3,true)
		if target.is_finite():
			var dest := _project([target.x*100,target.z*100])
			if dest.is_finite(): draw_arc(dest,11,0,TAU,24,Color.WHITE,2,true)
		return
	var a := _project([38400,0])
	var b := _project([38400,38400])
	if not wide and a.is_finite() and b.is_finite(): draw_dashed_line(a,b,Color(1,1,1,.6),1.5,9)
	for i in plans.size():
		if wide and saved[i].is_empty() and not (i==team.selected and start.is_finite()):
			var idx := 0
			for c in i: idx += totals[c]
			var home: Vector3 = core.mass_unit(idx)
			var screen := _project([home.x*100,home.z*100])
			if screen.is_finite():
				draw_rect(Rect2(screen-Vector2(29,13),Vector2(58,26)),Color("101823"))
				draw_string(ThemeDB.fallback_font,screen+Vector2(-29,6),_tag(i,0),HORIZONTAL_ALIGNMENT_CENTER,58,16,colors[i])
		for j in maxi(1,saved[i].size()):
			var selected: bool = i==team.selected and j==active[i]
			if selected and start.is_finite():
				_shape(preview,colors[i],_tag(i,j),true)
			elif j<saved[i].size():
				_shape(saved[i][j],colors[i],_tag(i,j),selected)
