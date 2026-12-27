extends Node
## Deux instances réelles sur la boucle locale : `role=hote` ou `role=client`. Compare les ticks et guette toute désynchronisation.
var main: Node; var host := false; var bad := []; var goal := 1500
func _ready() -> void:
	host = "role=hote" in OS.get_cmdline_user_args(); var c: Object = main.core; await get_tree().process_frame
	if host:
		print("héberge : ", c.host("Hôte", "Essai", 47811)); c.use_map(FileAccess.get_file_as_bytes("res://maps/01.rtsmap")); c.edit_lobby(JSON.stringify({"size": 200}))
		while JSON.parse_string(c.lobby()).slots[1].kind != "Human" or not JSON.parse_string(c.lobby()).slots[1].ready: c.advance(.02); await get_tree().process_frame
		print("démarrage : ", c.start(7))
	else:
		await get_tree().create_timer(1.).timeout; c.search(true); await get_tree().create_timer(1.5).timeout; var f: Array = JSON.parse_string(c.search(true)); print("découverte UDP : ", f.size(), " partie(s)"); print("connexion : '", c.join("127.0.0.1:47811", "Client", 0), "'")
	var on := false; var sent := false
	while not on:
		for n in c.advance(.02):
			if n[0] == "start": on = c.begin()
			if n[0] in ["lost", "refused"]: print("ECHEC ", n); get_tree().quit(1); return
		if not host and not sent and JSON.parse_string(c.lobby()).get("starts", 0) > 0: sent = true; c.mine(1, 1, Rules.RECRUIT, true)
		await get_tree().process_frame
	main.game(); var g: Game = main.screen; c.cmd(JSON.stringify({"Ready": {"on": true}})); var w := Time.get_ticks_msec(); var last := 0; if host: c.set_speed(4.)
	while int(g.hud.tick) < goal and Time.get_ticks_msec() - w < 80000 and main.screen == g:
		await get_tree().process_frame; var t := int(g.hud.tick)
		if t > last + 200: last = t; var all: PackedInt64Array = c.gather(Game.ANY, 2, 0); g.sel = all; g._order(Game.O.AMOVE, Vector3(randf() * 160, 0, randf() * 160)); c.cmd(JSON.stringify({"Air": {"x": 80, "y": 80, "dir": 0}}))
	var logs := g.log_box.get_children().map(func(l): return l.text) if main.screen == g else ["perdu"]; print("tick ", g.hud.tick, " joueurs ", g.hud.players.map(func(p): return [p.pop, p.kills]), " messages ", logs); var fine := int(g.hud.tick) >= goal and not str(logs).to_lower().contains("sync")
	if host: await get_tree().create_timer(12.).timeout; print("RESULTAT ", "OK" if fine else "ECHEC"); c.quit(); get_tree().quit(); return
	# Le client quitte puis revient avec son jeton, l'hôte disparaît ensuite : le client doit reprendre la partie.
	var back: String = App.opt.back; main.menu(); await get_tree().process_frame; main.screen._join("127.0.0.1:47811"); fine = await until(func(): return main.screen is Game and int(main.screen.hud.get("tick", 0)) > goal + 40) and back != "" and fine; print("retour au tick ", main.screen.hud.tick if fine else -1)
	if fine: fine = await until(func(): return JSON.parse_string(c.lobby()).get("host", false), 40.); var t := int(main.screen.hud.tick) if main.screen is Game else 0; print("relève au tick ", t); fine = await until(func(): return main.screen is Game and int(main.screen.hud.tick) > t + 60, 30.) and fine
	print("RESULTAT ", "OK" if fine else "ECHEC"); c.quit(); get_tree().quit()
func until(f: Callable, s := 20.) -> bool:
	var t := Time.get_ticks_msec(); while not f.call(): await get_tree().process_frame; if Time.get_ticks_msec() - t > s * 1000.: return false
	return true
