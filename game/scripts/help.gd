class_name Help
extends PanelContainer
## Mode d'emploi intégré.
signal closed
func _ready() -> void:
	set_anchors_and_offsets_preset(PRESET_CENTER); grow_horizontal = GROW_DIRECTION_BOTH; grow_vertical = GROW_DIRECTION_BOTH; var v := VBoxContainer.new(); add_child(v); v.add_child(App.text("HELP", 28, App.GOLD, true)); var t := RichTextLabel.new(); t.bbcode_enabled = true; t.custom_minimum_size = Vector2(820, 520); t.add_theme_color_override("default_color", App.INK); t.add_theme_font_override("bold_font", load("res://fonts/Inter-Bold.otf"))
	t.text = tr("HELP_TEXT").format({"card": " ".join(range(Game.CARD.size()).map(func(i): return App.label("c%d" % i))), "build": App.label("build"), "army": App.label("army"), "idle": App.label("idle"), "squad": App.label("squad"), "solo": App.label("solo"), "event": App.label("event"), "home": App.label("home"), "save": App.label("save"), "score": App.label("score"), "rl": App.label("rot_l"), "rr": App.label("rot_r"), "wheel": App.label("wheel"), "retreat": App.label("c12"), "smoke": App.label("c13"), "dig": App.label("c14"), "mute": App.label("c15")}); v.add_child(t); v.add_child(App.button("BACK", func(): closed.emit()))
func _input(e: InputEvent) -> void:
	if e is InputEventKey and e.pressed and e.keycode == KEY_ESCAPE: closed.emit(); get_viewport().set_input_as_handled()
