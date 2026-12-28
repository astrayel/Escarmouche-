class_name Ghost
extends Node3D
## Aperçu d'un élément à poser, en bataille comme dans l'éditeur : ses vrais modèles, verts si la pose est possible, rouges sinon.
const GOOD := Color(.55, 1., .45); const BAD := Color(1., .3, .2)
static var mats := {}
var core: Object; var key := []; var parts := []  # [MultiMesh, matériau] d'un exemplaire
func _init(c: Object) -> void: core = c; visible = false
## Position réelle d'un bâtiment, d'un pont ou d'un quartier : calée au mètre, sauf de biais.
static func snap(p: Vector3, a := 0.) -> Vector3: return Vector3(floorf(p.x), p.y, floorf(p.z)) if cap(a) % 16384 == 0 else p
## Cap de la simulation.
static func cap(a: float) -> int: return roundi(fposmod(a, TAU) / TAU * 65536) & 65535
## Rotation par pas de 15°, ou de 1° (`fine`).
static func turn(a: float, n: int, fine: bool) -> float: var s := deg_to_rad(1. if fine else 15.); return fposmod(snappedf(a, s) + n * s, TAU)
static func mat(t: Texture2D) -> ShaderMaterial:
	if t not in mats: mats[t] = Assets.smat("ghost", {"tex_a": t})
	return mats[t]
## Choisit l'objet montré ; `k`, `v` et `w` sont ceux de `Core.ed_add`.
func pick(k: int, v: int, w: int) -> void:
	if key == [k, v, w]: return
	_reset([k, v, w]); var d: Dictionary = core.ghost(k, v, w)
	for n: String in d:
		if n in ["flag", "sails"] or n.ends_with("_f"): continue  # drapeaux et feuillages : matériaux animés
		var l: Array = Assets.mesh(n)[0]; var i := mini(1, l.size() - 1); _part(l[i], d[n], Assets.material(n, i).get_shader_parameter("tex_a"))
## Gabarit sans modèle.
func block(s: Vector3) -> void:
	if key == [s]: return
	_reset([s]); var b := BoxMesh.new(); b.size = s; _part(b, PackedFloat32Array([1, 0, 0, 0, 0, 1, 0, s.y / 2., 0, 0, 1, 0]), null)
func _reset(k: Array) -> void:
	key = k; parts = []; for c in get_children(): c.free()
func _part(m: Mesh, at: PackedFloat32Array, t: Texture2D) -> void: var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.mesh = m; mm.instance_count = at.size() / 12; mm.buffer = at; parts.append([mm, mat(t)])
func empty() -> bool: return parts.is_empty()
## Un exemplaire par emplacement [position, cap].
func put(spots: Array, good: bool) -> void:
	while get_child_count() < spots.size():
		var n := Node3D.new(); add_child(n)
		for p in parts: var i := MultiMeshInstance3D.new(); i.multimesh = p[0]; i.material_override = p[1]; i.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; n.add_child(i)
	for i in get_child_count():
		var n: Node3D = get_child(i); n.visible = i < spots.size(); if not n.visible: continue
		n.transform = Transform3D(Basis(Vector3.UP, spots[i][1]), spots[i][0])
		for c: MultiMeshInstance3D in n.get_children(): c.set_instance_shader_parameter("tint", GOOD if good else BAD)
