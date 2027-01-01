extends RefCounted
## Document commun au Studio et au serveur MCP. Les deux alpha sont des données.
const CHANNELS := ["color", "team", "roughness"]
const HISTORY_BYTES := 96 * 1024 * 1024
var images: Array[Image] = []
var originals: Array[Image] = []
var history: Array = []
var future: Array = []
var dirty := [false, false]
var channel := 0
var radius := 10.0
var hardness := .7
var opacity := 1.0
var tolerance := .1
var color := Color("bd9657")
var value := .5
var last := Vector2.INF
var tree: TriangleMesh
var faces := PackedVector3Array()
var coords := PackedVector2Array()
var lines := PackedVector2Array()

func setup(albedo: Image, surface: Image) -> void:
	images.clear()
	originals.clear()
	for source in [albedo, surface]:
		var img: Image = source.duplicate()
		if img.is_compressed(): img.decompress()
		img.clear_mipmaps()
		img.convert(Image.FORMAT_RGBA8)
		images.append(img)
		originals.append(img.duplicate())
	history.clear()
	future.clear()
	dirty = [false, false]
	last = Vector2.INF

func set_original(i: int, base: Image) -> void:
	if not base: return
	var img := base.duplicate() as Image
	if img.is_compressed(): img.decompress()
	img.clear_mipmaps()
	img.convert(Image.FORMAT_RGBA8)
	if img.get_size() != images[i].get_size():
		img.resize(images[i].get_width(),images[i].get_height())
	originals[i] = img

func bind_mesh(mesh: Mesh) -> void:
	tree = null
	lines.clear()
	coords.clear()
	faces.clear()
	if not mesh or mesh.get_surface_count() == 0: return
	var data := mesh.surface_get_arrays(0)
	if data[Mesh.ARRAY_TEX_UV] == null: return
	var verts: PackedVector3Array = data[Mesh.ARRAY_VERTEX]
	var uv: PackedVector2Array = data[Mesh.ARRAY_TEX_UV]
	var indices = data[Mesh.ARRAY_INDEX]
	if indices == null or indices.is_empty(): indices = range(verts.size())
	for i in indices:
		faces.append(verts[i])
		coords.append(uv[i])
	if faces.is_empty(): return
	tree = TriangleMesh.new()
	tree.create_from_faces(faces)
	for i in range(0, coords.size(), 3):
		for j in 3:
			lines.append(coords[i + j])
			lines.append(coords[i + (j + 1) % 3])

func ray_uv(origin: Vector3, direction: Vector3) -> Vector2:
	if not tree or direction.is_zero_approx(): return Vector2.INF
	var hit := tree.intersect_ray(origin, direction.normalized())
	if hit.is_empty(): return Vector2.INF
	var i := int(hit.face_index) * 3
	var b := Geometry3D.get_triangle_barycentric_coords(hit.position, faces[i], faces[i+1], faces[i+2])
	var uv := coords[i] * b.x + coords[i+1] * b.y + coords[i+2] * b.z
	return uv.posmod(1.0)

func index() -> int: return 1 if channel == 2 else 0
func image() -> Image: return images[index()]

func snapshot(i: int) -> Dictionary:
	return {"i":i, "img":images[i].duplicate(), "edited":dirty[i], "channel":channel}

func mark() -> void:
	history.append(snapshot(index()))
	future.clear()
	var total := 0
	for i in range(history.size()-1, -1, -1):
		total += history[i].img.get_data_size()
		if (total > HISTORY_BYTES or history.size()-i > 32) and i < history.size()-1:
			history = history.slice(i+1)
			break
	dirty[index()] = true
	last = Vector2.INF

func undo(redo := false) -> bool:
	var src := future if redo else history
	if src.is_empty(): return false
	var state: Dictionary = src.pop_back()
	channel = state.channel
	var dst := history if redo else future
	dst.append(snapshot(state.i))
	images[state.i] = state.img
	dirty[state.i] = state.edited
	last = Vector2.INF
	return true

