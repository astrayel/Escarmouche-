//! Le serveur et le Studio utilisent le même moteur de peinture Godot.
use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn schemas() -> Vec<Value> {
    let model = json!({"type":"string","description":"Identifiant du modèle natif"});
    let id = json!({"type":"string","pattern":"^[a-z0-9_-]{1,48}$"});
    let channel = json!({"enum":["color","team","roughness"],"default":"color"});
    let vec3 = json!({"type":"array","minItems":3,"maxItems":3,"items":{"type":"number"}});
    let point = json!({"oneOf":[
        {"type":"array","minItems":2,"maxItems":2,"items":{"type":"number","minimum":0,"maximum":1}},
        {"type":"object","required":["origin","direction"],"properties":{"origin":vec3,"direction":vec3}}
    ]});
    let unit_interval = json!({"type":"number","minimum":0,"maximum":1});
    let op = json!({"type":"object","required":["tool"],"properties":{
        "tool":{"enum":["brush","erase","fill","adjust"]},
        "points":{"type":"array","minItems":1,"maxItems":2048,"items":point},
        "radius":{"type":"number","minimum":1,"maximum":128},
        "color":{"type":"string","pattern":"^#[0-9a-fA-F]{6}$"},
        "value":unit_interval,"opacity":unit_interval,"hardness":unit_interval,"tolerance":unit_interval,
        "hue":{"type":"number","minimum":-0.5,"maximum":0.5},
        "saturation":{"type":"number","minimum":0,"maximum":2},
        "brightness":{"type":"number","minimum":0,"maximum":2}
    }});
    let def = |name:&str, text:&str, properties:Value, required:Value| json!({
        "name":name,"description":text,"inputSchema":{"type":"object","properties":properties,"required":required}
    });
    vec![
        def("list_unit_templates","Liste les 30 modèles natifs avec noms et classes.",json!({}),json!([])),
        def("get_unit_template","Lit la fiche complète du modèle sans écrire.",json!({"model":model}),json!(["model"])),
        def("create_from_template","Crée une variante indépendante sans écraser un fichier existant.",json!({"model":model,"id":id,"camp":{"enum":["b","r"]}}),json!(["model","id"])),
        def("inspect_texture","Dimensions, limites du modèle et prélèvements UV [u,v] ou rayons 3D locaux {origin,direction} en mètres, pose de repos.",json!({"id":id,"channel":channel,"points":{"type":"array","maxItems":2048,"items":point}}),json!(["id"])),
        def("preview_texture","Renvoie un aperçu PNG du canal à plat, de 512 px maximum.",json!({"id":id,"channel":channel}),json!(["id"])),
        def("paint_texture","Peint une variante et sauvegarde le PNG. points = trait UV [u,v] ou rayons 3D locaux {origin,direction}. radius en pixels, color pour couleur, value pour masque ou rugosité. erase restaure le modèle. dry_run vérifie sans écrire.",json!({"id":id,"channel":channel,"dry_run":{"type":"boolean"},"operations":{"type":"array","minItems":1,"maxItems":64,"items":op}}),json!(["id","operations"])),
    ]
}

fn engine() -> Result<Command,String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    for name in ["Escarmouche.exe","Escarmouche.x86_64","Escarmouche"] {
        let path = exe.with_file_name(name);
        if path.is_file() { return Ok(Command::new(path)); }
    }
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../game");
    if !project.join("project.godot").exists() { return Err("Placez le Studio à côté du jeu pour peindre.".into()); }
    let mut cmd = Command::new(env::var_os("GODOT").unwrap_or_else(|| "godot".into()));
    cmd.arg("--path").arg(project);
    Ok(cmd)
}

