extends Node
var main: Node
func _ready() -> void:
	await get_tree().process_frame
	main.editor(ClassDB.class_call_static("Core", "ed_blank", "Bassins", 128))
	await get_tree().process_frame
	var e: Editor = main.screen
	var k: Object = main.core
	for i in 12: k.ed_brush(0, 64, 64, 26, 120)
	for i in 8: k.ed_brush(1, 64, 64, 9, 110)
	var bed: float = k.ground_y(64, 64)
	e.tool = ["RELIEF", 7, "LAKE"]
	e._props()
	e._paint(Vector3(64, bed, 64))
	var level: float = k.ed_water_y(64, 64)
	print("BASIN ", bed, " ", level, " ", k.lake_surface().size())
	if level <= bed or e.w.ponds.mesh == null: get_tree().quit(1); return
	var saved: PackedByteArray = k.ed_bytes()
	if not k.ed_open(saved) or k.ed_water_y(64, 64) != level: get_tree().quit(2); return
	e.tool = ["RELIEF", 8, "DRAIN"]
	e._paint(Vector3(64, bed, 64))
	if not k.lake_surface().is_empty() or e.w.ponds.mesh != null: get_tree().quit(3); return
	var catalog: Dictionary = JSON.parse_string(ClassDB.class_call_static("Core", "catalog"))
	for model in catalog.cats.fort:
		var parts: Dictionary = k.ghost(28, int(model[0]), 0)
		print("CASTLE ",model[1]," ",parts.get("wt_stone", []).size()/12)
		if not parts.has("wt_stone"): get_tree().quit(4); return
	print("BASSINS OK")
	get_tree().quit()
