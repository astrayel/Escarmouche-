extends Node
## Expérimentation solo. Les ordres et les positions sont communs au banc de mesure.
const CASES := ["front","plaine","pont"]
const LABELS := ["MASS_FRONT","MASS_PLAIN","MASS_BRIDGE"]
const COUNTS := [5000,10000,20000]
const LIMIT := 12000
var main: Node
var world: World3
var scenario: int
var count: int
var side_a: int
var battle_seed: int
var paused := true
var finished := false
var pause_button: Button
var stats: Label
var last_tick := -1
var plans := []
var journal := []
var roster: PackedInt32Array
var terrain: String
var orders_button: Button
var warning: Label
var territory: Label
var replay := false
var tape := PackedInt32Array()
var original_map := PackedByteArray()
var hint: Label
var soldier := -1
var picking := false
var bearing := 0.
var elevation := 0.
var step_clock := 0.
var reticle: Label
var field_bar: HBoxContainer
var last_sector := -1
var last_edit := -1
var started := false
var wide := false
var deploy := preload("res://scripts/mass_deploy.gd").new()

func _init(m: Node, index: int, n: int, s: int, a := -1, sides := PackedInt32Array(), path := "") -> void:
	main = m
	scenario = index
	count = n
	side_a = n/2 if a<0 else a
	battle_seed = s
	terrain = path
	roster = sides if not sides.is_empty() else PackedInt32Array([side_a,n-side_a])
	wide = terrain!="" or roster.size()>2 or roster[0]>25000 or roster[1]>25000
	for i in roster.size(): plans.append(PackedInt32Array([i]))

func _ready() -> void:
	Snd.quiet()
	var data := FileAccess.get_file_as_bytes(terrain) if terrain!="" else PackedByteArray()
	if not original_map.is_empty(): data = original_map
	original_map = data
	if (terrain!="" and data.is_empty()) or not main.core.mass_battle(CASES[scenario],roster,data,battle_seed,LIMIT):
		set_process(false)
		_back.call_deferred(true)
		return
	for spec in journal:
		if not main.core.mass_place(spec):
			set_process(false)
			_back.call_deferred(true)
			return
	world = World3.new(main.core)
	add_child(world)
	world.rebuild()
	_overview()
	var overlay := CanvasLayer.new()
	add_child(overlay)
	var panel := PanelContainer.new()
	panel.theme = App.theme
	overlay.add_child(deploy)
	deploy.setup(main.core,world,plans,scenario,wide,journal)
	overlay.add_child(panel)
	panel.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
	panel.position.y = 12
	var box := VBoxContainer.new()
	panel.add_child(box)
	var bar := HBoxContainer.new()
	box.add_child(bar)
	var title := tr(LABELS[scenario]) if terrain=="" else str(JSON.parse_string(ClassDB.class_call_static("Core","map_info",data)).name).left(24)
	bar.add_child(App.text(title+"  ·  "+str(count),16,App.GOLD,true))
	pause_button = App.button("START",_toggle,185)
	bar.add_child(pause_button)
	bar.add_child(App.choice(["× 0,25","× 0,5","× 1","× 2","× 4"],2,_speed,100))
	bar.add_child(App.button("MASS_WIDE",_overview))
	bar.add_child(App.button("MASS_NEAR",_closeup))
	orders_button = App.button("MASS_COMMANDS",_commands)
	orders_button.visible = false
	bar.add_child(orders_button)
	bar.add_child(App.button("MASS_RESET",_restart))
	bar.add_child(App.button("BACK",_back))
	stats = App.text("",16)
	stats.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(stats)
	warning = App.text("",15,Color("ffac86"))
	warning.visible = false
	box.add_child(warning)
	territory = App.text("",14,App.GOLD)
	territory.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(territory)
	field_bar = HBoxContainer.new()
	field_bar.alignment = BoxContainer.ALIGNMENT_CENTER
	field_bar.hide()
	box.add_child(field_bar)
	field_bar.add_child(App.button("MASS_EYES",_choose))
	field_bar.add_child(App.button("MASS_WATCH",_watch))
	reticle = App.text("+",24,Color.WHITE,true)
	reticle.mouse_filter = Control.MOUSE_FILTER_IGNORE
	overlay.add_child(reticle)
	reticle.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	reticle.hide()
	hint = App.text("MASS_HELP",13,App.DIM)
	hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(hint)
	if replay:
		if not main.core.mass_replay(tape):
			_back.call_deferred(true)
			return
		_toggle()
		hint.text = "MASS_VIEWING"