pub(super) fn run(store:&UnitStore, name:&str, args:&Value) -> Result<Value,String> {
    let id = args["id"].as_str().ok_or("id manquant")?;
    let mut unit = store.get_unit(id).ok_or("Variante introuvable")?;
    if unit["id"] != id || prototype(id).is_some() { return Err("Identifiant invalide".into()); }
    let model = unit["appearance"]["costume"].as_str().unwrap_or("rifle");
    prototype(model).ok_or("Modèle inconnu")?;
    let mut inputs = json!({});
    for (field,exts) in [("custom_texture",&[".png",".jpg",".jpeg",".webp"][..]),("custom_surface",&[".png"][..]),("custom_mesh",&[".glb"][..])] {
        let file = unit["appearance"][field].as_str().unwrap_or("");
        if file.is_empty() { continue; }
        if !is_safe_asset_file(file,exts) { return Err(format!("Fichier non pris en charge : {field}")); }
        let path = store.dir.join(file);
        if !path.is_file() || path.is_symlink() { return Err(format!("Fichier absent ou lien : {file}")); }
        inputs[field] = json!(std::path::absolute(path).map_err(|e| e.to_string())?);
    }
    let suffix = if matches!(unit["appearance"]["helmet"].as_str(),Some("r"|"stahlhelm")) { "r" } else { "b" };
    let mesh = if matches!(model,"truck"|"acar") { model.into() } else { format!("{model}_{suffix}") };
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let dir = env::temp_dir().join(format!("escarmouche-paint-{}-{stamp}",std::process::id()));
    fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let run_job = || -> Result<Value,String> {
        let request = json!({"name":name,"args":args,"model":mesh,"inputs":inputs});
        fs::write(dir.join("job.json"),request.to_string()).map_err(|e| e.to_string())?;
        let mut cmd = engine()?;
        #[cfg(windows)] {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let out = cmd.args(["--headless","--quit-after","30","--","--studio-texture"]).arg(&dir)
            .output().map_err(|e| format!("Godot : {e}"))?;
        let mut result:Value = fs::read(dir.join("result.json")).ok().and_then(|b| serde_json::from_slice(&b).ok())
            .ok_or_else(|| format!("Échec de la peinture : {}",String::from_utf8_lossy(&out.stderr).chars().take(500).collect::<String>()))?;
        if let Some(err) = result["error"].as_str() { return Err(err.into()); }
        if !out.status.success() { return Err("Échec du moteur de peinture".into()); }
        if name == "paint_texture" && args["dry_run"] != true {
            let (field,suffix) = if args["channel"]=="roughness" { ("custom_surface","surface") } else { ("custom_texture","albedo") };
            let file = format!("{id}_{suffix}_{stamp}.png");
            let path = store.dir.join(&file);
            unit["appearance"][field] = json!(file);
            fs::copy(dir.join("paint.png"),&path).map_err(|e| e.to_string())?;
            // Préserver également les champs du mod inconnus du Studio.
            let tmp = store.dir.join(format!(".{id}_{stamp}.tmp"));
            let dest = store.dir.join(format!("{id}.json"));
            if let Err(e) = fs::write(&tmp, serde_json::to_string_pretty(&unit).map_err(|e| e.to_string())?)
                .and_then(|_| fs::rename(&tmp,dest)) {
                let _ = fs::remove_file(tmp);
                let _ = fs::remove_file(path);
                return Err(e.to_string());
            }
            result["file"] = json!(file);
            result["saved"] = json!(true);
        }
        Ok(result)
    };
    let mut run_job = run_job;
    let result = run_job();
    let _ = fs::remove_dir_all(dir);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn templates_match_game() {
        let store = UnitStore::new(env::temp_dir());
        assert_eq!(templates().len(),30);
        for u in templates() {
            let copy = store.normalize(&u);
            assert!(store.validate(&copy).is_empty(),"{copy}");
            sim::rules::parse_custom_unit(&copy.to_string()).unwrap();
            assert_eq!(copy["class"],u["class"]);
            for key in ["radius","turret","cargo","crew","setup","speed","hp"] {
                assert_eq!(copy["stats"][key],u["stats"][key],"{key}");
            }
        }
    }
}
