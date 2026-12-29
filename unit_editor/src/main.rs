//! Escarmouche — Éditeur d'unités autonome (exécutable natif) + Serveur MCP (JSON-RPC 2.0).
//! Format ouvert : `escarmouche-unit-v1` (voir `docs/UNIT_FORMAT.md`).
//!
//! Usages :
//!   EscarmoucheUnitEditor.exe [--units-dir <dossier>] [--port 8765] [--no-open]
//!   EscarmoucheUnitEditor.exe --mcp [--units-dir <dossier>]
//!   EscarmoucheUnitEditor.exe list|validate <fichier>|export <dest> [--id <id>]

use serde_json::{json, Map, Value};
use sim::magic::{MAGIC_POWERS, SECRET_CODE};
use sim::rules::weapon_presets;
use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

const FORMAT_VERSION: &str = "escarmouche-unit-v1";
const WEB_HTML: &str = include_str!("web.html");

const HELMETS: &[&str] = &["adrian", "stahlhelm"];
const BUILDINGS: &[&str] = &["hq", "barracks", "stable", "factory", "shipyard", "airfield"];
const SCHOOLS: &[&str] = &["fire", "ice", "storm", "earth", "light", "shadow"];
const EFFECTS: &[&str] = &[
    "blast", "chain", "frost", "heal", "shield", "haste", "stealth",
    "blink", "fear", "drain", "smoke", "transmute", "quake", "barricade",
];

fn costumes_json() -> Value {
    json!([
        {"id": "rifle", "class": "foot", "fr": "Fusilier", "en": "Rifleman"},
        {"id": "sabre", "class": "foot", "fr": "Sabreur", "en": "Sabre infantry"},
        {"id": "smg", "class": "foot", "fr": "Pistolet-mitrailleur", "en": "Submachine gunner"},
        {"id": "lmg", "class": "foot", "fr": "Mitrailleur léger", "en": "Light machine gunner"},
        {"id": "sniper", "class": "foot", "fr": "Tireur d'élite (ghillie)", "en": "Sniper (ghillie)"},
        {"id": "grenadier", "class": "foot", "fr": "Grenadier (musette)", "en": "Grenadier (satchel)"},
        {"id": "sapper", "class": "foot", "fr": "Sapeur (pelle)", "en": "Sapper (spade)"},
        {"id": "flamer", "class": "foot", "fr": "Lance-flammes (réservoirs)", "en": "Flamethrower (tanks)"},
        {"id": "officer", "class": "foot", "fr": "Officier (képi)", "en": "Officer (cap)"},
        {"id": "medic", "class": "foot", "fr": "Médecin (croix)", "en": "Medic (cross)"},
        {"id": "cav_sabre", "class": "horse", "fr": "Cavalier sabre", "en": "Sabre cavalry"},
        {"id": "cav_rifle", "class": "horse", "fr": "Cavalier fusil", "en": "Rifle cavalry"}
    ])
}

fn is_valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 48
        && s.as_bytes()[0].is_ascii_lowercase().then_some(()).or_else(|| s.as_bytes()[0].is_ascii_digit().then_some(())).is_some()
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

fn is_valid_hex_color(s: &str) -> bool {
    let hex = s.strip_prefix('#').unwrap_or(s);
    hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

fn builtin_powers_json() -> Vec<Value> {
    MAGIC_POWERS
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "school": p.school,
                "fr": p.fr,
                "en": p.en,
                "desc_fr": p.desc_fr,
                "desc_en": p.desc_en,
                "effect": format!("{:?}", p.effect).to_lowercase(),
                "cooldown": p.cooldown,
                "range": p.range,
                "radius": p.radius,
                "power": p.power,
            })
        })
        .collect()
}

struct UnitStore {
    dir: PathBuf,
    custom_powers_file: PathBuf,
    magic_unlocked: bool,
}

