//! Format de carte et objets du décor.
use serde::{Deserialize, Serialize};
pub const WATER: i32 = -110; // niveau d'eau, cm
pub mod g { pub const GRASS: u8 = 0; pub const DRY: u8 = 1; pub const MUD: u8 = 2; pub const ROAD: u8 = 3; pub const FORD: u8 = 4; pub const DEEP: u8 = 5; pub const ROCK: u8 = 6; pub const FIELD: u8 = 7; pub const COBBLE: u8 = 8; pub const SAND: u8 = 9; pub const MARSH: u8 = 10; pub const PATH: u8 = 11; pub const N: u8 = 12; }
pub mod o { pub const TREE: u8 = 0; /* 0..3 essences, 4 mort */ pub const DEAD: u8 = 4; pub const LOGS: u8 = 5; pub const PLANKS: u8 = 6; pub const COAL: u8 = 7; pub const CASTINGS: u8 = 8; pub const STALL: u8 = 9; pub const WIRE: u8 = 10; pub const SANDBAG: u8 = 11; pub const WALL: u8 = 12; pub const HEDGEHOG: u8 = 13; pub const FENCE: u8 = 14; pub const HAY: u8 = 15; pub const BOULDER: u8 = 16; pub const LAMP: u8 = 17; pub const CART: u8 = 18; pub const FUEL: u8 = 19;
    pub const HOUSE: u8 = 20; pub const NAVE: u8 = 21; pub const TOWER: u8 = 22; pub const FACTORY: u8 = 23; pub const BUNKER: u8 = 24; pub const STACK: u8 = 25; pub const WATERTOWER: u8 = 26; pub const MILL: u8 = 27; pub const CIVIL: u8 = 28; pub const BRIDGE: u8 = 40; pub const CRATER: u8 = 50;
    pub fn built(k: u8) -> bool { (HOUSE..=CIVIL).contains(&k) } }
/// Objet : x,y en cm ; rot = cap 16 bits (bâtiments et ponts : multiples de 16384).
/// v — maison : longueur | étages<<4 ; w — habillage | toit<<4  ; catalogue : v = rang, w = choix d'habillage | de toit<<4 ; pont : v = travées de 4 m.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Obj { pub k: u8, pub x: i32, pub y: i32, pub rot: u16, pub v: u8, pub w: u8 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ZoneDef { pub k: u8, pub x: i32, pub y: i32 } // 0 drapeau, 1 matériel, 2 carburant
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct MapData { pub name: String, pub w: i32, pub h: i32, pub height: Vec<i16>, pub ground: Vec<u8>, pub objs: Vec<Obj>, pub starts: Vec<(i32, i32)>, pub zones: Vec<ZoneDef>, /* sources à citer */ pub credit: String }
impl MapData {
    pub fn blank(name: &str, w: i32, h: i32) -> Self { Self { name: name.into(), w, h, height: vec![0; ((w + 1) * (h + 1)) as usize], ground: vec![g::GRASS; (w * h) as usize], ..Default::default() } }
    pub fn to_bytes(&self) -> Vec<u8> { let mut v = b"RTSMAP2\0".to_vec(); v.extend(postcard::to_stdvec(self).unwrap()); v }
    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        // Version 1 : sans le dernier champ, vide par défaut.
        let m: Self = if let Some(b) = b.strip_prefix(b"RTSMAP1\0") { postcard::from_bytes(&[b, &[0]].concat()) } else { postcard::from_bytes(b.strip_prefix(b"RTSMAP2\0")?) }.ok()?;
        let ok = (64..=768).contains(&m.w) && (64..=768).contains(&m.h) && m.height.len() == ((m.w + 1) * (m.h + 1)) as usize && m.ground.len() == (m.w * m.h) as usize && m.objs.len() < 60000 && m.zones.len() < 64 && m.starts.len() <= 8 && m.credit.len() < 400
            && m.objs.iter().all(|o| o.x >= 0 && o.y >= 0 && o.x < m.w * 100 && o.y < m.h * 100) && m.starts.iter().all(|s| s.0 >= 0 && s.1 >= 0 && s.0 < m.w * 100 && s.1 < m.h * 100) && m.zones.iter().all(|z| z.x >= 0 && z.y >= 0 && z.x < m.w * 100 && z.y < m.h * 100);
        ok.then_some(m)
    }
    pub fn hv(&self, x: i32, y: i32) -> i32 { self.height[(y.clamp(0, self.h) * (self.w + 1) + x.clamp(0, self.w)) as usize] as i32 }
}
