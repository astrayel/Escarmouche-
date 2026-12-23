//! Règles chargées depuis rules.json, seule source pour les valeurs d'équilibrage.
use serde::Deserialize;
use std::sync::OnceLock;
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Class { Foot, Horse, Wheel, Track }
impl Class { pub fn foot(self) -> bool { self == Class::Foot } pub fn vehicle(self) -> bool { matches!(self, Class::Wheel | Class::Track) } }
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Wk { Sabre, Rifle, Smg, Lmg, Sniper, Grenade, Cannon }
#[derive(Deserialize, Clone)]
pub struct Weapon { pub k: Wk, pub range: i32, #[serde(default)] pub min: i32, pub dmg: i32, pub pen: i32, pub reload: u16, pub acc: i32, #[serde(default)] pub supp: i32, #[serde(default)] pub splash: i32, #[serde(default)] pub arc: bool, #[serde(default)] pub mag: u16, #[serde(default)] pub magreload: u16 }
#[derive(Deserialize, Clone)]
pub struct UnitDef { pub id: String, pub class: Class, pub hp: i32, pub armor: i32, pub speed: i32, pub radius: i32, pub sight: i32, pub squad: i32, pub cost: [i32; 2], pub time: i32, pub at: String, pub w: Vec<Weapon>, #[serde(default)] pub mines: u8, #[serde(default)] pub cargo: u8, #[serde(default)] pub turret: bool }
#[derive(Deserialize, Clone)]
pub struct BuildDef { pub id: String, pub len: u8, pub floors: u8, pub skin: u8, pub roof: u8, pub cost: [i32; 2], pub time: i32, pub pop: i32 }
#[derive(Deserialize, Clone)]
pub struct DefDef { pub id: String, pub cost: [i32; 2] }
#[derive(Deserialize, Clone)]
pub struct Air { pub cost: [i32; 2], pub cooldown: u32, pub delay: u32, pub fixed_count: i32 }
#[derive(Deserialize, Clone)]
pub struct Rules { pub units: Vec<UnitDef>, pub buildings: Vec<BuildDef>, pub defenses: Vec<DefDef>, pub airstrike: Air }
pub const JSON: &str = include_str!("../rules.json");
pub fn rules() -> &'static Rules { static R: OnceLock<Rules> = OnceLock::new(); R.get_or_init(|| serde_json::from_str(JSON).expect("rules.json")) }
pub fn unit(k: u8) -> &'static UnitDef { &rules().units[k as usize] }
pub fn kind(id: &str) -> u8 { rules().units.iter().position(|u| u.id == id).expect("unité inconnue") as u8 }
/// Indices stables, dans l'ordre de rules.json.
pub mod k { pub const SABRE: u8 = 0; pub const RIFLE: u8 = 1; pub const SMG: u8 = 2; pub const LMG: u8 = 3; pub const SNIPER: u8 = 4; pub const GRENADIER: u8 = 5; pub const SAPPER: u8 = 6; pub const CAV_SABRE: u8 = 7; pub const CAV_RIFLE: u8 = 8; pub const TANK: u8 = 9; pub const ACAR: u8 = 10; pub const TRUCK: u8 = 11; pub const BRIDGER: u8 = 12; }
#[test] fn ordre() { for (i, n) in ["sabre", "rifle", "smg", "lmg", "sniper", "grenadier", "sapper", "cav_sabre", "cav_rifle", "tank", "acar", "truck", "bridger"].iter().enumerate() { assert_eq!(kind(n) as usize, i); } }
