//! Cartes tirées d'un lieu réel, ramené à 1939-1945 : OpenStreetMap (JSON d'Overpass, `out geom`), altitudes Terrarium et, en France, données de l'IGN (voir `ign`).
//! Hors partie, comme `mapgen` : la carte produite est ensuite transmise telle quelle.
use crate::{ign::{self, Grid, Ign}, build::foot, fx::{cm, heading, Rng, M}, map::*, mapgen::{grade, N}, nav::BLOCK, plan::{area2, kind, wall, Plan}, world::{Setup, World}};
use serde::Deserialize;
use std::{cmp::Reverse, collections::{BTreeMap, BinaryHeap}};

pub const CREDIT: &str = "© OpenStreetMap contributors (ODbL)";
pub const CREDIT_DEM: &str = "Mapzen Terrain Tiles";
const ZOOM: u32 = 14;
const LEVEL: f32 = 30.0; // hauteur des berges et des abords de pont, cm
const ERA: u32 = 1945; // ce qui est daté d'après n'existe pas encore
const RELIEF: f32 = 6000.0; // dénivelé maximal, cm : au-delà, le relief est comprimé
const START_R: i32 = 24; // rayon dégagé autour d'un départ, m
type P = (f32, f32);

// ---------------------------------------------------------------- données à télécharger
/// Décrit les téléchargements pour un carré de `size` mètres, quelle que soit son orientation finale.
pub fn plan(lat: f64, lon: f64, size: i32) -> serde_json::Value {
    let r = size as f64 * std::f64::consts::FRAC_1_SQRT_2 + 10.0; let (dy, dx) = (r / 111_132.0, r / (111_320.0 * lat.to_radians().cos()));
    let area = ["building", "natural", "landuse", "leisure", "waterway", "man_made", "amenity", "place", "military"]; let mut q = format!("[out:json][timeout:60][maxsize:134217728][bbox:{:.6},{:.6},{:.6},{:.6}];(", lat - dy, lon - dx, lat + dy, lon + dx);
    for k in area { q += &format!("way[\"{k}\"];relation[\"type\"=\"multipolygon\"][\"{k}\"];"); } for k in ["highway", "railway", "barrier"] { q += &format!("way[\"{k}\"];"); }
    for k in ["natural", "man_made", "amenity", "shop", "place", "military", "railway\"=\"station", "highway\"=\"street_lamp"] { q += &format!("node[\"{k}\"];"); } q += ");out geom;";
    let (a, b) = (pixel(lat + dy, lon - dx), pixel(lat - dy, lon + dx)); let t = |v: f64| (v / 256.0).floor() as i64;
    let (x, y) = (t(a.0 - 1.0), t(a.1 - 1.0)); serde_json::json!({"query": q, "z": ZOOM, "x": x, "y": y, "nx": t(b.0 + 1.0) - x + 1, "ny": t(b.1 + 1.0) - y + 1, "ign": ign::plan(lat, lon, r)})
}
/// Position en pixels Web Mercator au zoom des tuiles d'altitude.
fn pixel(lat: f64, lon: f64) -> (f64, f64) { let n = 256.0 * (1u32 << ZOOM) as f64; let p = lat.to_radians(); ((lon + 180.0) / 360.0 * n, (1.0 - (p.tan() + 1.0 / p.cos()).ln() / std::f64::consts::PI) / 2.0 * n) }
/// Mosaïque RVB de tuiles Terrarium ; `x`, `y` : tuile du coin nord-ouest, `w` : largeur en pixels.
pub struct Dem<'a> { pub x: i64, pub y: i64, pub w: usize, pub rgb: &'a [u8] }
impl Dem<'_> {
    fn at(&self, lat: f64, lon: f64) -> f32 {
        let q = pixel(lat, lon); let (x, y) = (q.0 - self.x as f64 * 256.0 - 0.5, q.1 - self.y as f64 * 256.0 - 0.5); let h = self.rgb.len() / 3 / self.w;
        let g = |i: f64, j: f64| { let c = (j.clamp(0.0, h as f64 - 1.0) as usize * self.w + i.clamp(0.0, self.w as f64 - 1.0) as usize) * 3; self.rgb[c] as f32 * 256.0 + self.rgb[c + 1] as f32 + self.rgb[c + 2] as f32 / 256.0 - 32768.0 };
        let (i, j) = (x.floor(), y.floor()); let (f, k) = ((x - i) as f32, (y - j) as f32); (g(i, j) * (1.0 - f) + g(i + 1.0, j) * f) * (1.0 - k) + (g(i, j + 1.0) * (1.0 - f) + g(i + 1.0, j + 1.0) * f) * k
    }
}
#[derive(Deserialize)] struct Doc { elements: Vec<Elem>, /* présent si la requête a été interrompue */ remark: Option<String>, /* relevé ancien (voir `assetgen/stalingrad.py`) : cap imposé à la carte, en degrés, et source à citer ; un bâtiment `keep=yes` n'est jamais retiré */ cap: Option<f32>, source: Option<String> }
#[derive(Clone, Deserialize)] pub(crate) struct Ll { pub lat: f64, pub lon: f64 }
#[derive(Default, Deserialize)] pub(crate) struct Elem { #[serde(default)] pub tags: BTreeMap<String, String>, pub lat: Option<f64>, pub lon: Option<f64>, #[serde(default)] pub geometry: Vec<Option<Ll>>, #[serde(default)] pub members: Vec<Member> }
#[derive(Clone, Deserialize)] pub(crate) struct Member { #[serde(default)] pub geometry: Vec<Option<Ll>> }

// ---------------------------------------------------------------- géométrie
/// Objet cartographique dans le repère de la carte (mètres, y vers le sud avant rotation).
#[derive(Clone)] struct Feat { tags: BTreeMap<String, String>, lines: Vec<Vec<P>>, at: P, closed: bool, area: f32 }
impl Feat {
    fn new(tags: BTreeMap<String, String>, lines: Vec<Vec<P>>) -> Self {
        let closed = lines.len() > 1 || lines[0].len() > 3 && lines[0].first() == lines[0].last(); let area = lines.iter().map(|l| l.windows(2).map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1).sum::<f32>().abs() / 2.0).fold(0.0, f32::max);
        let n = lines.iter().map(|l| l.len()).sum::<usize>() as f32; let s = lines.iter().flatten().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1)); Self { tags, lines, at: (s.0 / n, s.1 / n), closed, area }
    }
    fn t(&self, k: &str) -> &str { self.tags.get(k).map_or("", |s| s) }
    fn is(&self, k: &str, v: &[&str]) -> bool { v.contains(&self.t(k)) }
    fn num(&self, k: &str) -> Option<f32> { let t = self.t(k); t[..t.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(t.len())].parse().ok() }
    /// Daté d'après la guerre, ou d'un genre qui n'existait pas.
    fn modern(&self) -> bool { self.t("start_date").get(..4).and_then(|y| y.parse::<u32>().ok()).is_some_and(|y| y > ERA) || self.is("highway", &["motorway", "motorway_link", "trunk_link", "cycleway", "construction", "proposed"]) || self.is("building", &["supermarket", "parking"]) || self.is("amenity", &["parking", "parking_space", "fuel", "charging_station"]) && self.t("building") == "" }
    /// Point dans la surface, par parité.
    fn has(&self, p: P) -> bool { self.segs().filter(|(a, b)| (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1)).count() % 2 == 1 }
    fn segs(&self) -> impl Iterator<Item = (P, P)> + '_ { self.lines.iter().flat_map(|l| l.windows(2).map(|w| (w[0], w[1]))) }
    /// Cases intérieures, par parité : anneaux externes et internes dans n'importe quel ordre.
    fn fill(&self, s: i32, mut f: impl FnMut(i32, i32)) {
        let mut rows = BTreeMap::<i32, Vec<f32>>::new();
        for (a, b) in self.segs() { let (l, h) = (a.1.min(b.1), a.1.max(b.1)); for y in ((l - 0.5).ceil() as i32).max(0)..((h - 0.5).ceil() as i32).min(s) { rows.entry(y).or_default().push(a.0 + (b.0 - a.0) * (y as f32 + 0.5 - a.1) / (b.1 - a.1)); } }
        for (y, mut v) in rows { v.sort_by(f32::total_cmp); for w in v.chunks_exact(2) { for x in ((w[0] - 0.5).ceil() as i32).max(0)..((w[1] - 0.5).ceil() as i32).min(s) { f(x, y); } } }
    }
    /// Cases à moins de `r` mètres du tracé.
    fn stroke(&self, r: f32, s: i32, mut f: impl FnMut(i32, i32)) { for (a, b) in self.segs() { near(a, b, r, s, &mut f); } }
    /// Points régulièrement espacés : position et cap du tracé.
    fn walk(&self, step: f32) -> Vec<(P, u16)> { let mut v = vec![]; for l in &self.lines { let mut t = step / 2.0; for w in l.windows(2) { let d = (w[1].0 - w[0].0, w[1].1 - w[0].1); let n = d.0.hypot(d.1); while t < n { v.push(((w[0].0 + d.0 * t / n, w[0].1 + d.1 * t / n), heading((d.0 * 100.0) as i32, (d.1 * 100.0) as i32))); t += step; } t -= n; } } v }
}
fn near(a: P, b: P, r: f32, s: i32, f: &mut impl FnMut(i32, i32)) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1); let n = (dx * dx + dy * dy).max(1e-6); let c = |v: f32| (v as i32).clamp(0, s);
    for y in c(a.1.min(b.1) - r)..c(a.1.max(b.1) + r + 1.0) { for x in c(a.0.min(b.0) - r)..c(a.0.max(b.0) + r + 1.0) { let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1); let t = ((px * dx + py * dy) / n).clamp(0.0, 1.0); if (px - dx * t).hypot(py - dy * t) <= r { f(x, y); } } }
}
/// Projette les données et tourne la carte pour aligner la trame bâtie sur les axes : le jeu ne pose que des bâtiments orthogonaux.
fn project(doc: Doc, lat: f64, lon: f64, size: i32) -> (Vec<Feat>, f32) {
    let cap = doc.cap; let k = 111_320.0 * lat.to_radians().cos(); let line = |g: Vec<Option<Ll>>| -> Vec<P> { g.into_iter().flatten().map(|q| (((q.lon - lon) * k) as f32, ((lat - q.lat) * 111_132.0) as f32)).collect() };
    let mut v: Vec<(BTreeMap<String, String>, Vec<Vec<P>>)> = doc.elements.into_iter().map(|e| { let l = if let (Some(a), Some(b)) = (e.lat, e.lon) { vec![line(vec![Some(Ll { lat: a, lon: b })])] } else if e.members.is_empty() { vec![line(e.geometry)] } else { e.members.into_iter().map(|m| line(m.geometry)).collect() }; (e.tags, l.into_iter().filter(|l| !l.is_empty()).collect()) }).filter(|e: &(_, Vec<Vec<P>>)| !e.1.is_empty()).collect();
    let (mut c, mut s, mut n) = (0.0, 0.0, 0.0); for (t, l) in &v { let w = if t.contains_key("building") { 1.0 } else if t.contains_key("highway") { 0.3 } else { continue }; for q in l.iter().flat_map(|l| l.windows(2)) { let (dx, dy) = (q[1].0 - q[0].0, q[1].1 - q[0].1); let (d, a) = (dx.hypot(dy) * w, 4.0 * dy.atan2(dx)); c += a.cos() * d; s += a.sin() * d; n += d; } }
    let a = if let Some(c) = cap { c.to_radians() } else if s.hypot(c) > n * 0.12 { s.atan2(c) / 4.0 } else { 0.0 }; let (sn, cs) = a.sin_cos(); let h = size as f32 / 2.0; for p in v.iter_mut().flat_map(|e| e.1.iter_mut().flatten()) { *p = (h + p.0 * cs + p.1 * sn, h - p.0 * sn + p.1 * cs); }
    (v.into_iter().map(|(t, l)| Feat::new(t, l)).collect(), a)
}