impl UnitStore {
    fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        let custom_powers_file = dir.join("_custom_powers.json");
        Self { dir, custom_powers_file, magic_unlocked: false }
    }

    fn check_secret(&mut self, code: &str) -> bool {
        if code.trim().eq_ignore_ascii_case(SECRET_CODE) {
            self.magic_unlocked = true;
            true
        } else {
            false
        }
    }

    fn all_powers(&self) -> Vec<Value> {
        let mut out = builtin_powers_json();
        if let Ok(raw) = fs::read_to_string(&self.custom_powers_file) {
            if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&raw) {
                for p in arr {
                    if let Some(pid) = p.get("id").and_then(|v| v.as_str()) {
                        out.retain(|x| x.get("id").and_then(|v| v.as_str()) != Some(pid));
                        out.push(p);
                    }
                }
            }
        }
        out
    }

    fn save_custom_power(&self, p: &Value) -> Result<Value, String> {
        let pid = p.get("id").and_then(|v| v.as_str()).unwrap_or("").trim().to_lowercase();
        if !is_valid_id(&pid) {
            return Err("id de pouvoir invalide (minuscules, chiffres, _ ou -, 1-48 car.)".into());
        }
        let eff = p.get("effect").and_then(|v| v.as_str()).unwrap_or("blast");
        if !EFFECTS.contains(&eff) {
            return Err(format!("effect invalide, attendu parmi {:?}", EFFECTS));
        }
        let sch = p.get("school").and_then(|v| v.as_str()).unwrap_or("fire");
        if !SCHOOLS.contains(&sch) {
            return Err(format!("school invalide, attendu parmi {:?}", SCHOOLS));
        }
        let entry = json!({
            "id": pid,
            "school": sch,
            "fr": p.get("fr").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).unwrap_or(&pid),
            "en": p.get("en").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).unwrap_or(&pid),
            "desc_fr": p.get("desc_fr").and_then(|v| v.as_str()).unwrap_or("Pouvoir personnalisé."),
            "desc_en": p.get("desc_en").and_then(|v| v.as_str()).unwrap_or("Custom arcane power."),
            "effect": eff,
            "cooldown": p.get("cooldown").and_then(|v| v.as_i64()).unwrap_or(240).clamp(40, 1200),
            "range": p.get("range").and_then(|v| v.as_i64()).unwrap_or(5000).clamp(500, 12000),
            "radius": p.get("radius").and_then(|v| v.as_i64()).unwrap_or(450).clamp(150, 1200),
            "power": p.get("power").and_then(|v| v.as_i64()).unwrap_or(180).clamp(10, 1000),
            "color": p.get("color").and_then(|v| v.as_str()).unwrap_or(""),
        });
        let mut cur: Vec<Value> = fs::read_to_string(&self.custom_powers_file)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        cur.retain(|x| x.get("id").and_then(|v| v.as_str()) != Some(&pid));
        cur.push(entry.clone());
        let txt = serde_json::to_string_pretty(&cur).map_err(|e| e.to_string())?;
        fs::write(&self.custom_powers_file, txt).map_err(|e| e.to_string())?;
        Ok(entry)
    }

    fn validate(&self, u: &Value) -> Vec<String> {
        let mut errs = Vec::new();
        let uid = u.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if !is_valid_id(uid) {
            errs.push("id invalide (minuscules, chiffres, _ ou -, 1-48 caractères)".into());
        }
        let costumes = costumes_json();
        let costume_ok = |c: &str| {
            costumes.as_array().map_or(false, |a| a.iter().any(|x| x["id"].as_str() == Some(c)))
        };
        if let Some(ap) = u.get("appearance").and_then(|v| v.as_object()) {
            let c = ap.get("costume").and_then(|v| v.as_str()).unwrap_or("rifle");
            if !costume_ok(c) {
                errs.push(format!("appearance.costume inconnu : {c}"));
            }
            let h = ap.get("helmet").and_then(|v| v.as_str()).unwrap_or("adrian");
            if !HELMETS.contains(&h) {
                errs.push(format!("appearance.helmet doit être parmi {:?}", HELMETS));
            }
            let tint = ap.get("tint").and_then(|v| v.as_str()).unwrap_or("");
            if !tint.is_empty() && !is_valid_hex_color(tint) {
                errs.push("appearance.tint doit être un code hexadécimal #RRGGBB ou vide".into());
            }
        }
        let at = u.get("at").and_then(|v| v.as_str()).unwrap_or("barracks");
        if !BUILDINGS.contains(&at) {
            errs.push(format!("at doit être parmi {:?}", BUILDINGS));
        }
        let wp = weapon_presets();
        let has_w = |id: &str| wp.iter().any(|w| w.id == id);
        if let Some(w1) = u.get("weapon1") {
            if let Some(s) = w1.as_str() {
                if !has_w(s) { errs.push(format!("weapon1 inconnu : {s}")); }
            } else if let Some(p) = w1.get("preset").and_then(|v| v.as_str()) {
                if !has_w(p) { errs.push(format!("weapon1.preset inconnu : {p}")); }
            }
        }
        if let Some(w2) = u.get("weapon2") {
            if let Some(s) = w2.as_str() {
                if !s.is_empty() && s != "none" && !has_w(s) { errs.push(format!("weapon2 inconnu : {s}")); }
            } else if let Some(p) = w2.get("preset").and_then(|v| v.as_str()) {
                if !has_w(p) { errs.push(format!("weapon2.preset inconnu : {p}")); }
            }
        }
        if let Some(mg) = u.get("magic") {
            if !mg.is_null() {
                let mid = mg.get("id").and_then(|v| v.as_str()).unwrap_or("");
                if mid.is_empty() {
                    errs.push("magic doit être null ou un objet {id, cooldown?, power?}".into());
                } else {
                    let known = self.all_powers();
                    let has_eff = mg.get("effect").and_then(|v| v.as_str()).is_some_and(|e| EFFECTS.contains(&e));
                    if !known.iter().any(|p| p["id"].as_str() == Some(mid)) && !has_eff {
                        errs.push(format!("magic.id inconnu : {mid}"));
                    }
                }
            }
        }
        errs
    }

    fn normalize(&self, u: &Value) -> Value {
        let uid = u.get("id").and_then(|v| v.as_str()).unwrap_or("").trim().to_lowercase();
        let ap = u.get("appearance").and_then(|v| v.as_object());
        let vfx = ap.and_then(|a| a.get("vfx")).and_then(|v| v.as_object());
        let st = u.get("stats").and_then(|v| v.as_object());
        let nm = u.get("name").and_then(|v| v.as_object());
        let ds = u.get("description").and_then(|v| v.as_object());
        let c0 = u.get("cost").and_then(|v| v.get(0)).and_then(|v| v.as_i64()).unwrap_or(100).clamp(10, 2000);
        let c1 = u.get("cost").and_then(|v| v.get(1)).and_then(|v| v.as_i64()).unwrap_or(0).clamp(0, 1000);
        let gi = |m: Option<&Map<String, Value>>, k: &str, d: i64, lo: i64, hi: i64| {
            m.and_then(|x| x.get(k)).and_then(|v| v.as_i64()).unwrap_or(d).clamp(lo, hi)
        };
        let gs = |m: Option<&Map<String, Value>>, k: &str, d: &str| -> String {
            m.and_then(|x| x.get(k)).and_then(|v| v.as_str()).filter(|s| !s.is_empty()).unwrap_or(d).to_string()
        };
        let scale = (ap.and_then(|x| x.get("scale")).and_then(|v| v.as_f64()).unwrap_or(1.0).clamp(0.75, 1.45) * 100.0).round() / 100.0;
        let tint_strength = (ap.and_then(|x| x.get("tint_strength")).and_then(|v| v.as_f64()).unwrap_or(0.65).clamp(0.05, 1.0) * 100.0).round() / 100.0;
        let w2 = match u.get("weapon2") {
            None | Some(Value::Null) => Value::Null,
            Some(Value::String(s)) if s.is_empty() || s == "none" => Value::Null,
            Some(v) => v.clone(),
        };
        // Si le pouvoir magique est personnalisé (dans _custom_powers.json), embarque ses paramètres pour le moteur sim
        let mg = match u.get("magic") {
            None | Some(Value::Null) => Value::Null,
            Some(v) => {
                let mut mv = v.clone();
                if let Some(mid) = v.get("id").and_then(|x| x.as_str()) {
                    if sim::magic::magic_by_id(mid).is_none() {
                        if let Some(cp) = self.all_powers().into_iter().find(|p| p["id"].as_str() == Some(mid)) {
                            if let Some(obj) = mv.as_object_mut() {
                                for k in ["school", "effect", "range", "radius", "cooldown", "power", "color", "fr", "en"] {
                                    if !obj.contains_key(k) {
                                        if let Some(val) = cp.get(k) { obj.insert(k.to_string(), val.clone()); }
                                    }
                                }
                            }
                        }
                    }
                }
                mv
            }
        };
        json!({
            "format": FORMAT_VERSION,
            "id": uid,
            "name": {"fr": gs(nm, "fr", &uid), "en": gs(nm, "en", &uid)},
            "description": {"fr": gs(ds, "fr", ""), "en": gs(ds, "en", "")},
            "at": u.get("at").and_then(|v| v.as_str()).unwrap_or("barracks"),
            "squad": u.get("squad").and_then(|v| v.as_i64()).unwrap_or(6).clamp(1, 12),
            "cost": [c0, c1],
            "time": u.get("time").and_then(|v| v.as_i64()).unwrap_or(180).clamp(40, 1200),
            "appearance": {
                "costume": gs(ap, "costume", "rifle"),
                "helmet": gs(ap, "helmet", "adrian"),
                "tint": gs(ap, "tint", ""),
                "tint_strength": tint_strength,
                "scale": scale,
                "vfx": {
                    "muzzle_color": gs(vfx, "muzzle_color", "#ffd27a"),
                    "aura_color": gs(vfx, "aura_color", "#e0a94a"),
                    "magic_color": gs(vfx, "magic_color", "#a78bfa"),
                    "trail": gs(vfx, "trail", "none"),
                },
            },
            "stats": {
                "hp": gi(st, "hp", 220, 40, 5000),
                "armor": gi(st, "armor", 0, 0, 120),
                "speed": gi(st, "speed", 290, 100, 1200),
                "sight": gi(st, "sight", 55, 25, 140),
                "aura": gi(st, "aura", 0, 0, 4000),
                "heal": gi(st, "heal", 0, 0, 30),
                "mines": gi(st, "mines", 0, 0, 12),
                "smoke": gi(st, "smoke", 0, 0, 6),
                "aa": gi(st, "aa", 0, 0, 60),
                "aa_range": gi(st, "aa_range", 0, 0, 12000),
            },
            "weapon1": u.get("weapon1").cloned().unwrap_or_else(|| json!("rifle_std")),
            "weapon2": w2,
            "magic": mg,
        })
    }

    fn list_units(&self) -> Vec<Value> {
        let mut paths: Vec<PathBuf> = fs::read_dir(&self.dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension().and_then(|s| s.to_str()) == Some("json")
                    && !p.file_name().and_then(|s| s.to_str()).unwrap_or("").starts_with('_')
            })
            .collect();
        paths.sort();
        paths
            .into_iter()
            .filter_map(|p| fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()))
            .collect()
    }

    fn get_unit(&self, uid: &str) -> Option<Value> {
        if !is_valid_id(uid) {
            return None;
        }
        let p = self.dir.join(format!("{uid}.json"));
        fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok())
    }

    fn save_unit(&self, u: &Value) -> Result<Value, String> {
        let norm = self.normalize(u);
        let errs = self.validate(&norm);
        if !errs.is_empty() {
            return Err(errs.join(" ; "));
        }
        let uid = norm["id"].as_str().unwrap();
        let txt = serde_json::to_string_pretty(&norm).map_err(|e| e.to_string())?;
        fs::write(self.dir.join(format!("{uid}.json")), txt).map_err(|e| e.to_string())?;
        Ok(norm)
    }

    fn delete_unit(&self, uid: &str) -> bool {
        if !is_valid_id(uid) {
            return false;
        }
        fs::remove_file(self.dir.join(format!("{uid}.json"))).is_ok()
    }

    fn export_to(&self, dest: &Path, uid: Option<&str>) -> Result<Vec<String>, String> {
        fs::create_dir_all(dest).map_err(|e| e.to_string())?;
        let mut copied = Vec::new();
        if let Some(id) = uid {
            if !is_valid_id(id) {
                return Err(format!("ID invalide : {id}"));
            }
            let src = self.dir.join(format!("{id}.json"));
            if !src.exists() {
                return Err(format!("Unité introuvable : {id}"));
            }
            fs::copy(&src, dest.join(format!("{id}.json"))).map_err(|e| e.to_string())?;
            copied.push(format!("{id}.json"));
        } else {
            for e in fs::read_dir(&self.dir).map_err(|e| e.to_string())?.flatten() {
                let p = e.path();
                let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
                if name.ends_with(".json") && !name.starts_with('_') {
                    fs::copy(&p, dest.join(&name)).map_err(|e| e.to_string())?;
                    copied.push(name);
                }
            }
        }
        Ok(copied)
    }
}

