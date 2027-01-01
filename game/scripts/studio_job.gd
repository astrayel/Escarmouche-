extends RefCounted
## Adaptateur sans fenêtre. Seul le lanceur Rust publie les fichiers dans units/.
const Paint := preload("res://scripts/studio_paint.gd")
var doc := Paint.new()
var budget := 64000000.0

func run(dir: String) -> void:
	var job = JSON.parse_string(FileAccess.get_file_as_string(dir.path_join("job.json")))
	var result := execute(job,dir) if job is Dictionary else {"error":"Requête illisible"}
	var out := FileAccess.open(dir.path_join("result.json"),FileAccess.WRITE)
	if out:
		out.store_string(JSON.stringify(result))
		out.close()

func vector(a: Variant, n: int) -> bool:
	return a is Array and a.size() == n and a.all(func(v): return (v is float or v is int) and is_finite(v))

func point(p: Variant) -> Vector2:
	if vector(p,2):
		var uv := Vector2(p[0],p[1])
		if uv == uv.clamp(Vector2.ZERO,Vector2.ONE): return uv
	if p is Dictionary and vector(p.get("origin"),3) and vector(p.get("direction"),3):
		var a: Array = p.origin
		var b: Array = p.direction
		return doc.ray_uv(Vector3(a[0],a[1],a[2]),Vector3(b[0],b[1],b[2]))
	return Vector2.INF

func execute(job: Dictionary, dir: String) -> Dictionary:
	var args: Dictionary = job.args
	var files: Dictionary = job.inputs
	var model: String = job.model
	if model.get_file() != model or not ResourceLoader.exists(Assets.DIR + model + "_a.png"): return {"error":"Modèle absent"}
	var got := {}
	if files.has("custom_mesh"):
		got = Assets.bake_glb_to_game_mesh(files.custom_mesh,model)
		if got.is_empty(): return {"error":"GLB incompatible"}
	var mesh: Mesh = got.mesh if got else Assets.mesh(model)[0][0]
	var maps: Array[Image] = []
	for i in 2:
		var file: String = files.get("custom_surface" if i else "custom_texture","")
		var key := "normal" if i else "albedo"
		var img: Image
		if file: img = Image.load_from_file(file)
		elif got.has(key): img = Assets.image(got[key])
		else: img = Assets.raw_png(Assets.DIR + model + ("_n.png" if i else "_a.png"))
		if not img or img.get_width() > 4096 or img.get_height() > 4096: return {"error":"Texture absente ou supérieure à 4096 px"}
		maps.append(img)
	doc.setup(maps[0],maps[1])
	doc.bind_mesh(mesh)
	for i in 2:
		if files.has("custom_surface" if i else "custom_texture"):
			var key := "normal" if i else "albedo"
			doc.set_original(i, Assets.image(got[key]) if got.has(key) else Assets.raw_png(Assets.DIR + model + ("_n.png" if i else "_a.png")))
	doc.channel = Paint.CHANNELS.find(args.get("channel","color"))
	if doc.channel < 0: return {"error":"Canal invalide"}
	var img := doc.image()
	var bounds := mesh.get_aabb()
	var result := {"model":model,"width":img.get_width(),"height":img.get_height(),"channel":Paint.CHANNELS[doc.channel],
		"min":[bounds.position.x,bounds.position.y,bounds.position.z],"max":[bounds.end.x,bounds.end.y,bounds.end.z],"samples":[]}
	if job.name == "preview_texture":
		var thumb: Image = img.duplicate()
		var ratio := minf(1,512.0/maxi(thumb.get_width(),thumb.get_height()))
		thumb.resize(maxi(1,roundi(thumb.get_width()*ratio)),maxi(1,roundi(thumb.get_height()*ratio)),Image.INTERPOLATE_BILINEAR)
		for y in thumb.get_height():
			for x in thumb.get_width():
				var c := thumb.get_pixel(x,y)
				thumb.set_pixel(x,y,Color(c,1) if doc.channel == 0 else Color(c.a,c.a,c.a))
		return {"preview_png":Marshalls.raw_to_base64(thumb.save_png_to_buffer())}
	if job.name == "inspect_texture":
		var pts = args.get("points",[])
		if not pts is Array or pts.size()>2048: return {"error":"Liste de points invalide"}
		for p in pts:
			var uv := point(p)
			if not uv.is_finite(): result.samples.append(null)
			else: result.samples.append({"uv":[uv.x,uv.y],"value":("#"+doc.sample(uv).to_html(false)) if doc.channel == 0 else doc.sample(uv).r})
		return result
	var ops = args.get("operations")
	if not ops is Array or ops.is_empty() or ops.size()>64: return {"error":"1 à 64 opérations requises"}
	for op in ops:
		if not op is Dictionary: return {"error":"Opération invalide"}
		var err := apply_op(op)
		if err: return {"error":err}
	result.saved = false
	result.operations = ops.size()
	if not args.get("dry_run",false) and img.save_png(dir.path_join("paint.png")) != OK: return {"error":"Écriture PNG impossible"}
	return result

func apply_op(op: Dictionary) -> String:
	var tool := str(op.get("tool",""))
	if tool not in ["brush","erase","fill","adjust"]: return "Outil inconnu"
	for key in ["radius","opacity","hardness","tolerance","value","hue","brightness","saturation"]:
		if key in op and not (op[key] is int or op[key] is float): return "Valeur numérique requise"
	if tool == "adjust":
		if doc.channel != 0: return "La correction nécessite le canal couleur"
		budget -= doc.image().get_width()*doc.image().get_height()
		if budget < 0: return "Lot trop volumineux"
		doc.adjust(clampf(op.get("hue",0),-.5,.5),clampf(op.get("saturation",1),0,2),clampf(op.get("brightness",1),0,2))
		doc.history.clear()
		return ""
	var pts = op.get("points")
	if not pts is Array or pts.is_empty() or pts.size()>2048: return "Trait vide ou trop long"
	if tool == "fill" and pts.size()!=1: return "Le pot attend un seul point"
	var hex := str(op.get("color","#ffffff"))
	if not Color.html_is_valid(hex) or hex.length()!=7: return "Couleur attendue au format #rrggbb"
	doc.color = Color(hex)
	doc.value = clampf(op.get("value",.5),0,1)
	doc.radius = clampf(op.get("radius",10),1,128)
	doc.opacity = clampf(op.get("opacity",1),0,1)
	doc.hardness = clampf(op.get("hardness",.7),0,1)
	doc.tolerance = clampf(op.get("tolerance",.1),0,1)
	doc.last = Vector2.INF
	for p in pts:
		var uv := point(p)
		if not uv.is_finite(): return "UV invalide ou rayon hors du modèle"
		var d := doc.last.distance_to(Vector2(doc.pixel(uv))) if doc.last.is_finite() else 0.0
		budget -= doc.image().get_width()*doc.image().get_height() if tool == "fill" else (1 + d/maxf(.5,doc.radius*.32))*4*doc.radius*doc.radius
		if budget < 0: return "Lot trop volumineux"
		if tool == "fill": doc.fill(uv)
		else: doc.stroke(uv,tool=="erase",p is Dictionary)
	return ""
