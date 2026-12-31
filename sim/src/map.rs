//! Format de carte et objets du décor.
use crate::{look::Look, plan::Plan};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const WATER: i32 = -110; // niveau d'eau, cm
pub const SIDE: i32 = 2304; // côté maximal d'une carte, m
pub const OBJS: usize = 200_000; // nombre maximal d'objets
pub mod g { pub const GRASS: u8 = 0; pub const DRY: u8 = 1; pub const MUD: u8 = 2; pub const ROAD: u8 = 3; pub const FORD: u8 = 4; pub const DEEP: u8 = 5; pub const ROCK: u8 = 6; pub const FIELD: u8 = 7; pub const COBBLE: u8 = 8; pub const SAND: u8 = 9; pub const MARSH: u8 = 10; pub const PATH: u8 = 11; pub const TAR: u8 = 12; pub const SETT: u8 = 13; pub const N: u8 = 14;
    /// Sol dur, tracé pour rouler.
    pub fn hard(k: u8) -> bool { matches!(k, ROAD | COBBLE | TAR | SETT) } }
pub mod o { pub const TREE: u8 = 0; /* 0..3 essences, 4 mort, 51..55 essences ajoutées */ pub const DEAD: u8 = 4; pub const LOGS: u8 = 5; pub const PLANKS: u8 = 6; pub const COAL: u8 = 7; pub const CASTINGS: u8 = 8; pub const STALL: u8 = 9; pub const WIRE: u8 = 10; pub const SANDBAG: u8 = 11; pub const WALL: u8 = 12; pub const HEDGEHOG: u8 = 13; pub const FENCE: u8 = 14; pub const HAY: u8 = 15; pub const BOULDER: u8 = 16; pub const LAMP: u8 = 17; pub const CART: u8 = 18; pub const FUEL: u8 = 19;
    pub const HOUSE: u8 = 20; pub const NAVE: u8 = 21; pub const TOWER: u8 = 22; pub const FACTORY: u8 = 23; pub const BUNKER: u8 = 24; pub const STACK: u8 = 25; pub const WATERTOWER: u8 = 26; pub const MILL: u8 = 27; pub const CIVIL: u8 = 28; /* emprise réelle : rot = rang dans `plans`, v et w = demi-emprise en mètres */ pub const PLAN: u8 = 29; /* voie ferrée, décor seul */ pub const RAIL: u8 = 30; /* 31 à 33 : roue de moulin, roue de fonte, roue de pressoir ; dans l'eau */ pub const WHEEL: u8 = 31; pub const WHEELS: std::ops::RangeInclusive<u8> = WHEEL..=33; pub const BRIDGE: u8 = 40; pub const CRATER: u8 = 50;
    /* Nouvelles essences d'arbres (51..55 -> tree5..tree9 : bouleau, pin, saule, cyprès, buisson) */
    pub const BIRCH: u8 = 51; pub const PINE: u8 = 52; pub const WILLOW: u8 = 53; pub const CYPRESS: u8 = 54; pub const BUSH: u8 = 55;
    pub const TREES_EXTRA: std::ops::RangeInclusive<u8> = BIRCH..=BUSH;
    /* Éléments portuaires (60..67) */
    pub const QUAY: u8 = 60; pub const PIER: u8 = 61; pub const CRANE: u8 = 62; pub const BOLLARD: u8 = 63; pub const CARGO: u8 = 64; pub const BARGE: u8 = 65; pub const BUOY: u8 = 66; pub const LIGHTHOUSE: u8 = 67;
    pub const PORTS: std::ops::RangeInclusive<u8> = QUAY..=LIGHTHOUSE;
    /// Rang d'essence (0..=9) si l'objet est un arbre, sinon None.
    pub fn tree(k: u8) -> Option<u8> { if k <= DEAD { Some(k) } else if TREES_EXTRA.contains(&k) { Some(k - BIRCH + 5) } else { None } }
    pub fn is_tree(k: u8) -> bool { tree(k).is_some() }
    /// Élément posé à la cote de l'eau (roues, quais, pontons, péniche, bouée).
    pub fn water_prop(k: u8) -> bool { WHEELS.contains(&k) || matches!(k, QUAY | PIER | BARGE | BUOY) }
    /// Élément portuaire praticable en surface (quai ou ponton).
    pub fn deck_prop(k: u8) -> bool { matches!(k, QUAY | PIER) }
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
pub struct MapData { pub name: String, pub w: i32, pub h: i32, pub height: Vec<i16>, pub ground: Vec<u8>, pub objs: Vec<Obj>, pub starts: Vec<(i32, i32)>, pub zones: Vec<ZoneDef>, /* sources à citer */ pub credit: String, pub plans: Vec<Plan>, /* réglages propres à un bâtiment, par position en cm */ pub looks: BTreeMap<(i32, i32), Look>, pub roads: Vec<Road>,
    /// Case -> (niveau local en cm, sol avant immersion).
    pub lakes: BTreeMap<u32, (i16, u8)>,
}
/// Route : tracé lissé entre ses points (cm). Le sol en porte l'empreinte, seule prise en compte par la simulation ; le tracé sert au rendu et à l'éditeur.
/// k : surface, rang dans `SURFACES` ; w : demi-largeur de chaussée, dm ; kerb : trottoirs ; mark : signalisation horizontale (0 aucune, 1 axe discontinu, 2 axe continu, 3 axe+rives, 4 passages+axe, 5 passages cloutés).
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Road { pub k: u8, pub w: u8, pub kerb: bool, pub mark: u8, pub pts: Vec<(i32, i32)> }
/// Arrondit les virages d'un tracé, points tous les 0,5 m : moyenne glissante de 16 m, sauf aux extrémités et aux points `pin`.
pub fn soften(pts: &mut [(f32, f32)], pin: &[bool]) {
    let l = pts.len(); let held = |i: usize| pin.get(i) == Some(&true); for _ in 0..2 { let q = pts.to_vec(); for i in 0..l { if held(i) { continue; } let h = (0..=16.min(i).min(l - 1 - i)).take_while(|h| !held(i - h) && !held(i + h)).count() - 1; let z = q[i - h..=i + h].iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1)); let c = (2 * h + 1) as f32; pts[i] = (z.0 / c, z.1 / c); } }
}
/// Goudron, pavés, macadam.
pub const SURFACES: [u8; 3] = [g::TAR, g::SETT, g::ROAD];
pub const WALK: f32 = 1.5; // largeur d'un trottoir, m
const VERGE: f32 = 1.2; // accotement empierré, m
impl Road {
    pub fn new(k: u8, half: f32, kerb: bool, pts: &[(f32, f32)]) -> Self { Self { k, w: (half * 10.0).round() as u8, kerb, mark: 0, pts: pts.iter().map(|p| ((p.0 * 100.0) as i32, (p.1 * 100.0) as i32)).collect() } }
    pub fn with_mark(mut self, mark: u8) -> Self { self.mark = mark.min(5); self }
    /// Depuis une ligne brisée quelconque : points répartis tous les 6 m environ, pour un lissage sans boucle.
    pub fn trace(k: u8, half: f32, kerb: bool, l: &[(f32, f32)]) -> Option<Self> {
        let len: f32 = l.windows(2).map(|w| (w[0].0 - w[1].0).hypot(w[0].1 - w[1].1)).sum(); if len < 2.0 { return None; } let n = (len / 6.0).round().max(1.0); let (mut out, mut at, mut i) = (vec![l[0]], 0.0, 0);
        for j in 1..n as i32 { let t = len * j as f32 / n; loop { let d = (l[i].0 - l[i + 1].0).hypot(l[i].1 - l[i + 1].1); if at + d >= t || i + 2 >= l.len() { let q = ((t - at) / d.max(1e-3)).min(1.0); out.push((l[i].0 + (l[i + 1].0 - l[i].0) * q, l[i].1 + (l[i + 1].1 - l[i].1) * q)); break; } at += d; i += 1; } }
        out.push(l[l.len() - 1]); Some(Self::new(k, half, kerb, &out))
    }
    /// Route aux virages arrondis passant par quelques points.
    pub fn draw(k: u8, half: f32, kerb: bool, l: &[(f32, f32)]) -> Option<Self> {
        let mut p: Vec<(f32, f32)> = l.windows(2).flat_map(|w| { let n = ((w[0].0 - w[1].0).hypot(w[0].1 - w[1].1) * 2.0).ceil().max(1.0); (0..n as i32).map(move |i| { let t = i as f32 / n; (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t) }) }).collect(); p.extend(l.last()); soften(&mut p, &[]); Self::trace(k, half, kerb, &p)
    }
    pub fn half(&self) -> f32 { self.w as f32 / 10.0 }
    /// Demi-largeur de l'empreinte au sol, trottoirs ou accotements compris.
    pub fn edge(&self) -> f32 { self.half() + if self.kerb { WALK } else { VERGE } }
    fn sane(&self, w: i32, h: i32) -> bool { (self.k as usize) < SURFACES.len() && (10..=80).contains(&self.w) && self.mark < 6 && (2..20000).contains(&self.pts.len()) && self.pts.iter().all(|p| p.0 >= 0 && p.1 >= 0 && p.0 <= w * 100 && p.1 <= h * 100) }
    /// Tracé (Catmull-Rom) échantillonné tous les `step` mètres environ, extrémités comprises.
    pub fn line(&self, step: f32) -> Vec<(f32, f32)> {
        let p: Vec<(f32, f32)> = self.pts.iter().map(|q| (q.0 as f32 / 100.0, q.1 as f32 / 100.0)).collect(); let at = |i: i32| p[i.clamp(0, p.len() as i32 - 1) as usize]; let mut v = vec![at(0)];
        for i in 0..p.len() as i32 - 1 { let q = [at(i - 1), at(i), at(i + 1), at(i + 2)]; let n = ((q[2].0 - q[1].0).hypot(q[2].1 - q[1].1) / step).ceil().max(1.0) as i32;
            for j in 1..=n { let t = j as f32 / n as f32; let c = |a: f32, b: f32, c: f32, d: f32| b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a))); v.push((c(q[0].0, q[1].0, q[2].0, q[3].0), c(q[0].1, q[1].1, q[2].1, q[3].1))); } } v
    }
    /// Tronçons restants quand on ne garde que les points voulus ; intacte si rien ne tombe.
    pub fn cut(self, keep: impl Fn(f32, f32) -> bool) -> Vec<Road> {
        let l = self.line(2.0); if l.iter().all(|p| keep(p.0, p.1)) { return vec![self]; } l.split(|p| !keep(p.0, p.1)).filter(|l| l.len() > 2).map(|l| Road::new(self.k, self.half(), self.kerb, l).with_mark(self.mark)).collect()
    }
}
/// Formats antérieurs (RTSMAP1..4) relus sans perte dans le format courant (RTSMAP5).
#[derive(Deserialize)] struct FaceV4 { skin: u8, row: Vec<u8>, sign: u8 }
#[derive(Deserialize)] struct LookV4 { floors: u8, skin: u8, roof: u8, flue: u8, faces: BTreeMap<(u8, u8), FaceV4> }
#[derive(Deserialize)] struct RoadV4 { k: u8, w: u8, kerb: bool, pts: Vec<(i32, i32)> }
#[derive(Deserialize)] struct MapDataV4 { name: String, w: i32, h: i32, height: Vec<i16>, ground: Vec<u8>, objs: Vec<Obj>, starts: Vec<(i32, i32)>, zones: Vec<ZoneDef>, credit: String, plans: Vec<Plan>, looks: BTreeMap<(i32, i32), LookV4>, roads: Vec<RoadV4> }
impl From<MapDataV4> for MapData {
    fn from(v: MapDataV4) -> Self {
        let looks = v.looks.into_iter().map(|(k, l)| (k, Look { floors: l.floors, dep: 0, skin: l.skin, roof: l.roof, flue: l.flue, faces: l.faces.into_iter().map(|(b, f)| (b, crate::look::Face { skin: f.skin, row: f.row, sign: f.sign, text: String::new() })).collect() })).collect();
        let roads = v.roads.into_iter().map(|r| Road { k: r.k, w: r.w, kerb: r.kerb, mark: 0, pts: r.pts }).collect();
        Self { name: v.name, w: v.w, h: v.h, height: v.height, ground: v.ground, objs: v.objs, starts: v.starts, zones: v.zones, credit: v.credit, plans: v.plans, looks, roads, lakes: BTreeMap::new() }
    }
}
impl MapData {
    /// Imprime une route au sol : chaussée, puis trottoirs ou accotements, hors de l'eau.
    pub fn pave(&mut self, r: Road) {
        let (h, k) = (r.half(), SURFACES[r.k as usize]); let (e, side) = (r.edge(), if r.kerb { g::COBBLE } else { g::ROAD });
        for (px, py) in r.line(0.5) { for y in (py - e) as i32..=(py + e) as i32 { for x in (px - e) as i32..=(px + e) as i32 { if x < 0 || y < 0 || x >= self.w || y >= self.h { continue; } let d = (x as f32 + 0.5 - px).hypot(y as f32 + 0.5 - py); let c = &mut self.ground[(y * self.w + x) as usize]; if matches!(*c, g::DEEP | g::FORD) { continue; } if d < h { *c = k; } else if d < e && !g::hard(*c) { *c = side; } } } } self.roads.push(r);
    }
    /// Efface les arêtes du terrain sur les chaussées, dans le rectangle de sommets donné : elles perceraient le revêtement.
    pub fn roll(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (s, w) = (self.w, self.w + 1); let on: Vec<usize> = (y0.max(1)..=y1.min(self.h - 1)).flat_map(|y| (x0.max(1)..=x1.min(s - 1)).map(move |x| (x, y))).filter(|(x, y)| [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|(a, b)| g::hard(self.ground[((y - b) * s + x - a) as usize]))).map(|(x, y)| (y * w + x) as usize).collect();
        for _ in 0..4 { let v: Vec<i16> = on.iter().map(|&i| { let h = |i: usize| self.height[i] as i32; ((h(i) * 4 + h(i - 1) + h(i + 1) + h(i - w as usize) + h(i + w as usize)) / 8) as i16 }).collect(); for (i, h) in on.iter().zip(v) { self.height[*i] = h; } }
    }
    /// Retire les routes partout où `keep` est faux ; leur empreinte au sol reste.
    pub fn cut_roads(&mut self, keep: impl Fn(f32, f32) -> bool) { self.roads = std::mem::take(&mut self.roads).into_iter().flat_map(|r| r.cut(&keep)).collect(); }
    pub fn blank(name: &str, w: i32, h: i32) -> Self { Self { name: name.into(), w, h, height: vec![0; ((w + 1) * (h + 1)) as usize], ground: vec![g::GRASS; (w * h) as usize], ..Default::default() } }
    pub fn to_bytes(&self) -> Vec<u8> {
        // Garder le format 5 pour les cartes sans bassin. Postcard code une table vide par un zéro.
        let mut data = postcard::to_stdvec(self).unwrap();
        let mut v = if self.lakes.is_empty() {
            data.pop();
            b"RTSMAP5\0".to_vec()
        } else { b"RTSMAP6\0".to_vec() };
        v.extend(miniz_oxide::deflate::compress_to_vec(&data, 1));
        v
    }
    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        // Les versions antérieures à 6 utilisent uniquement le niveau marin.
        let v = b.strip_prefix(b"RTSMAP")?; let mut m: Self = match (v.first()?, v.get(2..)?) {
            (b'5', b) => {
                let mut data = miniz_oxide::inflate::decompress_to_vec_with_limit(b, 128 << 20).ok()?;
                data.push(0); // Table des bassins vide.
                postcard::from_bytes(&data)
            },
            (b'6', b) => postcard::from_bytes(&miniz_oxide::inflate::decompress_to_vec_with_limit(b, 128 << 20).ok()?),
            (b'4', b) => postcard::from_bytes::<MapDataV4>(&miniz_oxide::inflate::decompress_to_vec_with_limit(b, 128 << 20).ok()?).map(Into::into),
            (n @ b'1'..=b'3', b) => postcard::from_bytes::<MapDataV4>(&[b, &[0u8; 4][(n - b'1') as usize..]].concat()).map(Into::into),
            _ => return None }.ok()?;
        // Leurs gabarits étaient ramenés à ces bornes au chargement.
        if v[0] < b'4' { for b in &mut m.objs { let (l, f) = match b.k { o::HOUSE => (7, 6), o::NAVE | o::TOWER => (7, 7), o::FACTORY => (10, 3), _ => continue }; b.v = (b.v & 15).min(l) | (b.v >> 4).min(f) << 4; } }
        let ok = (64..=SIDE).contains(&m.w) && (64..=SIDE).contains(&m.h) && m.height.len() == ((m.w + 1) * (m.h + 1)) as usize && m.ground.len() == (m.w * m.h) as usize && m.objs.len() < OBJS && m.zones.len() < 256 && m.starts.len() <= 8 && m.credit.len() < 400 && m.roads.len() < 8000 && m.roads.iter().all(|r| r.sane(m.w, m.h))
            && m.plans.len() < 4000 && m.plans.iter().all(Plan::sane) && m.objs.iter().all(|o| o.k != o::PLAN || m.plans.get(o.rot as usize).is_some_and(|p| (p.x, p.y) == (o.x, o.y) && p.half() == (o.v, o.w)))
            && m.looks.len() < OBJS && m.looks.values().all(Look::sane) && m.objs.iter().all(|o| o.x >= 0 && o.y >= 0 && o.x < m.w * 100 && o.y < m.h * 100) && m.starts.iter().all(|s| s.0 >= 0 && s.1 >= 0 && s.0 < m.w * 100 && s.1 < m.h * 100) && m.zones.iter().all(|z| z.x >= 0 && z.y >= 0 && z.x < m.w * 100 && z.y < m.h * 100);
        let valid_water = m.lakes.iter().all(|(&i, &(level, soil))|
            (i as usize) < m.ground.len() && level as i32 > WATER && soil < g::N);
        (ok && valid_water).then_some(m)
    }
    pub fn add_plan(&mut self, p: Plan) { let (v, w) = p.half(); self.objs.push(Obj { k: o::PLAN, x: p.x, y: p.y, rot: self.plans.len() as u16, v, w }); self.plans.push(p); }
    pub fn hv(&self, x: i32, y: i32) -> i32 { self.height[(y.clamp(0, self.h) * (self.w + 1) + x.clamp(0, self.w)) as usize] as i32 }
}