// ---------------------------------------------------------------- construction
const ROAD: u8 = 1; const WET: u8 = 2; const BLD: u8 = 4; const OBJ: u8 = 8; const DECK: u8 = 16; /* bâtiment à ne jamais retirer */ const KEEP: u8 = 32;
/// `sur` : hauteur du sursol par case (m), vide si inconnue.
struct Site { m: MapData, s: i32, occ: Vec<u8>, r: Rng, sur: Vec<f32> }
/// Franchissement possible : ligne `y` (ou colonne si `v`), rives `a` et `b`, composantes reliées.
#[derive(Clone, Copy)] struct Ford { v: bool, a: i32, b: i32, y: i32, ca: usize, cb: usize }
impl Ford { fn mid(&self) -> P { let q = ((self.a + self.b) as f32 / 2.0, self.y as f32); if self.v { (q.1, q.0) } else { q } } }
impl Site {
    fn i(&self, x: i32, y: i32) -> usize { (y * self.s + x) as usize }
    fn has(&self, x: i32, y: i32) -> bool { x >= 0 && y >= 0 && x < self.s && y < self.s }
    fn disc(&self, x: i32, y: i32, r: i32) -> impl Iterator<Item = usize> + 'static { let s = self.s; (-r..=r).flat_map(move |b| (-r..=r).map(move |a| (a, b))).filter(move |(a, b)| a * a + b * b <= r * r && x + a >= 0 && y + b >= 0 && x + a < s && y + b < s).map(move |(a, b)| ((y + b) * s + x + a) as usize) }
    /// Sommets du relief bordant une case d'eau : leur hauteur est figée.
    fn shore(&self, x: i32, y: i32) -> bool { [(0, 0), (-1, 0), (0, -1), (-1, -1)].iter().any(|(a, b)| self.has(x + a, y + b) && self.occ[self.i(x + a, y + b)] & WET > 0) }
    fn clear(&self, q: [i32; 4]) -> bool { q[0] > 4 && q[1] > 4 && q[2] < self.s - 5 && q[3] < self.s - 5 && (q[1]..q[3]).all(|y| (q[0]..q[2]).all(|x| self.occ[self.i(x, y)] == 0)) }
    /// Pose un bâtiment sur un socle plat si l'emprise est libre.
    fn put(&mut self, k: u8, x: i32, y: i32, rot: u8, v: u8, w: u8) -> bool {
        let ob = Obj { k, x: x * 100, y: y * 100, rot: rot as u16 * 16384, v, w }; let q = foot(&ob); if !self.clear(q) { return false; } let z = self.m.hv(x, y) as i16;
        for j in q[1]..=q[3] { for i in q[0]..=q[2] { if !self.shore(i, j) { self.m.height[(j * (self.s + 1) + i) as usize] = z; } if i < q[2] && j < q[3] { let c = self.i(i, j); self.occ[c] |= BLD; } } } self.m.objs.push(ob); true
    }
    /// Cases couvertes par un bâtiment posé.
    fn cells(m: &MapData, b: &Obj) -> Vec<(i32, i32)> { if b.k == o::PLAN { return m.plans[b.rot as usize].cells(); } crate::build::area(b).cells() }
    /// Retire les bâtiments dont une case est désignée, sauf les intouchables.
    fn raze(&mut self, f: impl Fn(i32, i32) -> bool) { let s = self.s; let l = std::mem::take(&mut self.m.objs); let mut keep = vec![]; for b in l { if o::built(b.k) { let c = Self::cells(&self.m, &b); if c.iter().any(|c| f(c.0, c.1)) && c.iter().all(|c| self.occ[(c.1 * s + c.0) as usize] & KEEP == 0) { for (x, y) in c { self.occ[(y * s + x) as usize] &= !BLD; } continue; } } keep.push(b); } self.m.objs = keep; }
    fn prop(&mut self, k: u8, p: P, rot: u16) -> bool { let (x, y) = (p.0 as i32, p.1 as i32); if p.0 < 2.0 || p.1 < 2.0 || !self.has(x + 2, y + 2) { return false; } let c = self.i(x, y); if self.occ[c] != 0 { return false; } self.occ[c] |= OBJ; self.m.objs.push(Obj { k, x: (p.0 * 100.0) as i32, y: (p.1 * 100.0) as i32, rot, v: 0, w: 0 }); true }

    /// Mer : le trait de côte laisse la terre à gauche ; l'eau se propage depuis sa droite.
    fn sea(&mut self, fs: &[Feat]) {
        let l: Vec<&Feat> = fs.iter().filter(|f| f.is("natural", &["coastline"])).collect(); let mut side = vec![0u8; self.occ.len()]; let mut q = std::collections::VecDeque::new(); let s = self.s;
        for f in &l { f.stroke(0.75, s, |x, y| side[(y * s + x) as usize] = 3); }
        for (a, b) in l.iter().flat_map(|f| f.segs()) { let (dx, dy) = (b.0 - a.0, b.1 - a.1); let n = dx.hypot(dy).max(1e-3); for i in 0..=n as i32 { for (k, e) in [(1u8, 2.0), (2, -2.0)] { let t = i as f32 / n; let p = (a.0 + dx * t - dy / n * e, a.1 + dy * t + dx / n * e); if p.0 >= 0.0 && p.1 >= 0.0 && self.has(p.0 as i32, p.1 as i32) { let c = self.i(p.0 as i32, p.1 as i32); if side[c] == 0 { side[c] = k; q.push_back(c); } } } } }
        while let Some(c) = q.pop_front() { let (x, y) = (c as i32 % s, c as i32 / s); for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { if self.has(x + a, y + b) { let d = self.i(x + a, y + b); if side[d] == 0 { side[d] = side[c]; q.push_back(d); } } } } for (o, k) in self.occ.iter_mut().zip(side) { if k == 1 { *o |= WET; } }
    }
    fn water(&mut self, fs: &[Feat]) {
        self.sea(fs); let s = self.s; let occ = &mut self.occ; let mut wet = |x: i32, y: i32| occ[(y * s + x) as usize] |= WET;
        for f in fs { if f.is("tunnel", &["yes", "culvert"]) || f.is("intermittent", &["yes"]) || f.is("location", &["underground"]) { continue; } if f.closed && (f.is("natural", &["water"]) || f.is("waterway", &["riverbank", "dock"]) || f.is("landuse", &["reservoir", "basin"])) { f.fill(s, &mut wet); } else if let Some(d) = match f.t("waterway") { "river" => Some(10.0), "canal" => Some(8.0), "stream" => f.num("width").filter(|w| *w >= 4.0), _ => None } { f.stroke(f.num("width").unwrap_or(d).clamp(4.0, 60.0) / 2.0, s, &mut wet); } }
        let (id, n) = self.parts(|o| o & WET > 0); for (o, i) in self.occ.iter_mut().zip(id) { if i > 0 && n[i] < 40 { *o &= !WET; } }
    }
    /// Composantes 4-connexes des cases retenues : numéro par case (0 = aucune) et surfaces.
    fn parts(&self, f: impl Fn(u8) -> bool) -> (Vec<usize>, Vec<usize>) { let mut id = vec![0; self.occ.len()]; let mut n = vec![0]; for c in 0..id.len() { if id[c] > 0 || !f(self.occ[c]) { continue; } let k = n.len(); n.push(0); id[c] = k; let mut st = vec![c]; while let Some(c) = st.pop() { n[k] += 1; let (x, y) = (c as i32 % self.s, c as i32 / self.s); for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { if self.has(x + a, y + b) { let d = self.i(x + a, y + b); if id[d] == 0 && f(self.occ[d]) { id[d] = k; st.push(d); } } } } } (id, n) }

