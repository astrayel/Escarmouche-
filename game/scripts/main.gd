extends Node
## Enchaînement des écrans : menu (avec bataille de démonstration), partie, éditeur.
var core: Object = ClassDB.instantiate("Core")
var screen: Node
func _ready() -> void:
	randomize(); await get_tree().process_frame; await Icons.make(self)
	if Bench.wanted(): add_child(Bench.new(self)); return
	menu()
func swap(n: Node) -> void:
	if screen: remove_child(screen); screen.queue_free()
	screen = n; add_child(n)
func menu(msg := "") -> void: core.quit(); swap(Menu.new(self, msg))
func game(marks := PackedByteArray()) -> void: swap(Game.new(self, marks))
func editor(b: PackedByteArray) -> void: core.quit(); swap(Editor.new(self, b))
func _notification(w: int) -> void:
	if w == NOTIFICATION_WM_CLOSE_REQUEST: core.quit(); get_tree().quit()