func _overview() -> void:
	_leave()
	world.dist = clampf(world.size.y*1.82,70,700)
	world.tilt = 0
	world.yaw = 0
	world.snap_cam(Vector3(world.size.x*.5,0,world.size.y*.55))

func _closeup() -> void:
	_leave()
	world.dist = 16
	world.tilt = -14
	world.yaw = -1.32
	if wide:
		var pos: Vector3 = main.core.mass_unit(deploy.first_index() if deploy.team else 0)
		if pos.x>=0: world.snap_cam(Vector3(pos.x,0,pos.z))
		return
	var x := 384.0
	if scenario == 0: x -= 12
	if scenario == 1: x -= maxf(40,120-main.core.mass_tick()*.145)
	if scenario == 0 and not deploy.saved[0].is_empty():
		var p: Dictionary = deploy.saved[0][deploy.active[0]]
		world.dist = clampf(p.depth*.055,16,42)
		var a: Array = p.corners[0]
		var b: Array = p.corners[1]
		var f := Vector2(p.forward[0],p.forward[1]).normalized()
		world.yaw = atan2(-f.x,-f.y)+.25
		world.snap_cam(Vector3((a[0]+b[0])*.005+f.x*4,0,(a[1]+b[1])*.005+f.y*4))
	else:
		world.snap_cam(Vector3(x,0,192))

func _speed(i: int) -> void:
	main.core.set_speed([.25,.5,1.,2.,4.][i])

func _commands() -> void:
	_leave()
	deploy.visible = not deploy.visible
	deploy._mode(deploy.tool.selected)

func _toggle() -> void:
	if finished: return
	if not started:
		started = true
		deploy.begin()
		orders_button.visible = not replay
		field_bar.show()
	if warning.visible: main.core.mass_resume()
	warning.hide()
	paused = not paused
	pause_button.text = "RESUME" if paused else "MASS_PAUSE"

func _watch() -> void:
	_restart(true)

func _restart(watch := false) -> void:
	var next: Node = get_script().new(main,scenario,count,battle_seed,side_a,roster,terrain)
	next.replay = watch
	next.original_map = original_map
	if watch: next.tape = tape if replay else main.core.mass_record()
	next.plans = plans.duplicate(true)
	next.journal = journal.duplicate(true)
	main.swap(next)

func _back(failed := false) -> void:
	main.menu()
	main.screen.mass_menu(scenario,count,battle_seed,side_a,roster,terrain,failed)

func _input(e: InputEvent) -> void:
	if get_viewport().gui_get_focus_owner() is LineEdit: return
	if e is InputEventKey and e.pressed and not e.echo and e.keycode in [KEY_ESCAPE,KEY_SPACE]:
		get_viewport().set_input_as_handled()
		if e.keycode==KEY_ESCAPE and (picking or soldier>=0): _leave()
		elif deploy.visible and deploy.start.is_finite(): deploy.cancel()
		elif e.keycode == KEY_ESCAPE: _back()
		else: _toggle()

func _unhandled_input(e: InputEvent) -> void:
	if not world: return
	if soldier>=0:
		if e is InputEventMouseMotion and e.button_mask & MOUSE_BUTTON_MASK_RIGHT:
			bearing -= e.relative.x*.004
			elevation = clampf(elevation-e.relative.y*.004,-1.25,1.25)
		elif e is InputEventMouseButton and e.pressed and e.button_index==MOUSE_BUTTON_LEFT and not replay and not finished:
			var cam := world.cam
			var hit: Dictionary = main.core.pick(cam.position,-cam.basis.z,false)
			if hit.t=="unit": _send(-6,Vector3.ZERO,int(hit.id)-65536)
		return
	if picking and e is InputEventMouseButton and e.pressed and e.button_index==MOUSE_BUTTON_LEFT:
		var point := world.ground(e.position)
		_enter(main.core.mass_nearest(point,clampf(world.dist*.012,1.,6.)))
		return
	if e is InputEventMouseButton and e.pressed and e.button_index in [MOUSE_BUTTON_WHEEL_UP,MOUSE_BUTTON_WHEEL_DOWN]:
		world.wheel(e)
	elif e is InputEventMouseMotion and e.button_mask & (MOUSE_BUTTON_MASK_RIGHT | MOUSE_BUTTON_MASK_MIDDLE):
		world.drag(e, bool(e.button_mask & MOUSE_BUTTON_MASK_MIDDLE))

