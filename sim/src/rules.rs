//! Règles chargées depuis rules.json + unités personnalisées (format ouvert escarmouche-unit-v1).
use serde::{Deserialize, Serialize};
use std::sync::{OnceLock, RwLock};
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Class { Foot, Horse, Wheel, Track, Gun, Boat, Air }
impl Class {
    pub fn foot(self) -> bool { self == Class::Foot }
    pub fn vehicle(self) -> bool { matches!(self, Class::Wheel | Class::Track) }
    /* se déplace sur roues ou chenilles, équipage compris */
    pub fn rolls(self) -> bool { self.vehicle() || self == Class::Gun }
    pub fn boat(self) -> bool { self == Class::Boat }
    pub fn air(self) -> bool { self == Class::Air }
    pub fn craft(self) -> bool { matches!(self, Class::Boat | Class::Air) }
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Wk { Sabre, Rifle, Smg, Lmg, Sniper, Grenade, Cannon, Mortar, Flame, Hmg }
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Weapon { pub k: Wk, pub range: i32, #[serde(default)] pub min: i32, pub dmg: i32, pub pen: i32, pub reload: u16, pub acc: i32, #[serde(default)] pub supp: i32, #[serde(default)] pub splash: i32, #[serde(default)] pub arc: bool, #[serde(default)] pub mag: u16, #[serde(default)] pub magreload: u16 }
impl Weapon { /* unités par tic */ pub fn shell_speed(&self) -> i32 { match self.k { Wk::Grenade => 700, Wk::Mortar => 1700, _ => 3500 } } }
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UnitDef {
    pub id: String, pub class: Class, pub hp: i32, pub armor: i32, pub speed: i32, pub radius: i32, pub sight: i32, pub squad: i32, pub cost: [i32; 2], pub time: i32, pub at: String, pub w: Vec<Weapon>,
    #[serde(default)] pub mines: u8, #[serde(default)] pub cargo: u8, #[serde(default)] pub turret: bool,
    /* tics d'immobilité avant de tirer */ #[serde(default)] pub setup: u16, #[serde(default)] pub crew: u8,
    /* rayon de commandement, cm */ #[serde(default)] pub aura: i32, #[serde(default)] pub heal: i32,
    /* fumigènes : nombre, portée en cm */ #[serde(default)] pub smoke: u8, #[serde(default)] pub smoke_range: i32,
    /* dégâts et portée contre avion */ #[serde(default)] pub aa: i32, #[serde(default)] pub aa_range: i32,
    // champs optionnels pour les unités personnalisées (units/*.json)
    #[serde(default)] pub costume: String, #[serde(default)] pub helmet: u8, #[serde(default)] pub tint: String,
    #[serde(default)] pub tint_strength: f32, #[serde(default)] pub wear: f32, #[serde(default)] pub vfx_color: String,
    #[serde(default)] pub scale: f32, #[serde(default)] pub scale_xyz: [f32; 3],
    #[serde(default)] pub custom_mesh: String, #[serde(default)] pub custom_texture: String, #[serde(default)] pub custom_surface: String,
    #[serde(default)] pub name_fr: String, #[serde(default)] pub name_en: String,
    #[serde(default)] pub desc_fr: String, #[serde(default)] pub desc_en: String,
    #[serde(default)] pub magic: String, #[serde(default)] pub magic_cd: u16, #[serde(default)] pub magic_power: i32,
    #[serde(default)] pub magic_effect: String, #[serde(default)] pub magic_range: i32, #[serde(default)] pub magic_radius: i32,
    #[serde(default)] pub custom: bool,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct BuildDef { pub id: String, #[serde(default)] pub shape: u8, pub len: u8, pub floors: u8, pub skin: u8, pub roof: u8, pub cost: [i32; 2], pub time: i32, pub pop: i32 }
#[derive(Serialize, Deserialize, Clone)]
pub struct DefDef { pub id: String, pub cost: [i32; 2] }
#[derive(Serialize, Deserialize, Clone)]
pub struct Air { pub cost: [i32; 2], pub cooldown: u32, pub delay: u32, pub fixed_count: i32 }
/// Un niveau d'IA : seule sa conduite change, jamais ses moyens.
#[derive(Serialize, Deserialize, Clone)]
pub struct Skill {
    /* tics entre deux décisions */ pub period: u32, /* escouades oubliées, sur 10 */ #[serde(default)] pub lazy: u32, /* zones visées à la fois */ pub zones: usize, /* modèles d'armée recrutés, rangs dans ARMIES */ pub armies: Vec<u8>,
    /* un assaut engage 1/split de l'armée fixe, ou `need` unités en mode ressources */ pub split: usize, pub need: usize, /* s entre deux assauts, puis assaut sans masse critique */ pub wait: u32, pub rest: u32,
    /* bâtiments de production, effectif avant d'épargner pour eux */ pub works: usize, pub thrift: usize,
    /* mines, pièges, travées réparées */ #[serde(default)] pub tactics: bool, /* escouades retranchées à chaque décision */ #[serde(default)] pub dig: usize, /* valeur que doit détruire une frappe aérienne, 0 : jamais */ #[serde(default)] pub raid: i32, /* valeur du groupe visé par l'artillerie, 0 : la cible la plus proche */ #[serde(default)] pub barrage: i32,
    /* canons et mortiers à 80 m de l'objectif */ #[serde(default)] pub siege: bool, /* antichars et chars : cible la plus rentable */ #[serde(default)] pub hunt: bool, #[serde(default)] pub flank: bool, #[serde(default)] pub smoke: bool,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Rules { pub units: Vec<UnitDef>, pub buildings: Vec<BuildDef>, pub defenses: Vec<DefDef>, pub airstrike: Air, pub ai: Vec<Skill> }
pub const JSON: &str = include_str!("../rules.json");
fn base_rules() -> Rules { serde_json::from_str(JSON).expect("rules.json") }
fn store() -> &'static RwLock<&'static Rules> {
    static R: OnceLock<RwLock<&'static Rules>> = OnceLock::new();
    R.get_or_init(|| RwLock::new(Box::leak(Box::new(base_rules()))))
}
pub fn rules() -> &'static Rules { *store().read().unwrap() }
pub fn rules_json() -> String { serde_json::to_string(rules()).unwrap_or_else(|_| JSON.to_string()) }
/// Enregistre les unités personnalisées (à la suite des 30 unités officielles).
pub fn set_custom_units(extra: Vec<UnitDef>) -> usize {
    let mut r = base_rules();
    let mut added = 0usize;
    for mut u in extra {
        if r.units.len() >= 220 { break; }
        if u.id.is_empty() || r.units.iter().any(|e| e.id == u.id) { continue; }
        u.custom = true;
        r.units.push(u);
        added += 1;
    }
    *store().write().unwrap() = Box::leak(Box::new(r));
    added
}

/// Catalogue d'armes prédéfinies pour la création d'unités (les dégâts sont définis par l'arme).
#[derive(Serialize, Clone)]
pub struct WeaponPreset {
    pub id: &'static str, pub cat: &'static str, pub fr: &'static str, pub en: &'static str, pub w: Weapon,
}
pub fn weapon_presets() -> Vec<WeaponPreset> {
    vec![
        // Fusils
        WeaponPreset { id: "rifle_std", cat: "rifle", fr: "Fusil réglementaire", en: "Service rifle", w: Weapon { k: Wk::Rifle, range: 5000, min: 0, dmg: 58, pen: 12, reload: 70, acc: 14, supp: 12, splash: 0, arc: false, mag: 0, magreload: 0 } },
        WeaponPreset { id: "carbine", cat: "rifle", fr: "Carabine légère", en: "Light carbine", w: Weapon { k: Wk::Rifle, range: 4000, min: 0, dmg: 50, pen: 10, reload: 56, acc: 15, supp: 10, splash: 0, arc: false, mag: 0, magreload: 0 } },
        WeaponPreset { id: "sniper_rifle", cat: "rifle", fr: "Fusil de précision", en: "Sniper rifle", w: Weapon { k: Wk::Sniper, range: 9500, min: 0, dmg: 310, pen: 22, reload: 145, acc: 68, supp: 38, splash: 0, arc: false, mag: 0, magreload: 0 } },
        WeaponPreset { id: "at_rifle", cat: "rifle", fr: "Fusil antichar", en: "Anti-tank rifle", w: Weapon { k: Wk::Sniper, range: 6500, min: 0, dmg: 185, pen: 75, reload: 150, acc: 52, supp: 24, splash: 0, arc: false, mag: 0, magreload: 0 } },
        // Armes blanches
        WeaponPreset { id: "sabre", cat: "melee", fr: "Sabre de cavalerie", en: "Cavalry sabre", w: Weapon { k: Wk::Sabre, range: 190, min: 0, dmg: 78, pen: 4, reload: 22, acc: 84, supp: 0, splash: 0, arc: false, mag: 0, magreload: 0 } },
        WeaponPreset { id: "bayonet", cat: "melee", fr: "Baïonnette", en: "Bayonet", w: Weapon { k: Wk::Sabre, range: 170, min: 0, dmg: 65, pen: 3, reload: 20, acc: 82, supp: 0, splash: 0, arc: false, mag: 0, magreload: 0 } },
        WeaponPreset { id: "trench_spade", cat: "melee", fr: "Pelle de tranchée", en: "Trench spade", w: Weapon { k: Wk::Sabre, range: 165, min: 0, dmg: 72, pen: 5, reload: 24, acc: 80, supp: 4, splash: 0, arc: false, mag: 0, magreload: 0 } },
        WeaponPreset { id: "assault_axe", cat: "melee", fr: "Hache d'assaut", en: "Assault axe", w: Weapon { k: Wk::Sabre, range: 175, min: 0, dmg: 95, pen: 8, reload: 28, acc: 78, supp: 6, splash: 0, arc: false, mag: 0, magreload: 0 } },
        // Pistolets & PM
        WeaponPreset { id: "revolver", cat: "pistol", fr: "Revolver d'officier", en: "Officer revolver", w: Weapon { k: Wk::Smg, range: 2200, min: 0, dmg: 38, pen: 7, reload: 26, acc: 20, supp: 5, splash: 0, arc: false, mag: 6, magreload: 65 } },
        WeaponPreset { id: "semi_pistol", cat: "pistol", fr: "Pistolet semi-auto", en: "Semi-auto pistol", w: Weapon { k: Wk::Smg, range: 2100, min: 0, dmg: 28, pen: 6, reload: 15, acc: 16, supp: 4, splash: 0, arc: false, mag: 8, magreload: 55 } },
        WeaponPreset { id: "smg_std", cat: "pistol", fr: "Pistolet-mitrailleur", en: "Submachine gun", w: Weapon { k: Wk::Smg, range: 2800, min: 0, dmg: 22, pen: 6, reload: 6, acc: 10, supp: 6, splash: 0, arc: false, mag: 24, magreload: 70 } },
        // Grenades & explosifs
        WeaponPreset { id: "frag_grenade", cat: "explosive", fr: "Grenade à fragmentation", en: "Frag grenade", w: Weapon { k: Wk::Grenade, range: 3200, min: 500, dmg: 125, pen: 75, reload: 240, acc: 60, supp: 35, splash: 350, arc: true, mag: 0, magreload: 0 } },
        WeaponPreset { id: "at_grenade", cat: "explosive", fr: "Grenade antichar", en: "Anti-tank grenade", w: Weapon { k: Wk::Grenade, range: 2400, min: 400, dmg: 180, pen: 120, reload: 280, acc: 62, supp: 30, splash: 220, arc: true, mag: 0, magreload: 0 } },
        WeaponPreset { id: "dynamite", cat: "explosive", fr: "Bâton de dynamite", en: "Dynamite stick", w: Weapon { k: Wk::Grenade, range: 2200, min: 450, dmg: 210, pen: 95, reload: 300, acc: 55, supp: 45, splash: 420, arc: true, mag: 0, magreload: 0 } },
        // Armes d'appui
        WeaponPreset { id: "lmg_std", cat: "heavy", fr: "Fusil-mitrailleur", en: "Light machine gun", w: Weapon { k: Wk::Lmg, range: 5600, min: 0, dmg: 24, pen: 14, reload: 5, acc: 5, supp: 18, splash: 0, arc: false, mag: 40, magreload: 100 } },
        WeaponPreset { id: "flamer_std", cat: "heavy", fr: "Lance-flammes", en: "Flamethrower", w: Weapon { k: Wk::Flame, range: 1700, min: 0, dmg: 16, pen: 40, reload: 5, acc: 75, supp: 24, splash: 0, arc: false, mag: 35, magreload: 90 } },
    ]
}
// Les variantes utilisent les armes natives, y compris les champs non exposés par les curseurs.
fn builtin_units() -> &'static [UnitDef] {
    static U: OnceLock<Vec<UnitDef>> = OnceLock::new();
    U.get_or_init(|| base_rules().units)
}
pub fn prototype(id: &str) -> Option<&'static UnitDef> {
    builtin_units().iter().find(|u| u.id == id)
}
pub fn role(kind: u8) -> u8 {
    if kind as usize >= k::N {
        let d = unit(kind);
        if let Some(i) = builtin_units().iter().position(|u| u.id == d.costume) { return i as u8; }
    }
    kind
}
fn names(id: &str) -> (&str, &str) {
    for line in include_str!("../../game/lang.txt").lines() {
        let mut cols = line.split('|');
        if cols.next().and_then(|v| v.strip_prefix("U_")) == Some(id) {
            return (cols.next().unwrap_or(id), cols.next().unwrap_or(id));
        }
    }
    (id,id)
}
pub fn templates() -> Vec<serde_json::Value> {
    use serde_json::json;
    builtin_units().iter().map(|u| {
        let (fr,en) = names(&u.id);
        let weapon = |i| u.w.get(i).map(|_| format!("native_{}_{}",u.id,i));
        json!({"format":"escarmouche-unit-v1","id":format!("{}_perso",u.id),
            "name":{"fr":fr,"en":en},"class":u.class,"at":u.at,"cost":u.cost,"time":u.time,"squad":u.squad,
            "appearance":{"costume":u.id,"helmet":"adrian"},
            "stats":{"hp":u.hp,"armor":u.armor,"speed":u.speed,"radius":u.radius,"sight":u.sight,
                "aura":u.aura,"heal":u.heal,"mines":u.mines,"smoke":u.smoke,"smoke_range":u.smoke_range,
                "aa":u.aa,"aa_range":u.aa_range,"cargo":u.cargo,"turret":u.turret,"setup":u.setup,"crew":u.crew},
            "weapon1":weapon(0).unwrap_or_else(|| "none".into()),"weapon2":weapon(1)})
    }).collect()
}
pub fn weapon_catalog() -> Vec<serde_json::Value> {
    use serde_json::json;
    let mut list: Vec<_> = weapon_presets().iter().map(|v| json!(v)).collect();
    for u in builtin_units() {
        let (fr,en) = names(&u.id);
        for (i,w) in u.w.iter().enumerate() {
            list.push(json!({"id":format!("native_{}_{}",u.id,i),"cat":"native",
                "fr":format!("{fr} · {}", i+1),"en":format!("{en} · {}", i+1),"w":w}));
        }
    }
    list.push(json!({"id":"none","fr":"Sans arme","en":"Unarmed","cat":"none",
        "w":{"k":"none","range":0,"dmg":0,"pen":0,"acc":0,"reload":1}}));
    list
}
pub fn weapon_catalog_json() -> String { serde_json::to_string(&weapon_catalog()).unwrap() }
fn preset_weapon(id: &str) -> Option<Weapon> {
    if let Some((name,index)) = id.strip_prefix("native_").and_then(|v| v.rsplit_once('_')) {
        return prototype(name)?.w.get(index.parse::<usize>().ok()?).cloned();
    }
    weapon_presets().into_iter().find(|p| p.id == id).map(|p| p.w)
}


/// Format ouvert JSON (`escarmouche-unit-v1`) lu depuis `units/*.json`.
#[derive(Deserialize)]
struct OpenUnit {
    id: String,
    #[serde(default)] name: OpenText,
    #[serde(default)] description: OpenText,
    #[serde(default)] class: Option<Class>,
    #[serde(default = "def_at")] at: String,
    #[serde(default = "def_squad")] squad: i32,
    #[serde(default = "def_cost")] cost: [i32; 2],
    #[serde(default = "def_time")] time: i32,
    #[serde(default)] appearance: OpenAppear,
    #[serde(default)] stats: OpenStats,
    #[serde(default)] weapon1: Option<serde_json::Value>,
    #[serde(default)] weapon2: Option<serde_json::Value>,
    #[serde(default)] magic: Option<OpenMagic>,
}
#[derive(Deserialize, Default)]
struct OpenText { #[serde(default)] fr: String, #[serde(default)] en: String }
#[derive(Deserialize, Default)]
struct OpenVfx {
    #[serde(default)] muzzle_color: String,
    #[serde(default)] aura_color: String,
    #[serde(default)] magic_color: String,
}
#[derive(Deserialize, Default)]
struct OpenAppear {
    #[serde(default)] costume: String, #[serde(default)] helmet: String,
    #[serde(default)] tint: String, #[serde(default)] tint_strength: f32,
    #[serde(default)] wear: f32, #[serde(default)] scale: f32,
    #[serde(default)] scale_xyz: [f32; 3], #[serde(default)] vfx: OpenVfx,
    #[serde(default)] custom_mesh: String, #[serde(default)] custom_texture: String, #[serde(default)] custom_surface: String,
}
#[derive(Deserialize, Default)]
struct OpenStats {
    #[serde(default)] cargo: Option<u8>, #[serde(default)] turret: Option<bool>,
    #[serde(default)] setup: Option<u16>, #[serde(default)] crew: Option<u8>,
    #[serde(default)] hp: i32, #[serde(default)] armor: i32, #[serde(default)] speed: i32,
    #[serde(default)] radius: i32, #[serde(default)] sight: i32,
    #[serde(default)] aura: i32, #[serde(default)] heal: i32,
    #[serde(default)] mines: u8, #[serde(default)] smoke: u8, #[serde(default)] smoke_range: i32,
    #[serde(default)] aa: i32, #[serde(default)] aa_range: i32,
}
#[derive(Deserialize, Default)]
struct OpenMagic {
    #[serde(default)] id: String, #[serde(default)] cooldown: u16, #[serde(default)] power: i32,
    #[serde(default)] effect: String, #[serde(default)] range: i32, #[serde(default)] radius: i32,
}
fn def_at() -> String { "barracks".into() }
fn def_squad() -> i32 { 6 }
fn def_cost() -> [i32; 2] { [90, 0] }
fn def_time() -> i32 { 180 }

fn resolve_weapon(v: &serde_json::Value) -> Option<Weapon> {
    if let Some(id) = v.as_str() {
        if id.is_empty() || id == "none" { return None; }
        return preset_weapon(id);
    }
    if let Some(id) = v.get("preset").and_then(|x| x.as_str()) {
        if let Some(mut w) = preset_weapon(id) {
            if let Some(x) = v.get("range").and_then(|x| x.as_i64()) { w.range = x as i32; }
            if let Some(x) = v.get("min").and_then(|x| x.as_i64()) { w.min = x as i32; }
            if let Some(x) = v.get("dmg").and_then(|x| x.as_i64()) { w.dmg = x as i32; }
            if let Some(x) = v.get("pen").and_then(|x| x.as_i64()) { w.pen = x as i32; }
            if let Some(x) = v.get("reload").and_then(|x| x.as_u64()) { w.reload = x as u16; }
            if let Some(x) = v.get("acc").and_then(|x| x.as_i64()) { w.acc = x as i32; }
            if let Some(x) = v.get("supp").and_then(|x| x.as_i64()) { w.supp = x as i32; }
            if let Some(x) = v.get("splash").and_then(|x| x.as_i64()) { w.splash = x as i32; }
            if let Some(x) = v.get("arc").and_then(|x| x.as_bool()) { w.arc = x; }
            if let Some(x) = v.get("mag").and_then(|x| x.as_u64()) { w.mag = x as u16; }
            if let Some(x) = v.get("magreload").and_then(|x| x.as_u64()) { w.magreload = x as u16; }
            return Some(w);
        }
    }
    serde_json::from_value::<Weapon>(v.clone()).ok()
}

pub fn parse_custom_unit(raw: &str) -> Result<UnitDef, String> {
    let o: OpenUnit = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let id: String = o.id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
    if id.is_empty() { return Err("id vide".into()); }
    let costume = if o.appearance.costume.is_empty() { "rifle".to_string() } else { o.appearance.costume.clone() };
    let base = prototype(&costume).ok_or("modèle inconnu")?;
    let class = o.class.unwrap_or(base.class);
    let mut w = vec![];
    if let Some(v) = &o.weapon1 { if let Some(wp) = resolve_weapon(v) { w.push(wp); } }
    if let Some(v) = &o.weapon2 { if let Some(wp) = resolve_weapon(v) { w.push(wp); } }
    if w.is_empty() && o.weapon1.as_ref().and_then(|v| v.as_str()) != Some("none") { w.push(weapon_presets()[0].w.clone()); }
    let (magic, magic_cd, magic_power, magic_effect, magic_range, magic_radius) = match o.magic {
        Some(m) if !m.id.is_empty() && (crate::magic::magic_by_id(&m.id).is_some() || crate::magic::effect_from_str(&m.effect).is_some()) => {
            (m.id, m.cooldown, m.power, m.effect, m.range, m.radius)
        }
        _ => (String::new(), 0, 0, String::new(), 0, 0),
    };
    let vfx_color = if !o.appearance.vfx.magic_color.is_empty() { o.appearance.vfx.magic_color } else if !o.appearance.vfx.aura_color.is_empty() { o.appearance.vfx.aura_color } else { o.appearance.vfx.muzzle_color };
    Ok(UnitDef {
        id: id.clone(), class,
        hp: if o.stats.hp > 0 { o.stats.hp.clamp(40, 5000) } else { 220 },
        armor: o.stats.armor.clamp(0, 120),
        speed: if o.stats.speed > 0 { o.stats.speed.clamp(100, 3000) } else if class == Class::Horse { 800 } else { 290 },
        radius: if o.stats.radius > 0 { o.stats.radius.clamp(24, 300) } else if class == Class::Horse { 75 } else { 32 },
        sight: if o.stats.sight > 0 { o.stats.sight.clamp(25, 140) } else { 55 },
        squad: o.squad.clamp(1, 12),
        cost: [o.cost[0].clamp(10, 2000), o.cost[1].clamp(0, 1000)],
        time: o.time.clamp(40, 1200),
        at: if matches!(o.at.as_str(), "hq" | "barracks" | "stable" | "factory" | "shipyard" | "airfield") { o.at } else { "barracks".into() },
        w,
        mines: o.stats.mines.min(12), cargo: o.stats.cargo.unwrap_or(base.cargo).min(60),
        turret: o.stats.turret.unwrap_or(base.turret), setup: o.stats.setup.unwrap_or(base.setup).min(1200),
        crew: o.stats.crew.unwrap_or(base.crew).min(3),
        aura: o.stats.aura.clamp(0, 4000), heal: o.stats.heal.clamp(0, 30),
        smoke: o.stats.smoke.min(6), smoke_range: if o.stats.smoke > 0 { o.stats.smoke_range.max(3000) } else { 0 },
        aa: o.stats.aa.clamp(0, 60), aa_range: o.stats.aa_range.clamp(0, 12000),
        costume,
        helmet: if o.appearance.helmet == "stahlhelm" || o.appearance.helmet == "r" { 1 } else { 0 },
        tint: o.appearance.tint,
        tint_strength: if o.appearance.tint_strength > 0.01 { o.appearance.tint_strength.clamp(0.05, 1.0) } else { 0.65 },
        wear: o.appearance.wear.clamp(0.0, 0.65),
        vfx_color,
        scale: if o.appearance.scale > 0.1 { o.appearance.scale.clamp(0.75, 1.45) } else { 1.0 },
        scale_xyz: [
            if o.appearance.scale_xyz[0] > 0.1 { o.appearance.scale_xyz[0].clamp(0.7, 1.5) } else { 1.0 },
            if o.appearance.scale_xyz[1] > 0.1 { o.appearance.scale_xyz[1].clamp(0.7, 1.5) } else { 1.0 },
            if o.appearance.scale_xyz[2] > 0.1 { o.appearance.scale_xyz[2].clamp(0.7, 1.5) } else { 1.0 },
        ],
        custom_mesh: o.appearance.custom_mesh,
        custom_texture: o.appearance.custom_texture, custom_surface: o.appearance.custom_surface,
        name_fr: if o.name.fr.is_empty() { id.clone() } else { o.name.fr },
        name_en: if o.name.en.is_empty() { id } else { o.name.en },
        desc_fr: o.description.fr, desc_en: o.description.en,
        magic, magic_cd, magic_power, magic_effect, magic_range, magic_radius, custom: true,
    })
}

impl UnitDef {
    /// Places occupées dans un camion ou une vedette.
    pub fn load(&self) -> usize { match (self.class, self.crew) { (Class::Foot, 0) => 1, (Class::Foot, _) => 3, (Class::Gun, _) => 8, _ => 99 } }
    /// Valeur en points : prix au recrutement et poids d'une troupe aux yeux de l'IA.
    pub fn points(&self) -> i32 { self.cost[0] + self.cost[1] * 2 }
    pub fn enters(&self, k: u8) -> bool { self.class.foot() && k != k::MORTAR }
    pub fn aim(&self) -> u16 { match (self.class, self.setup) { (Class::Foot, 0) => 6000, (Class::Foot, _) => 1100, (Class::Gun, _) => 260, (Class::Boat, _) => 900, (Class::Air, _) => 1400, _ => 3500 } }
}
/// Niveau d'IA par défaut, et du remplaçant d'un joueur parti.
pub const LEVEL: u8 = 5;
/// Niveau d'IA, de 1 à 10.
pub fn skill(l: u8) -> &'static Skill { let v = &rules().ai; &v[(l.max(1) as usize).min(v.len()) - 1] }
// Les mises à jour du Studio ajoutent leurs variantes après le catalogue immuable.
// Éviter de prendre le verrou des règles pour chaque voisin ou cible native.
#[inline]
pub fn unit(k: u8) -> &'static UnitDef {
    let i = k as usize;
    if i < k::N { &builtin_units()[i] } else { &rules().units[i] }
}
pub fn kind(id: &str) -> u8 { rules().units.iter().position(|u| u.id == id).expect("unité inconnue") as u8 }
/// Indices stables, dans l'ordre de rules.json.
pub mod k { pub const SABRE: u8 = 0; pub const RIFLE: u8 = 1; pub const SMG: u8 = 2; pub const LMG: u8 = 3; pub const SNIPER: u8 = 4; pub const GRENADIER: u8 = 5; pub const SAPPER: u8 = 6; pub const CAV_SABRE: u8 = 7; pub const CAV_RIFLE: u8 = 8; pub const TANK: u8 = 9; pub const ACAR: u8 = 10; pub const TRUCK: u8 = 11; pub const BRIDGER: u8 = 12; pub const MORTAR: u8 = 13; pub const GUN: u8 = 14; pub const ATGUN: u8 = 15; pub const HMG: u8 = 16; pub const FLAMER: u8 = 17; pub const OFFICER: u8 = 18; pub const MEDIC: u8 = 19; pub const LTANK: u8 = 20; pub const HTANK: u8 = 21; pub const SIDECAR: u8 = 22; pub const FLAK: u8 = 23; pub const BOAT: u8 = 24; pub const GUNBOAT: u8 = 25; pub const MONITOR: u8 = 26; pub const RECON: u8 = 27; pub const FIGHTER: u8 = 28; pub const BOMBER: u8 = 29; pub const N: usize = 30; }
#[test] fn ordre() { for (i, n) in ["sabre", "rifle", "smg", "lmg", "sniper", "grenadier", "sapper", "cav_sabre", "cav_rifle", "tank", "acar", "truck", "bridger", "mortar", "gun", "atgun", "hmg", "flamer", "officer", "medic", "ltank", "htank", "sidecar", "flak", "assault_boat", "gunboat", "monitor", "recon_plane", "fighter", "bomber"].iter().enumerate() { assert_eq!(kind(n) as usize, i); } assert!(rules().units.len() >= k::N); }

#[test]
fn studio_native_roundtrip() {
    for (v, base) in templates().iter().zip(builtin_units()) {
        let u = parse_custom_unit(&v.to_string()).unwrap();
        let (a,b) = (serde_json::to_value(u).unwrap(),serde_json::to_value(base).unwrap());
        for key in ["class","at","cost","squad","time","hp","armor","speed","radius","sight","setup","crew","cargo","turret","aa","aa_range","mines","aura","smoke","smoke_range","heal","w"] {
            assert_eq!(a[key], b[key], "{} {key}",base.id);
        }
    }
}