    /// Relief rapporté au plan d'eau le plus proche, car toute l'eau du jeu est au même niveau.
    fn relief(&mut self, fs: &[Feat], dem: Option<&Dem>, sol: &[Grid], lat: f64, lon: f64, ang: f32, n: &N) {
        let (s, w1) = (self.s, self.s + 1); let h = s as f32 / 2.0; let (sn, cs) = ang.sin_cos(); let k = 111_320.0 * lat.to_radians().cos();
        let at = |c: i32, d: f32| { let (dx, dy) = ((c % w1) as f32 + d - h, (c / w1) as f32 + d - h); (lat - (dx * sn + dy * cs) as f64 / 111_132.0, lon + (dx * cs - dy * sn) as f64 / k) };
        let bare: Vec<Option<f32>> = (0..w1 * w1).map(|c| { let q = at(c, 0.0); sol.iter().find_map(|g| g.at(q.0, q.1)).map(|v| v * 100.0) }).collect(); let fine = !sol.is_empty() && bare.iter().filter(|v| v.is_none()).count() < bare.len() / 50; let mut last = bare.iter().flatten().next().copied().unwrap_or(0.0);
        let mut z: Vec<f32> = if fine { bare.iter().map(|v| { last = v.unwrap_or(last); last }).collect() } else { (0..w1 * w1).map(|c| { let q = at(c, 0.0); dem.map_or(0.0, |d| d.at(q.0, q.1)) * 100.0 }).collect() };
        // Les altitudes ouvertes incluent souvent les toits : en ville, le sol est le point bas du voisinage.
        if fine { blur(&mut z, w1, 1); } else { let mut k = vec![0.0f32; z.len()]; for f in fs.iter().filter(|f| f.closed && f.tags.contains_key("building")) { f.fill(s, |x, y| k[(y * w1 + x) as usize] = 1.0); } blur(&mut k, w1, 24); let mut low = z.clone(); slide(&mut low, w1, 24, f32::min); slide(&mut low, w1, 12, f32::max); for ((z, l), k) in z.iter_mut().zip(&low).zip(&k) { *z += (l - *z) * (k * 5.0).min(1.0); } for r in [12, 8, 8] { blur(&mut z, w1, r); } }
        // Niveau d'eau de référence : fixé sur l'eau, harmonique ailleurs, par mailles de 8 m.
        let g = s / 8 + 1; let mut base: Vec<Option<f32>> = vec![None; (g * g) as usize]; for c in 0..g * g { let (x, y) = ((c % g * 8).min(s - 1), (c / g * 8).min(s - 1)); if self.occ[self.i(x, y)] & WET > 0 { base[c as usize] = Some(z[(y * w1 + x) as usize]); } }
        let low = z.iter().copied().fold(f32::MAX, f32::min); let pin: Vec<f32> = base.iter().flatten().copied().collect(); let mean = if pin.is_empty() { low } else { pin.iter().sum::<f32>() / pin.len() as f32 }; let mut b: Vec<f32> = base.iter().map(|v| v.unwrap_or(mean)).collect();
        if !pin.is_empty() { for _ in 0..600 { for c in 0..g * g { if base[c as usize].is_none() { let (x, y) = (c % g, c / g); let q = |i: i32, j: i32| b[(j.clamp(0, g - 1) * g + i.clamp(0, g - 1)) as usize]; b[c as usize] = (q(x - 1, y) + q(x + 1, y) + q(x, y - 1) + q(x, y + 1)) / 4.0; } } } }
        let at = |x: i32, y: i32| { let (fx, fy) = (x as f32 / 8.0, y as f32 / 8.0); let (i, j) = ((fx as i32).min(g - 2), (fy as i32).min(g - 2)); let (u, v) = (fx - i as f32, fy - j as f32); let q = |a: i32, c: i32| b[((j + c) * g + i + a) as usize]; (q(0, 0) * (1.0 - u) + q(1, 0) * u) * (1.0 - v) + (q(0, 1) * (1.0 - u) + q(1, 1) * u) * v };
        for y in 0..w1 { for x in 0..w1 { z[(y * w1 + x) as usize] -= at(x, y); } } let top = z.iter().copied().fold(1.0, f32::max); let sc = (RELIEF / top).min(1.0);
        let shore: Vec<bool> = (0..w1 * w1).map(|c| self.shore(c % w1, c / w1)).collect(); let (dl, dw) = (spread(&shore, w1), spread(&shore.iter().map(|v| !v).collect::<Vec<_>>(), w1));
        for c in 0..(w1 * w1) as usize { let (x, y) = ((c as i32 % w1) as f32, (c as i32 / w1) as f32); self.m.height[c] = if shore[c] { -(70.0 + 70.0 * dw[c].min(3.3)) } else { let t = ((dl[c] - 3.0) / 14.0).clamp(0.0, 1.0); (z[c] * sc).max(0.0) * t + LEVEL + n.fbm(x / 7.0, y / 7.0) * if fine { 4.0 } else { 14.0 } * t } as i16; }
    }
    /// Sols : les plus petites surfaces recouvrent les plus grandes. Renvoie, par case, la végétation et le tissu urbain dense.
    fn soil(&mut self, fs: &[Feat], n: &N) -> (Vec<u8>, Vec<bool>) {
        let s = self.s; let mut veg = vec![0u8; self.occ.len()]; let mut set = vec![false; veg.len()]; let mut l: Vec<(&Feat, u8, u8)> = fs.iter().filter(|f| f.closed).filter_map(|f| { let (a, b) = match (f.t("natural"), f.t("landuse")) { ("wood", _) | (_, "forest") => (g::GRASS, if f.is("leaf_type", &["needleleaved"]) { 3 } else { 1 }), ("scrub" | "heath", _) => (g::DRY, 4), ("wetland", _) => (if f.is("wetland", &["tidalflat"]) { g::SAND } else { g::MARSH }, 0), ("sand" | "beach" | "dune" | "desert", _) => (g::SAND, 0), ("bare_rock" | "scree" | "shingle", _) => (g::ROCK, 0), (_, "farmland") => (g::FIELD, 0), (_, "orchard" | "vineyard") => (g::DRY, 5), (_, "industrial" | "railway" | "quarry") => (g::DRY, 0), (_, "construction" | "brownfield") => (g::MUD, 0), (_, "meadow" | "grass" | "village_green" | "recreation_ground" | "cemetery") => (g::GRASS, 0), _ if f.is("leisure", &["park", "garden", "pitch"]) => (g::GRASS, 0), _ if f.is("amenity", &["marketplace"]) || f.is("place", &["square"]) || f.is("highway", &["pedestrian"]) => (g::COBBLE, 0), _ => return None }; Some((f, a, b)) }).collect();
        l.sort_by(|a, b| b.0.area.total_cmp(&a.0.area)); for (f, a, b) in l { f.fill(s, |x, y| { let c = (y * s + x) as usize; self.m.ground[c] = a; veg[c] = b; set[c] = true; }); }
        // Tissu urbain dense : cours de terre battue et d'herbe, rues et trottoirs pavés (voir `roads`).
        let mut d = vec![0.0f32; veg.len()]; for f in fs.iter().filter(|f| f.closed && f.tags.contains_key("building")) { f.fill(s, |x, y| d[(y * s + x) as usize] = 1.0); } blur(&mut d, s, 12); let dense = d.iter().map(|v| *v > 0.3).collect(); for f in fs.iter().filter(|f| f.closed && f.is("surface", &["ground", "dirt", "earth"]) && f.t("highway") == "") { f.fill(s, |x, y| d[(y * s + x) as usize] = 1.0); }
        for y in 0..s { for x in 0..s { let c = self.i(x, y); let hs = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| self.m.hv(x + a, y + b)); let v = n.fbm(x as f32 / 16.0 + 40.0, y as f32 / 16.0); let g = &mut self.m.ground[c]; if self.occ[c] & WET > 0 { *g = g::DEEP; veg[c] = 0; } else if hs.iter().max().unwrap() - hs.iter().min().unwrap() > 78 && self.occ[c] == 0 { *g = g::ROCK; } else if !set[c] { *g = if d[c] > 0.3 { if v > 0.0 { g::PATH } else if v > -0.2 { g::DRY } else { g::GRASS } } else if v > 0.38 { g::MUD } else if v < -0.26 { g::DRY } else { g::GRASS }; } } }
        for f in fs.iter().filter(|f| f.is("waterway", &["stream", "ditch"]) && !f.is("tunnel", &["yes", "culvert"])) { f.stroke(1.0, s, |x, y| { let c = (y * s + x) as usize; if self.occ[c] & WET == 0 { self.m.ground[c] = g::MUD; } }); } (veg, dense)
    }
    fn roads(&mut self, fs: &[Feat], dense: &[bool]) {
        let mut l: Vec<(f32, u8, &Feat)> = fs.iter().filter(|f| !f.is("tunnel", &["yes"]) && !f.closed | !f.is("highway", &["pedestrian"]) && !f.is("area", &["yes"])).filter_map(|f| { let (w, k) = match f.t("highway") { "trunk" | "primary" => (9.0, g::ROAD), "secondary" => (8.0, g::ROAD), "tertiary" => (7.0, g::ROAD), "residential" | "unclassified" | "living_street" | "primary_link" | "secondary_link" | "tertiary_link" | "road" => (6.0, g::ROAD), "service" => (4.0, g::ROAD), "pedestrian" => (5.0, g::COBBLE), "track" => (3.2, g::PATH), "path" | "footway" | "cycleway" | "bridleway" | "steps" if !f.is("footway", &["sidewalk", "crossing"]) => (2.0, g::PATH), _ if f.is("railway", &["rail", "light_rail", "narrow_gauge", "disused", "abandoned"]) => (3.0, g::PATH), _ => return None }; let w = f.num("width").filter(|_| k == g::ROAD).map_or(w, |v| v.clamp(3.0, 14.0)); Some((w, if k == g::ROAD && f.is("surface", &["cobblestone", "sett", "paving_stones", "unhewn_cobblestone"]) { g::COBBLE } else { k }, f)) }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0)); let s = self.s; for (w, k, f) in &l { let (w, k) = (*w, *k); let (occ, m) = (&mut self.occ, &mut self.m); f.stroke(w / 2.0 + 2.8, s, |x, y| { let c = (y * s + x) as usize; if occ[c] & WET == 0 && dense[c] && k == g::ROAD { m.ground[c] = g::COBBLE; } }); f.stroke(w / 2.0, s, |x, y| { let c = (y * s + x) as usize; if occ[c] & WET == 0 && !(dense[c] && k == g::ROAD) { m.ground[c] = k; } }); if w >= 3.0 { f.stroke(w / 2.0 + 0.6, s, |x, y| occ[(y * s + x) as usize] |= ROAD); } }
        // Chaussées de l'époque : goudron sur les grands axes, pavés en ville, macadam ailleurs ; une surface connue l'emporte.
        for (w, k, f) in l { let old = f.is("surface", &["cobblestone", "sett", "paving_stones", "unhewn_cobblestone"]); if f.is("railway", &["rail", "light_rail", "narrow_gauge", "disused", "abandoned"]) && f.t("highway").is_empty() || !(k == g::ROAD || k == g::COBBLE && old) { continue; }
            for r in f.lines.iter().filter_map(|l| { let town = { let v: Vec<bool> = l.iter().filter(|p| p.0 >= 0.0 && p.1 >= 0.0 && self.has(p.0 as i32, p.1 as i32)).map(|p| dense[self.i(p.0 as i32, p.1 as i32)]).collect(); v.iter().filter(|d| **d).count() * 2 > v.len() }; let k = if old { 1 } else if f.is("surface", &["asphalt"]) { 0 } else if f.is("surface", &["ground", "dirt", "earth", "unpaved", "gravel", "fine_gravel", "compacted"]) { 2 } else if f.is("highway", &["trunk", "primary", "secondary"]) { 0 } else if town { 1 } else { 2 }; Road::trace(k, w / 2.0, town && w > 4.5, l) }).flat_map(|r| r.cut(|x, y| x >= 0.0 && y >= 0.0 && x <= s as f32 && y <= s as f32)).collect::<Vec<_>>() { self.m.pave(r); } } self.m.roll(0, 0, s, s);
    }

    // ------------------------------------------------------------ ponts
    /// Rives en vis-à-vis, sur chaque ligne et chaque colonne, entre deux terres notables.
    fn fords(&self, id: &[usize], big: &[bool]) -> Vec<Ford> {
        let s = self.s; let mut out = vec![]; for v in [false, true] { let c = |a: i32, y: i32| if v { self.i(y, a) } else { self.i(a, y) }; for y in 14..s - 14 { let mut last = None; for a in 6..s - 6 { let k = id[c(a, y)]; if k == 0 { continue; } if let Some((p, q)) = last { if a > p + 1 && a - p < 130 && big[q] && big[k] {
            // Le tablier fait 6 m de large : ses deux bouts doivent reposer sur la terre.
            let dry = |a: i32| (-3..3).all(|t| a > 5 && a < s - 6 && id[c(a, y + t)] > 0); let (x, z) = ((0..8).map(|d| p - d).find(|a| dry(*a)), (0..8).map(|d| a + d).find(|a| dry(*a))); if let (Some(x), Some(z)) = (x, z) { out.push(Ford { v, a: x, b: z, y, ca: q, cb: k }); } } } last = Some((a, k)); } } } out
    }
    fn bridge(&mut self, f: Ford) {
        let l = f.b - f.a + 5; let n = (l + 5) / 50 + 1; let v = ((l - (n - 1) * 6 + n * 4 - 1) / (n * 4)).clamp(2, 12); let full = n * v * 4 + (n - 1) * 6; let a0 = (f.a + f.b + 1) / 2 - full / 2; let s = self.s; let at = |a: i32, y: i32| if f.v { (y, a) } else { (a, y) };
        for i in 0..n { let a = a0 + i * (v * 4 + 6); let (x, y) = at(a + v * 2, f.y); self.m.objs.push(Obj { k: o::BRIDGE, x: x * 100, y: y * 100, rot: if f.v { 16384 } else { 0 }, v: v as u8, w: 0 });
            // Un pont porte 12 travées au plus : au-delà, des piles maçonnées forment des îlots.
            if i + 1 < n { for b in a + v * 4 - 2..a + v * 4 + 8 { for t in -5..5 { let (x, y) = at(b, f.y + t); if self.has(x, y) { let c = self.i(x, y); self.occ[c] = self.occ[c] & !WET | ROAD; self.m.ground[c] = g::COBBLE; for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] { self.m.height[((y + j) * (s + 1) + x + i) as usize] = LEVEL as i16; } } } } } }
        for a in a0..a0 + full { for t in -3..3 { let (x, y) = at(a, f.y + t); if self.has(x, y) { let c = self.i(x, y); self.occ[c] |= ROAD | DECK; } } } for a in [a0 - 3, a0 + full + 3] { let (x, y) = at(a, f.y); for c in self.disc(x, y, 5) { self.occ[c] |= ROAD; } }
    }
    /// Ponts réels d'abord, puis ceux qui manquent pour relier les rives, et un second passage par paire de rives.
    fn bridges(&mut self, fs: &[Feat]) {
        let (id, n) = self.parts(|o| o & WET == 0); let big: Vec<bool> = n.iter().map(|n| *n > self.occ.len() / 40).collect(); let cand = self.fords(&id, &big); if cand.is_empty() { return; }
        let ways: Vec<&Feat> = fs.iter().filter(|f| !f.t("highway").is_empty() && !f.is("highway", &["footway", "path", "steps", "cycleway"]) || f.is("railway", &["rail"])).collect(); let mut done: Vec<Ford> = vec![]; let far = |done: &[Ford], q: P, d: f32| done.iter().all(|o| { let p = o.mid(); (p.0 - q.0).hypot(p.1 - q.1) >= d });
        for f in ways.iter().filter(|f| !f.is("bridge", &["", "no"])) { let l: Vec<P> = f.walk(2.0).into_iter().map(|q| q.0).filter(|q| q.0 >= 0.0 && q.1 >= 0.0 && self.has(q.0 as i32, q.1 as i32) && self.occ[self.i(q.0 as i32, q.1 as i32)] & WET > 0).collect(); if l.is_empty() { continue; } let q = l[l.len() / 2]; let gap = |f: &Ford| { let p = f.mid(); (p.0 - q.0).hypot(p.1 - q.1) + (f.b - f.a) as f32 * 0.5 }; if let Some(b) = cand.iter().min_by(|a, b| gap(a).total_cmp(&gap(b))) { let p = b.mid(); if done.len() < 12 && (p.0 - q.0).hypot(p.1 - q.1) < 25.0 && far(&done, p, 24.0) { done.push(*b); } } }
        // À défaut, le passage le plus court, de préférence dans l'axe d'une route.
        let mut road = vec![false; self.occ.len()]; for f in &ways { f.stroke(3.0, self.s, |x, y| road[(y * self.s + x) as usize] = true); } let cost = |f: &Ford| { let p = f.mid(); (f.b - f.a) + if road[self.i(p.0 as i32, p.1 as i32)] { 0 } else { 14 } };
        for two in [false, true] { loop { let mut set: Vec<usize> = (0..n.len()).collect(); let mut pair = BTreeMap::new(); for f in &done { let (a, b) = (set[f.ca], set[f.cb]); for q in &mut set { if *q == a { *q = b; } } *pair.entry((f.ca.min(f.cb), f.ca.max(f.cb))).or_insert(0) += 1; }
            let next = cand.iter().filter(|f| if two { f.ca != f.cb && pair.get(&(f.ca.min(f.cb), f.ca.max(f.cb))) == Some(&1) && far(&done, f.mid(), self.s as f32 / 4.0) } else { set[f.ca] != set[f.cb] }).min_by_key(|f| cost(f)); let Some(f) = next else { break }; done.push(*f); } }
        for f in done { self.bridge(f); }
    }

    // ------------------------------------------------------------ bâtiments
    /// Emprises réelles : celles de l'IGN si elles sont fournies, enrichies des étiquettes d'OpenStreetMap, sinon celles-ci.
    fn buildings(&mut self, fs: &[Feat], ang: f32, mark: Option<P>) {
        let s = self.s; let sf = s as f32; let inside = |p: P, d: f32| p.0 > d && p.1 > d && p.0 < sf - d && p.1 < sf - d; let mut ind = vec![false; self.occ.len()]; for f in fs.iter().filter(|f| f.closed && f.is("landuse", &["industrial"])) { f.fill(s, |x, y| ind[(y * s + x) as usize] = true); }
        let built = |f: &&Feat| f.closed && f.tags.contains_key("building") && !f.is("building", &["no", "roof", "carport", "greenhouse", "ruins", "service"]) && !f.is("location", &["underground"]) && f.t("light") == "" && f.area > 12.0 && inside(f.at, 8.0);
        for f in fs.iter().filter(built).filter(|f| f.area > 1200.0 && f.t("name").contains("Basilique Saint-Nicolas")) { self.basilica(f, ang); }
        if let Some(p) = mark { let near = |f: &Feat| if f.has(p) { 0.0 } else { f.segs().map(|(a, b)| { let d = (b.0 - a.0, b.1 - a.1); let t = (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1).max(0.01)).clamp(0.0, 1.0); (a.0 + d.0 * t - p.0).hypot(a.1 + d.1 * t - p.1) }).fold(f32::MAX, f32::min) }; let best = fs.iter().filter(built).map(|f| (near(f), f)).min_by(|a, b| a.0.total_cmp(&b.0)); if let Some((_, f)) = best.filter(|b| b.0 < 25.0) { self.mansard(f, p); } }
        for f in fs.iter().filter(|f| inside(f.at, 8.0)) { let (k, v, w) = match (f.t("man_made"), f.t("military")) { ("chimney", _) => (o::STACK, 1, 4), ("water_tower", _) => (o::WATERTOWER, 2, 4), ("windmill", _) => (o::MILL, 2, 3), (_, "bunker") => (o::BUNKER, 2, 3), _ => continue }; self.put(k, f.at.0 as i32, f.at.1 as i32, 0, v, w); }
        let ign = fs.iter().any(|f| f.t("src") == "ign" && f.closed); let mut l: Vec<Feat> = fs.iter().filter(built).filter(|f| (f.t("src") == "ign") == ign).cloned().collect(); l.sort_by(|a, b| b.area.total_cmp(&a.area).then(a.at.0.total_cmp(&b.at.0))); l.truncate(3200);
        // Case -> bâtiment : le plus grand d'abord, et chaque case à un seul.
        let mut own = vec![usize::MAX; self.occ.len()]; let mut size = vec![(0, 0); l.len()]; for (i, f) in l.iter().enumerate() { f.fill(s, |x, y| { let c = (y * s + x) as usize; size[i].1 += 1; if own[c] == usize::MAX && self.occ[c] & (BLD | WET) == 0 { own[c] = i; size[i].0 += 1; } }); }
        for f in fs.iter().filter(|f| inside(f.at, 1.0) && f.t("src") == "" && (!f.closed || ign && f.tags.contains_key("building"))) { let i = own[self.i(f.at.0 as i32, f.at.1 as i32)]; if let Some(q) = l.get_mut(i) { for (k, v) in &f.tags { if matches!(k.as_str(), "name" | "amenity" | "shop" | "railway" | "building:levels") || k == "building" && v != "yes" { q.tags.insert(k.clone(), v.clone()); } } } }
        let mut plans: Vec<(usize, Plan)> = vec![]; for (i, f) in l.iter().enumerate() { if size[i].0 * 10 < size[i].1 * 7 { continue; } if let Some(p) = self.shape(f, i, &l, &own, &ind) { plans.push((i, p)); } }
        for (i, mut p) in plans { let c: Vec<(i32, i32)> = p.cells(); if c.is_empty() || c.iter().any(|c| c.0 < 5 || c.1 < 5 || c.0 > s - 6 || c.1 > s - 6) { continue; } p.z = self.bed(&c, 12); let keep = l[i].has((sf / 2.0, sf / 2.0)) || l[i].is("keep", &["yes"]); for (x, y) in c { let c = self.i(x, y); self.occ[c] |= BLD | if keep { KEEP } else { 0 }; } if p.kind == kind::CHURCH { self.steeple(&p); } self.m.add_plan(p); }
    }
    /// Assise d'un bâtiment : le niveau que `pct` % de ses abords ne dépassent pas, le sol intérieur étant mis à ce niveau. Renvoie l'altitude.
    fn bed(&mut self, c: &[(i32, i32)], pct: usize) -> i16 {
        let s = self.s; let mut at = BTreeMap::new(); for (x, y) in c { let i = self.i(*x, *y); self.m.ground[i] = g::PATH; for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { *at.entry((x + a, y + b)).or_insert(0) += 1; } } let h = |q: &(i32, i32)| self.m.hv(q.0, q.1); let mut l: Vec<i32> = at.keys().map(h).collect(); l.sort_unstable(); let z = l[l.len() * pct / 100].max(LEVEL as i32) as i16;
        for ((x, y), n) in at { if self.shore(x, y) { continue; } let q = &mut self.m.height[(y * (s + 1) + x) as usize]; if n == 4 || *q < z { *q = z; } } z
    }
    /// Plan d'un bâtiment : contour simplifié, nature de chaque mur, étages et toit.
    fn shape(&mut self, f: &Feat, me: usize, l: &[Feat], own: &[usize], ind: &[bool]) -> Option<Plan> {
        let s = self.s; let (cx, cy) = ((f.at.0 * 100.0) as i32, (f.at.1 * 100.0) as i32); let mut rings: Vec<Vec<P>> = f.lines.iter().map(|l| simple(l, 0.35)).filter(|l| l.len() > 2 && area2(l).abs() > 8.0).collect(); rings.sort_by(|a, b| area2(b).abs().total_cmp(&area2(a).abs())); if rings.is_empty() { return None; }
        for (i, r) in rings.iter_mut().enumerate() { if (area2(r) > 0.0) == (i == 0) { r.reverse(); } } let cell = |p: P| (p.0 >= 0.0 && p.1 >= 0.0 && self.has(p.0 as i32, p.1 as i32)).then(|| self.i(p.0 as i32, p.1 as i32));
        let sides: Vec<u8> = rings.iter().flat_map(|r| (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()]))).map(|(a, b)| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1); let n = dx.hypot(dy).max(0.01); let out = |t: f32, d: f32| (a.0 + dx * t - dy / n * d, a.1 + dy * t + dx / n * d);
            let joint = [0.2, 0.5, 0.8].iter().filter(|t| { let p = out(**t, 0.45); (-1..=1).any(|y| (-1..=1).any(|x| cell((p.0 + x as f32, p.1 + y as f32)).is_some_and(|c| own[c] != me && l.get(own[c]).is_some_and(|q| q.has(p))))) }).count(); if joint > 1 { return wall::PARTY; }
            for d in 1..13 { match cell(out(0.5, d as f32)) { Some(c) if self.occ[c] & ROAD > 0 => return wall::STREET, Some(c) if own[c] < l.len() && own[c] != me => break, _ => {} } } wall::YARD }).collect();
        let area = f.area; let mid = self.i(cx / 100, cy / 100); let church = f.is("building", &["church", "cathedral", "chapel", "basilica"]) || f.is("amenity", &["place_of_worship"]); let plant = f.is("building", &["industrial", "warehouse", "hangar", "manufacture", "factory"]) || ind[mid] && area > 250.0;
        let kind = if church && area > 60.0 { kind::CHURCH } else if plant { kind::WORKS } else if f.t("shop") != "" || f.is("building", &["retail", "commercial", "hotel"]) || f.is("amenity", &["cafe", "restaurant", "bar", "bank", "pharmacy", "fast_food"]) { if area > 700.0 { kind::WORKS } else { kind::SHOP } } else if f.is("building", &["school", "university", "public", "civic", "hospital", "train_station"]) || f.is("amenity", &["school", "college", "townhall", "hospital", "post_office", "library", "theatre", "cinema", "police"]) || f.is("railway", &["station"]) { kind::PUBLIC } else if f.is("building", &["barn", "shed", "garage", "garages", "hut", "stable", "farm_auxiliary"]) || area < 28.0 { kind::BARN } else { kind::HOUSE };
        // Hauteurs mesurées : égout au bas du toit, faîte au plus haut, à l'écart des murs.
        let mut hs = vec![]; if !self.sur.is_empty() { f.fill(s, |x, y| if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(a, b)| self.has(x + a, y + b) && own[((y + b) * s + x + a) as usize] == me) { hs.push(self.sur[(y * s + x) as usize]); }); hs.sort_by(f32::total_cmp); } let q = |p: usize| hs.get(hs.len() * p / 100).copied(); let gauge = hs.len() > 5;
        let eave = if gauge { q(8) } else { None }.filter(|h| *h > 1.8).or(f.num("height")).filter(|h| *h > 1.8); let told = f.num("building:levels").filter(|v| *v > 0.0);
        let floors = match (told, eave) { (Some(n), Some(h)) if (2.3..4.0).contains(&(h / n)) => n, (_, Some(h)) => (h / 2.95).round(), (Some(n), _) => n, _ => match kind { kind::BARN => 1.0, kind::CHURCH => 3.0, kind::WORKS => 2.0, _ if f.is("building", &["apartments", "hotel"]) || area > 260.0 => 3.0, _ => 2.0 } }.clamp(1.0, 9.0); if floors > 6.0 && kind == kind::HOUSE { return None; } // tours et barres d'après-guerre
        let fh = (eave.unwrap_or(floors * 2.9) / floors * 100.0).clamp(220.0, 400.0) as u16;
        let skin = match f.t("building:material") { "brick" if kind != kind::HOUSE => 4, "stone" | "sandstone" | "limestone" if self.r.pct(35) => 3, "wood" | "timber_framing" => 5, _ => match kind { kind::CHURCH | kind::PUBLIC => 3, kind::WORKS => 4, kind::BARN if self.r.pct(45) => 5, _ => self.r.below(3) as u8 } }; let mut roof = match f.t("roof:material") { "slate" => 1, "metal" | "metal_sheet" | "tin" => 2, "roof_tiles" | "concrete" => 0, _ => match kind { kind::WORKS => 2, kind::CHURCH => 1, kind::PUBLIC => self.r.pct(50) as u8, _ => self.r.pct(12) as u8 } };
        let mut p = Plan { x: cx, y: cy, z: 0, rings: rings.iter().map(|r| r.iter().map(|q| (((q.0 * 100.0) as i32 - cx).clamp(-30000, 30000) as i16, ((q.1 * 100.0) as i32 - cy).clamp(-30000, 30000) as i16)).collect()).collect(), sides, kind, floors: floors as u8, fh, slope: 100, skin, roof, yaw: 0 }; if !p.sane() { return None; }
        let one = p.roofs().0.iter().flat_map(|b| b.h).fold(0.1, f32::max); let rise = if gauge { q(94).zip(q(8)).map(|(a, b)| (a - b) * 1.12) } else { f.num("roof:height") }; let flat = rise.is_some_and(|r| r < 0.7) && area > 120.0; if flat && kind != kind::CHURCH { roof = 3; } p.roof = roof; p.slope = if roof == 3 { 0 } else { (rise.map_or(match kind { kind::CHURCH => 95.0, kind::WORKS => 32.0, _ => 52.0 }, |r| r / one * 100.0)).clamp(18.0, 120.0) as u8 }; Some(p)
    }
    /// Clocher carré contre l'un des petits côtés de l'église, là où la place est libre.
    fn steeple(&mut self, p: &Plan) {
        let l: Vec<(P, P)> = p.edges().collect(); let (a, b) = *l.iter().max_by(|a, b| { let k = |e: &(P, P)| (e.0.0 - e.1.0).hypot(e.0.1 - e.1.1); k(a).total_cmp(&k(b)) }).unwrap(); let n = (b.0 - a.0).hypot(b.1 - a.1); let u = ((b.0 - a.0) / n, (b.1 - a.1) / n); let ps: Vec<P> = p.rings[0].iter().map(|q| (q.0 as f32 / 100.0, q.1 as f32 / 100.0)).collect(); let ext = |d: P| ps.iter().map(|q| q.0 * d.0 + q.1 * d.1).fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v), a.1.max(v))); let v = (-u.1, u.0); let (e, w) = (ext(u), ext(v)); let m = (w.0 + w.1) / 2.0;
        let half = ((w.1 - w.0) * 0.27).clamp(2.2, 3.6); for t in [e.1 + half + 0.1, e.0 - half - 0.1] { let (x, y) = (p.x + ((u.0 * t + v.0 * m) * 100.0) as i32, p.y + ((u.1 * t + v.1 * m) * 100.0) as i32); let q = |a: f32, b: f32| (((u.0 * a + v.0 * b) * half * 100.0) as i16, ((u.1 * a + v.1 * b) * half * 100.0) as i16); let mut ring = vec![q(-1.0, 1.0), q(1.0, 1.0), q(1.0, -1.0), q(-1.0, -1.0)]; if area2(&ring.iter().map(|p| (p.0 as f32, p.1 as f32)).collect::<Vec<_>>()) > 0.0 { ring.reverse(); }
            let mut t = Plan { x, y, z: p.z, rings: vec![ring], sides: vec![wall::YARD; 4], kind: kind::TOWER, floors: (p.floors + 3).min(10), slope: 60, ..p.clone() }; let c = t.cells(); if t.sane() && !c.is_empty() && c.iter().all(|c| c.0 > 5 && c.1 > 5 && c.0 < self.s - 6 && c.1 < self.s - 6 && self.occ[self.i(c.0, c.1)] & (BLD | WET) == 0) { t.z = self.bed(&c, 12); for (x, y) in c { let c = self.i(x, y); self.occ[c] |= BLD; } self.m.add_plan(t); return; } }
    }
    /// La basilique de Saint-Nicolas-de-Port, calée sur le rectangle qui enserre son emprise ; sa façade regarde l'ouest.
    fn basilica(&mut self, f: &Feat, ang: f32) {
        let ps: Vec<P> = f.lines.iter().flatten().copied().collect(); let mut best = (f32::MAX, (0.0, 1.0), f.at); for i in 0..360 { let (sn, cs) = (i as f32 * std::f32::consts::PI / 360.0).sin_cos(); let (u, v) = ((cs, sn), (-sn, cs)); let e = |d: P| ps.iter().map(|q| q.0 * d.0 + q.1 * d.1).fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v), a.1.max(v))); let (a, b) = (e(u), e(v)); let (la, lb) = (a.1 - a.0, b.1 - b.0); if la * lb < best.0 { let (m, n) = ((a.0 + a.1) / 2.0, (b.0 + b.1) / 2.0); best = (la * lb, if la > lb { u } else { v }, (u.0 * m + v.0 * n, u.1 * m + v.1 * n)); } }
        let (_, mut d, c) = best; let west = (-ang.cos(), ang.sin()); if d.0 * west.0 + d.1 * west.1 < 0.0 { d = (-d.0, -d.1); } self.monument(kind::BASILICA, c, d);
    }
    /// L'immeuble mansardé, au milieu du plus long mur sur rue du bâtiment `f`.
    fn mansard(&mut self, f: &Feat, p: P) {
        let l = &f.lines[0]; let out = if area2(l) < 0.0 { 1.0 } else { -1.0 }; let mut best = (0.0, p, (0.0, 1.0)); for w in l.windows(2) { let (a, b) = (w[0], w[1]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let n = dx.hypot(dy).max(0.01); let d = (-dy / n * out, dx / n * out); let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0); let road = (1..14).any(|t| { let (x, y) = ((m.0 + d.0 * t as f32) as i32, (m.1 + d.1 * t as f32) as i32); self.has(x, y) && self.occ[self.i(x, y)] & ROAD > 0 }); let k = n + if road { 1000.0 } else { 0.0 }; if k > best.0 { best = (k, m, d); } }
        let (_, m, d) = best; self.monument(kind::MANSARD, (m.0 - d.0 * 10.0, m.1 - d.1 * 10.0), d);
    }
    fn monument(&mut self, kind: u8, c: P, d: P) {
        let mut p = Plan::special(kind, (c.0 * 100.0) as i32, (c.1 * 100.0) as i32, heading((d.0 * 1000.0) as i32, (d.1 * 1000.0) as i32)); let l = p.cells(); let s = self.s; if l.iter().any(|c| c.0 < 6 || c.1 < 6 || c.0 > s - 7 || c.1 > s - 7) { return; }
        p.z = self.bed(&l, 70); for (x, y) in l { let c = self.i(x, y); self.occ[c] |= BLD | KEEP; self.m.ground[c] = g::COBBLE; } self.m.add_plan(p);
    }
    /// Plafonds d'objets : à proportion de la surface au-delà de 768 m.
    fn big(&self) -> usize { ((self.s as f32 / 768.0).powi(2) as usize).max(1) }
    /// Voies ferrées : tronçons de 2 m, posés sur le sol, sans effet sur la partie.
    fn rails(&mut self, fs: &[Feat]) { let s = self.s; for f in fs.iter().filter(|f| f.is("railway", &["rail", "light_rail", "narrow_gauge", "disused"]) && !f.is("tunnel", &["yes"])) { for (p, a) in f.walk(2.0) { if p.0 > 3.0 && p.1 > 3.0 && self.has(p.0 as i32 + 3, p.1 as i32 + 3) && self.occ[(p.1 as i32 * s + p.0 as i32) as usize] & (BLD | WET) == 0 && self.m.objs.len() < 40000 * self.big() { self.m.objs.push(Obj { k: o::RAIL, x: (p.0 * 100.0) as i32, y: (p.1 * 100.0) as i32, rot: a, v: 0, w: 0 }); } } } }
    /// Ne garde que les plans encore utilisés.
    fn pack(&mut self) { let l = std::mem::take(&mut self.m.plans); for b in self.m.objs.iter_mut().filter(|b| b.k == o::PLAN) { let p = l[b.rot as usize].clone(); b.rot = self.m.plans.len() as u16; self.m.plans.push(p); } }
}
/// Contour sans point de clôture ni détails de moins de `e` mètres (Douglas-Peucker, depuis les deux points les plus éloignés du premier).
fn simple(l: &[P], e: f32) -> Vec<P> {
    let mut p = l.to_vec(); if p.len() > 1 && p.first() == p.last() { p.pop(); } if p.len() < 4 { return p; } let d = |a: P, b: P| (a.0 - b.0).hypot(a.1 - b.1); let far = (0..p.len()).max_by(|i, j| d(p[*i], p[0]).total_cmp(&d(p[*j], p[0]))).unwrap(); p.rotate_left(far); let k = (0..p.len()).max_by(|i, j| d(p[*i], p[0]).total_cmp(&d(p[*j], p[0]))).unwrap(); p.push(p[0]);
    fn cut(p: &[P], e: f32, out: &mut Vec<P>) { let (a, b) = (p[0], p[p.len() - 1]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let n = dx.hypot(dy).max(1e-3); let m = (1..p.len() - 1).map(|i| (((p[i].0 - a.0) * dy - (p[i].1 - a.1) * dx).abs() / n, i)).max_by(|a, b| a.0.total_cmp(&b.0)); match m { Some((h, i)) if h > e => { cut(&p[..=i], e, out); cut(&p[i..], e, out); } _ => out.push(a) } }
    let mut out = vec![]; cut(&p[..=k], e, &mut out); cut(&p[k..], e, &mut out); out
}
impl Site {

    // ------------------------------------------------------------ jouabilité
    /// Départs éloignés les uns des autres, sur le terrain le plus ouvert de la terre principale.
    fn starts(&mut self, n: usize) -> bool {
        let s = self.s; let (id, sz) = self.parts(|o| o & WET == 0 || o & DECK > 0); let main = (1..sz.len()).max_by_key(|i| sz[*i]).unwrap_or(0); let mut d: Vec<f32> = self.occ.iter().map(|o| if o & WET > 0 { 1.6 } else if o & BLD > 0 { 1.0 } else { 0.0 }).collect(); blur(&mut d, s, START_R);
        let e = START_R + 6; let cand: Vec<(P, f32)> = (e..s - e).step_by(6).flat_map(|y| (e..s - e).step_by(6).map(move |x| (x, y))).filter(|(x, y)| { let c = self.i(*x, *y); id[c] == main && self.disc(*x, *y, 9).all(|c| self.occ[c] & WET == 0) && self.disc(*x, *y, START_R + 1).all(|c| self.occ[c] & KEEP == 0) }).map(|(x, y)| ((x as f32, y as f32), (1.05 - d[self.i(x, y)]).max(0.05).powi(2))).collect(); if cand.len() < n { return false; }
        let mut v: Vec<P> = vec![]; let best = |v: &[P]| cand.iter().map(|(p, o)| (*p, o * v.iter().map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(f32::MAX, f32::min))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0; let c = s as f32 / 2.0; v.push(best(&[(c, c)])); while v.len() < n { v.push(best(&v)); } for _ in 0..4 { for _ in 0..n { v.remove(0); v.push(best(&v)); } }
        if v.iter().enumerate().any(|(i, a)| v[..i].iter().any(|b| (a.0 - b.0).hypot(a.1 - b.1) < 50.0)) { return false; }
        for p in &v { let (x, y) = (p.0 as i32, p.1 as i32); self.raze(|a, b| (x - a).pow(2) + (y - b).pow(2) < START_R * START_R); for c in self.disc(x, y, START_R) { self.occ[c] |= ROAD; } let l = self.disc(x, y, 12).map(|c| self.m.hv(c as i32 % s, c as i32 / s) as f32).collect::<Vec<_>>(); let z = l.iter().sum::<f32>() / l.len() as f32;
            for j in y - 42..=y + 42 { for i in x - 42..=x + 42 { if i < 0 || j < 0 || i > s || j > s || self.shore(i, j) { continue; } let t = (((i as f32 - p.0).hypot(j as f32 - p.1) - 20.0) / 22.0).clamp(0.0, 1.0); let h = &mut self.m.height[(j * (s + 1) + i) as usize]; *h = (*h as f32 * t + z * (1.0 - t)) as i16; } } self.m.starts.push((x * 100, y * 100)); } true
    }
    /// Voies carrossables depuis le premier départ vers `to` ; ce qui les obstrue est retiré sur `r` mètres.
    fn link(&mut self, to: &[(i32, i32)], r: i32) {
        let s = self.s; let a = self.m.starts[0]; let mut d = vec![u32::MAX; self.occ.len()]; let mut from = vec![0usize; d.len()]; let mut tight = vec![0.0f32; d.len()]; for (t, o) in tight.iter_mut().zip(&self.occ) { if o & (BLD | WET) > 0 && o & DECK == 0 { *t = 1.0; } } blur(&mut tight, s, 2);
        let mut q = BinaryHeap::new(); let c = self.i(a.0 / 100, a.1 / 100); d[c] = 0; q.push((Reverse(0u32), c)); while let Some((Reverse(k), c)) = q.pop() { if k > d[c] { continue; } let (x, y) = (c as i32 % s, c as i32 / s); for (i, (a, b)) in crate::nav::D8.iter().enumerate() { let (x, y) = (x + a, y + b); if x < 3 || y < 3 || x > s - 4 || y > s - 4 { continue; } let e = self.i(x, y); let o = self.occ[e]; if o & WET > 0 && o & DECK == 0 || o & KEEP > 0 { continue; } let w = if o & BLD > 0 { 60 } else if o & DECK > 0 { 4 } else { match self.m.ground[e] { k if g::hard(k) => 4, g::PATH => 5, g::ROCK => 14, g::MARSH => 12, _ => 8 } } + (tight[e] * 30.0) as u32; let n = k + w * if i < 4 { 5 } else { 7 }; if n < d[e] { d[e] = n; from[e] = c; q.push((Reverse(n), e)); } } }
        for t in to { let mut c = self.i(t.0 / 100, t.1 / 100); if d[c] == u32::MAX { continue; } let mut l = vec![c]; while d[c] > 0 { c = from[c]; l.push(c); } let pts: Vec<P> = l.iter().map(|c| ((*c as i32 % s) as f32 + 0.5, (*c as i32 / s) as f32 + 0.5)).collect(); let mut way = vec![false; self.occ.len()]; for p in &pts { for c in self.disc(p.0 as i32, p.1 as i32, r) { way[c] = true; } } self.raze(|x, y| way[(y * s + x) as usize]);
            // Seuls les passages raides sont terrassés.
            let m = &self.m; let steep: Vec<bool> = pts.iter().map(|p| { let (x, y) = (p.0 as i32, p.1 as i32); (-2..=2).any(|b| (-2..=2).any(|a| (m.hv(x + a, y + b) - m.hv(x + a + 1, y + b)).abs().max((m.hv(x + a, y + b) - m.hv(x + a, y + b + 1)).abs()) > 70)) }).collect(); let cut: Vec<bool> = (0..pts.len()).map(|i| self.occ[self.i(pts[i].0 as i32, pts[i].1 as i32)] & DECK == 0 && steep[i.saturating_sub(14)..(i + 15).min(pts.len())].contains(&true)).collect();
            let mut i = 0; while i < pts.len() { let n = cut[i..].iter().take_while(|c| **c).count(); if n > 1 { grade(&mut self.m, &pts[i..i + n], 2.2, false); } i += n + 1; } for p in &pts { let (x, y) = (p.0 as i32, p.1 as i32); for c in self.disc(x, y, r) { if self.occ[c] & WET == 0 { self.occ[c] |= ROAD; } } for c in self.disc(x, y, 1) { if self.occ[c] & WET == 0 && !g::hard(self.m.ground[c]) { self.m.ground[c] = g::PATH; } } } }
    }
    /// Ouvre un passage vers chaque cour fermée assez grande pour y manœuvrer.
    fn yards(&mut self) {
        let (id, n) = self.parts(|o| o & (BLD | WET) == 0 || o & DECK > 0); let main = id[self.i(self.m.starts[0].0 / 100, self.m.starts[0].1 / 100)]; let s = self.s; let mut at = vec![0usize; n.len()]; let d = spread(&id.iter().map(|k| *k == 0).collect::<Vec<_>>(), s); for c in 0..id.len() { if d[c] > d[at[id[c]]] || at[id[c]] == 0 { at[id[c]] = c; } }
        let to: Vec<(i32, i32)> = (1..n.len()).filter(|k| *k != main && n[*k] > 60).map(|k| (at[k] as i32 % s * 100, at[k] as i32 / s * 100)).collect(); self.link(&to, 1);
    }
    /// Cases accessibles aux véhicules à roues, les plus exigeants, depuis le premier départ.
    fn reach(&self) -> Vec<bool> {
        let w = World::new(Setup { mode: 0, players: vec![], size: 20, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, self.m.clone()); let a = self.m.starts[0]; let p = w.nav.snap(2, cm(a.0), cm(a.1)); let mut v = vec![false; self.occ.len()]; let mut st = vec![(p.0 / M, p.1 / M)];
        while let Some((x, y)) = st.pop() { if w.nav.at(2, x, y) == BLOCK || std::mem::replace(&mut v[(y * self.s + x) as usize], true) { continue; } st.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]); } v
    }
    /// Zones sur les lieux marquants, puis aux carrefours, et une paire de ressources par départ.
    fn zones(&mut self, fs: &[Feat], ok: &[bool]) {
        let s = self.s; let snap = |p: P| -> Option<P> { let (x, y) = (p.0 as i32, p.1 as i32); (0..20).find_map(|r| { let mut l: Vec<(i32, i32, i32)> = vec![]; for b in -r..=r { for a in -r..=r { let (i, j) = (x + a, y + b); if a.abs().max(b.abs()) == r && i > 7 && j > 7 && i < s - 8 && j < s - 8 && ok[(j * s + i) as usize] && self.occ[(j * s + i) as usize] & DECK == 0 { l.push((a * a + b * b, i, j)); } } } l.into_iter().min().map(|q| (q.1 as f32 + 0.5, q.2 as f32 + 0.5)) }) };
        let st: Vec<P> = self.m.starts.iter().map(|a| (a.0 as f32 / 100.0, a.1 as f32 / 100.0)).collect(); let mut z: Vec<(u8, P)> = vec![]; let free = |z: &[(u8, P)], p: P, d: f32| z.iter().map(|z| z.1).chain(st.iter().copied()).all(|q| (q.0 - p.0).hypot(q.1 - p.1) > d); let n = (st.len() + 3).min(10); let gap = s as f32 / 7.0;
        for f in fs.iter().filter(|f| f.is("place", &["square"]) || f.is("amenity", &["townhall", "place_of_worship", "marketplace"]) || f.is("railway", &["station"]) || f.is("man_made", &["water_tower", "windmill"]) || f.is("building", &["church", "cathedral", "train_station"])) { if z.len() < n && f.at.0 > 8.0 && f.at.1 > 8.0 && f.at.0 < s as f32 - 8.0 && f.at.1 < s as f32 - 8.0 { if let Some(p) = snap(f.at).filter(|p| free(&z, *p, gap)) { z.push((z.len() as u8 % 3, p)); } } }
        let road: Vec<P> = (0..self.occ.len()).step_by(7).filter(|c| g::hard(self.m.ground[*c]) || self.m.ground[*c] == g::PATH).map(|c| ((c as i32 % s) as f32, (c as i32 / s) as f32)).collect(); for t in 0..600 { if z.len() >= n { break; } let c = s as f32 / 2.0; let q = if z.is_empty() { (c, c) } else if t % 3 < 2 && !road.is_empty() { road[self.r.below(road.len() as i32) as usize] } else { (self.r.range(16, s - 16) as f32, self.r.range(16, s - 16) as f32) }; if let Some(p) = snap(q).filter(|p| free(&z, *p, if t < 300 { gap } else { gap / 2.0 })) { z.push((z.len() as u8 % 3, p)); } }
        for q in &st { let c = s as f32 / 2.0; let d = (c - q.1).atan2(c - q.0); for (k, a, l) in [(1, 0.75f32, 38.0), (2, -0.75, 44.0)] { if let Some(p) = snap((q.0 + (d + a).cos() * l, q.1 + (d + a).sin() * l)) { z.push((k, p)); } } } self.m.zones = z.into_iter().map(|(k, p)| ZoneDef { k, x: (p.0 * 100.0) as i32, y: (p.1 * 100.0) as i32 }).collect();
    }
    /// Arbres, clôtures, réverbères et rochers, hors des voies.
    fn props(&mut self, fs: &[Feat], veg: &[u8], n: &N) {
        let s = self.s; let kind = |r: &mut Rng, p: P| ((n.at(p.0 / 30.0, p.1 / 30.0) * 2.0 + 1.5) as i32 + r.range(0, 1)).clamp(0, 2) as u8;
        for f in fs { match (f.t("natural"), f.t("barrier")) { ("tree", _) => { let k = if f.is("leaf_type", &["needleleaved"]) { 3 } else { kind(&mut self.r, f.at) }; let a = self.r.next() as u16; self.prop(k, f.at, a); } ("stone" | "rock", _) if !f.closed => { let a = self.r.next() as u16; self.prop(o::BOULDER, f.at, a); } ("tree_row", _) => for (p, _) in f.walk(7.0) { let (k, a) = (kind(&mut self.r, p), self.r.next() as u16); self.prop(k, p, a); }, (_, b @ ("wall" | "city_wall" | "retaining_wall" | "fence" | "hedge")) => for (i, (p, a)) in f.walk(2.0).into_iter().enumerate() { if i % 9 != 8 && self.m.objs.len() < 12000 * self.big() { self.prop(if b.ends_with("wall") { o::WALL } else { o::FENCE }, p, a); } }, _ if f.is("highway", &["street_lamp"]) => { self.prop(o::LAMP, f.at, 0); } _ => {} } }
        let wood = veg.iter().filter(|v| matches!(v, 1 | 3)).count() as i32 / 4; let dense = (7_000_000 * self.big() as i32 / wood.max(1)).min(600);
        // Arbres mesurés : sommets locaux du sursol hors bâti. Ils remplacent les semis.
        if !self.sur.is_empty() { let mut top = self.sur.clone(); slide(&mut top, s, 2, f32::max); let l: Vec<usize> = (0..top.len()).filter(|c| self.sur[*c] > 3.0 && self.sur[*c] >= top[*c] && self.occ[*c] == 0 && self.disc(*c as i32 % s, *c as i32 / s, 1).all(|c| self.occ[c] & BLD == 0)).collect(); let pct = 700_000 * self.big() as i32 / l.len().max(1) as i32; for c in l { if self.r.pct(pct) { let p = ((c as i32 % s) as f32 + 0.5, (c as i32 / s) as f32 + 0.5); let k = if veg[c] == 3 { 3 } else { kind(&mut self.r, p) }; let a = self.r.next() as u16; self.prop(k, p, a); } } }
        else { for y in (3..s - 3).step_by(2) { for x in (3..s - 3).step_by(2) { let c = self.i(x, y); let p = match veg[c] { 1 | 3 => dense, 4 => 40, 5 => if x % 6 < 2 && y % 6 < 2 { 850 } else { 0 }, _ => match self.m.ground[c] { g::GRASS | g::DRY | g::MUD => 6, g::MARSH => 30, _ => 0 } }; if self.r.below(1000) >= p { continue; } let q = (x as f32 + self.r.range(0, 99) as f32 / 100.0, y as f32 + self.r.range(0, 99) as f32 / 100.0); let k = if veg[c] == 3 { 3 } else if self.m.ground[c] == g::MARSH && self.r.pct(45) { o::DEAD } else { kind(&mut self.r, q) }; let a = self.r.next() as u16; self.prop(k, q, a); } } }
        for c in 0..self.occ.len() { if self.m.ground[c] == g::ROCK && self.r.below(1000) < 7 { let a = self.r.next() as u16; self.prop(o::BOULDER, ((c as i32 % s) as f32 + 0.5, (c as i32 / s) as f32 + 0.5), a); } }
    }
}
/// Moyenne glissante carrée de rayon `r` sur une grille `w` × `w`.
fn blur(v: &mut [f32], w: i32, r: i32) { let w = w as usize; let r = r as usize; let mut line = vec![0.0f32; w + 1]; for ax in 0..2 { for j in 0..w { let at = |i: usize| if ax == 0 { j * w + i } else { i * w + j }; for i in 0..w { line[i + 1] = line[i] + v[at(i)]; } for i in 0..w { let (a, b) = (i.saturating_sub(r), (i + r + 1).min(w)); v[at(i)] = (line[b] - line[a]) / (b - a) as f32; } } } }
/// Extremum glissant carré de rayon `r`.
fn slide(v: &mut [f32], w: i32, r: i32, f: fn(f32, f32) -> f32) { let (w, r) = (w as usize, r as usize); let mut line = vec![0.0f32; w]; for ax in 0..2 { for j in 0..w { let at = |i: usize| if ax == 0 { j * w + i } else { i * w + j }; for i in 0..w { line[i] = v[at(i)]; } for i in 0..w { v[at(i)] = line[i.saturating_sub(r)..(i + r + 1).min(w)].iter().copied().reduce(f).unwrap(); } } } }
/// Distance approchée à la case marquée la plus proche.
fn spread(on: &[bool], w: i32) -> Vec<f32> { let h = on.len() as i32 / w; let mut d: Vec<f32> = on.iter().map(|v| if *v { 0.0 } else { 1e6 }).collect(); let n = d.len() as i32; for back in [false, true] { for i in 0..n { let c = if back { n - 1 - i } else { i }; let (x, y) = (c % w, c / w); let k = if back { 1 } else { -1 }; for (a, b, l) in [(k, 0, 1.0), (0, k, 1.0), (k, k, 1.414), (-k, k, 1.414)] { let (i, j) = (x + a, y + b); if i >= 0 && j >= 0 && i < w && j < h { d[c as usize] = d[c as usize].min(d[(j * w + i) as usize] + l); } } } } d }

/// Construit la carte. `mark` : point où poser l'immeuble mansardé. Erreurs : codes de traduction de l'interface.
#[allow(clippy::too_many_arguments)]
pub fn build(name: &str, lat: f64, lon: f64, size: i32, players: usize, json: &str, dem: Option<&Dem>, fr: &Ign, mark: Option<(f64, f64)>) -> Result<MapData, &'static str> {
    let mut doc: Doc = serde_json::from_str(json).map_err(|_| "OSM_BUSY")?; if doc.remark.is_some() { return Err("OSM_BUSY"); } let (bati, routes) = (fr.bati(), fr.routes()); let own = doc.elements.iter().filter(|e| e.tags.contains_key("building")).count(); if bati.len() * 2 > own { doc.elements.extend(bati); }
    if routes.len() > 20 { doc.elements.retain(|e| e.tags.get("highway").is_none_or(|h| matches!(h.as_str(), "footway" | "pedestrian" | "steps" | "path" | "street_lamp"))); doc.elements.extend(routes); } let source = doc.source.take(); let (mut fs, ang) = project(doc, lat, lon, size); fs.retain(|f| !f.modern()); if fs.iter().filter(|f| f.tags.contains_key("building") || f.tags.contains_key("highway") || f.closed).count() < 3 { return Err("OSM_EMPTY"); }
    let mut r = Rng((lat * 1e5) as i64 as u64 ^ ((lon * 1e5) as i64 as u64) << 24); let n = N::new(&mut r); let mut t = Site { m: MapData::blank(name, size, size), s: size, occ: vec![0; (size * size) as usize], r, sur: vec![] }; t.m.credit = source.unwrap_or_else(|| CREDIT.into()); for c in [(!fr.empty()).then_some(ign::CREDIT), dem.filter(|_| fr.sol.is_empty()).map(|_| CREDIT_DEM)].into_iter().flatten() { t.m.credit += " · "; t.m.credit += c; }
    if let Some(g) = fr.sursol { let (h, (sn, cs), k) = (size as f32 / 2.0, ang.sin_cos(), 111_320.0 * lat.to_radians().cos()); t.sur = (0..size * size).map(|c| { let (dx, dy) = ((c % size) as f32 + 0.5 - h, (c / size) as f32 + 0.5 - h); g.at(lat - (dx * sn + dy * cs) as f64 / 111_132.0, lon + (dx * cs - dy * sn) as f64 / k).unwrap_or(0.0).max(0.0) }).collect(); }
    t.water(&fs); if t.occ.iter().filter(|o| **o & WET > 0).count() > t.occ.len() * 7 / 10 { return Err("OSM_SEA"); }
    t.relief(&fs, dem, &fr.sol, lat, lon, ang, &n); let (veg, dense) = t.soil(&fs, &n); t.bridges(&fs); t.roads(&fs, &dense); t.buildings(&fs, ang, mark.map(|p| { let (sn, cs) = ang.sin_cos(); let (n, e) = (((p.0 - lat) * 111_132.0) as f32, ((p.1 - lon) * 111_320.0 * lat.to_radians().cos()) as f32); (e * cs - n * sn + size as f32 / 2.0, -(e * sn + n * cs) + size as f32 / 2.0) })); if !t.starts(players) { return Err("OSM_ROOM"); }
    let ends: Vec<(i32, i32)> = t.m.starts[1..].iter().copied().chain(t.m.objs.iter().filter(|b| b.k == o::BRIDGE).map(|b| (b.x, b.y))).collect(); t.link(&ends, 1); t.yards(); t.props(&fs, &veg, &n);
    for r in [2, 3, 4, 6, 0] { let ok = t.reach(); let miss: Vec<(i32, i32)> = t.m.starts.iter().copied().filter(|a| t.disc(a.0 / 100, a.1 / 100, 4).all(|c| !ok[c])).collect(); if miss.is_empty() { t.zones(&fs, &ok); let z = t.m.zones.clone(); t.m.objs.retain(|b| b.k >= o::HOUSE || z.iter().all(|z| (z.x - b.x).abs() > 260 || (z.y - b.y).abs() > 260)); t.rails(&fs); t.pack(); return Ok(t.m); } if r > 0 { t.link(&miss, r); let (occ, s) = (&t.occ, size); t.m.objs.retain(|b| b.k >= o::HOUSE || occ[(b.y / 100 * s + b.x / 100) as usize] & ROAD == 0); } } Err("OSM_ROOM")
}
