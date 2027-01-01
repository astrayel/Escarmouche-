extends Node
## Parcours complet de l'interface : menus, escarmouche dans les deux modes, ordres, sauvegarde, replay, éditeur. `photos=dossier` enregistre des captures.
var main: Node; var dir := ""; var fails := 0; var only := ""; var done := false
func ok(c: bool, m: String) -> void: print(("ok    " if c else "ECHEC ") + m); fails += int(not c)
func wait(n: int) -> void: for i in n: await get_tree().process_frame
func shot(n: String) -> void:
	if dir: RenderingServer.render_loop_enabled = true; await wait(2); await RenderingServer.frame_post_draw; RenderingServer.render_loop_enabled = false; get_viewport().get_texture().get_image().save_png("%s/%s.png" % [dir, n])
func until(f: Callable, s := 40.) -> bool:
	var t := Time.get_ticks_msec(); while not f.call(): await get_tree().process_frame; if Time.get_ticks_msec() - t > s * (9000 if dir else 1000): return false
	return true
func tick() -> int: return int(JSON.parse_string(main.core.hud()).get("tick", 0))
func click(p: Vector2, b := MOUSE_BUTTON_LEFT, to := Vector2.INF) -> void:
	for d in [true, false]: var e := InputEventMouseButton.new(); e.button_index = b; e.pressed = d; e.position = p if d or to == Vector2.INF else to; main.screen._unhandled_input(e)
var headless := DisplayServer.get_name() == "headless"
## Souris et clavier réels, par la file d'entrées du moteur : passe par l'interface, `_unhandled_input` et `_process`, comme chez le joueur.
func mouse(p: Vector2) -> void:
	var e := InputEventMouseMotion.new(); e.position = get_window().get_final_transform() * p; Input.warp_mouse(e.position); Input.parse_input_event(e); await wait(3)
func tap(p: Vector2, frames := 3) -> void:
	await mouse(p)
	for d in [true, false]: var e := _btn(get_window().get_final_transform() * p, d); Input.parse_input_event(e); await wait(frames)
func hold(a: String, frames := 6) -> void:
	for d in [true, false]: var e := InputEventKey.new(); e.physical_keycode = App.key(a); e.pressed = d; Input.parse_input_event(e); await wait(frames)
## Aucun bâtiment de l'éditeur en ce point.
func core_free(x: float, z: float, k: Object) -> bool: return k.ed_can(10, x, z, 0., 0, 0)
func at(g: Game, p: Vector3) -> Vector2: return g.w.cam.unproject_position(Vector3(p.x, g.core.ground_y(p.x, p.z), p.z))
func _ready() -> void:
	for u in OS.get_cmdline_user_args():
		if u.begins_with("photos="): dir = u.trim_prefix("photos="); RenderingServer.render_loop_enabled = false
		if u.begins_with("partie="): only = u.trim_prefix("partie=")
	if headless: get_window().size = Vector2i(1280, 720); App.opt.edge = false  # le curseur y reste en (0, 0)
	await wait(1)
	for p in ["menus", "lecons", "perso", "armee", "spectateur", "replay", "recrues", "recents", "base", "editeur", "routes", "facades", "degre", "boutons", "lieu", "maj"]:
		if only == "" or only == p: done = false; await call(p); ok(done, "étape " + p)
	print("RESULTAT ", "OK" if fails == 0 else "%d échec(s)" % fails); main.core.quit(); get_tree().quit(int(fails > 0))
func menus() -> void:
	main.menu(); ok(await until(func(): return main.screen.page != null), "menu affiché"); await wait(3); await shot("menu"); var m: Menu = main.screen
	for f in [m._skirmish, m._lan, m._saves, m._replays, m._editor, m._sub.bind(Options), m._sub.bind(Help)]: f.call(); await wait(2)
	await shot("aide"); m._skirmish(); await wait(3); await shot("escarmouche"); var lv := m.page.find_children("*", "OptionButton", true, false).filter(func(b): return b.item_count == 10); ok(lv.size() == 1 and lv[0].selected == 4, "niveaux d'IA de 1 à 10, 5 par défaut"); if lv: lv[0].item_selected.emit(9); ok(int(JSON.parse_string(main.core.lobby()).slots[1].level) == 10, "niveau 10 retenu"); m._sub(Options); await wait(2); await shot("options"); m.home(); done = true
## Une leçon ouverte par unité, puis la première suivie jusqu'au bilan par le bouton « Montrer ».
func lecons() -> void:
	App.opt.learnt = []; main.drills(); await wait(3); await shot("lecons"); var pics: Array = main.screen.page.find_children("*", "Button", true, false).filter(func(b): return b is Tip.Btn); ok(pics.size() == Rules.units.size(), "%d leçons proposées" % pics.size())
	for k in Rules.units.size():
		main.drill(k); var d := lesson(); ok(await until(func(): return not d.st.is_empty(), 5.), "leçon " + Rules.units[k].id); await wait(3); ok(d.body.text != "" and not "{" in d.body.text and not d.st.fail, "consigne : " + d.body.text.left(60)); await shot("lecon_" + Rules.units[k].id)
	main.drill(0)
	for p in 2:
		var d := lesson(); await until(func(): return not d.st.is_empty(), 5.); await wait(3); var s := [-1]; main.core.set_speed(8.); var play := func() -> bool:
			if not d.over and s[0] != int(d.st.step): s[0] = int(d.st.step); d._solve(); ok(s[0] > 0 or not main.screen.sel.is_empty(), "consigne %d montrée" % (s[0] + 1))
			return d.over
		ok(await until(play, 40.), "exercice %d réussi%s" % [p + 1, "" if d.over else " : %s, tour %d" % [d.body.text, tick()]]); await wait(3); if p == 0: d._next(); await wait(2)
	ok(App.opt.learnt == ["sabre"] and lesson().over, "bilan affiché, leçon retenue"); await shot("bilan"); var g: Game = main.screen; g._menu(); await wait(2); ok(g.veil.find_children("*", "Button", true, false).filter(func(b): return b.text in ["SAVE", "SURRENDER", "SAVE_REPLAY"]).is_empty(), "menu sans sauvegarde"); g._close(); main.drills(); await wait(2); done = true
func lesson() -> Drill: return main.screen.ui.get_children().filter(func(n): return n is Drill)[0]
func begin(mode: int, map: int, size := 150) -> Game:
	var c: Object = main.core; c.solo("Test"); c.use_map(FileAccess.get_file_as_bytes("res://maps/%02d.rtsmap" % map)); c.edit_lobby(JSON.stringify({"slot": 1, "kind": 2, "team": 1, "level": 5, "mode": mode, "size": size, "rich": 2})); ok(c.start(5) == 0, "démarrage mode %d" % mode)
	c.advance(.01); ok(c.begin(), "monde créé"); main.game(); ok(await until(func(): return tick() > 5), "simulation en marche"); var g: Game = main.screen; g._refresh(); g._deploying(); print("zone ", g.hud.zone, " ", g.hud.begun, " prêts ", g.hud.players.map(func(p): return p.ready)); ok(g.ready_btn.is_visible_in_tree() and g.hud.zone[2] > 0, "déploiement ouvert")
	if mode == 0: await pose(g)
	var a: PackedInt64Array = g.core.gather(Game.ANY, 2, 0); g.sel = a; var h: Vector3 = g.core.home(); g._order(Game.O.MOVE, g.w.size.x / 2. * Vector3(1, 0, 1)); Bench.skip(g.core, g.w, tick() + 200); ok(g.core.centroid(a).distance_to(h) < g.hud.zone[2] + 5., "troupes retenues à %.0f m" % g.core.centroid(a).distance_to(h)); if mode == 0: await shot("deploiement")
	g.ready_btn.pressed.emit(); ok(await until(func(): g._refresh(); return g.hud.begun, 10.), "combat lancé par PRÊT"); g.sel = PackedInt64Array(); g.w.snap_cam(g.core.centroid(a)); await wait(1); return g