func pixel(uv: Vector2) -> Vector2i:
	return Vector2i(uv * Vector2(image().get_size())).clamp(Vector2i.ZERO, image().get_size()-Vector2i.ONE)

func sample(uv: Vector2) -> Color:
	var c := image().get_pixelv(pixel(uv))
	return Color(c, 1) if channel == 0 else Color(c.a, c.a, c.a)

func mix_at(p: Vector2i, strength: float, erase: bool) -> void:
	var img := image()
	var old := img.get_pixelv(p)
	var dst := originals[index()].get_pixelv(p) if erase else Color(color, value)
	if channel == 0:
		dst.a = old.a
	else:
		dst = Color(old, dst.a)
	img.set_pixelv(p, dst if strength >= 1.0 else old.lerp(dst, strength))

func dab(at: Vector2, erase: bool) -> void:
	var side := image().get_size()
	var r := ceili(radius)
	var c := Vector2i(at)
	for y in range(maxi(0,c.y-r), mini(side.y,c.y+r+1)):
		for x in range(maxi(0,c.x-r), mini(side.x,c.x+r+1)):
			var d := Vector2(x,y).distance_to(at) / radius
			if d > 1.0: continue
			var weight := 1.0 if d <= hardness else (1.0-d)/(1.0-hardness)
			mix_at(Vector2i(x,y), opacity * weight, erase)

func stroke(uv: Vector2, erase := false, projected := false) -> void:
	if not uv.is_finite():
		last = Vector2.INF
		return
	var at := Vector2(pixel(uv))
	var distance := last.distance_to(at)
	if not last.is_finite() or (projected and distance > maxf(2.5 * radius, 10.0)):
		dab(at, erase)
	elif distance > 0.0:
		var steps := ceili(distance / maxf(.5, radius * .32))
		for s in range(1, steps+1): dab(last.lerp(at, float(s)/steps), erase)
	last = at

func fill(uv: Vector2) -> void:
	var img := image()
	var size := img.get_size()
	var start := pixel(uv)
	var ref := img.get_pixelv(start)
	var stack := PackedInt32Array([start.y * size.x + start.x])
	var visited := PackedByteArray()
	visited.resize(size.x * size.y)
	var head := 0
	visited[stack[0]] = 1
	while head < stack.size():
		var i := stack[head]
		head += 1
		var p := Vector2i(i % size.x, i / size.x)
		var c := img.get_pixelv(p)
		var diff := maxf(absf(c.r-ref.r), maxf(absf(c.g-ref.g), absf(c.b-ref.b))) if channel == 0 else absf(c.a-ref.a)
		if diff > tolerance: continue
		mix_at(p, opacity, false)
		if p.x > 0 and not visited[i-1]: visited[i-1] = 1; stack.append(i-1)
		if p.x+1 < size.x and not visited[i+1]: visited[i+1] = 1; stack.append(i+1)
		if p.y > 0 and not visited[i-size.x]: visited[i-size.x] = 1; stack.append(i-size.x)
		if p.y+1 < size.y and not visited[i+size.x]: visited[i+size.x] = 1; stack.append(i+size.x)

func adjust(hue: float, saturation: float, brightness: float) -> void:
	channel = 0
	mark()
	var img := image()
	for y in img.get_height():
		for x in img.get_width():
			var c := img.get_pixel(x,y)
			img.set_pixel(x,y,Color.from_hsv(fposmod(c.h+hue,1.0), clampf(c.s*saturation,0,1),clampf(c.v*brightness,0,1),c.a))

func reset_channel() -> void:
	mark()
	var img := image()
	var src := originals[index()]
	for y in img.get_height():
		for x in img.get_width():
			var c := img.get_pixel(x,y)
			var original := src.get_pixel(x,y)
			img.set_pixel(x,y,Color(original,c.a) if channel == 0 else Color(c,original.a))
