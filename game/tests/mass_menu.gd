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
	check(editor._commit(PackedInt32Array([0,32300,10700,34400,27600,150,0,1,1,2500])),"formation A")
	check(editor._commit(PackedInt32Array([1,42000,11000,43700,27800,125,0,0,1,2500])),"formation B")
	var single: String = main.core.mass_hash()
	for i in range(1,8):
		editor._split(i)
		check(editor.saved[1].size()==i+1,"division du camp B")
		editor._undo()
		check(main.core.mass_hash()==single,"annulation de la division")
	editor._split(2)
	editor._pick(1)
	var before: String = main.core.mass_hash()
	var other: PackedInt32Array = battle.plans[1].duplicate()
	for i in 4: other[10+i] = other[1+i]
	check(not editor._commit(other) and main.core.mass_hash()==before,"conflit de formations")
	editor.start = Vector3(428,0,151)
	editor.end = Vector3(428,0,233)
	editor.order.select(1)
	check(editor._commit(editor._spec()),"B2 avance")
	check(battle.plans[1][16]==1 and battle.plans[1][7]==0,"ordre local")
	editor.kind.select(2)
	editor.kind.item_selected.emit(2)
	check(battle.plans[1][17]==2,"type B2")
	editor.partner.select(1)
	editor.partner.item_selected.emit(1)
	editor.strength.get_line_edit().text = "1000"
	editor._transfer()
	check(battle.plans[1][18]==1000 and battle.plans[1][27]==666 and battle.plans[1][9]==834,"transfert B3 vers B2")
	editor._undo()
	check(battle.plans[1][18]==833,"annuler le transfert")
	editor.strength.get_line_edit().text = "1000"
	editor._transfer()
	editor._reset()
	editor._undo()
	check(editor.active[1]==1 and editor.saved[1].size()==3 and battle.plans[1][18]==1000,"récupération des groupes")
	editor.team.select(0)
	editor._split(2)
	editor._pick(0)
	editor.start = Vector3(324,0,63)
	editor.end = Vector3(350,0,133)
	check(editor._commit(editor._spec()),"aile gauche")
	editor.kind.select(4)
	editor.kind.item_selected.emit(4)
	editor._pick(2)
	editor.start = Vector3(350,0,251)
	editor.end = Vector3(324,0,321)
	check(editor._commit(editor._spec()),"aile droite")
	for t in [1,0]:
		var click := press.duplicate() as InputEventMouseButton
		click.position = editor._badge(editor.saved[t][1]).get_center()
		get_viewport().push_input(click,true)
		check(editor.team.selected==t and editor.active[t]==1 and not editor.start.is_finite(),"sélection sur la carte")
	editor.kind.select(3)
	editor.kind.item_selected.emit(3)
	editor.order.select(3)
	editor.order.item_selected.emit(3)
	check(battle.plans[0][17]==3 and battle.plans[0][16]==3,"mitrailleurs en position")
	check(main.core.mass_counts()==PackedInt32Array([2500,2500,0]),"totaux inchangés")
	var drawn: String = main.core.mass_hash()
	if DisplayServer.get_name() != "headless":
		for i in 6: await get_tree().process_frame
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("user://armees.png")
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
	menu = main.screen
	var left := menu.page.find_child("SideA",true,false) as SpinBox
	var right := menu.page.find_child("SideB",true,false) as SpinBox
	left.get_line_edit().text = "180"
	right.get_line_edit().text = "433"
	for button in menu.page.find_children("*","Button",true,false):
		if button.text == "MASS_PREPARE":
			button.pressed.emit()
			break
	await get_tree().process_frame
	battle = main.screen
	editor = battle.deploy
	check(main.core.mass_counts()==PackedInt32Array([180,433,0]),"armées asymétriques")
	for t in 2:
		editor.team.select(t)
		editor._split(2)
		for j in 3:
			editor._pick(j)
			var unit_type: int = [[8,21,14],[1,15,7]][t][j]
			var idx: int = editor.KINDS.find(unit_type)
			editor.kind.select(idx)
			editor.kind.item_selected.emit(idx)
			check(battle.plans[t][9*j+8]==unit_type,"gabarit "+str(unit_type))
			check(battle.plans[t][9*j+5]>=editor._minimum(),"espacement automatique")
	check(battle.plans[1][9]==145 and battle.plans[0][9]==60,"répartition inégale")
	editor.team.select(0)
	editor._pick(1)
	drawn = main.core.mass_hash()
	if DisplayServer.get_name() != "headless":
		for i in 8: await get_tree().process_frame
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("user://mixte.png")
	battle._closeup()
	if DisplayServer.get_name() != "headless":
		for i in 20: await get_tree().process_frame
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("user://blindes.png")
	battle._toggle()
	for i in 500:
		await get_tree().process_frame
		if main.core.mass_tick()>=5: break
	check(main.core.mass_tick()>=5,"combat mixte")
	battle._restart()
	await get_tree().process_frame
	check(main.core.mass_hash()==drawn and main.screen.side_a==180 and main.screen.count==613,"rejouer en asymétrique")
	main.screen._back()
	await get_tree().process_frame
	check(main.screen.page.find_child("SideB",true,false).value==433,"restauration du menu")
	print("ECHEC" if failed else "RESULTAT OK")
	get_tree().quit(1 if failed else 0)
