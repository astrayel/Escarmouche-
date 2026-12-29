extends Node
## Mixage : sons 3D groupés, bruit de fond, musique calme/combat fondue selon l'intensité. Un fichier du même nom dans user://sons remplace le son d'origine.
const DIR := "res://assets/audio/"
const GUN := {1: ["rifle", 3], 2: ["smg", 3], 3: ["lmg", 3], 4: ["sniper", 1], 5: ["throw", 1], 6: ["cannon", 2], 7: ["mortar", 2], 8: ["flame", 3], 9: ["hmg", 3], 0: ["sabre", 3]}
var bank := {}; var pool: Array[AudioStreamPlayer3D] = []; var flat: Array[AudioStreamPlayer] = []; var loops := {}; var last := {}; var mus: Array[AudioStreamPlayer] = []; var mood := 0.; var want := 0.; var track := ""; var next := 0
const LIST := ["a", "b", "c", "d", "e", "f", "g", "h", "i"]; var left := 0.; var fade := 1.; var queue := []  # suite aléatoire en partie, sans répétition immédiate

func _ready() -> void:
	process_mode = PROCESS_MODE_ALWAYS
	for b in ["Music", "Sfx"]: AudioServer.add_bus(); AudioServer.set_bus_name(AudioServer.bus_count - 1, b)
	var li := AudioEffectHardLimiter.new(); AudioServer.add_bus_effect(0, li)
	for i in 40: var p := AudioStreamPlayer3D.new(); p.bus = "Sfx"; p.unit_size = 26; p.max_distance = 420; p.attenuation_filter_cutoff_hz = 9000; p.panning_strength = .7; add_child(p); pool.append(p)
	for i in 6: var p := AudioStreamPlayer.new(); p.bus = "Sfx"; add_child(p); flat.append(p)
	for i in 2: var p := AudioStreamPlayer.new(); p.bus = "Music"; add_child(p); mus.append(p)
	for n in ["engine_track", "engine_wheel", "hooves", "birds", "rumble", "fire"]: var p := AudioStreamPlayer.new(); p.bus = "Sfx"; p.stream = get_snd(n); p.volume_db = -80; add_child(p); loops[n] = p
	App.apply()

func get_snd(n: String) -> AudioStream:
	if n not in bank:
		var u := ""
		for e in ["ogg", "wav", "mp3"]: if u == "" and FileAccess.file_exists("user://sons/%s.%s" % [n, e]): u = "user://sons/%s.%s" % [n, e]
		if u.ends_with("ogg"): bank[n] = AudioStreamOggVorbis.load_from_file(u)
		elif u.ends_with("wav"): bank[n] = AudioStreamWAV.load_from_file(u)
		elif u.ends_with("mp3"): bank[n] = AudioStreamMP3.load_from_file(u)
		else: bank[n] = load(DIR + n + ".ogg")
		if u and "loop" in bank[n] and (n.begins_with("musique") or n in loops): bank[n].loop = true
	return bank[n]

## Joue un son localisé ; `gap` : délai minimal entre deux sons du même groupe.
func at(n: String, count: int, p: Vector3, db := 0., gap := .03, pitch := .08) -> void:
	var t := Time.get_ticks_msec() / 1000.; if t - last.get(n, -9.) < gap: return
	last[n] = t; var c := get_viewport().get_camera_3d(); if c and c.global_position.distance_to(p) > 400.: return
	for k in pool.size():
		var q := pool[(next + k) % pool.size()]
		if not q.playing or k == pool.size() - 1: next = (next + k + 1) % pool.size(); q.stream = get_snd(n + str(randi() % count)); q.position = p; q.volume_db = db; q.pitch_scale = randf_range(1. - pitch, 1. + pitch); q.play(); return
func ui(n: String, db := -8.) -> void:
	for q in flat:
		if not q.playing: q.stream = get_snd(n); q.volume_db = db; q.play(); return

