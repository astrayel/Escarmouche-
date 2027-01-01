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
	var editor = battle.deploy
	var initial: String = main.core.mass_hash()
	for i in 4: await get_tree().process_frame
	var cam: Camera3D = battle.world.cam
	var a := cam.unproject_position(Vector3(323,0,107))
	var b := cam.unproject_position(Vector3(344,0,276))
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.position = a
	get_viewport().push_input(press,true)
	var motion := InputEventMouseMotion.new()
	motion.position = b
	motion.button_mask = MOUSE_BUTTON_MASK_LEFT
	get_viewport().push_input(motion,true)
	check(editor.preview.get("valid",false),"aperçu du tracé")
	var release := press.duplicate() as InputEventMouseButton
	release.pressed = false
	release.position = b
	get_viewport().push_input(release,true)
	check(main.core.mass_hash() != initial,"placement à la souris")
	editor._undo()
	check(main.core.mass_hash() == initial,"annuler le tracé")
	check(editor._commit(PackedInt32Array([0,32300,10700,34400,27600,150,0,1])),"formation A")
	check(editor._commit(PackedInt32Array([1,42000,11000,43700,27800,125,0,0])),"formation B")
	var drawn: String = main.core.mass_hash()
	if DisplayServer.get_name() != "headless":
		for i in 6: await get_tree().process_frame
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("user://formations.png")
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
	check(not editor.visible and not main.core.mass_place(PackedInt32Array([0])),"verrouillage")
	battle._restart()
	await get_tree().process_frame
	check(main.core.mass_tick() == 0 and main.screen.battle_seed == 42,"rejouer")
	check(main.core.mass_hash() == drawn,"rejouer les formations")
	main.screen._back()
	await get_tree().process_frame
	check(main.screen is Menu,"retour")
	print("ECHEC" if failed else "RESULTAT OK")
	get_tree().quit(1 if failed else 0)