// ------------------------------------------------------------------ Serveur MCP (JSON-RPC 2.0)

fn mcp_tools() -> Value {
    json!([
        {"name": "get_format_spec", "description": "Retourne la spécification complète du format escarmouche-unit-v1 (costumes, casques, bâtiments, catalogue d'armes).", "inputSchema": {"type": "object", "properties": {}}},
        {"name": "list_units", "description": "Liste toutes les unités personnalisées présentes dans le dossier de travail.", "inputSchema": {"type": "object", "properties": {}}},
        {"name": "get_unit", "description": "Lit une unité personnalisée par son id.", "inputSchema": {"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]}},
        {"name": "validate_unit", "description": "Valide un objet JSON au format escarmouche-unit-v1.", "inputSchema": {"type": "object", "properties": {"unit": {"type": "object"}}, "required": ["unit"]}},
        {"name": "create_unit", "description": "Crée ou remplace une unité personnalisée. Un champ magic requiert un déblocage préalable par secret_code.", "inputSchema": {"type": "object", "properties": {"unit": {"type": "object"}, "secret_code": {"type": "string"}}, "required": ["unit"]}},
        {"name": "update_unit", "description": "Met à jour partiellement une unité existante.", "inputSchema": {"type": "object", "properties": {"id": {"type": "string"}, "patch": {"type": "object"}, "secret_code": {"type": "string"}}, "required": ["id", "patch"]}},
        {"name": "delete_unit", "description": "Supprime une unité personnalisée par son id.", "inputSchema": {"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]}},
        {"name": "unlock_magic", "description": "Déverrouille l'accès aux 54 pouvoirs magiques et à la création de nouveaux pouvoirs via le code secret partagé avec le jeu.", "inputSchema": {"type": "object", "properties": {"secret_code": {"type": "string"}}, "required": ["secret_code"]}},
        {"name": "list_magic_powers", "description": "Liste tous les pouvoirs magiques disponibles (nécessite unlock_magic ou secret_code).", "inputSchema": {"type": "object", "properties": {"school": {"type": "string"}, "secret_code": {"type": "string"}}}},
        {"name": "create_magic_power", "description": "Crée ou modifie un pouvoir magique personnalisé (nécessite unlock_magic ou secret_code).", "inputSchema": {"type": "object", "properties": {"power": {"type": "object"}, "secret_code": {"type": "string"}}, "required": ["power"]}},
        {"name": "export_to_game", "description": "Copie une ou toutes les unités créées dans le sous-répertoire units/ du jeu.", "inputSchema": {"type": "object", "properties": {"game_units_dir": {"type": "string"}, "id": {"type": "string"}}, "required": ["game_units_dir"]}}
    ])
}

fn need_magic(store: &mut UnitStore, args: &Value) -> Result<(), String> {
    if let Some(code) = args.get("secret_code").and_then(|v| v.as_str()) {
        if !code.is_empty() {
            store.check_secret(code);
        }
    }
    if store.magic_unlocked {
        Ok(())
    } else {
        Err("Accès aux pouvoirs magiques verrouillé : appelez unlock_magic ou fournissez secret_code.".into())
    }
}

fn mcp_call(store: &mut UnitStore, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "get_format_spec" => Ok(json!({
            "format": FORMAT_VERSION,
            "costumes": costumes_json(),
            "helmets": HELMETS,
            "buildings": BUILDINGS,
            "weapons": weapon_presets(),
            "magic_unlocked": store.magic_unlocked,
        })),
        "list_units" => Ok(Value::Array(store.list_units())),
        "get_unit" => {
            let id = args.get("id").and_then(|v| v.as_str()).ok_or("id manquant")?;
            store.get_unit(id).ok_or_else(|| format!("Unité introuvable : {id}"))
        }
        "validate_unit" => {
            let u = args.get("unit").ok_or("unit manquant")?;
            let errs = store.validate(u);
            Ok(json!({"valid": errs.is_empty(), "errors": errs}))
        }
        "create_unit" => {
            let u = args.get("unit").ok_or("unit manquant")?;
            if u.get("magic").map_or(false, |m| !m.is_null()) {
                need_magic(store, args)?;
            }
            store.save_unit(u)
        }
        "update_unit" => {
            let id = args.get("id").and_then(|v| v.as_str()).ok_or("id manquant")?;
            let mut cur = store.get_unit(id).ok_or_else(|| format!("Unité introuvable : {id}"))?;
            let patch = args.get("patch").and_then(|v| v.as_object()).ok_or("patch manquant")?;
            if patch.get("magic").map_or(false, |m| !m.is_null()) {
                need_magic(store, args)?;
            }
            if let Some(cur_obj) = cur.as_object_mut() {
                for (k, v) in patch {
                    if let (Some(vo), Some(co)) = (v.as_object(), cur_obj.get_mut(k).and_then(|x| x.as_object_mut())) {
                        for (sk, sv) in vo {
                            co.insert(sk.clone(), sv.clone());
                        }
                    } else {
                        cur_obj.insert(k.clone(), v.clone());
                    }
                }
            }
            store.save_unit(&cur)
        }
        "delete_unit" => {
            let id = args.get("id").and_then(|v| v.as_str()).ok_or("id manquant")?;
            Ok(json!({"deleted": store.delete_unit(id)}))
        }
        "unlock_magic" => {
            let code = args.get("secret_code").and_then(|v| v.as_str()).unwrap_or("");
            let ok = store.check_secret(code);
            Ok(json!({"unlocked": ok, "powers_count": if ok { store.all_powers().len() } else { 0 }}))
        }
        "list_magic_powers" => {
            need_magic(store, args)?;
            let sch = args.get("school").and_then(|v| v.as_str()).unwrap_or("");
            let ps: Vec<Value> = store
                .all_powers()
                .into_iter()
                .filter(|p| sch.is_empty() || sch == "all" || p["school"].as_str() == Some(sch))
                .collect();
            Ok(Value::Array(ps))
        }
        "create_magic_power" => {
            need_magic(store, args)?;
            let p = args.get("power").ok_or("power manquant")?;
            store.save_custom_power(p)
        }
        "export_to_game" => {
            let dest = args.get("game_units_dir").and_then(|v| v.as_str()).ok_or("game_units_dir manquant")?;
            let id = args.get("id").and_then(|v| v.as_str());
            let copied = store.export_to(Path::new(dest), id)?;
            Ok(json!({"exported": copied, "count": copied.len()}))
        }
        _ => Err(format!("Outil MCP inconnu : {name}")),
    }
}

fn run_mcp(store: &mut UnitStore) {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().flatten() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let rid = req.get("id").cloned();
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
        if method == "notifications/initialized" {
            continue;
        }
        let resp = match method {
            "initialize" => Ok(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "escarmouche-unit-editor", "version": "1.0.0"}
            })),
            "tools/list" => Ok(json!({"tools": mcp_tools()})),
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                mcp_call(store, name, &args).map(|data| {
                    let txt = serde_json::to_string_pretty(&data).unwrap_or_else(|_| "{}".into());
                    json!({"content": [{"type": "text", "text": txt}]})
                })
            }
            _ => Err(format!("Méthode non gérée : {method}")),
        };
        if let Some(id) = rid {
            let out = match resp {
                Ok(res) => json!({"jsonrpc": "2.0", "id": id, "result": res}),
                Err(msg) => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": msg}}),
            };
            let _ = writeln!(stdout, "{}", out);
            let _ = stdout.flush();
        }
    }
}

