//! Format de carte et objets du décor.
use crate::{look::Look, plan::Plan};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const WATER: i32 = -110; // niveau d'eau, cm
pub mod g { pub const GRASS: u8 = 0; pub const DRY: u8 = 1; pub const MUD: u8 = 2; pub const ROAD: u8 = 3; pub const FORD: u8 = 4; pub const DEEP: u8 = 5; pub const ROCK: u8 = 6; pub const FIELD: u8 = 7; pub const COBBLE: u8 = 8; pub const SAND: u8 = 9; pub const MARSH: u8 = 10; pub const PATH: u8 = 11; pub const N: u8 = 12; }
pub mod o { pub const TREE: u8 = 0; /* 0..3 essences, 4 mort */ pub const DEAD: u8 = 4; pub const LOGS: u8 = 5; pub const PLANKS: u8 = 6; pub const COAL: u8 = 7; pub const CASTINGS: u8 = 8; pub const STALL: u8 = 9; pub const WIRE: u8 = 10; pub const SANDBAG: u8 = 11; pub const WALL: u8 = 12; pub const HEDGEHOG: u8 = 13; pub const FENCE: u8 = 14; pub const HAY: u8 = 15; pub const BOULDER: u8 = 16; pub const LAMP: u8 = 17; pub const CART: u8 = 18; pub const FUEL: u8 = 19;
    pub const HOUSE: u8 = 20; pub const NAVE: u8 = 21; pub const TOWER: u8 = 22; pub const FACTORY: u8 = 23; pub const BUNKER: u8 = 24; pub const STACK: u8 = 25; pub const WATERTOWER: u8 = 26; pub const MILL: u8 = 27; pub const CIVIL: u8 = 28; /* emprise réelle : rot = rang dans `plans`, v et w = demi-emprise en mètres */ pub const PLAN: u8 = 29; /* voie ferrée, décor seul */ pub const RAIL: u8 = 30; /* 31 à 33 : roue de moulin, roue de fonte, roue de pressoir ; dans l'eau */ pub const WHEEL: u8 = 31; pub const WHEELS: std::ops::RangeInclusive<u8> = WHEEL..=33; pub const BRIDGE: u8 = 40; pub const CRATER: u8 = 50;
    /// Hauteur d'une assise (cm) de ce qui s'empile, sinon 0, et nombre maximal d'assises.
    pub fn tall(k: u8) -> i32 { match k { SANDBAG => 70, WALL => 85, FENCE => 105, _ => 0 } }
    pub const ROWS: usize = 12;
    pub fn built(k: u8) -> bool { (HOUSE..=PLAN).contains(&k) } }
/// Objet : x,y en cm ; rot = cap 16 bits (ponts : multiples de 16384 ; un bâtiment de biais est placé au centimètre, sinon au mètre).
/// v — maison : longueur | étages<<4 (7 au plus, au-delà voir `Look`) | 128 pour 16 de longueur en plus ; w — habillage | toit<<4 ; catalogue : v = rang, w = choix d'habillage | de toit<<4 ; pont : v = travées de 4 m ; mur, clôture, sacs : v = 1 si posé sur l'assise du même point.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Obj { pub k: u8, pub x: i32, pub y: i32, pub rot: u16, pub v: u8, pub w: u8 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ZoneDef { pub k: u8, pub x: i32, pub y: i32 } // 0 drapeau, 1 matériel, 2 carburant
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct MapData { pub name: String, pub w: i32, pub h: i32, pub height: Vec<i16>, pub ground: Vec<u8>, pub objs: Vec<Obj>, pub starts: Vec<(i32, i32)>, pub zones: Vec<ZoneDef>, /* sources à citer */ pub credit: String, pub plans: Vec<Plan>, /* réglages propres à un bâtiment, par position en cm */ pub looks: BTreeMap<(i32, i32), Look> }
impl MapData {
    pub fn blank(name: &str, w: i32, h: i32) -> Self { Self { name: name.into(), w, h, height: vec![0; ((w + 1) * (h + 1)) as usize], ground: vec![g::GRASS; (w * h) as usize], ..Default::default() } }
    pub fn to_bytes(&self) -> Vec<u8> { let mut v = b"RTSMAP4\0".to_vec(); v.extend(postcard::to_stdvec(self).unwrap()); v }
    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        // Versions 1 à 3 : sans les trois, deux ou le dernier champ, vides par défaut.
        let v = b.strip_prefix(b"RTSMAP")?; let mut m: Self = match (v.first()?, v.get(2..)?) { (b'4', b) => postcard::from_bytes(b), (n @ b'1'..=b'3', b) => postcard::from_bytes(&[b, &[0u8; 3][(n - b'1') as usize..]].concat()), _ => return None }.ok()?;
        // Leurs gabarits étaient ramenés à ces bornes au chargement.
        if v[0] < b'4' { for b in &mut m.objs { let (l, f) = match b.k { o::HOUSE => (7, 6), o::NAVE | o::TOWER => (7, 7), o::FACTORY => (10, 3), _ => continue }; b.v = (b.v & 15).min(l) | (b.v >> 4).min(f) << 4; } }
        let ok = (64..=768).contains(&m.w) && (64..=768).contains(&m.h) && m.height.len() == ((m.w + 1) * (m.h + 1)) as usize && m.ground.len() == (m.w * m.h) as usize && m.objs.len() < 60000 && m.zones.len() < 64 && m.starts.len() <= 8 && m.credit.len() < 400
            && m.plans.len() < 4000 && m.plans.iter().all(Plan::sane) && m.objs.iter().all(|o| o.k != o::PLAN || m.plans.get(o.rot as usize).is_some_and(|p| (p.x, p.y) == (o.x, o.y) && p.half() == (o.v, o.w)))
            && m.looks.len() < 60000 && m.looks.values().all(Look::sane) && m.objs.iter().all(|o| o.x >= 0 && o.y >= 0 && o.x < m.w * 100 && o.y < m.h * 100) && m.starts.iter().all(|s| s.0 >= 0 && s.1 >= 0 && s.0 < m.w * 100 && s.1 < m.h * 100) && m.zones.iter().all(|z| z.x >= 0 && z.y >= 0 && z.x < m.w * 100 && z.y < m.h * 100);
        ok.then_some(m)
    }
    pub fn add_plan(&mut self, p: Plan) { let (v, w) = p.half(); self.objs.push(Obj { k: o::PLAN, x: p.x, y: p.y, rot: self.plans.len() as u16, v, w }); self.plans.push(p); }
    pub fn hv(&self, x: i32, y: i32) -> i32 { self.height[(y.clamp(0, self.h) * (self.w + 1) + x.clamp(0, self.w)) as usize] as i32 }
}