func pose(g: Game) -> void:
	var u: PackedInt64Array = g.core.squad_of(PackedInt64Array([g.core.gather(Game.ANY, 3, 0)[0]])); var a: Vector3 = g.core.centroid(u); g.w.dist = 45.; g.w.snap_cam(a); await wait(3)
	var p := Vector2.INF; var v := g.w.get_viewport().get_visible_rect().size  # premier point de l'écran où le jeu voit un soldat du joueur
	for i in 900: var q := Vector2(i % 30, i / 30) / 30. * v; if g._pick(q).get("own", false) and g._pick(q).t == "unit": p = q; break
	ok(p != Vector2.INF, "soldat sous le curseur"); g.mode = ""; click(p); g._left(_btn(p, true)); u = g.take; a = g.core.centroid(u); var from := g.ground(p); var z := Vector3(g.hud.zone[0], 0, g.hud.zone[1]); var to := from + (z - from).normalized() * 9. if from.distance_to(z) > 9. else from + Vector3(9, 0, 0)
	g._carry(.2, at(g, to)); ok(g.grab, "escouade saisie : %d" % u.size()); g._zoom(_btn(p, true, MOUSE_BUTTON_WHEEL_UP)); g._left(_btn(at(g, to), false)); var done_ := await until(func(): var d: Vector3 = g.core.centroid(u) - a - to + from; return Vector2(d.x, d.z).length() < 4., 10.); ok(done_ and not g.grab, "pose libre : déplacée de %.1f m" % g.core.centroid(u).distance_to(a))
func _btn(p: Vector2, down: bool, b := MOUSE_BUTTON_LEFT) -> InputEventMouseButton: var e := InputEventMouseButton.new(); e.button_index = b; e.pressed = down; e.position = p; return e
## Unité personnalisée à texture retouchée : chargée depuis son dossier, dessinée en bataille, puis retirée.
func perso() -> void:
	var d := Rules.units_dir(); var was := Rules.refresh(); Image.create(64, 64, false, Image.FORMAT_RGBA8).save_png(d.path_join("essai.png")); var f := FileAccess.open(d.path_join("essai.json"), FileAccess.WRITE); f.store_string(JSON.stringify({"id": "essai", "appearance": {"costume": "rifle", "helmet": "adrian", "custom_texture": "essai.png"}})); f.close()
	ok(Rules.refresh() == was + 1 and Rules.units[-1].custom, "unité personnalisée chargée"); ok("custom_essai" in Assets.names() and Assets.mesh("custom_essai")[0].size() == 4, "modèle à quatre niveaux de détail")
	var g := await begin(0, 1); ok(g.w.find_children("custom_essai_*", "MultiMeshInstance3D", true, false).size() == 4, "lots de bataille créés"); main.menu(); await wait(2)
	for x in ["essai.json", "essai.png"]: DirAccess.remove_absolute(d.path_join(x))
	ok(Rules.refresh() == was, "unité retirée"); done = true
func armee() -> void:
	var g := await begin(0, 1); await shot("depart"); var all: PackedInt64Array = g.core.gather(Game.ANY, 2, 0); ok(all.size() > 100, "armée : %d unités" % all.size()); g._set_sel(PackedInt64Array([all[0]]), false); var one := g.sel.size(); g._set_sel(g.core.squad_of(g.sel), false); ok(g.sel.size() > one, "escouade complétée : %d" % g.sel.size())
	await solo(g); all = g.core.gather(Game.ANY, 2, 0); troupes(g, all)
	var r := g.w.get_viewport().get_visible_rect(); click(r.size * .2, MOUSE_BUTTON_LEFT, r.size * .8); ok(g.sel.size() > 5, "cadre de sélection : %d" % g.sel.size()); await shot("selection")
	g._set_sel(all, false); var c0: Vector3 = g.core.centroid(all); var goal := Vector3(g.w.size.x / 2., 0, g.w.size.y / 2.); g.rpick = {"t": "none"}; g._wheel(r.size / 2., goal); ok(g.wheel.visible and g.wheel.items.size() > 8, "roue d'actions : %d entrées" % g.wheel.items.size()); g.wheel.t = 1.; await shot("roue"); g.wheel.hit = 1; g._wheel_done(); var t := tick(); Bench.skip(g.core, g.w, t + 100); ok(g.core.centroid(all).distance_to(c0) > 3., "l'armée avance de %.1f m" % g.core.centroid(all).distance_to(c0))
	for k in [KEY_Z, KEY_X, KEY_C, KEY_E, KEY_R]: var e := InputEventKey.new(); e.physical_keycode = k; e.pressed = true; g._unhandled_input(e)
	g._refresh(); Bench.skip(g.core, g.w, tick() + 20 * int(g.hud.air_in) + 40); g.mode = "air"; click(r.size * .5, MOUSE_BUTTON_LEFT, r.size * .6); t = tick(); Bench.skip(g.core, g.w, t + 900); g._refresh(); ok(g.hud.air_left < 3, "frappe aérienne lancée"); g.core.set_speed(1.); g.w.snap_cam(g.core.centroid(g.core.gather(Game.ANY, 2, 0))); await wait(3); await shot("bataille")
	var foe := {}; var seen := 0; var hit := 0  # clic droit sur chaque ennemi visible, décalé de quelques pixels
	for i in 40:
		var b: PackedFloat32Array = g.core.blips(); for j in range(0, b.size(), 4):
			if int(b[j + 2]) != 1 or b[j + 3] >= 2.: continue
			g.w.dist = 40.; g.w.snap_cam(Vector3(b[j], 0, b[j + 1])); var at_: Vector2 = at(g, Vector3(b[j], 0, b[j + 1])) + Vector2(6, -8); var q := g._pick(at_, true); seen += 1; if q.get("foe", false): hit += 1; foe = q
		if seen > 20: break
		Bench.skip(g.core, g.w, tick() + 40)
	ok(seen > 0 and hit >= seen * .9, "clic droit sur ennemi : %d/%d" % [hit, seen])
	var t1 := tick(); g._save(); var f: String = App.files("user://saves", ".sauv").reduce(func(a, b): return b if a == "" or FileAccess.get_modified_time(b) >= FileAccess.get_modified_time(a) else a, ""); g._replay("test"); await wait(3); main.menu(); await wait(2)
	var s := App.read(f); ok(s.size() > 1000, "sauvegarde %d Ko" % (s.size() / 1024)); ok(main.core.load(s), "rechargement"); main.game(main.core.saved_marks()); ok(await until(func(): return tick() > t1 + 10, 20.), "reprise au tick %d" % tick()); await wait(2); await shot("recharge"); DirAccess.remove_absolute(f)
	main.menu(); await wait(2); ok(main.core.watch(App.read("user://replays/test.replay")), "replay ouvert"); main.game(); Bench.skip(main.core, main.screen.w, 220); ok(tick() > 200, "replay au tick %d" % tick()); await shot("replay"); DirAccess.remove_absolute("user://replays/test.replay"); done = true
## Un humain éliminé regarde les deux IA restantes sans commander.
func spectateur() -> void:
	var c: Object = main.core
	c.solo("Test")
	c.use_map(FileAccess.get_file_as_bytes("res://maps/04.rtsmap"))
	for i in [1, 2]:
		c.edit_lobby(JSON.stringify({"slot": i, "kind": 2, "team": i, "mode": 0, "fog": true, "size": 80}))
	ok(c.start(5) == 0, "trois camps")
	c.advance(.01)
	ok(c.begin(), "monde créé")
	main.game()
	var g: Game = main.screen
	ok(await until(func(): return tick() > 5 and g.w.t_f.get_width() > 4), "brouillard actif")
	var initial: PackedFloat32Array = c.blips()
	var own_only := not initial.is_empty()
	for i in range(2, initial.size(), 4):
		if initial[i] != g.hud.players[int(g.hud.me)].color: own_only = false
	ok(own_only, "minicarte sans adversaire au déploiement")
	g.ready_btn.pressed.emit()
	ok(await until(func(): return g.hud.begun), "combat lancé")
	g.sel = c.gather(Game.ANY, 2, 0)
	g.mode = "amove"
	c.cmd("\"Surrender\"")
	ok(await until(func(): return not g.hud.alive and g.w.t_f.get_width() == 4), "brouillard levé")
	var t := tick()
	ok(await until(func(): return tick() > t + 40), "combat poursuivi")
	ok(not g.ended and not g.mine() and not c.watching(), "spectateur en direct")
	ok(g.sel.is_empty() and not g.mode and not g.bar_build.is_visible_in_tree(), "commandes retirées")
	var colors := {}
	var points: PackedFloat32Array = c.blips()
	for i in range(2, points.size(), 4): colors[points[i]] = true
	ok(colors.size() >= 2, "les deux armées sont visibles")
	done = true

