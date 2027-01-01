extends Node
var main: Node
var failed := false

func check(ok: bool, label: String) -> void:
	if not ok:
		failed = true
		print("ECHEC ",label)

func _ready() -> void:
	await get_tree().process_frame
	main.menu()
	await get_tree().process_frame
	var menu: Node = main.screen
	menu.mass_menu(0,5000,42)
	await get_tree().process_frame
	for b in menu.page.find_children("*","Button",true,false):
		if b.text == "MASS_PREPARE":
			b.pressed.emit()
			break
	await get_tree().process_frame
	var battle: Node = main.screen
	if battle == menu:
		print("ECHEC lancement")
		get_tree().quit(1)
		return
	check(main.core.mass_tick() == 0 and battle.paused,"pause initiale")
	check(main.core.mass_counts() == PackedInt32Array([2500,2500,0]),"deux camps")
	battle._closeup()
	if DisplayServer.get_name() != "headless":
		for i in 12: await get_tree().process_frame
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("user://mass.png")
	battle._speed(3)
	battle._toggle()
	for i in 500:
		await get_tree().process_frame
		if main.core.mass_tick() >= 5: break
	battle._toggle()
	var tick: int = main.core.mass_tick()
	for i in 4: await get_tree().process_frame
	check(tick >= 5 and tick == main.core.mass_tick(),"pause")
	battle._restart()
	await get_tree().process_frame
	check(main.core.mass_tick() == 0 and main.screen.battle_seed == 42,"rejouer")
	main.screen._back()
	await get_tree().process_frame
	check(main.screen is Menu,"retour")
	print("ECHEC" if failed else "RESULTAT OK")
	get_tree().quit(1 if failed else 0)