func _process(dt: float) -> void:
	var core: Object = main.core
	if not paused:
		core.advance(dt)
		var slow: float = core.mass_slow()
		if slow>1000: _slow(slow)
	if soldier>=0: _follow(dt)
	elif not deploy.start.is_finite(): world.steer(dt,true,false)
	world.frame(dt,[] if paused else core.events())
	var tick: int = core.mass_tick()
	if tick/10!=last_sector or paused:
		last_sector = tick/10
		if tick!=last_tick or journal.size()!=last_edit: _sectors()
	if tick == last_tick: return
	last_tick = tick
	var alive: PackedInt32Array = core.mass_counts()
	var remaining := 0
	for i in roster.size():
		if alive[i]>0: remaining+=1
	if tick >= LIMIT or remaining<2:
		finished = true
		_sectors()
		orders_button.hide()
		deploy.hide()
		paused = true
		pause_button.disabled = true
		pause_button.text = "MASS_END"
	if roster.size()==2:
		stats.text = tr("MASS_SCORE") % [tick/1200,tick/20%60,alive[0],side_a-alive[0],alive[1],count-side_a-alive[1]]
		if scenario == 2 and not wide: stats.text += tr("MASS_CROSSED") % alive[2]
	else:
		var scores := PackedStringArray()
		for i in roster.size():
			var losses := roster[i]-alive[i]
			var loss_text := "  (−%d)" % losses if losses>0 else ""
			scores.append("%s  %d/%d" % [char(65+i),alive[i],roster[i]]+loss_text)
		stats.text = "%02d:%02d    " % [tick/1200,tick/20%60]+"     ".join(scores.slice(0,4))
		if scores.size()>4: stats.text += "\n"+"     ".join(scores.slice(4))

func _slow(ms: float) -> void:
	paused = true
	pause_button.text = "RESUME"
	warning.text = tr("MASS_SLOW") % (ms*.001)
	warning.show()

func _sectors() -> void:
	last_edit = journal.size()
	var cells: PackedInt32Array = main.core.mass_sectors()
	var names := PackedStringArray()
	for i in roster.size(): names.append("%s %d" % [char(65+i),cells[i]])
	territory.text = tr("MASS_TERRAIN") % ["   ".join(names),cells[-2],cells[-1]]

func _choose() -> void:
	if soldier>=0 or picking:
		_leave()
		return
	deploy.cancel()
	deploy.hide()
	picking = true
	hint.text = "MASS_CHOOSE"

func _enter(index: int) -> void:
	var pose: PackedFloat32Array = main.core.mass_eyes(index)
	if pose.is_empty():
		hint.text = "MASS_CHOOSE"
		return
	soldier = index
	picking = false
	bearing = atan2(-pose[3],-pose[4])
	elevation = 0.
	step_clock = 0.
	world.env.background_mode = Environment.BG_SKY
	world.cam.fov = 70.
	get_viewport().gui_release_focus()
	world.cam.near = .08
	reticle.show()
	_follow(0.)

func _leave() -> void:
	if not picking and soldier<0: return
	picking = false
	soldier = -1
	main.core.mass_eyes(-1)
	world.eye_view = null
	world.env.background_mode = Environment.BG_COLOR
	world.cam.fov = 34.
	world.cam.near = .5
	reticle.hide()
	hint.text = "MASS_VIEWING" if replay else "MASS_HELP"

func _send(op: int, point: Vector3, victim := 0) -> void:
	var x := clampi(roundi(point.x*100),0,world.size.x*100-1)
	var z := clampi(roundi(point.z*100),0,world.size.y*100-1)
	main.core.mass_order(PackedInt32Array([op,soldier,soldier+1,x,z,victim]))

func _follow(dt: float) -> void:
	var pose: PackedFloat32Array = main.core.mass_eyes(soldier)
	if pose.is_empty():
		_leave()
		return
	var pos := Vector3(pose[0],pose[1],pose[2])
	var facing := Basis(Vector3.UP,bearing)
	var eye := pos+Vector3.UP*1.58
	if world.eye_view!=null:
		eye = world.cam.position.lerp(eye,1.-exp(-dt*30.))
	world.eye_view = Transform3D(facing*Basis(Vector3.RIGHT,elevation),eye)
	hint.text = "%s  ·  %d %%    " % [char(65+int(pose[6])),roundi(pose[5]*100)] + tr("MASS_VIEWING" if replay or finished else "MASS_WALK")
	if replay or paused or finished: return
	step_clock -= dt
	var movement := Vector2(int(Input.is_key_pressed(KEY_RIGHT))-int(Input.is_key_pressed(KEY_LEFT)),
		int(Input.is_key_pressed(KEY_DOWN))-int(Input.is_key_pressed(KEY_UP))).normalized()
	if step_clock<=0. and not movement.is_zero_approx():
		_send(-4,pos+facing*Vector3(movement.x,0,movement.y)*1.5)
		step_clock = .15