## Sortie d'un replay par vrais clics : depuis le menu de partie, en pause, puis depuis la fenêtre de fin.
func replay() -> void:
	var g := await begin(0, 1); g.core.cmd("\"Surrender\""); ok(await until(func(): return g.ended, 10.), "partie finie"); var f := "user://replays/essai.replay"; g._replay("essai")
	var find := func(t: String) -> Array: return main.screen.ui.find_children("*", "Button", true, false).filter(func(b): return b.text == t and b.is_visible_in_tree() and not b.is_queued_for_deletion())
	var press := func(t: String) -> void: var l: Array = find.call(t); ok(l.size() == 1, "bouton " + t); if l: await tap(l[0].get_global_rect().get_center())
	for how in ["lecture", "pause", "fin"]:
		main.menu(); await wait(3); ok(main.core.watch(App.read(f)), "replay ouvert : " + how); main.game(); await wait(20)
		if how == "fin": main.core.set_speed(8.); ok(await until(func(): return main.screen.ended, 20.), "fin du replay")
		else:
			if how == "pause": await press.call("❚❚")
			await press.call("MENU")
		await wait(20); await shot("replay_" + how); await press.call("QUIT_MENU"); await wait(5); ok(main.screen is Menu and not main.core.watching(), "retour au menu : " + how)
	DirAccess.remove_absolute(f); done = true
## Recrutement libre, par vrais clics : salon, vignettes, renvoi, modèle, pose, combat.
func recrues() -> void:
	main.menu(); await wait(3); var m: Menu = main.screen; m._skirmish(); await wait(2); var c: Object = main.core; c.edit_lobby(JSON.stringify({"slot": 0, "army": Rules.RECRUIT, "size": 200, "deploy": false})); c.edit_lobby(JSON.stringify({"slot": 1, "kind": 2, "army": Rules.RECRUIT})); m._ed({}); await wait(3)
	var dp: CheckButton = m.find_children("*", "CheckButton", true, false).filter(func(b): return b.text == "DEPLOY_ON" and not b.is_queued_for_deletion())[0]; ok(dp.button_pressed and dp.disabled, "déploiement imposé dans le salon"); await shot("salon_recrues")
	ok(c.start(5) == 0, "démarrage"); c.advance(.01); ok(c.begin(), "monde créé"); main.game(); var g: Game = main.screen; ok(await until(func(): return tick() > 5), "simulation en marche"); await wait(20); g._refresh(); await wait(2)
	var r := func(k: String) -> int: g._refresh(); return int(g.hud.recruit[k])
	var pop := func() -> int: g._refresh(); return int(g.hud.pop)
	var tile := func(k: int) -> Vector2: return g.shop.get_children().filter(func(b): return b.tooltip_text == "unit:%d" % k)[0].get_global_rect().get_center()
	var total: int = r.call("total"); ok(g.shop.is_visible_in_tree() and pop.call() == 0 and r.call("left") == total and g.shop.get_child_count() == Rules.units.size(), "recrutement ouvert : %d points" % total); var all := g.get_viewport().get_visible_rect(); ok(all.encloses(g.shop.get_parent().get_parent().get_global_rect()) and not g.shop.get_parent().get_parent().get_global_rect().intersects(g.ready_box.get_parent().get_global_rect()), "panneau dans l'écran, sans recouvrement"); await shot("recrues_vide")
	await tap(tile.call(21)); ok(await until(func(): return pop.call() == 1, 5.), "char lourd recruté au clic"); ok(r.call("left") == total - Rules.points[21], "points débités : %d" % r.call("left")); await tap(tile.call(1)); ok(await until(func(): return pop.call() == 9, 5.), "escouade recrutée")
	var p: Vector2 = tile.call(21); await mouse(p); for d in [true, false]: Input.parse_input_event(_btn(get_window().get_final_transform() * p, d, MOUSE_BUTTON_RIGHT)); await wait(3)
	ok(await until(func(): return pop.call() == 8, 5.) and r.call("left") == total - Rules.points[1], "renvoi au clic droit, points rendus"); await until(func(): return g.core.alive(g.core.of_kind(1)).size() == 8, 5.); g._set_sel(g.core.of_kind(1), false); await wait(20); g.fire.pressed.emit(); ok(await until(func(): return pop.call() == 0, 5.) and r.call("left") == total, "sélection renvoyée")
	await tap(tile.call(21)); var fill: OptionButton = g.fire.get_parent().get_child(0); fill.select(3); fill.item_selected.emit(3); ok(await until(func(): return pop.call() > 100, 5.) and fill.selected == 0, "modèle blindé : %d unités, reste %d points" % [pop.call(), r.call("left")]); await wait(20); await shot("recrues"); await pose(g)
	g.ready_btn.pressed.emit(); ok(await until(func(): g._refresh(); return g.hud.begun, 10.) and g.hud.recruit == null and not g.shop.is_visible_in_tree(), "combat lancé, recrutement fermé"); done = true
## Barre du bas sans sélection : toute l'armée par type, dont un clic prend toutes les unités.
func troupes(g: Game, all: PackedInt64Array) -> void:
	g._set_sel(PackedInt64Array(), false); ok(g.troops.visible and g.army.reduce(func(a, k): return a + k[1], 0) == all.size() and g.troops.get_child_count() == g.army.size() and not g.crew.visible, "armée dans la barre : %d types" % g.army.size())
	ok(g.army.all(func(k): return k[2] > 0. and k[2] <= 1.) and g.cards.all(func(c): return c.f in ["", "air", "detonate"]), "santé moyenne, aucun ordre actif"); var b: Button = g.troops.get_child(0); g._detail(); ok(g.troops.get_child(0) == b, "vignettes conservées")
	var n := int(g.army[0][1]); b.pressed.emit(); ok(g.sel.size() == n, "type choisi : %d" % g.sel.size()); g._set_sel(PackedInt64Array([all[0]]), false); g._set_sel(g.core.squad_of(g.sel), false)
## Sélection soldat par soldat, ordre à un seul homme, fiches de survol et recul maximal.
func solo(g: Game) -> void:
	var u := g.sel; g._detail(); ok(g.crew.get_child_count() == u.size(), "portraits : %d" % g.crew.get_child_count()); g.crew.get_child(1).pressed.emit(); ok(g.sel.size() == 1 and g.crew.get_child_count() == u.size(), "un seul soldat par son portrait")
	ok(g._whole(g.sel, false).size() == u.size() and g._whole(g.sel, true).size() == 1, "clic : escouade, Alt : soldat"); g._solo_mode(true); ok(g._whole(g.sel, false).size() == 1 and g._whole(g.sel, true).size() == u.size(), "mode par soldat"); g._solo_mode(false)
	var one := g.sel; var rest := PackedInt64Array(Array(u).filter(func(i): return i != one[0])); var a: Vector3 = g.core.centroid(one); var b: Vector3 = g.core.centroid(rest); g._order(Game.O.MOVE, a + (Vector3(g.w.size.x / 2., 0, g.w.size.y / 2.) - a).normalized() * 12.); Bench.skip(g.core, g.w, tick() + 80); g.core.set_speed(1.)
	ok(g.core.centroid(one).distance_to(a) > 5. and g.core.centroid(rest).distance_to(b) < 2., "un homme détaché : %.1f m, escouade : %.1f m" % [g.core.centroid(one).distance_to(a), g.core.centroid(rest).distance_to(b)])
	var c: Vector3 = g.core.centroid(one); var p := {"t": "unit", "id": one[0], "x": c.x, "y": 0., "z": c.z, "own": true, "foe": false}; var o := {}; await until(func(): o.assign(Tip.world(g, p)); return not o.has("busy"), 5.); ok(o.get("col") == Tip.SIDE[0] and o.lines.size() > 1, "fiche d'unité : " + o.get("title", "")); g.tip.show_at(o, Vector2(400, 300)); ok(g.tip.visible, "fiche affichée")
	g._detail(); g.crew.get_child(0).add_child(Popup.new()); g._detail(); var seen := {}; var hits := range(4096).map(func(i): return g.core.pick(Vector3(i % 64 + .5, 60, i / 64 + .5) * Vector3(g.w.size.x / 64., 1, g.w.size.y / 64.), Vector3.DOWN, false))
	for q in hits: var x := {}; await until(func(): x.assign(Tip.world(g, q)); return not x.has("busy"), 5.); if x: seen[x.title] = x.pills[0][0]
	print("fiches ", seen); ok(["CAT_building", "CAT_ground"].all(func(k): return tr(k) in seen.values()) and seen.keys().all(func(n): return n != "" and "_" not in n), "fiches du terrain : %d" % seen.size())
	for k in ["O_amove|Q", "unit:3", "B_hq", "SOLO|L", "D_wire"]: var n := Tip.of(k); ok(n.get_child_count() > 0 and Tip.title(k) != k, "infobulle " + Tip.title(k)); n.free()
	g.w.zoom(9.); ok(g.w.dist == World3.FAR, "recul maximal : %d m" % g.w.dist); g.w.dist = 45.
