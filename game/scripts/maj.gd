class_name Maj
extends Node
## Mise à jour du client depuis l'adresse de `maj.cfg`, à côté de l'exécutable. `maj.json` décrit la version installée et, sur le serveur, la version publiée : seuls les blocs différents sont téléchargés.
signal changed
const LIST := "maj.json"; const OLD := ".old"
var dir := OS.get_executable_path().get_base_dir(); var url := ""; var auto := false; var news := {}; var todo: Array = []; var plan := {}; var total := 0; var note := ""; var busy := false; var got := 0; var raw := PackedByteArray(); var part := raw; var btn: Button; var restart := _restart

func _ready() -> void: if OS.has_feature("template"): check()
func check() -> void:
	for f in DirAccess.get_files_at(dir): if f.ends_with(OLD): DirAccess.remove_absolute(dir.path_join(f))  # version précédente, gardée jusqu'à ce que la nouvelle atteigne le menu
	var c := ConfigFile.new(); if c.load(dir.path_join("maj.cfg")) != OK: return
	url = str(c.get_value("maj", "url", "")).strip_edges(); auto = c.get_value("maj", "auto", false) == true; if url == "": return
	_say("", true); news = {}; todo = []; plan = {}; total = 0; url = url.trim_suffix("/") + "/"
	if not _safe(url): return _say("MAJ_URL")
	if not await _fetch(LIST): return _say("MAJ_NET")
	raw = part; var n := _parse(raw.get_string_from_utf8()); if n.is_empty(): return _say("MAJ_BAD")
	var old := _local()
	if n.build > old.get("build", 0):
		news = n; todo = n.files.keys().filter(func(f): return not FileAccess.file_exists(dir.path_join(f)) or old.get("files", {}).get(f, {}).get("sha256") != n.files[f].sha256)
		for f in todo:
			plan[f] = _plan(old.get("files", {}).get(f, {}) if FileAccess.file_exists(dir.path_join(f)) else {}, n.files[f])
			for r in plan[f].load: total += r[1]
	_say(""); if news and auto: install()

## Télécharge et vérifie tout dans `maj/`, puis remplace les fichiers et relance le jeu, une fois le joueur au menu principal.
func install() -> void:
	if busy: return
	_say("", true); got = 0; var tmp := dir.path_join("maj"); DirAccess.make_dir_absolute(tmp); var l := FileAccess.open(tmp.path_join(LIST), FileAccess.WRITE); if l == null: return _say("MAJ_WRITE")
	l.store_buffer(raw); l.close()
	for f: String in todo:
		var p := tmp.path_join(f)
		var need: int = plan[f].load.reduce(func(s, r): return s + r[1], 0)
		if await _same(p, f): got += need
		else:
			var base := got; var size := int(news.files[f].size)
			if plan[f].copy.is_empty() or not await _patch(f, p) or not await _same(p, f):
				got = base; total += size - need  # serveur sans requête partielle, ou fichier local modifié : tout reprendre
				if not await _fetch(f, p, size): return _say("MAJ_NET")
				if not await _same(p, f): DirAccess.remove_absolute(p); return _say("MAJ_BAD")
	while not (is_instance_valid(btn) and btn.is_visible_in_tree()): await get_tree().process_frame
	if _swap(tmp): restart.call()
	else: _say("MAJ_WRITE")
func _restart() -> void: OS.set_restart_on_exit(true, OS.get_cmdline_args()); get_parent().core.quit(); get_tree().quit()
## Windows refuse d'écraser un fichier en cours d'usage mais permet de le renommer. Au premier échec, tout est remis en place.
func _swap(tmp: String) -> bool:
	var moved := []
	for f: String in todo + [LIST]:
		var p := dir.path_join(f); var had := FileAccess.file_exists(p); var ok := not had or DirAccess.rename_absolute(p, p + OLD) == OK
		if ok:
			if had: moved.append(f)
			ok = DirAccess.rename_absolute(tmp.path_join(f), p) == OK
		if not ok:
			for m: String in moved: var q := dir.path_join(m); DirAccess.rename_absolute(q, tmp.path_join(m)); DirAccess.rename_absolute(q + OLD, q)
			return false
		if OS.get_name() == "Linux" and p == OS.get_executable_path(): FileAccess.set_unix_permissions(p, 0x1ed)  # 0755
	DirAccess.remove_absolute(tmp); return true

## Blocs du nouveau fichier : à recopier de l'ancien [source, cible, taille], ou à télécharger [début, taille]. Deux plages proches sont réunies en une requête.
static func _plan(old: Dictionary, new: Dictionary) -> Dictionary:
	var has := {}; var at := 0; var copy := []; var load_ := []
	for b in old.get("blocks", []): has[b[1]] = [at, int(b[0])]; at += int(b[0])
	at = 0
	for b in new.blocks:
		var n := int(b[0]); var o: Variant = has.get(b[1])
		if o and o[1] == n: copy.append([o[0], at, n])
		elif load_ and at - load_[-1][0] - load_[-1][1] < 1 << 16: load_[-1][1] = at + n - load_[-1][0]
		else: load_.append([at, n])
		at += n
	return {"copy": copy, "load": load_}
func _patch(f: String, p: String) -> bool:
	if not await _thread(_copy.bind(dir.path_join(f), p, plan[f].copy)): return false
	var out := FileAccess.open(p, FileAccess.READ_WRITE); if out == null: return false
	for r in plan[f].load:
		if not await _fetch(f, "", r[1], r[0]): return false
		out.seek(r[0]); out.store_buffer(part)
	return out.get_error() == OK
