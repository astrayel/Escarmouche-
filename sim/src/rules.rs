//! Règles chargées depuis rules.json, seule source pour les valeurs d'équilibrage.
use serde::Deserialize;
use std::sync::OnceLock;
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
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
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Wk { Sabre, Rifle, Smg, Lmg, Sniper, Grenade, Cannon, Mortar, Flame, Hmg }
#[derive(Deserialize, Clone)]
pub struct Weapon { pub k: Wk, pub range: i32, #[serde(default)] pub min: i32, pub dmg: i32, pub pen: i32, pub reload: u16, pub acc: i32, #[serde(default)] pub supp: i32, #[serde(default)] pub splash: i32, #[serde(default)] pub arc: bool, #[serde(default)] pub mag: u16, #[serde(default)] pub magreload: u16 }
impl Weapon { /* unités par tic */ pub fn shell_speed(&self) -> i32 { match self.k { Wk::Grenade => 700, Wk::Mortar => 1700, _ => 3500 } } }
#[derive(Deserialize, Clone)]
pub struct UnitDef { pub id: String, pub class: Class, pub hp: i32, pub armor: i32, pub speed: i32, pub radius: i32, pub sight: i32, pub squad: i32, pub cost: [i32; 2], pub time: i32, pub at: String, pub w: Vec<Weapon>, #[serde(default)] pub mines: u8, #[serde(default)] pub cargo: u8, #[serde(default)] pub turret: bool, /* tics d'immobilité avant de tirer */ #[serde(default)] pub setup: u16, #[serde(default)] pub crew: u8, /* rayon de commandement, cm */ #[serde(default)] pub aura: i32, #[serde(default)] pub heal: i32, /* fumigènes : nombre, portée en cm */ #[serde(default)] pub smoke: u8, #[serde(default)] pub smoke_range: i32, /* dégâts et portée contre avion */ #[serde(default)] pub aa: i32, #[serde(default)] pub aa_range: i32 }
#[derive(Deserialize, Clone)]
pub struct BuildDef { pub id: String, #[serde(default)] pub shape: u8, pub len: u8, pub floors: u8, pub skin: u8, pub roof: u8, pub cost: [i32; 2], pub time: i32, pub pop: i32 }
#[derive(Deserialize, Clone)]
pub struct DefDef { pub id: String, pub cost: [i32; 2] }
#[derive(Deserialize, Clone)]
pub struct Air { pub cost: [i32; 2], pub cooldown: u32, pub delay: u32, pub fixed_count: i32 }
/// Un niveau d'IA : seule sa conduite change, jamais ses moyens.
#[derive(Deserialize, Clone)]
pub struct Skill {
    /* tics entre deux décisions */ pub period: u32, /* escouades oubliées, sur 10 */ #[serde(default)] pub lazy: u32, /* zones visées à la fois */ pub zones: usize, /* modèles d'armée recrutés, rangs dans ARMIES */ pub armies: Vec<u8>,
    /* un assaut engage 1/split de l'armée fixe, ou `need` unités en mode ressources */ pub split: usize, pub need: usize, /* s entre deux assauts, puis assaut sans masse critique */ pub wait: u32, pub rest: u32,
    /* bâtiments de production, effectif avant d'épargner pour eux */ pub works: usize, pub thrift: usize,
    /* mines, pièges, travées réparées */ #[serde(default)] pub tactics: bool, /* escouades retranchées à chaque décision */ #[serde(default)] pub dig: usize, /* valeur que doit détruire une frappe aérienne, 0 : jamais */ #[serde(default)] pub raid: i32, /* valeur du groupe visé par l'artillerie, 0 : la cible la plus proche */ #[serde(default)] pub barrage: i32,
    /* canons et mortiers à 80 m de l'objectif */ #[serde(default)] pub siege: bool, /* antichars et chars : cible la plus rentable */ #[serde(default)] pub hunt: bool, #[serde(default)] pub flank: bool, #[serde(default)] pub smoke: bool,
}
#[derive(Deserialize, Clone)]
pub struct Rules { pub units: Vec<UnitDef>, pub buildings: Vec<BuildDef>, pub defenses: Vec<DefDef>, pub airstrike: Air, pub ai: Vec<Skill> }
pub const JSON: &str = include_str!("../rules.json");
pub fn rules() -> &'static Rules { static R: OnceLock<Rules> = OnceLock::new(); R.get_or_init(|| serde_json::from_str(JSON).expect("rules.json")) }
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
pub fn unit(k: u8) -> &'static UnitDef { &rules().units[k as usize] }
pub fn kind(id: &str) -> u8 { rules().units.iter().position(|u| u.id == id).expect("unité inconnue") as u8 }
/// Indices stables, dans l'ordre de rules.json.
pub mod k { pub const SABRE: u8 = 0; pub const RIFLE: u8 = 1; pub const SMG: u8 = 2; pub const LMG: u8 = 3; pub const SNIPER: u8 = 4; pub const GRENADIER: u8 = 5; pub const SAPPER: u8 = 6; pub const CAV_SABRE: u8 = 7; pub const CAV_RIFLE: u8 = 8; pub const TANK: u8 = 9; pub const ACAR: u8 = 10; pub const TRUCK: u8 = 11; pub const BRIDGER: u8 = 12; pub const MORTAR: u8 = 13; pub const GUN: u8 = 14; pub const ATGUN: u8 = 15; pub const HMG: u8 = 16; pub const FLAMER: u8 = 17; pub const OFFICER: u8 = 18; pub const MEDIC: u8 = 19; pub const LTANK: u8 = 20; pub const HTANK: u8 = 21; pub const SIDECAR: u8 = 22; pub const FLAK: u8 = 23; pub const BOAT: u8 = 24; pub const GUNBOAT: u8 = 25; pub const MONITOR: u8 = 26; pub const RECON: u8 = 27; pub const FIGHTER: u8 = 28; pub const BOMBER: u8 = 29; pub const N: usize = 30; }
#[test] fn ordre() { for (i, n) in ["sabre", "rifle", "smg", "lmg", "sniper", "grenadier", "sapper", "cav_sabre", "cav_rifle", "tank", "acar", "truck", "bridger", "mortar", "gun", "atgun", "hmg", "flamer", "officer", "medic", "ltank", "htank", "sidecar", "flak", "assault_boat", "gunboat", "monitor", "recon_plane", "fighter", "bomber"].iter().enumerate() { assert_eq!(kind(n) as usize, i); } assert_eq!(rules().units.len(), k::N); }