## Ordres récents, sauvegarde automatique, entraînement.
func recents() -> void:
	var g := await begin(0, 1, 200); var k := func(n: int) -> PackedInt64Array: return PackedInt64Array(Array(g.core.gather(Game.ANY, 2, 0)).filter(func(i): var d: Array = JSON.parse_string(g.core.detail(PackedInt64Array([i]), 0)).kinds; return d.size() > 0 and d[0][0] == n))
	ok(k.call(23).size() > 0, "pièce antiaérienne présente"); var c: Vector3 = g.core.centroid(g.core.gather(Game.ANY, 2, 0)); var r := g.w.get_viewport().get_visible_rect().size
	g._set_sel(k.call(1).slice(0, 24), false); await wait(12); ok(g.cards[14].f == "dig" and g.cards[15].f == "mute", "nouveaux ordres dans la grille"); g._card(15); Bench.skip(g.core, g.w, tick() + 10); g._detail(); await wait(14); g._detail(); ok(int(g.det.mute) == g.sel.size(), "tir retenu : %d" % g.det.mute); g._card(15)
	var grid: Array = range(1600).map(func(i): return c + Vector3(i % 40 * 2 - 40, 0, i / 40 * 2 - 40)); var free := func(p: Vector3) -> bool: return range(9).all(func(i): return g.core.pick(p + Vector3(i % 3 * 6 - 6, 60, i / 3 * 6 - 6), Vector3.DOWN, false).t in ["ground", "unit"])
	var spots := grid.filter(free); spots.sort_custom(func(a, b): return a.distance_to(c) < b.distance_to(c)); ok(spots.size() > 0, "terrain libre : %d points" % spots.size()); c = spots[0]
	g.w.dist = 30.; g.w.snap_cam(c); await wait(2); g._card(14); ok(g.mode == "dig", "mode tranchée"); var h := grid.map(func(p): return g.core.ground_y(p.x, p.z)); click(r * .5, MOUSE_BUTTON_LEFT, r * Vector2(.5, .35)); Bench.skip(g.core, g.w, tick() + 900); g.core.set_speed(1.)
	var dug := range(1600).filter(func(i): return g.core.ground_y(grid[i].x, grid[i].z) < h[i] - .5); ok(dug.size() > 3, "tranchée creusée : %d points" % dug.size()); g.w.refresh_ground(); g.w.dist = 18.; g.w.snap_cam(c); await wait(4); await shot("tranchee")
	g._set_sel(k.call(5), false); await wait(14); g._detail(); ok(int(g.det.smk) > 0, "fumigènes : %d" % g.det.smk); g._card(13); g.w.snap_cam(g.core.centroid(g.sel)); await wait(2); click(r * Vector2(.5, .3)); Bench.skip(g.core, g.w, tick() + 260); g.core.set_speed(1.); g._detail(); await wait(4); ok(int(g.det.smk) < 40, "fumée lancée, reste %d" % g.det.smk); await shot("fumee")
	var fl: PackedInt64Array = k.call(23); g.w.dist = 16.; g.w.snap_cam(g.core.centroid(PackedInt64Array([fl[0]]))); await wait(3); await shot("dca"); g._set_sel(fl, false); g._card(12); Bench.skip(g.core, g.w, tick() + 20); g._save(); g.t_auto = 1e4; g._autosave(.1); await wait(20); ok(App.files("user://saves", "1.sauv").any(func(f): return tr("AUTOSAVE") in f), "sauvegarde automatique")
	var c2: Object = main.core; c2.quit(); main.tutorial(); await wait(3); g = main.screen; var t: Tuto = g.ui.get_children().filter(func(n): return n is Tuto)[0]; ok(t.i == 0, "entraînement ouvert"); await shot("tutoriel"); g.w.focus += Vector3(20, 0, 0); g.w.dist += 20.; await wait(2); ok(t.i == 1, "consigne validée"); g.core.cmd(JSON.stringify({"Ready": {"on": true}})); ok(await until(func(): return t.i >= 3, 15.), "consignes suivantes : %d" % t.i); done = true
func base() -> void:
	var g := await begin(1, 2); g._detail(); g._refresh(); var hq: int = int(g.hud.own[0][0]); g.bld = hq; g._detail(); ok(g.cards[0].f == "make:0", "grille du QG : " + g.cards[0].f); g._card(1); ok(await until(func(): return JSON.parse_string(g.core.detail([], hq)).b.queue.size() > 0, 5.), "production lancée"); await shot("qg")
	var h: Vector3 = g.core.home(); var put := Vector3.INF
	for i in 400:
		var p := h + Vector3(randf_range(-40, 40), 0, randf_range(-40, 40)); if put == Vector3.INF and g.core.can_place(1, p.x, p.z, 0.): put = p
	ok(put != Vector3.INF, "emplacement trouvé"); g.core.cmd(JSON.stringify({"Build": {"def": 1, "x": put.x, "y": put.z, "rot": 0}})); Bench.skip(g.core, g.w, tick() + 600); g._refresh(); ok(g.hud.own.size() > 1 and g.hud.own[1][2], "caserne construite")
	var a: PackedInt64Array = g.core.gather(Game.ANY, 2, 0); var c: Vector3 = g.core.centroid(a); g.lground = c + Vector3(3, 0, 6); g.mode = "def:0"; for p in g._line(c + Vector3(15, 0, 6)): g.core.cmd(JSON.stringify({"Defense": {"k": 0, "x": p[0].x, "y": p[0].z, "rot": 0}}))
	var free := range(900).map(func(i): return h + Vector3(i % 30 * 3 - 45, 0, i / 30 * 3 - 45)).filter(func(p): return g.core.can_place(3, p.x, p.z, PI / 2)); ok(not free.is_empty(), "place pour une usine"); g.w.dist = 60.; g.w.snap_cam(free[0]); await wait(3); g.set_process(false)
	g.set_process(true); g.core.set_speed(1.); g._refresh(); var own: int = g.hud.own.size(); g.mode = "build:3"; g.rot = deg_to_rad(75.); await mouse(at(g, free[0])); await hold("rot_l"); ok((g.ghost.visible or headless) and Ghost.cap(g.rot) == 16384, "touche de rotation pendant la pose"); await tap(at(g, free[0])); ok(await until(func(): g._refresh(); return g.hud.own.size() == own + 1, 10.), "usine posée au clic"); g.set_process(false)
	g.mode = "build:1"; g.rot = 0.; var near := range(24).map(func(i): return put + Vector3.RIGHT.rotated(Vector3.UP, i * TAU / 24) * 9.).filter(func(p): return g._site(p).distance_to(p) > 1.5 and g.core.can_place(1, g._site(p).x, g._site(p).z, 0.)); ok(not near.is_empty(), "bataille : bâtiment serré contre la caserne"); await hold("magnet"); ok(not App.opt.magnet and g._site(put) == put, "bataille : touche de collage"); await hold("magnet")
	for m in ["build:3", "def:1"]:
		g.mode = m; g.rot = 0.; var e := InputEventKey.new(); e.physical_keycode = App.key("rot_l"); e.pressed = true; g._key(e); g._ghost(at(g, free[0])); ok(is_equal_approx(g.rot, PI / 12) and g.ghost.visible and not g.ghost.empty() and g.mode == m, "aperçu et rotation de " + m); await shot("apercu_" + m.get_slice(":", 0))
	g.set_process(true)
	g.mode = "bmenu"; g.core.set_speed(1.); await wait(4); g.w.dist = 34.; g.w.snap_cam(put); await shot("base"); g._menu(); await wait(2); await shot("pause"); g._close(); g.core.cmd("\"Surrender\""); ok(await until(func(): return g.ended, 10.), "fin de partie"); await shot("fin"); done = true