static func _copy(from: String, to: String, l: Array) -> bool:
	var a := FileAccess.open(from, FileAccess.READ); var b := FileAccess.open(to, FileAccess.WRITE); if a == null or b == null: return false
	for c in l: a.seek(c[0]); b.seek(c[1]); b.store_buffer(a.get_buffer(c[2]))
	return b.get_error() == OK
func _thread(f: Callable) -> Variant:
	var t := Thread.new(); t.start(f)
	while t.is_alive(): await get_tree().process_frame
	return t.wait_to_finish()

func _local() -> Dictionary: var p := dir.path_join(LIST); return _parse(FileAccess.get_file_as_string(p)) if FileAccess.file_exists(p) else {}
## Version affichée au menu, suivie de la date du commit compilé (heure locale) si le jeu est exporté.
func label() -> String:
	var v := "v" + str(ProjectSettings.get_setting("application/config/version")); var d := _local()
	return v + " · " + Time.get_datetime_string_from_unix_time(int(d.build) + Time.get_time_zone_from_system().bias * 60, true).left(16) if d else v
## Manifeste contrôlé, ou vide. Un nom de fichier ne peut ni sortir du dossier du jeu, ni viser la configuration.
func _parse(t: String) -> Dictionary:
	var j := JSON.new(); if j.parse(t) != OK or not j.data is Dictionary: return {}
	var d: Dictionary = j.data; var name_ := RegEx.create_from_string("^[A-Za-z0-9_][A-Za-z0-9_-]*(\\.[A-Za-z0-9_-]+)*$"); if not (d.get("build") is float and d.get("version") is String and d.get("files") is Dictionary): return {}
	for f in d.files:
		var e: Variant = d.files[f]; if not name_.search(f) or f.to_lower() in ["maj", "maj.cfg", LIST] or f.ends_with(OLD) or not (e is Dictionary and e.get("size") is float and e.get("sha256") is String and e.get("blocks") is Array): return {}
		if not e.blocks.all(func(b): return b is Array and b.size() == 2 and b[0] is float and b[0] > 0 and b[1] is String) or e.blocks.reduce(func(s, b): return s + b[0], 0.) != e.size: return {}
	return d
func _same(p: String, f: String) -> bool:
	return FileAccess.file_exists(p) and await _thread(func(): return FileAccess.get_sha256(p)) == news.files[f].sha256
## HTTP admis pour un serveur de LAN ; une adresse HTTPS ne peut pas être redirigée vers HTTP.
func _safe(u: String) -> bool: return u.begins_with("https://") or u.begins_with("http://") and url.begins_with("http://")
## Télécharge `f` dans le fichier `to`, ou dans `part` ; en entier, ou `size` octets à partir de `from`. Abandonne après 30 s sans donnée reçue.
func _fetch(f: String, to := "", size := 1 << 22, from := -1) -> bool:
	var u := url + f; var base := got; var head := ["User-Agent: Escarmouche", "Cache-Control: no-cache"]; if from >= 0: head.append("Range: bytes=%d-%d" % [from, from + size - 1])
	for hop in 6:
		if not _safe(u): return false
		var q := HTTPRequest.new(); q.use_threads = true; q.max_redirects = 0; q.body_size_limit = maxi(size, 1); q.download_file = to; q.accept_gzip = false; add_child(q); var r := []; var last := 0; var t := Time.get_ticks_msec()
		q.request_completed.connect(func(a, b, c, d): r.assign([a, b, c, d])); var e := q.request(u, head)
		while e == OK and r.is_empty() and Time.get_ticks_msec() - t < 30000:
			await get_tree().process_frame; var n := q.get_downloaded_bytes()
			if n != last: last = n; t = Time.get_ticks_msec(); if to or from >= 0: got = base + n; changed.emit()
		q.queue_free()
		if r and r[0] == HTTPRequest.RESULT_SUCCESS and r[1] == (206 if from >= 0 else 200) and (from < 0 or r[3].size() == size): got = base + size if to or from >= 0 else base; part = r[3]; return true
		var loc := Array(r[2]).filter(func(h): return h.to_lower().begins_with("location:")) if r and r[1] in [301, 302, 303, 307, 308] else []
		if loc.is_empty(): printerr("Mise à jour : %s, erreur %s, HTTP %s" % [u, r[0] if r else e, r[1] if r else "—"]); return false
		var next: String = loc[0].substr(9).strip_edges(); u = u.get_slice("/", 0) + "//" + u.get_slice("/", 2) + next if next.begins_with("/") and not next.begins_with("//") else next
	return false

func _say(t: String, run := false) -> void:
	note = t; busy = run; if t: printerr("Mise à jour : ", t)
	changed.emit()
## Bouton du menu principal, caché s'il n'y a rien à dire. Après une erreur, il relance la vérification.
func button() -> Button:
	btn = App.button("", func(): if news and not note: install() else: check()); var draw := _draw.bind(btn); changed.connect(draw); btn.tree_exiting.connect(func(): changed.disconnect(draw)); draw.call(); return btn
func _draw(b: Button) -> void:
	b.disabled = busy; b.visible = note != "" or not news.is_empty()
	b.text = tr(note) if note else tr("MAJ_RUN") % (100 * got / maxi(total, 1)) if busy else tr("MAJ_GET") % [news.get("version", ""), String.humanize_size(total)]
