class_name Bench
extends Node
## Bancs d'essai. `--vue carte,secondes,x,z,distance,lacet,sortie.png[,images]` : bataille d'IA ; `--essai fichier.gd` : scénario piloté.
var main: Node; var w: World3; var a: PackedStringArray; var t := 0
static func wanted() -> bool: return "--vue" in OS.get_cmdline_user_args() or "--essai" in OS.get_cmdline_user_args()
func _init(m: Node) -> void: main = m
func _ready() -> void:
	var u := OS.get_cmdline_user_args()
	for o in u:
		if "=" in o and o.get_slice("=", 0) in App.opt: App.opt[o.get_slice("=", 0)] = str_to_var(o.get_slice("=", 1))
	App.apply()
	if "--essai" in u: set_process(false); var s: Node = load(u[u.find("--essai") + 1]).new(); s.main = main; add_child(s); return
	a = u[u.find("--vue") + 1].split(","); var c: Object = main.core; c.demo(FileAccess.get_file_as_bytes("res://maps/%s.rtsmap" % a[0]), 0, 150, 3)
	for i in 3: c.advance(.01)
	c.begin(); w = World3.new(c); add_child(w); w.rebuild(); skip(c, w, int(float(a[1]) * 20))
	if a[2] == "t":
		var tk: PackedFloat32Array = c.blips()
		for i in range(0, tk.size(), 4):
			if tk[i + 3] > 1.2: a[2] = str(tk[i]); a[3] = str(tk[i + 1]); break
	w.dist = float(a[4]); w.yaw = float(a[5]); w.snap_cam(Vector3(float(a[2]), 0, float(a[3])))
## Avance rapide jusqu'au tick demandé.
static func skip(c: Object, wd: World3, n: int) -> void:
	c.set_speed(8.); var s := Time.get_ticks_msec()
	while JSON.parse_string(c.hud()).tick < n and Time.get_ticks_msec() - s < 60000: c.advance(.02); wd.frame(.02, c.events()); OS.delay_msec(1)
	c.set_speed(1.)
func _process(_d: float) -> void:
	t += 1; main.core.advance(.03); w.frame(.03, main.core.events())
	if t == int(a[7] if a.size() > 7 else "12"): get_viewport().get_texture().get_image().save_png(a[6]); main.core.quit(); get_tree().quit()