func music(n: String) -> void:
	if n == track or n == "jeu" and track in LIST: return
	if n == "jeu":
		if queue.is_empty(): queue = LIST.duplicate(); queue.shuffle(); if queue[-1] == last.get("piste", ""): queue.reverse()
		n = queue.pop_back(); last.piste = n
	track = n; fade = 1.; for m in mus: m.stop()
	if n == "": return
	if n in LIST:
		left = 0.
		for i in 2: mus[i].stream = get_snd("musique_%s_%s" % [n, ["calme", "combat"][i]]); mus[i].volume_db = -60. if i else 0.
		for m in mus: m.play()
		left = mus[0].stream.get_length() * 2.
	else: mus[0].stream = get_snd("musique_" + n); mus[0].volume_db = 0.; mus[0].play()
func quiet() -> void: for l in loops.values(): l.volume_db = -80

func _process(dt: float) -> void:
	mood = move_toward(mood, want, dt * (.35 if want > mood else .06))
	if track not in LIST: return
	left -= dt; fade = clampf(left / 5., 0., 1.); if left < -lerpf(14., 1., mood): track = ""; music("jeu"); return  # respiration entre deux pièces, plus courte au combat
	mus[0].volume_db = linear_to_db(maxf(.001, cos(mood * PI / 2) * fade)); mus[1].volume_db = linear_to_db(maxf(.001, sin(mood * PI / 2) * fade))
func _loop(n: String, v: float) -> void:
	var p: AudioStreamPlayer = loops[n]; var c := db_to_linear(p.volume_db); c = lerpf(c, v, .08); p.volume_db = linear_to_db(maxf(c, .0001))
	if c > .002 and not p.playing: p.play(randf() * 3.)
	elif c <= .002 and p.playing and v == 0.: p.stop()

## Sons d'une image de jeu : événements, moteurs, ambiance.
func battle(core: Object, cam: Vector3, evs: Array, hot: int) -> void:
	want = clampf(hot / 14., 0., 1.); var r: PackedFloat32Array = core.rumble(cam)
	for i in 3: _loop(["engine_track", "engine_wheel", "hooves"][i], 0. if r[i * 2 + 1] == 0. else [.5, .35, .5][i] * clampf(24. / maxf(r[i * 2], 24.), 0., 1.) * minf(1., .55 + r[i * 2 + 1] * .07))
	_loop("birds", .16 * (1. - mood)); _loop("rumble", .35 * mood)
	for e: PackedFloat32Array in evs:
		var p := Vector3(e[2], e[3], e[4]) if e.size() > 4 else cam
		match int(e[0]):
			0:
				var g: Array = GUN.get(int(e[1]), GUN[1]); at(g[0], g[1], p, {6: 5., 7: 2., 5: 0., 4: 0., 9: -3.}.get(int(e[1]), -5.), .02 if int(e[1]) == 6 else (.3 if int(e[1]) == 8 else .035))
				if e[8] < .5 and randf() < .06: at("ricochet", 2, Vector3(e[5], e[6], e[7]), -10., .3)
			1 when e[1] == 5: at("collapse", 2, p, 6., .15)
			1: at("boom_l" if e[5] > 3.4 else "boom_s", 2, p, 9. if e[5] > 3.4 else 5., .04)
			2: at("neigh" if e[1] >= 7. else "cry", 1 if e[1] >= 7. else 3, p, -7., .12) if e[1] < 9. else at("boom_s", 2, p, 4., .1)
			3, 12: at("collapse", 2, p, -9., .12, .2)
			4, 6: at("collapse", 2, p, 9., .1)
			5: at("tree", 1, p, -2., .1)
			13: at("boom_l", 2, p, 6., .1) if e[1] else at("hmg", 3, Vector3(e[5], e[6], e[7]), -1., .05)
			14: at("boom_s", 2, p, -9., .1)
			15: at("cry", 3, p, -5., .2)
			7: ui("plane", -3.); ui("whistle", -9.)
			8: ui("attack1" if e[1] else "error", -6.)
			9: ui("build", -6.)
			10: ui("horn0" if e[1] == 5 else "error", -7.)
