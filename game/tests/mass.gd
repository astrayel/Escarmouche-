extends Node
## Même état initial et même nombre de pas que le binaire Rust mass.
var main: Node

func _ready() -> void:
	var opts := {"cas":"front","unites":"10000","pas":"200","graine":"42","vue":"ensemble"}
	for arg in OS.get_cmdline_user_args():
		if "=" in arg and arg.get_slice("=",0) in opts:
			opts[arg.get_slice("=",0)] = arg.get_slice("=",1)
	for count in str(opts.unites).split(","):
		for scenario in str(opts.cas).split(","):
			for view in str(opts.vue).split(","):
				if not await measure({"unites":count,"cas":scenario,"vue":view,"pas":opts.pas,"graine":opts.graine}):
					get_tree().quit(1)
					return
	get_tree().quit()

func measure(opts: Dictionary) -> bool:
	var n := int(opts.unites)
	var ticks := int(opts.pas)
	var seed_value := int(opts.graine)
	var core: Object = main.core
	if DisplayServer.get_name() == "headless" or opts.vue not in ["ensemble","proche"] or not core.mass_start(opts.cas,n,seed_value,ticks):
		push_error("Vue graphique ou paramètres de bataille invalides")
		return false
	var world := World3.new(core)
	add_child(world)
	world.rebuild()
	var overview: bool = opts.vue == "ensemble"
	world.dist = 550 if overview else 50
	world.yaw = 0
	var x := 384.0
	if not overview:
		if opts.cas == "front": x -= 16
		if opts.cas == "plaine": x -= 120
	world.snap_cam(Vector3(x,0,192))
	var vp := get_viewport()
	var rid := vp.get_viewport_rid()
	RenderingServer.viewport_set_measure_render_time(rid,true)
	# Préparer les shaders avant de lancer les ordres.
	for i in 12:
		world.frame(.016,core.events())
		await RenderingServer.frame_post_draw
	var start := Time.get_ticks_usec()
	var prev := start
	var frame_ms: Array[float] = []
	var gpu := 0.0
	var gpu_frames := 0
	var vram := 0
	var ram := 0
	while core.mass_tick() < ticks:
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		var dt := (now-prev)*.000001
		prev = now
		core.advance(dt)
		if core.mass_slow()>1000:
			push_error("Pause de sécurité à %d unités (%s) : %.1f ms" % [n,opts.cas,core.mass_slow()])
			return false
		world.frame(dt,core.events())
		await RenderingServer.frame_post_draw
		var elapsed := Time.get_ticks_usec()
		frame_ms.append((elapsed-now)*.001)
		var ms := RenderingServer.viewport_get_measured_render_time_gpu(rid)
		if ms > 0:
			gpu += ms
			gpu_frames += 1
		vram = maxi(vram,RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_VIDEO_MEM_USED))
		ram = maxi(ram,OS.get_static_memory_usage())
		if elapsed-start > 600000000:
			push_error("Délai de mesure dépassé")
			return false
	var seconds := (Time.get_ticks_usec()-start)*.000001
	frame_ms.sort()
	print("MASS ",JSON.stringify({"case":opts.cas,"units":n,"ticks":ticks,"seed":seed_value,
		"view":opts.vue,"hash":core.mass_hash(),"fps":frame_ms.size()/seconds,"tps":ticks/seconds,
		"gpu_ms":gpu/gpu_frames if gpu_frames else null,"gpu":RenderingServer.get_video_adapter_name(),
		"godot":Engine.get_version_info().string,"cpu":OS.get_processor_name(),"resolution":str(DisplayServer.window_get_size()),
		"godot_bytes":ram,"video_bytes":vram,"draw_p95_ms":frame_ms[ceili(.95*frame_ms.size())-1]}))
	RenderingServer.viewport_set_measure_render_time(rid,false)
	world.queue_free()
	await get_tree().process_frame
	core.quit()
	return true