func editeur() -> void:
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Essai", 128)); var e: Editor = main.screen; await wait(3); var k: Object = main.core; for i in 6: k.ed_brush(0, 40, 40, 14, 40)
	k.ed_brush(4, 64, 20, 9, 3); ok(k.ed_add(20, 64, 90, 0., 5 | 2 << 4, 4), "maison posée"); ok(not k.ed_add(20, 65, 90, 0., 5 | 2 << 4, 4), "superposition refusée"); e.tool = ["TOWN", 208, "scierie"]; ok(e._models().size() > 3, "catalogue : %d scieries" % e._models().size()); e._paint(Vector3(100, 0, 100)); ok(e.note.text == "", "scierie posée"); e.last = Vector3.INF; e.tool = ["TOWN", 120, "quarters"]; for i in e._models().size(): e.opt.pick = i; e._props()
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Essai", 192)); e = main.screen; await wait(3); e.w.dist = 60.; e.w.snap_cam(Vector3(60, 0, 60)); await wait(3)
	for t in [["BUILDINGS", 20, "HOUSE"], ["TOWN", 206, "industrie"], ["WORKS", 40, "BRIDGE"], ["RULES", 110, "START"]]:
		e.tool = t; e._props(); var n: int = k.ed_bytes().size(); await tap(e.w.cam.unproject_position(Vector3(60, 0, 60))); ok(k.ed_bytes().size() > n and e.note.text == "", "posé au clic : " + t[2]); e._undo(); ok(k.ed_bytes().size() == n, "annulé : " + t[2])
	# matériaux : la liste ne propose que les familles de l'ouvrage, et le choix change la carte ; les roues ne vont que dans l'eau
	for t in [["BUILDINGS", 25, "STACK"], ["BUILDINGS", 26, "WATERTOWER"], ["BUILDINGS", 27, "MILL"], ["TOWN", 200, "maison"]]:
		e.tool = t; e.opt.pick = 0; e._coats(); e._props(); await wait(2); var l := e.props.find_children("*", "OptionButton", true, false).filter(func(b): return b.item_count > 5 and b.get_item_icon(1) != null); ok(l.size() == (2 if t[1] == 200 else 1) and (t[1] == 200) == (l[0].item_count > e.cat.materials.size()), "matériaux proposés : %s %s" % [t[2], l.map(func(b): return b.item_count)])
		var raw: PackedByteArray = k.ed_bytes(); var p := e.w.cam.unproject_position(Vector3(60, 0, 60)); await tap(p); var auto: PackedByteArray = k.ed_bytes(); e._undo(); l[0].select(3); l[0].item_selected.emit(3); ok(e.opt.skin == l[0].get_item_id(3), "matériau retenu"); await tap(p); ok(auto != raw and k.ed_bytes().size() > auto.size(), "matériau posé : " + l[0].get_item_text(3)); e._undo(); ok(k.ed_bytes() == raw, "annulé : " + t[2])
	e.tool = ["WORKS", 31, "WHEEL0"]; e._props(); var dry: int = k.ed_bytes().size(); await tap(e.w.cam.unproject_position(Vector3(60, 0, 60))); ok(k.ed_bytes().size() == dry and e.note.text != "", "roue refusée à terre"); e._undo()
	k.ed_brush(4, 60, 60, 14, 5); k.ed_refresh(); e.w.refresh_ground(); await wait(3); for t in 3: e.tool = ["WORKS", 31 + t, "WHEEL%d" % t]; e._props(); await tap(e.w.cam.unproject_position(Vector3(56 + 5 * t, k.ground_y(56 + 5 * t, 60), 60))); ok(k.ed_bytes().size() > dry and e.note.text == "", "roue posée dans l'eau : %d %s" % [t, e.note.text]); dry = k.ed_bytes().size()
	await shot("roues"); main.editor(ClassDB.class_call_static("Core", "ed_blank", "Essai", 192)); e = main.screen; await wait(3); e.w.dist = 60.; e.w.snap_cam(Vector3(60, 0, 60)); await wait(3)
	# collage : la seconde maison, posée à 2 m et de biais, vient contre la première ; touche pour le couper
	e.tool = ["BUILDINGS", 20, "HOUSE"]; e.rot = 0.; e._props(); await tap(e.w.cam.unproject_position(Vector3(60.5, 0, 60.5))); await tap(e.w.cam.unproject_position(Vector3(72.5, 0, 61.5))); var s := core_free.bind(k)
	ok(not s.call(64.5, 60) and not s.call(65.5, 60) and not s.call(74.5, 57.5) and s.call(75.5, 60) and s.call(74.5, 56.5), "maisons mitoyennes, façades alignées"); await shot("collage"); await hold("magnet"); ok(not App.opt.magnet, "éditeur : touche de collage"); await tap(e.w.cam.unproject_position(Vector3(72.5, 0, 69.5))); ok(s.call(72.5, 64.5) and not s.call(72.5, 69.5), "pose libre sans collage"); await hold("magnet"); ok(App.opt.magnet, "collage rétabli"); for i in 3: e._undo()
	e.tool = ["BUILDINGS", 20, "HOUSE"]; e.rot = 0.; e._props(); await hold("rot_l"); ok(e.rot > 0. and e.w.yaw == 0., "éditeur : rotation de l'élément"); e.tool = ["RELIEF", 0]; e._props(); await hold("rot_l"); ok(e.w.yaw > 0., "éditeur : rotation de la vue"); await hold("north"); ok(e.w.yaw == 0., "éditeur : vue au nord")
	App.opt.keys = {"right": KEY_D, "zoom_out": KEY_KP_SUBTRACT}; var x: float = e.w.focus.x; await hold("right"); ok(e.w.focus.x > x, "éditeur : touche de défilement reconfigurée"); var far: float = e.w.dist; await hold("zoom_out"); ok(e.w.dist > far, "éditeur : touche de recul reconfigurée"); e._save(); await wait(1); x = e.w.focus.x; await hold("right"); ok(e.w.focus.x == x, "éditeur : saisie du nom sans défilement"); e.name_ed.text = "Essai"; e._commit_save("Essai"); App.opt.keys = {}
	e.w.dist = 110.; e.w.snap_cam(Vector3(62, 0, 62)); await wait(2); e.set_process(false)  # la souris ne déplace plus l'aperçu
	for t in [["BUILDINGS", 29, "BASILICA", 2], ["TOWN", 206, "industrie", 1], ["WORKS", 40, "BRIDGE", 1], ["WORKS", 10, "WIRE", 1], ["TOWN", 120, "quarters", 1]]:
		e.tool = t.slice(0, 3); e.rot = 0.; e._turn(0); e._props(); e._turn(t[3]); var g := Vector3(60, 0, 58); e.laid = Vector3.INF; e._ghost(g); ok(not e.ghost.empty() and not e.brush.visible and e.rot > 0., "aperçu : %s à %s" % [t[2], e.cap.value]); await shot("apercu_" + t[2])
		if t[1] == 29:
			e._paint(g); ok(e.note.text == "" and not k.ed_can(20, g.x, g.z, 0., 5 | 2 << 4, 4), "basilique posée"); e.set_process(true); await wait(3); e.set_process(false); await shot("basilique"); e.last = Vector3.INF; e._ghost(g + Vector3(8, 0, 0)); await shot("apercu_refus"); k.ed_brush(5, g.x + 9, g.z + 9, 2., 0.); ok(k.ed_can(20, g.x, g.z, 0., 5 | 2 << 4, 4), "basilique effacée"); k.ed_refresh(); e.w.refresh_ground(); e.set_process(true); await wait(2); e.set_process(false)
	e.set_process(true); e.last = Vector3.INF; e.tool = ["TOWN", 120, "quarters"]; e.opt.pick = 1; e._props(); e._paint(Vector3(96, 0, 96)); ok(e.note.text == "", "quartier posé"); e.tool = ["NATURE", 0]; e._paint(Vector3(90, 0, 40)); e._check(); ok(k.ed_check().is_empty(), "carte jouable : " + e.note.text); k.ed_refresh(); e.w.refresh_ground(); e.w.dist = 75.; await wait(3); await shot("editeur"); e._test(); ok(await until(func(): return main.screen is Game and tick() > 10, 30.), "essai de la carte"); DirAccess.remove_absolute("user://maps/Essai.rtsmap"); done = true
