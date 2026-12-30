extends Node
## Enchaînement des écrans : menu (avec bataille de démonstration), partie, éditeur.
var core: Object = ClassDB.instantiate("Core")
var screen: Node
var maj := Maj.new()
func _ready() -> void:
	randomize(); await get_tree().process_frame; Rules.refresh(); await Icons.make(self)
	if "--unit-studio" in OS.get_cmdline_user_args() or "--unit-studio" in OS.get_cmdline_args():
		var w := get_window(); w.title = "Escarmouche — Studio d'Unités 3D"
		if DisplayServer.get_name() != "headless": w.mode = Window.MODE_WINDOWED; w.size = Vector2i(1440, 860); w.min_size = Vector2i(1180, 700)
		swap(UnitEditor.new(true)); return
	if Bench.wanted(): add_child(Bench.new(self)); return
	menu(); add_child(maj)
func reload_units() -> void: Rules.refresh(); await Icons.make(self)
func swap(n: Node) -> void:
	if screen: remove_child(screen); screen.queue_free()
	screen = n; add_child(n)
func menu(msg := "") -> void: core.quit(); swap(Menu.new(self, msg))
func game(marks := PackedByteArray()) -> void: swap(Game.new(self, marks))
## Bataille guidée contre un ordinateur facile.
func tutorial() -> void:
	core.solo(App.opt.name); core.use_map(FileAccess.get_file_as_bytes("res://maps/01.rtsmap")); core.edit_lobby(JSON.stringify({"slot": 1, "kind": 2, "team": 1, "level": 4, "mode": 0, "size": 60, "deploy": true})); core.start(1); core.advance(.01); core.begin(); game(); screen.ui.add_child(Tuto.new(screen))
## Exercice `part` du tutoriel de l'unité `kind`, puis page de choix.
func drill(kind: int, part := 0) -> void: core.drill(kind, part, randi()); game(); screen.ui.add_child(Drill.new(screen, kind, part))
func drills() -> void: Snd.quiet(); menu(); screen.drills()
func editor(b: PackedByteArray) -> void: core.quit(); swap(Editor.new(self, b))
func _notification(w: int) -> void:
	if w == NOTIFICATION_WM_CLOSE_REQUEST: core.quit(); get_tree().quit()
