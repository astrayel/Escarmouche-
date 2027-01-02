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
var plans := [PackedInt32Array([0]),PackedInt32Array([1])]
var deploy := preload("res://scripts/mass_deploy.gd").new()

func _init(m: Node, index: int, n: int, s: int, a := -1) -> void:
	main = m
	scenario = index
	count = n
	side_a = n/2 if a<0 else a
	battle_seed = s

func _ready() -> void:
	Snd.quiet()
	if not main.core.mass_sides(CASES[scenario],side_a,count-side_a,battle_seed,LIMIT):
		set_process(false)
		main.menu.call_deferred("ERR_START")
		return
	for spec in plans:
		if spec.size() > 1: main.core.mass_place(spec)
	world = World3.new(main.core)
	add_child(world)
	world.rebuild()
	_overview()
	var overlay := CanvasLayer.new()
	add_child(overlay)
	var panel := PanelContainer.new()
	panel.theme = App.theme
	overlay.add_child(deploy)
	deploy.setup(main.core,world,plans,scenario)
	overlay.add_child(panel)
	panel.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
	panel.position.y = 12
	var box := VBoxContainer.new()
	panel.add_child(box)
	var bar := HBoxContainer.new()
	box.add_child(bar)
	bar.add_child(App.text(tr(LABELS[scenario])+"  ·  "+str(count),18,App.GOLD,true))
	pause_button = App.button("START",_toggle,185)
	bar.add_child(pause_button)
	bar.add_child(App.choice(["× 0,25","× 0,5","× 1","× 2","× 4"],2,_speed,100))
	bar.add_child(App.button("MASS_WIDE",_overview))
	bar.add_child(App.button("MASS_NEAR",_closeup))
	bar.add_child(App.button("MASS_RESET",_restart))
	bar.add_child(App.button("BACK",_back))
	stats = App.text("",16)
	stats.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(stats)
	var hint := App.text("MASS_HELP",13,App.DIM)
	hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(hint)

func _overview() -> void:
	world.dist = 700
	world.tilt = 0
	world.yaw = 0
	world.snap_cam(Vector3(384,0,212))

func _closeup() -> void:
	world.dist = 16
	world.tilt = -14
	world.yaw = -1.32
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

func _toggle() -> void:
	if finished: return
	if deploy.visible:
		deploy.cancel()
		deploy.hide()
	paused = not paused
	pause_button.text = "RESUME" if paused else "MASS_PAUSE"

func _restart() -> void:
	var next: Node = get_script().new(main,scenario,count,battle_seed,side_a)
	next.plans = plans.duplicate(true)
	main.swap(next)

func _back() -> void:
	main.menu()
	main.screen.mass_menu(scenario,count,battle_seed,side_a)

func _input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and not e.echo and e.keycode in [KEY_ESCAPE,KEY_SPACE]:
		get_viewport().set_input_as_handled()
		if deploy.visible and deploy.start.is_finite(): deploy.cancel()
		elif e.keycode == KEY_ESCAPE: _back()
		else: _toggle()

func _unhandled_input(e: InputEvent) -> void:
	if not world: return
	if e is InputEventMouseButton and e.pressed and e.button_index in [MOUSE_BUTTON_WHEEL_UP,MOUSE_BUTTON_WHEEL_DOWN]:
		world.wheel(e)
	elif e is InputEventMouseMotion and e.button_mask & (MOUSE_BUTTON_MASK_RIGHT | MOUSE_BUTTON_MASK_MIDDLE):
		world.drag(e, bool(e.button_mask & MOUSE_BUTTON_MASK_MIDDLE))

func _process(dt: float) -> void:
	var core: Object = main.core
	if not paused: core.advance(dt)
	if not deploy.start.is_finite(): world.steer(dt,true,false)
	world.frame(dt,[] if paused else core.events())
	var tick: int = core.mass_tick()
	if tick == last_tick: return
	last_tick = tick
	var alive: PackedInt32Array = core.mass_counts()
	if tick >= LIMIT or not alive[0] or not alive[1]:
		finished = true
		paused = true
		pause_button.disabled = true
		pause_button.text = "MASS_END"
	stats.text = tr("MASS_SCORE") % [tick/1200,tick/20%60,alive[0],side_a-alive[0],alive[1],count-side_a-alive[1]]
	if scenario == 2: stats.text += tr("MASS_CROSSED") % alive[2]