## Routes : tracé point par point et à main levée, abandon, annulation, refus, gomme ; herbe recyclée sur une carte de 2304 m.
func routes() -> void:
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Essai", 192)); var e: Editor = main.screen; await wait(3); var k: Object = main.core; e.w.dist = 110.; e.w.snap_cam(Vector3(90, 0, 90)); await wait(3); var p := func(x: float, z: float) -> Vector2: return e.w.cam.unproject_position(Vector3(x, k.ground_y(x, z), z))
	var n := func() -> int: return k.road_parts().size()
	await press(e.ui, "ED_TAB_ROADS"); await press(e.ui, "ED_TAR"); ok(e.tool == ["ROADS", 0, "TAR"], "outil goudron"); e.set_process(false)  # sans affichage, le curseur reste en (0, 0) : une image lente y poserait un point à main levée
	for q in [[70, 80], [90, 80], [105, 95]]: await tap(p.call(q[0], q[1]))
	ok(e.way.size() == 3 and n.call() == 0, "trois points posés"); e.set_process(true); await mouse(p.call(110, 80)); e.set_process(false); ok(e.draft.get_child_count() > 0, "aperçu du tracé"); await shot("route_trace"); await tap(p.call(105, 95)); ok(e.way.is_empty() and n.call() > 0 and e.w.ways.get_child_count() > 0 and e.undo.size() == 1, "route achevée en visant le dernier point"); await wait(3); await shot("route")
	e._undo(); ok(n.call() == 0, "route annulée"); await tap(p.call(70, 80)); await tap(p.call(100, 80)); for d in [true, false]: var i := InputEventKey.new(); i.keycode = KEY_ESCAPE; i.pressed = d; Input.parse_input_event(i); await wait(3)
	ok(e.way.is_empty() and n.call() == 0 and main.screen == e, "tracé abandonné"); e.set_process(true)
	# à main levée : bouton maintenu
	var at := func(x: float, z: float) -> Vector2: return get_window().get_final_transform() * p.call(x, z)
	await mouse(p.call(66, 84)); Input.parse_input_event(_btn(at.call(66, 84), true)); await wait(3)
	for i in 6: e._paint(Vector3(66 + i * 11, 0, 84 + i * 3)); await wait(1)
	Input.parse_input_event(_btn(at.call(66, 84), false)); await wait(3); ok(e.way.size() >= 5, "tracé à main levée : %d points" % e.way.size()); e._finish(); ok(n.call() > 0, "route à main levée")
	ok(k.ed_road_snap(Vector2(78, 90), 6.).distance_to(Vector2(78, 90)) > .5, "accrochage à la route"); e.last = Vector3.INF; ok(k.ed_add(20, 90, 60, 0., 5 | 2 << 4, 4), "maison posée"); ok(not k.ed_road(1, 3., true, 1, PackedVector2Array([Vector2(90, 40), Vector2(90, 75)])), "route refusée sous une maison")
	await press(e.ui, "ED_ERASER"); e.radius = 30.; var old: int = k.ed_bytes().size(); await tap(p.call(90, 90)); ok(k.ed_road_snap(Vector2(90, 90), 20.) == Vector2(90, 90) and k.ed_bytes().size() != old, "route gommée")
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Grande", 2304)); e = main.screen; await wait(3); var turf: Array = e.w.turf.l; ok(turf.size() < 1500, "herbe : %d carrés" % turf.size()); e.w.dist = 40.
	for q in [Vector3(200, 0, 200), Vector3(2200, 0, 2100)]: e.w.snap_cam(q); await wait(3); ok(turf.any(func(t): return Vector2(t.position.x - q.x, t.position.z - q.z).length() < 16.), "herbe autour de la vue en %d, %d" % [q.x, q.z])
	ok(k.ed_add(20, 2200, 2100, 0., 5 | 2 << 4, 4), "maison au bout de la carte"); done = true
## Bâtiments au degré et murs empilés, à la souris et au clavier.
func degre() -> void:
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Essai", 128)); var e: Editor = main.screen; await wait(3); var k: Object = main.core; e.w.dist = 60.; e.w.snap_cam(Vector3(60, 0, 60)); await wait(3); var pix := func(x: float, z: float) -> Vector2: return e.w.cam.unproject_position(Vector3(x, 0, z))
	e.tool = ["BUILDINGS", 20, "HOUSE"]; e.rot = 0.; e._props(); e.cap.value = 30; await hold("rot_l"); ok(e.cap.value == 45, "touche : 15°"); var c := InputEventKey.new(); c.physical_keycode = App.key("rot_r"); c.pressed = true; c.ctrl_pressed = true; for i in 12: e._unhandled_input(c)
	ok(e.cap.value == 33 and is_equal_approx(e.rot, deg_to_rad(33.)), "Ctrl : 1°, soit %s" % e.cap.value); await tap(pix.call(52, 52)); var s := core_free.bind(k); var u := Vector3.RIGHT.rotated(Vector3.UP, e.rot); var o := Vector3(52, 0, 52); var on := func(q: Vector3) -> bool: return not s.call(q.x, q.z)
	ok(on.call(o + u * 4.6) and on.call(o - u * 4.6) and not on.call(o + Vector3(4.6, 0, 2.6)), "maison posée à 33°"); var p := o + u * 11.4 + u.rotated(Vector3.UP, PI / 2); await tap(pix.call(p.x, p.z)); ok(on.call(o + u * 5.3) and on.call(o + u * 14.6) and not on.call(o + u * 15.4), "voisine collée de biais")
	e.tool = ["WORKS", 12, "WALL"]; e.opt.rows = 2; e.rot = 0.; e._props(); var n: int = k.ed_bytes().size(); e.set_process(false)  # sans affichage, le curseur reste en (0, 0)
	for t in 2:  # la seconde passe monte sur la première
		var b := _btn(pix.call(50, 68), true); e._unhandled_input(b); for x in [51, 57, 66]: e._paint(Vector3(x, 0, 68 + (x - 50) / 8.))
		b.pressed = false; e._unhandled_input(b)
		var h := range(8).map(func(i): return snappedf(k.ed_snug(12, Vector3(50, 0, 68) + Vector3(16, 0, 2).normalized() * i * 2., atan2(16., 2.), 0, 0).y, .01)); ok(h.all(func(y): return y == snappedf(1.7 * (t + 1), .01)), "mur continu après %d passes : %s" % [t + 1, h])
	e.set_process(true); ok(k.ed_bytes().size() > n, "murs enregistrés"); e.tool = ["WORKS", 14, "FENCE"]; e._props(); await tap(pix.call(62, 80)); e._ghost(Vector3(62, 0, 80)); e.laid = Vector3.INF; e.set_process(false); e._ghost(Vector3(62.2, 0, 80.1)); ok(e.lift > 2. and not e.ghost.empty(), "aperçu au-dessus de la clôture : %.2f m" % e.lift); await shot("pose"); done = true
## Vrai clic sur chaque commande visible sous `root` : bouton pressé, choix ouvert puis modifié, curseur déplacé. `skip` : textes ou infobulles des boutons à laisser.
func press_all(root: Control, skip := []) -> void:
	for id in root.find_children("*", "Control", true, false).map(func(c): return c.get_instance_id()):
		var c := instance_from_id(id) as Control; if c == null or not c.is_visible_in_tree() or not (c is BaseButton or c is Slider) or c is BaseButton and (c.disabled or c.text in skip or c.tooltip_text in skip): continue
		await exert(c)
## Vrai clic sur une commande : bouton, curseur ou liste.
func exert(c: Control) -> void:
	var what: String = "%s « %s »" % [c.get_class(), tr(c.text) if c is Button else ""]; await reveal(c)
	var hit := [false]; var note := func(_v = null) -> void: hit[0] = true
	if c is Slider: c.value_changed.connect(note); await tap(c.get_global_rect().position + c.size * Vector2(.9 if c.value < (c.min_value + c.max_value) / 2. else .1, .5))
	elif c is OptionButton:
		if c.item_count < 2: return
		c.item_selected.connect(note); await tap(c.get_global_rect().get_center(), 1); var m: PopupMenu = c.get_popup(); if not m.visible: ok(false, what + " : liste fermée"); return
		var row := m.get_theme_font("font").get_height(m.get_theme_font_size("font_size")) + m.get_theme_constant("v_separation"); await tap(Vector2(m.position) + Vector2(m.size.x / 2., m.get_theme_stylebox("panel").get_margin(SIDE_TOP) + row * ((1 if c.selected == 0 else 0) + .5))); if is_instance_valid(m) and m.visible: m.hide()  # une longue liste défile : sa hauteur ne dit pas celle d'une ligne
	else: c.pressed.connect(note); await tap(c.get_global_rect().get_center())
	ok(hit[0], what)