// ------------------------------------------------------------------ Serveur HTTP local (Web UI)

fn send_http(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8]) {
    let hdr = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(hdr.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn percent_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn handle_http(mut stream: TcpStream, store: Arc<Mutex<UnitStore>>) {
    let mut reader = BufReader::new(&mut stream);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
        return;
    }
    let parts: Vec<&str> = req_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0];
    let target = parts[1];
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    let mut content_len = 0usize;
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).unwrap_or(0) == 0 || h == "\r\n" || h == "\n" {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0u8; content_len.min(4 * 1024 * 1024)];
    if !body.is_empty() {
        let _ = reader.read_exact(&mut body);
    }
    drop(reader);

    let json_ct = "application/json; charset=utf-8";
    match (method, path) {
        ("GET", "/") => send_http(&mut stream, "200 OK", "text/html; charset=utf-8", WEB_HTML.as_bytes()),
        ("GET", "/api/catalog") => {
            let st = store.lock().unwrap();
            let benchmarks: Vec<Value> = sim::rules::rules()
                .units
                .iter()
                .filter(|u| matches!(u.id.as_str(), "rifle" | "sniper" | "lmg" | "officer" | "cav_sabre" | "ltank"))
                .map(|u| {
                    json!({
                        "id": u.id, "hp": u.hp, "armor": u.armor, "speed": u.speed,
                        "sight": u.sight, "squad": u.squad, "cost": u.cost, "w": u.w
                    })
                })
                .collect();
            let payload = json!({
                "units_dir": st.dir.to_string_lossy(),
                "costumes": costumes_json(),
                "weapons": weapon_presets(),
                "buildings": BUILDINGS,
                "schools": SCHOOLS,
                "effects": EFFECTS,
                "benchmarks": benchmarks,
            });
            send_http(&mut stream, "200 OK", json_ct, payload.to_string().as_bytes());
        }
        ("POST", "/api/export") => {
            let data: Value = serde_json::from_slice(&body).unwrap_or_else(|_| json!({}));
            let dest = data.get("dest").and_then(|v| v.as_str()).unwrap_or("");
            let id = data.get("id").and_then(|v| v.as_str()).filter(|s| !s.is_empty());
            if dest.is_empty() {
                send_http(&mut stream, "400 Bad Request", json_ct, br#"{"error":"Chemin de destination vide"}"#);
                return;
            }
            let st = store.lock().unwrap();
            match st.export_to(Path::new(dest), id) {
                Ok(copied) => send_http(&mut stream, "200 OK", json_ct, json!({"exported": copied, "count": copied.len()}).to_string().as_bytes()),
                Err(e) => send_http(&mut stream, "400 Bad Request", json_ct, json!({"error": e}).to_string().as_bytes()),
            }
        }
        ("GET", "/api/units") => {
            let st = store.lock().unwrap();
            let payload = Value::Array(st.list_units()).to_string();
            send_http(&mut stream, "200 OK", json_ct, payload.as_bytes());
        }
        ("POST", "/api/unlock") => {
            let data: Value = serde_json::from_slice(&body).unwrap_or_else(|_| json!({}));
            let code = data.get("secret_code").and_then(|v| v.as_str()).unwrap_or("");
            let mut st = store.lock().unwrap();
            let ok = st.check_secret(code);
            let payload = json!({"unlocked": ok, "powers": if ok { st.all_powers() } else { vec![] }});
            send_http(&mut stream, "200 OK", json_ct, payload.to_string().as_bytes());
        }
        ("POST", "/api/powers") => {
            let data: Value = serde_json::from_slice(&body).unwrap_or_else(|_| json!({}));
            let mut st = store.lock().unwrap();
            if let Some(code) = data.get("secret_code").and_then(|v| v.as_str()) {
                st.check_secret(code);
            }
            if !st.magic_unlocked {
                send_http(&mut stream, "403 Forbidden", json_ct, br#"{"error":"Code secret requis"}"#);
                return;
            }
            match st.save_custom_power(data.get("power").unwrap_or(&Value::Null)) {
                Ok(p) => {
                    let payload = json!({"power": p, "powers": st.all_powers()});
                    send_http(&mut stream, "200 OK", json_ct, payload.to_string().as_bytes());
                }
                Err(e) => send_http(&mut stream, "400 Bad Request", json_ct, json!({"error": e}).to_string().as_bytes()),
            }
        }
        ("POST", "/api/units") => {
            let data: Value = serde_json::from_slice(&body).unwrap_or_else(|_| json!({}));
            let st = store.lock().unwrap();
            match st.save_unit(&data) {
                Ok(saved) => send_http(&mut stream, "200 OK", json_ct, saved.to_string().as_bytes()),
                Err(e) => send_http(&mut stream, "400 Bad Request", json_ct, json!({"error": e}).to_string().as_bytes()),
            }
        }
        ("DELETE", "/api/units") => {
            let uid = query
                .split('&')
                .find_map(|kv| kv.split_once('=').filter(|(k, _)| *k == "id").map(|(_, v)| percent_decode(v)))
                .unwrap_or_default();
            let st = store.lock().unwrap();
            let payload = json!({"deleted": st.delete_unit(&uid)});
            send_http(&mut stream, "200 OK", json_ct, payload.to_string().as_bytes());
        }
        _ => send_http(&mut stream, "404 Not Found", json_ct, br#"{"error":"not found"}"#),
    }
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = Command::new("xdg-open").arg(url).spawn();
}

fn run_web(store: UnitStore, port: u16, auto_open: bool) {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).unwrap_or_else(|e| {
        eprintln!("Impossible d'ouvrir {addr} : {e}");
        std::process::exit(1);
    });
    let url = format!("http://{addr}");
    println!("Éditeur d'unités Escarmouche : {url}");
    println!("Dossier des unités : {}", store.dir.display());
    println!("Appuyez sur Ctrl+C pour fermer.");
    if auto_open {
        open_browser(&url);
    }
    let shared = Arc::new(Mutex::new(store));
    for stream in listener.incoming().flatten() {
        let s = Arc::clone(&shared);
        thread::spawn(move || handle_http(stream, s));
    }
}

fn default_units_dir() -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            // Si lancé à côté de Escarmouche.exe (dossier d'installation), édite directement <dossier>/units
            if dir.join("Escarmouche.exe").exists() || dir.join("Escarmouche.x86_64").exists() || dir.join("units").exists() {
                return dir.join("units");
            }
        }
    }
    PathBuf::from("units")
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut units_dir: Option<PathBuf> = None;
    let mut mcp = false;
    let mut no_open = false;
    let mut port: u16 = 8765;
    let mut pos: Vec<String> = Vec::new();
    let mut export_id: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--units-dir" if i + 1 < args.len() => { units_dir = Some(PathBuf::from(&args[i + 1])); i += 2; }
            "--port" if i + 1 < args.len() => { port = args[i + 1].parse().unwrap_or(8765); i += 2; }
            "--id" if i + 1 < args.len() => { export_id = Some(args[i + 1].clone()); i += 2; }
            "--mcp" => { mcp = true; i += 1; }
            "--web" => { i += 1; }
            "--no-open" => { no_open = true; i += 1; }
            "-h" | "--help" => {
                println!("EscarmoucheUnitEditor — Éditeur d'unités autonome & Serveur MCP");
                println!("  (sans option)                    Lance l'interface web locale et ouvre le navigateur");
                println!("  --mcp [--units-dir <dir>]        Lance le serveur MCP (JSON-RPC 2.0 sur stdio)");
                println!("  --web [--port 8765] [--no-open]  Lance l'interface web locale");
                println!("  list                             Liste les unités au format JSON");
                println!("  validate <fichier.json>          Valide un fichier escarmouche-unit-v1");
                println!("  export <dest> [--id <id>]        Exporte vers le dossier units/ du jeu");
                return;
            }
            other => { pos.push(other.to_string()); i += 1; }
        }
    }

    let mut store = UnitStore::new(units_dir.unwrap_or_else(default_units_dir));
    if mcp {
        run_mcp(&mut store);
        return;
    }
    match pos.first().map(|s| s.as_str()) {
        Some("list") => {
            println!("{}", serde_json::to_string_pretty(&store.list_units()).unwrap());
        }
        Some("validate") => {
            let Some(file) = pos.get(1) else { eprintln!("Usage: validate <fichier.json>"); std::process::exit(2); };
            let raw = fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("Erreur lecture : {e}"); std::process::exit(1); });
            let data: Value = serde_json::from_str(&raw).unwrap_or_else(|e| { eprintln!("JSON invalide : {e}"); std::process::exit(1); });
            let errs = store.validate(&data);
            println!("{}", json!({"valid": errs.is_empty(), "errors": errs}));
            if !errs.is_empty() { std::process::exit(1); }
        }
        Some("export") => {
            let Some(dest) = pos.get(1) else { eprintln!("Usage: export <dest> [--id <id>]"); std::process::exit(2); };
            match store.export_to(Path::new(dest), export_id.as_deref()) {
                Ok(c) => println!("{}", serde_json::to_string(&c).unwrap()),
                Err(e) => { eprintln!("Erreur export : {e}"); std::process::exit(1); }
            }
        }
        _ => run_web(store, port, !no_open),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_flow_and_magic_unlock() {
        let dir = env::temp_dir().join(format!("esc_ue_test_{}", std::process::id()));
        let exp = dir.join("exported");
        let _ = fs::remove_dir_all(&dir);
        let mut store = UnitStore::new(dir.clone());

        // Magic locked before secret code
        assert!(mcp_call(&mut store, "list_magic_powers", &json!({})).is_err());
        // Wrong code fails
        let r = mcp_call(&mut store, "unlock_magic", &json!({"secret_code": "NOPE"})).unwrap();
        assert_eq!(r["unlocked"], false);
        // Correct code unlocks 54+ powers
        let r = mcp_call(&mut store, "unlock_magic", &json!({"secret_code": "ARCANA1914"})).unwrap();
        assert_eq!(r["unlocked"], true);
        assert!(r["powers_count"].as_u64().unwrap() >= 54);

        // Create custom power
        let cp = json!({"id": "solar_lance", "fr": "Lance solaire", "en": "Solar Lance", "school": "light", "effect": "blast", "cooldown": 160, "range": 5500, "radius": 500, "power": 240});
        let p = mcp_call(&mut store, "create_magic_power", &json!({"power": cp})).unwrap();
        assert_eq!(p["id"], "solar_lance");

        // Create unit using custom power
        let u = json!({
            "id": "garde_solaire", "name": {"fr": "Garde Solaire", "en": "Solar Guard"},
            "weapon1": "sniper_rifle", "weapon2": "revolver",
            "appearance": {"costume": "officer", "helmet": "adrian", "tint": "#e8c454", "scale": 1.05},
            "stats": {"hp": 250, "armor": 10, "speed": 330, "sight": 65},
            "magic": {"id": "solar_lance", "cooldown": 160, "power": 240}
        });
        let saved = mcp_call(&mut store, "create_unit", &json!({"unit": u})).unwrap();
        assert_eq!(saved["id"], "garde_solaire");
        let val = mcp_call(&mut store, "validate_unit", &json!({"unit": saved})).unwrap();
        assert_eq!(val["valid"], true);

        let ex = mcp_call(&mut store, "export_to_game", &json!({"game_units_dir": exp.to_string_lossy(), "id": "garde_solaire"})).unwrap();
        assert_eq!(ex["count"], 1);
        assert!(exp.join("garde_solaire.json").exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