## Façades réglées une à une, à la souris : choix du panneau, portées, matériau, ouvertures, écriteau, retour à l'origine ; puis un bâtiment de 20 sur 20.
func facades() -> void:
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Essai", 192)); var e: Editor = main.screen; await wait(3); var k: Object = main.core; k.ed_add(20, 60, 60, 0., 5 | 3 << 4, 0); k.ed_add(20, 90, 60, 0., 5, 0); k.ed_refresh(); e.w.dist = 34.; e.w.snap_cam(Vector3(60, 0, 62)); e.tool = ["FACADES", 130, "FACADE"]; e._props(); await wait(3)
	var state := func() -> Dictionary: return JSON.parse_string(k.ed_wall(e.aimed, e.span))
	var face := func(x: float, y: float) -> void: await tap(e.w.cam.unproject_position(Vector3(x, k.ground_y(60, 63.5) + y, 63.)))
	await tap(e.w.cam.unproject_position(Vector3(50, 0, 72))); ok(e.aimed.is_empty(), "clic au sol : aucune façade"); await face.call(58., 3.9); ok(Array(e.aimed) == [1, 0, 1, 1], "façade visée : %s" % e.aimed); ok(e.frame.multimesh.instance_count == 1, "façade encadrée"); await shot("facade_choix")
	for i in 5: e.span = 1; e._props(); await wait(2); await exert(e.props.find_children("*", "BaseButton", true, false)[i])  # chaque réglage reconstruit le panneau
	ok(e.aimed.size() == 4 and state.call().skin == 255, "façade toujours choisie")
	var name_ := func(t: String) -> int: return JSON.parse_string(ClassDB.class_call_static("Core", "catalog")).materials.find_custom(func(m): return m.id == t)
	e.span = 4; e._dress(3, 0); e.span = 1; e._dress(0, name_.call("rouge")); e._dress(2, int(e.cat.signs[0][0])); e.span = 0; e._dress(1, "f".unicode_at(0)); await wait(3); var d: Dictionary = state.call(); ok(d.skin == name_.call("rouge") and d.panel == "f".unicode_at(0) and d.sign == e.cat.signs[0][0], "étage réglé")
	e.span = 1; e._sign_text("BOULANGERIE"); await wait(2); ok(state.call().text == "BOULANGERIE" and JSON.parse_string(k.custom_signs()).size() == 1, "écriteau libre affiché")
	await face.call(58., 1.3); ok(e.aimed[2] == 0 and state.call().skin == 255, "rez-de-chaussée inchangé"); e.span = 1; e._dress(1, "v".unicode_at(0)); e._dress(0, name_.call("doree")); await face.call(56., 6.5); e.span = 3; e._dress(0, name_.call("colombage")); await wait(3); ok(e.frame.multimesh.instance_count == 4, "étage entier encadré"); await shot("facade_etages")
	var n: int = e.undo.size(); e._undo(); ok(e.undo.size() == n - 1 and state.call().skin == 255, "réglage annulé"); e.span = 4; e._dress(3, 0); await face.call(58., 3.9); d = state.call(); ok(d.skin == 255 and d.panel == 0 and d.sign == 0 and d.text == "", "bâtiment remis d'origine")
	e.tool = ["BUILDINGS", 20, "HOUSE"]; e.opt.len = 20; e.opt.floors = 20; e._props(); e._paint(Vector3(80, 0, 100)); e.opt.len = 5; e.opt.floors = 2; ok(e.note.text == "" and not k.ed_can(20, 97.5, 100, 0., 5, 0) and k.ed_can(20, 105.5, 100, 0., 5, 0), "maison de 40 m posée"); e.w.dist = 110.; e.w.snap_cam(Vector3(80, 0, 100)); await wait(3); await shot("vingt"); done = true
## Écran de création de carte, puis tous les boutons de l'éditeur, outil par outil.
func boutons() -> void:
	main.menu(); await until(func(): return main.screen.page != null); var m: Menu = main.screen; m._editor(); await wait(3); await press_all(m.page, ["GENERATE", "OSM_TITLE", "BLANK", "ED_LOAD", "BACK"])
	for t in ["GENERATE", "OSM_TITLE", "BLANK", "ED_LOAD", "BACK"]:
		main.menu(); await until(func(): return main.screen.page != null); m = main.screen; m._editor(); await wait(3); var old := m.page.get_instance_id(); await press(m.page, t); ok(await until(func(): return main.screen is Editor or main.screen.page.get_instance_id() != old, 30.), "création de carte : " + tr(t))
		if t == "OSM_TITLE": await wait(2); await press_all(main.screen.page, ["OSM_SEARCH", "OSM_IMPORT", "BACK"])
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Essai", 128)); var e: Editor = main.screen; await wait(3)
	await press_all(e.ui, ["SAVE", "ED_TEST", "QUIT_MENU"]); await press(e.ui, "SAVE"); await press_all(e.save_dlg); ok(not is_instance_valid(e.save_dlg) and FileAccess.file_exists("user://maps/Essai.rtsmap"), "carte enregistrée")
	for t in [["BUILDINGS", 20, "HOUSE"], ["BUILDINGS", 21, "NAVE"], ["BUILDINGS", 26, "WATERTOWER"], ["TOWN", 206, "industrie"], ["WORKS", 40, "BRIDGE"], ["PORT", 60, "QUAY"], ["NATURE", 51, "TREE5"], ["SOIL", 0, "GRASS"], ["ROADS", 0, "TAR"]]: e.tool = t; e._props(); await wait(2); print("-- ", t[2]); await press_all(e.props)
	for td in Editor.TABS:
		await press(e.ui, "ED_TAB_" + td[0])
		for c in td[1]:
			if c in Editor.T:
				for t in Editor.T[c]: await press(e.ui, "ED_" + t[0]); ok(e.tool == [c, t[1], t[0]], "outil choisi : " + tr("ED_" + t[0]))
	ok(e.core.ed_add(100, 64., 64., 0., 0, 0), "zone posée"); await press(e.ui, "ED_TEST"); ok(await until(func(): return main.screen is Game, 30.), "essai de la carte")
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Essai", 128)); e = main.screen; await wait(3); await press(e.ui, "QUIT_MENU"); ok(await until(func(): return main.screen is Menu), "retour au menu"); DirAccess.remove_absolute("user://maps/Essai.rtsmap"); done = true
## Amène une commande à l'écran dans sa liste défilante.
func reveal(c: Control) -> void:
	var up := c.get_parent()
	while up and not up is ScrollContainer: up = up.get_parent()
	if up: up.ensure_control_visible(c); await wait(2)
## Vrai clic sur le bouton de ce texte.
func press(root: Control, t: String) -> void:
	for c: Button in root.find_children("*", "Button", true, false):
		if (c.text != t and c.tooltip_text != t) or not c.is_visible_in_tree(): continue
		await reveal(c)
		await tap(c.get_global_rect().get_center()); return
	ok(false, "bouton absent : " + t)
## Serveur HTTP local, à l'adresse `http` : `reply` reçoit la requête et rend [statut, corps, en-têtes éventuels]. Rend de quoi l'arrêter.
var http := ""
func serve(reply: Callable) -> Callable:
	var srv := TCPServer.new(); srv.listen(0, "127.0.0.1"); http = "http://127.0.0.1:%d/" % srv.get_local_port(); var step := func() -> void:
		if not srv.is_connection_available(): return
		var c := srv.take_connection(); var req := PackedByteArray(); var size := -1; var t0 := Time.get_ticks_msec()
		while Time.get_ticks_msec() - t0 < 2000:
			c.poll(); if c.get_available_bytes() > 0: req.append_array(c.get_data(c.get_available_bytes())[1])
			var s := req.get_string_from_utf8(); var e := s.find("\r\n\r\n"); if e > 0: var m := RegEx.create_from_string("(?i)content-length: (\\d+)").search(s); size = e + 4 + (int(m.get_string(1)) if m else 0)
			if size > 0 and req.size() >= size: break
			OS.delay_msec(1)
		var r: Array = reply.call(req.get_string_from_utf8()); c.put_data(("HTTP/1.1 %s\r\nContent-Length: %d\r\n%sConnection: close\r\n\r\n" % [r[0], r[1].size(), r[2] if r.size() > 2 else ""]).to_utf8_buffer()); c.put_data(r[1]); for i in 20: c.poll(); OS.delay_msec(1)
	get_tree().process_frame.connect(step); return func(): get_tree().process_frame.disconnect(step); srv.stop()
## Import d'un lieu réel, services remplacés par un serveur HTTP local : aucune requête ne sort.
func lieu() -> void:
	ok(Place.coords("https://www.openstreetmap.org/#map=15/49.4400/1.0900").get("lon") == 1.09 and Place.coords("49.44, -1.09").get("lat") == 49.44 and Place.coords("Rouen").is_empty(), "coordonnées reconnues")
	var log_ := []; var png := Image.create_empty(256, 256, false, Image.FORMAT_RGB8); png.fill(Color8(128, 20, 0)); var osm := FileAccess.get_file_as_bytes(ProjectSettings.globalize_path("res://").path_join("../sim/tests/lieu.json")); var keep: Dictionary = App.opt.duplicate();
	var stop := serve(func(txt: String) -> Array:
		log_.append(txt); var b := "[{\"name\":\"Essai-sur-Seine\",\"display_name\":\"Essai-sur-Seine, France\",\"lat\":\"49.44\",\"lon\":\"1.09\"}]".to_utf8_buffer(); if " /osm" in txt: b = osm
		if " /dem" in txt: b = png.save_png_to_buffer()
		return ["504 Occupé" if " /panne" in txt else "200 OK", b])
	App.opt.merge({"geocoder": http + "find", "overpass": http + "panne " + http + "osm", "elevation": http + "dem/{z}/{x}/{y}.png", "ign": ""}, true); for f in DirAccess.get_files_at("user://lieux"): DirAccess.remove_absolute("user://lieux/" + f)
	main.menu(); ok(await until(func(): return main.screen.page != null), "menu affiché"); main.screen._place(); var p: Place = main.screen.page; ok(p.go.disabled, "création bloquée sans lieu"); p.find.text = "Essai"; p._search(); ok(await until(func(): return p.hits.get_child_count() > 0 and not p.busy, 10.), "lieu trouvé"); await shot("lieu"); p.hits.get_child(0).pressed.emit(); ok(p.label == "Essai-sur-Seine" and not p.go.disabled, "lieu choisi")
	p._import(); ok(await until(func(): return main.screen is Editor, 40.), "carte importée, relais après panne"); if not main.screen is Editor: print(p.note.text); return
	var k: Object = main.core; await wait(3); ok(k.ed_check().is_empty(), "carte jouable"); ok("OpenStreetMap" in JSON.parse_string(ClassDB.class_call_static("Core", "map_info", k.ed_bytes())).credit, "sources citées"); ok(log_.all(func(r): return "User-Agent: Escarmouche/" in r), "client identifié : %d requêtes" % log_.size()); main.screen.w.dist = 110.; await wait(3); await shot("lieu_carte")
	var n := log_.size(); main.menu(); await until(func(): return main.screen.page != null); main.screen._place(); p = main.screen.page; p._pick(Vector2i(49440000, 1090000), "Essai"); p._import(); ok(await until(func(): return main.screen is Editor, 40.) and log_.size() == n, "second import sans requête"); stop.call(); App.opt = keep; main.menu(); done = true
## Mise à jour depuis un serveur local, dans un dossier de jeu factice : refus, reprise après erreur, remplacement.
func maj() -> void:
	var d := OS.get_user_data_dir().path_join("jeu"); var put := func(f: String, t: String) -> void: var h := FileAccess.open(d.path_join(f), FileAccess.WRITE); h.store_string(t); h.close()
	var get_ := func(f: String) -> String: return FileAccess.get_file_as_string(d.path_join(f)) if FileAccess.file_exists(d.path_join(f)) else ""
	var list := func(build: int, files: Dictionary) -> String:
		var o := {}; for f in files: var l: Array = Array(files[f].split(" ")).map(func(b): return b + " "); l[-1] = l[-1].trim_suffix(" "); o[f] = {"size": files[f].length(), "sha256": files[f].sha256_text(), "blocks": l.map(func(b): return [b.length(), b.sha256_text().left(16)])}
		return JSON.stringify({"build": build, "version": "9.%d" % build, "files": o})
	var web := {}; var log_ := []; var cut := [true]; var range_ := RegEx.create_from_string("bytes=(\\d+)-(\\d+)"); var stop := serve(func(txt: String) -> Array:
		var f := txt.get_slice(" ", 1).trim_prefix("/"); log_.append(f); if f.begins_with("vieux/"): return ["302 Found", PackedByteArray(), "Location: %s\r\n" % (web.vers + f.trim_prefix("vieux/"))]
		var g := range_.search(txt) if cut[0] and f in web else null; if g: log_[-1] += "[%s]" % g.get_string().trim_prefix("bytes="); return ["206 Partial Content", web[f].to_utf8_buffer().slice(int(g.get_string(1)), int(g.get_string(2)) + 1)]
		return ["200 OK", web[f].to_utf8_buffer()] if f in web else ["404 Not Found", PackedByteArray()])
	DirAccess.make_dir_recursive_absolute(d); var v1 := {"jeu.exe": "moteur", "jeu.pck": "ancien commun"}; var v2 := {"jeu.exe": "moteur", "jeu.pck": "nouveau commun", "plus.dll": "ajout"}; for f in v1: put.call(f, v1[f])
	put.call("maj.json", list.call(1, v1)); main.menu(); ok(await until(func(): return main.screen.page != null), "menu affiché"); var m: Maj = main.maj; main.add_child(m); m.dir = d; ok(" · 1970-01-01" in m.label() or " · 1969-12-31" in m.label(), "build affiché : " + m.label()); var runs := [0]; m.restart = func(): runs[0] += 1
	var cfg := func(u: String, auto := false) -> void: put.call("maj.cfg", "[maj]\nurl=\"%s\"\nauto=%s\n" % [u, auto]); await m.check()
	await cfg.call(""); ok(not m.btn.visible and log_.is_empty(), "adresse vide : rien")
	for u in ["ftp://exemple.fr/", "exemple.fr", "file:///jeu"]: await cfg.call(u); ok(m.note == "MAJ_URL" and log_.is_empty(), "adresse refusée : " + u)
	await cfg.call(http); ok(m.note == "MAJ_NET" and m.btn.visible and not m.btn.disabled, "manifeste absent signalé")
	for f in ["../jeu.exe", "C:x.dll", "maj.cfg", "a/b", "MAJ.JSON"]: web["maj.json"] = list.call(2, {f: "x"}); await m.check(); ok(m.note == "MAJ_BAD", "nom refusé : " + f)
	for b in [1, 0]: web["maj.json"] = list.call(b, v2); await m.check(); ok(m.note == "" and not m.btn.visible, "pas de retour en arrière : %d" % b)
	web["maj.json"] = list.call(2, v2); web["jeu.pck"] = "falsifi commun"; web["plus.dll"] = "ajout"; await m.check(); ok(m.btn.visible and "9.2" in m.btn.text and m.todo == ["jeu.pck", "plus.dll"], "proposée : " + m.btn.text); await shot("maj"); await m.install(); ok(m.note == "MAJ_BAD" and get_.call("jeu.pck") == v1["jeu.pck"] and runs[0] == 0, "fichier falsifié refusé")
	web["jeu.pck"] = v2["jeu.pck"]; m.url = "https://exemple.fr/"; ok(not m._safe("http://exemple.fr/") and m._safe("https://autre.fr/"), "HTTPS non dégradé en HTTP"); web.vers = "ftp://exemple.fr/"; await cfg.call(http + "vieux"); ok(m.note == "MAJ_NET", "redirection hors HTTP refusée"); web.vers = http; await m.check(); ok(m.note == "" and m.news, "redirection suivie")
	var tmp := d.path_join("maj"); DirAccess.make_dir_absolute(tmp); DirAccess.copy_absolute(d.path_join("jeu.pck"), tmp.path_join("jeu.pck")); ok(not m._swap(tmp) and get_.call("jeu.pck") == v1["jeu.pck"] and get_.call("jeu.exe") == "moteur" and '"build":1' in get_.call("maj.json"), "échec à mi-chemin : tout est remis en place")
	log_.clear(); main.screen._sub(Options); m.install(); await until(func(): return m.got == 13, 10.); await wait(5); ok(runs[0] == 0 and get_.call("jeu.pck") == v1["jeu.pck"], "attend le menu principal"); main.screen.home(); ok(await until(func(): return runs[0] == 1, 5.), "relance"); ok("jeu.pck[0-7]" in log_ and not log_.any(func(f): return "jeu.exe" in f), "seul le bloc modifié est téléchargé")
	ok(v2.keys().all(func(f): return get_.call(f) == v2[f]) and get_.call("jeu.pck.old") == v1["jeu.pck"] and "vieux" in get_.call("maj.cfg") and not DirAccess.dir_exists_absolute(tmp), "fichiers remplacés, configuration gardée")
	await m.check(); ok(not m.btn.visible and get_.call("jeu.pck.old") == "", "à jour, ancienne version effacée"); web["maj.json"] = list.call(3, v1); web.merge(v1, true); await cfg.call(http, true); ok(await until(func(): return runs[0] == 2, 10.) and get_.call("jeu.pck") == v1["jeu.pck"], "installation d'office")
	for x in ["serveur sans requête partielle", "fichier local modifié"]:
		cut[0] = x[0] == "f"; var w: Dictionary = v1 if cut[0] else v2; if cut[0]: put.call("jeu.pck", "altere  !!")
		web["maj.json"] = list.call(5 if cut[0] else 4, w); web.merge(w, true); await cfg.call(http); await m.install(); ok(m.note == "" and get_.call("jeu.pck") == w["jeu.pck"], x + " : fichier entier repris")
	stop.call(); done = true
