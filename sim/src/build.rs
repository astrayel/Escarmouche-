//! Bâtiments modulaires : panneaux de 2 m, étages de 2,6 m, graphe de portance.
use crate::{catalog::{catalog, family, outfit, role, shade, Model}, fx::*, look::*, map::{o, Obj}, plan::{Plan, NONE}};
use serde::{Deserialize, Serialize};
pub const FLOOR_CM: i32 = 260;
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[repr(u8)]
pub enum Ek { Solid, Window, Door, Slab, Roof, Gable, Spire }
/// État : 0 intact, 1 endommagé, 2 détruit.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Elem { pub k: Ek, pub lx: i16, pub lz: i16, pub f: u8, pub side: u8, pub hp: i16, pub max: i16, pub st: u8 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Building { pub id: u32, pub def: u8, /* 255 = civil, sinon index de rules.buildings */ pub shape: u8, /* 0 maison, 1 nef, 2 clocher, 3 halle d'usine, puis blocs d'un seul tenant : 4 casemate, 5 cheminée, 6 château d'eau, 7 moulin, 8 haut fourneau, 9 silo, 10 gazomètre, 11 fontaine, 12 emprise réelle */ pub x: i32, pub y: i32, /* cap */ pub rot: u16, pub len: u8, pub dep: u8, pub floors: u8, pub skin: u8, pub roof: u8, pub owner: u8, pub elems: Vec<Elem>, pub inside: Vec<u32>, pub queue: Vec<u8>, pub prog: i32, pub rally: Option<(i32, i32)>, pub done: i32, pub need: i32, pub down: bool, /* profil de ruine, voir `ruin` */ pub wreck: u8, /* cap de la chute */ pub lean: u16, /* incendie : secondes restantes */ pub burn: u16, /* secondes brûlées */ pub soot: u8, /* rang dans le catalogue + 1 ; 0 : gabarit libre */ pub plan: u8, /* emprise réelle, puis lettre de chaque panneau (0 : celle du modèle), appuis de chaque élément et cap de chaque mur */ pub free: Option<Box<Plan>>, pub face: Vec<u8>, pub held: Vec<[u16; 2]>, pub dirs: Vec<u16>, /* matériau de chaque élément, vide si uniforme */ pub coat: Vec<u8>, /* écriteaux : mur, étage, modèle + 1 */ pub signs: Vec<(u8, u8, u8)>, /* écriteaux libres : mur, étage, texte */ pub texts: Vec<(u8, u8, String)>, /* matériau des cheminées, `KEEP` : assorti aux murs */ pub flue: u8 }
/// Profils de ruine d'un bâtiment à terre.
pub mod ruin { pub const HEAP: u8 = 0; /* basculé d'un bloc */ pub const TOPPLE: u8 = 1; pub const FRONT: u8 = 2; pub const ANGLE: u8 = 3; pub const GABLE: u8 = 4; /* murs calcinés */ pub const SHELL: u8 = 5; /* affaissé d'un côté */ pub const SPREAD: u8 = 6; }
fn mix(a: u32, b: u32) -> u32 { let h = (a ^ b).wrapping_mul(16777619); h ^ h >> 13 }
impl Ek { pub fn wall(self) -> bool { matches!(self, Ek::Solid | Ek::Window | Ek::Door) } }
impl Elem { pub fn wall(&self) -> bool { self.k.wall() } }
pub fn wall_hp(skin: u8) -> i16 { match family(skin) { "stone" => 900, "brick" => 720, "wood" => 360, "half" => 460, "conc" => 980, "iron" => 300, _ => 580 } }
/// Emprise rectangulaire orientée : centre, demi-côtés, cap ; en 1/1024 m.
#[derive(Clone, Copy, Debug)]
pub struct Quad { pub x: i32, pub y: i32, pub hx: i32, pub hy: i32, pub rot: u16 }
const SLACK: i32 = M / 20; // jeu admis au contact, pour les arrondis
impl Quad {
    /// Demi-côtés du rectangle droit englobant.
    pub fn half(&self) -> (i32, i32) { let (a, b) = (spin(self.rot, self.hx, 0), spin(self.rot, 0, self.hy)); (a.0.abs() + b.0.abs(), a.1.abs() + b.1.abs()) }
    pub fn grow(self, d: i32) -> Self { Self { hx: self.hx + d, hy: self.hy + d, ..self } }
    pub fn has(&self, x: i32, y: i32) -> bool { let (x, y) = spin(self.rot.wrapping_neg(), x - self.x, y - self.y); x.abs() < self.hx - SLACK && y.abs() < self.hy - SLACK }
    /// Bornes de `o` autour du centre de `self`, dans le repère de cap `rot`.
    fn sight(&self, o: &Quad, rot: u16) -> [i32; 4] { let (x, y) = spin(rot.wrapping_neg(), o.x - self.x, o.y - self.y); let (a, b) = Quad { rot: o.rot.wrapping_sub(rot), ..*o }.half(); [x - a, y - b, x + a, y + b] }
    /// Se recouvrent-ils ?
    pub fn hits(&self, o: &Quad) -> bool { [(self, o), (o, self)].iter().all(|(a, b)| { let r = a.sight(b, a.rot); r[0] < a.hx - SLACK && r[2] > SLACK - a.hx && r[1] < a.hy - SLACK && r[3] > SLACK - a.hy }) }
    /// Bornes en mètres, hautes exclues.
    pub fn foot(&self) -> [i32; 4] { let (a, b) = self.half(); [(self.x - a).div_euclid(M), (self.y - b).div_euclid(M), -(-self.x - a).div_euclid(M), -(-self.y - b).div_euclid(M)] }
    /// Cases de 1 m dont le centre est couvert.
    pub fn cells(&self) -> Vec<(i32, i32)> { let f = self.foot(); (f[1]..f[3]).flat_map(|y| (f[0]..f[2]).map(move |x| (x, y))).filter(|c| self.has(c.0 * M + M / 2, c.1 * M + M / 2)).collect() }
}
/// Emprise d'un bâtiment, d'un pont ou d'un quai/ponton ; rectangle englobant pour une emprise réelle.
pub fn area_of(b: &Obj, k: &Look) -> Quad { let (x, y) = (b.x / 100 * M, b.y / 100 * M); match b.k { o::PLAN => Quad { x, y, hx: (b.v as i32 + 1) * M, hy: (b.w as i32 + 1) * M, rot: 0 }, o::BRIDGE => Quad { x, y, hx: b.v as i32 * 2 * M, hy: 3 * M, rot: b.rot & 49152 }, o::QUAY => Quad { x: cm(b.x), y: cm(b.y), hx: 2 * M, hy: 2 * M, rot: b.rot }, o::PIER => Quad { x: cm(b.x), y: cm(b.y), hx: 2 * M, hy: M * 3 / 2, rot: b.rot }, _ => Building::of(0, b, k).area() } }
pub fn area(b: &Obj) -> Quad { area_of(b, &PLAIN) }
/// Emprise au sol en mètres, bornes hautes exclues.
pub fn foot(b: &Obj) -> [i32; 4] { area(b).foot() }
/// Décalage qui met l'emprise `f` contre un voisin, à `gap` mètres, façades alignées si possible : 4 m au plus, 10 si la place est prise ; (0, 0) sinon. De biais, tout se mesure dans le repère de `f`.
pub fn snug(f: &Quad, near: &[(Quad, Option<&Plan>)], gap: i32, fits: impl Fn(i32, i32) -> bool) -> (i32, i32) {
    let grid = square(f.rot); let rot = if grid { 0 } else { f.rot }; let me = f; let f = me.sight(me, rot); let gap = gap * M; let round = |r: [i32; 4]| if grid { [r[0].div_euclid(M) * M, r[1].div_euclid(M) * M, -(-r[2]).div_euclid(M) * M, -(-r[3]).div_euclid(M) * M] } else { r };
    let reach = if fits(0, 0) { 4 } else { 10 } * M; let over = |a: [i32; 4], b: [i32; 4], k: usize, g: i32| a[k] < b[k + 2] + g && b[k] < a[k + 2] + g; let (mut l, mut solid) = (vec![], vec![]);
    for (q, p) in near { let r = round(me.sight(q, rot)); if !over(f, r, 0, reach + gap) || !over(f, r, 1, reach + gap) { continue; }
        let Some(p) = p else { l.push(r); if grid && square(q.rot) || square(q.rot.wrapping_sub(rot)) { solid.push(r); } continue; };
        // emprise quelconque : ce qui fait face au bâtiment, par rangées puis par colonnes
        let c: Vec<[i32; 4]> = p.cells().iter().map(|c| { let (x, y) = spin(rot.wrapping_neg(), c.0 * M + M / 2 - me.x, c.1 * M + M / 2 - me.y); [x - M / 2, y - M / 2, x + M / 2, y + M / 2] }).collect(); for k in [1, 0] { let e = c.iter().filter(|e| over(f, **e, k, 0)).copied().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]); l.extend(e); }
    }
    let axis = |k: usize| { let mut v: Vec<i32> = l.iter().flat_map(|r| [r[k] - gap - f[k + 2], r[k + 2] + gap - f[k], r[k] - f[k], r[k + 2] - f[k + 2]]).filter(|d| d.abs() <= reach).collect(); v.sort_unstable(); v.dedup(); v };
    let (ax, ay) = (axis(0), axis(1)); let mut c = vec![];
    for &x in ax.iter().chain(&[0]) { for &y in ay.iter().chain(&[0]) {
        let m = [f[0] + x, f[1] + y, f[2] + x, f[3] + y]; let side = |r: &[i32; 4], k: usize| (m[k + 2] + gap == r[k] || r[k + 2] + gap == m[k]) && over(m, *r, 1 - k, 0);
        if l.iter().any(|r| side(r, 0) || side(r, 1)) && !solid.iter().any(|r| over(m, *r, 0, gap - SLACK) && over(m, *r, 1, gap - SLACK)) { c.push((x * x + y * y + if ax.contains(&x) && ay.contains(&y) { 0 } else { 10 * M * M }, x, y)); }
    } }
    c.sort_unstable(); c.dedup(); c.iter().map(|c| spin(rot, c.1, c.2)).take(24).find(|c| fits(c.0, c.1)).unwrap_or((0, 0))
}
impl Building {
    pub fn new(id: u32, shape: u8, x: i32, y: i32, rot: u16, len: u8, floors: u8, skin: u8, roof: u8) -> Self { Self::new_sized(id, shape, x, y, rot, len, 0, floors, skin, roof) }
    pub fn new_sized(id: u32, shape: u8, x: i32, y: i32, rot: u16, len: u8, dep: u8, floors: u8, skin: u8, roof: u8) -> Self {
        let pick_d = |def: u8| if dep > 0 { dep.clamp(1, 4) } else { def };
        let (len, dep, floors) = match shape { 2 => (2, pick_d(2), floors.clamp(5, FLOORS)), 1 => (len.clamp(3, LEN), pick_d(3), 3), 3 => (len.clamp(4, LEN), pick_d(5), floors.clamp(2, FLOORS)), 4 => (2, 2, 1), 5 => (1, 1, 6), 6 => (2, 2, 4), 7 => (2, 2, 4), _ => (len.clamp(2, LEN), pick_d(3), floors.clamp(1, FLOORS)) };
        Self::raise(id, shape, x, y, rot, (len, dep, floors), skin, roof, 0)
    }
    /// Bâtiment du catalogue ; `w` choisit la famille d'habillage (4 bits bas) et le toit (4 bits hauts) parmi ceux du modèle, puis la nuance.
    pub fn civil(id: u32, n: u8, w: u8, x: i32, y: i32, rot: u16, k: &Look) -> Self {
        let n = (n as usize).min(catalog().len() - 1); let m = &catalog()[n]; let pick = |l: &[u8], i: u8| if l.is_empty() { 0 } else { l[i as usize % l.len()] };
        let (shape, size) = match m.block { 0 => (if m.hall { 3 } else { 0 }, (m.len(), if k.dep > 0 { k.dep.clamp(1, 4) } else { m.dep }, if k.floors > 0 { k.floors } else { m.floors })), 8 => (8, (3, 3, 4)), 9 => (9, (2, 2, 5)), 10 => (10, (4, 4, 3)), k => (k, (2, 2, 1)) };
        let seed = (n << 8 | w as usize) as u64; let (skin, roof) = if m.block > 0 { outfit(shape, seed) } else { (shade(&[family(pick(&m.skin, w & 15))], seed), pick(&m.roof, w >> 4)) };
        Self { flue: k.flue, ..Self::raise(id, shape, x, y, rot, size, Look::or(k.skin, skin), Look::or(k.roof, roof), n as u8 + 1) }
    }
    /// Coquille vide, à garnir d'éléments.
    pub fn bare(id: u32, shape: u8, x: i32, y: i32, (len, dep, floors): (u8, u8, u8), skin: u8, roof: u8) -> Self { Self { id, def: 255, shape, x, y, rot: 0, len, dep, floors, skin, roof, owner: 255, elems: vec![], inside: vec![], queue: vec![], prog: 0, rally: None, done: 1, need: 1, down: false, wreck: 0, lean: 0, burn: 0, soot: 0, plan: 0, free: None, face: vec![], held: vec![], dirs: vec![], coat: vec![], signs: vec![], texts: vec![], flue: KEEP } }
    /// Bâtiment d'un objet de la carte, sans ses réglages de façade (voir `MapData::raise`).
    pub fn of(id: u32, b: &Obj, k: &Look) -> Self { let r = b.rot; let at = |v| if square(r) { cm(v) / M * M } else { cm(v) }; let (x, y) = (at(b.x), at(b.y)); if b.k == o::CIVIL { Self::civil(id, b.v, b.w, x, y, r, k) } else { let (skin, roof) = if (o::BUNKER..=o::MILL).contains(&b.k) { outfit(b.k - o::HOUSE, (b.y as u64) << 20 ^ b.x as u64) } else { (b.w & 15, b.w >> 4) }; Self { flue: k.flue, ..Self::new_sized(id, b.k - o::HOUSE, x, y, r, b.v & 15 | b.v >> 3 & 16, k.dep, if k.floors > 0 { k.floors } else { b.v >> 4 & 7 }, Look::or(k.skin, skin), Look::or(k.roof, roof)) } } }
    pub fn model(&self) -> Option<&'static Model> { catalog().get((self.plan as usize).wrapping_sub(1)) }
    /// Rang d'un panneau dans sa façade, vue de l'extérieur.
    pub fn rank(&self, i: usize) -> usize { let e = &self.elems[i]; if self.free.is_some() { return self.elems[..i].iter().rev().take_while(|q| q.wall() && (q.side, q.f) == (e.side, e.f)).count(); } self.place(e.side, e.lx, e.lz) }
    fn place(&self, side: u8, lx: i16, lz: i16) -> usize { let (u, n) = match side { 0 => (lx, self.len), 1 => (-lz, self.dep), 2 => (-lx, self.len), _ => (lz, self.dep) }; ((u / 100 + n as i16 - 1) / 2).max(0) as usize }
    /// Lettre réglée ou du catalogue pour ce panneau.
    pub fn letter(&self, i: usize) -> Option<u8> { if let Some(c) = self.face.get(i).filter(|c| **c > 0) { return Some(*c); } let e = &self.elems[i]; self.model().filter(|m| m.block == 0 && e.wall()).map(|m| m.panel(e.side, e.f, self.rank(i))) }
    #[allow(clippy::too_many_arguments)]
    fn raise(id: u32, shape: u8, x: i32, y: i32, rot: u16, (len, dep, floors): (u8, u8, u8), skin: u8, roof: u8, plan: u8) -> Self {
        let model = catalog().get((plan as usize).wrapping_sub(1)); let mut e = vec![]; let hp = wall_hp(skin); let (l, d) = (len as i16, dep as i16);
        let mut add = |k, lx, lz, f, side, hp| e.push(Elem { k, lx, lz, f, side, hp, max: hp, st: 0 });
        if shape > 3 { let (k, hp) = match shape { 4 => (Ek::Window, 3400), 5 => (Ek::Solid, 900), 6 => (Ek::Solid, 800), 8 => (Ek::Solid, 2600), 9 => (Ek::Solid, 1500), 10 => (Ek::Solid, 1100), 11 => (Ek::Solid, 500), _ => (Ek::Window, 1000) }; for (s, a, b) in [(0u8, 0, d), (1, l, 0), (2, 0, -d), (3, -l, 0)] { add(k, a * 100, b * 100, 0, s, hp); } }
        for f in 0..if shape > 3 { 0 } else { floors } {
            for side in 0..4u8 {
                let n = if side % 2 == 0 { l } else { d };
                for i in 0..n {
                    let u = (2 * i + 1 - n) * 100; // cm
                    let (lx, lz) = match side { 0 => (u, d * 100), 1 => (l * 100, -u), 2 => (-u, -d * 100), _ => (-l * 100, u) };
                    let k = if side == 0 && f == 0 && i == n / 2 { Ek::Door } else if side % 2 == 1 && i != n / 2 || shape == 2 && f % 2 == 0 && f + 1 != floors || shape == 1 && f == 0 { Ek::Solid } else { Ek::Window };
                    let (k, q) = model.map_or((k, 100), |m| role(m.panel(side, f, i as usize))); add(k, lx, lz, f, side, (hp as i32 * q / 100) as i16);
                }
            }
            if f > 0 && shape != 3 { for i in 0..l { add(Ek::Slab, (2 * i + 1 - l) * 100, 0, f, 0, 320); } }
        }
        if shape > 3 {} else if shape == 2 { add(Ek::Spire, 0, 0, floors, 0, 650); } else {
            for i in 0..l { let u = (2 * i + 1 - l) * 100; add(Ek::Roof, u, 0, floors, 0, 280); add(Ek::Roof, -u, 0, floors, 2, 280); }
            add(Ek::Gable, l * 100, 0, floors, 1, hp); add(Ek::Gable, -l * 100, 0, floors, 3, hp);
        }
        Self { rot, elems: e, plan, ..Self::bare(id, shape, x, y, (len, dep, floors), skin, roof) }
    }
    pub fn area(&self) -> Quad { Quad { x: self.x, y: self.y, hx: self.len as i32 * M, hy: self.dep as i32 * M, rot: self.rot } }
    /// Demi-côtés du rectangle droit englobant.
    pub fn half(&self) -> (i32, i32) { self.area().half() }
    /// Cases de 1 m couvertes.
    pub fn cells(&self) -> Vec<(i32, i32)> { self.free.as_ref().map_or_else(|| self.area().cells(), |p| p.cells()) }
    pub fn to_world(&self, lx: i32, lz: i32) -> (i32, i32) { let (x, z) = spin(self.rot, lx, lz); (self.x + x, self.y + z) }
    /// Hauteur d'étage, cm.
    pub fn fh(&self) -> i32 { self.free.as_ref().map_or(FLOOR_CM, |p| p.fh as i32) }
    /// Façade cardinale (0 à 3) la plus proche de l'orientation d'un élément.
    fn quad(&self, e: &Elem) -> u8 { if self.free.is_some() { (self.dirs.get(e.side as usize).map_or(0, |d| d.wrapping_add(8192)) >> 14) as u8 } else { e.side & 3 } }
    /// Point du pourtour le plus proche.
    pub fn edge(&self, x: i32, y: i32) -> (i32, i32) {
        let Some(p) = &self.free else { let q = self.area(); let (x, y) = spin(q.rot.wrapping_neg(), x - q.x, y - q.y); return self.to_world(x.clamp(-q.hx, q.hx), y.clamp(-q.hy, q.hy)) }; let mut best = (i64::MAX, (x, y)); let at = |q: (i16, i16)| ((self.x + cm(q.0 as i32)) as i64, (self.y + cm(q.1 as i32)) as i64); let q = (x as i64, y as i64);
        for r in &p.rings { for i in 0..r.len() { let (a, b) = (at(r[i]), at(r[(i + 1) % r.len()])); let d = (b.0 - a.0, b.1 - a.1); let t = ((q.0 - a.0) * d.0 + (q.1 - a.1) * d.1).clamp(0, d.0 * d.0 + d.1 * d.1); let l = (d.0 * d.0 + d.1 * d.1).max(1); let c = ((a.0 + d.0 * t / l) as i32, (a.1 + d.1 * t / l) as i32); let k = d2(x, y, c.0, c.1); if k < best.0 { best = (k, c); } } } best.1
    }
    /// Devant la porte, à `d` cm du mur.
    pub fn exit(&self, d: i32) -> (i32, i32) { if self.free.is_none() { return self.to_world(cm(100), cm(self.dep as i32 * 100 + d)); } let i = self.elems.iter().position(|e| e.k == Ek::Door).unwrap_or(0); let p = self.elem_pos(i); let o = polar(self.post_dir(i), cm(d)); (p.0 + o.0, p.1 + o.1) }
    pub fn elem_pos(&self, i: usize) -> (i32, i32, i32) {
        let e = &self.elems[i]; let mut lz = e.lz as i32; if e.k == Ek::Roof && self.free.is_none() { lz = self.dep as i32 * if e.side == 0 { 50 } else { -50 }; }
        let (x, y) = self.to_world(cm(e.lx as i32), cm(lz)); (x, y, e.f as i32 * self.fh() + if e.k == Ek::Slab { 0 } else { 130 })
    }
    pub fn cap(&self) -> usize { match self.shape { 12 => (0..self.elems.len()).filter(|i| matches!(self.elems[*i].k, Ek::Window | Ek::Door)).count().clamp(4, 48), 4 => 8, 7 => 6, 5.. => 0, _ => (self.len as usize * self.floors as usize * 2).min(100) } }

    /// Géométrie partagée avec le rendu, en centimètres.
    pub fn fort(&self) -> Option<(i32, i32, bool)> {
        let m = self.model().filter(|m| m.cat == "fort")?;
        Some(match m.id.as_str() {
            "chateau" => (195,165,true), "castel" => (166,215,false),
            "porte_fort" => (166,235,false), "citadelle" => (205,165,true),
            "bastion" => (150,70,true), "donjon" => (104,130,true),
            "tour_garde" => (82,90,false), "rempart" => (122,75,false),
            _ => return None,
        })
    }
    pub fn tower_support(&self, x: i32, side: u8) -> Option<usize> {
        self.elems.iter().enumerate().filter(|(_,e)| e.wall() && e.side == side && e.f + 1 == self.floors)
            .min_by_key(|(_,e)| (e.lx as i32 - x).abs()).map(|(i,_)| i)
    }
    pub fn tower_post(&self, i: usize) -> bool {
        let Some((r,_,rear)) = self.fort() else { return false };
        let e = &self.elems[i];
        if !e.wall() || e.f+1 != self.floors || !(e.side == 0 || rear && e.side == 2) { return false; }
        let x = self.len as i32 * 100 - r*66/100;
        self.tower_support(x,e.side) == Some(i) || self.tower_support(-x,e.side) == Some(i)
    }
    /// Impact sur la maçonnerie, compte tenu des brèches et du niveau.
    pub fn blocks_shot(&self, x: i32, y: i32, z: i32) -> bool {
        if self.down { return false; }
        if self.free.is_some() || self.shape > 3 { return z < self.height_cm(); }
        let (a,b) = spin(self.rot.wrapping_neg(),x-self.x,y-self.y);
        let (x,y) = (a*100/M,b*100/M);
        let (l,d) = (self.len as i32*100,self.dep as i32*100);
        let (dx,dy) = (l-x.abs(),d-y.abs());
        let top = self.floors as i32*self.fh();
        if let Some((r,rise,rear)) = self.fort() {
            let tx = x.signum()*(l-r*66/100);
            let ty = d-r*55/100;
            if (rear || y>=0) && z < top+rise+60 &&
                (x-tx).pow(2)+(y.abs()-ty).pow(2) <= r*r &&
                self.tower_support(tx,if y>=0 {0} else {2}).is_some_and(|i| self.elems[i].st<2) { return true; }
        }
        if dx < -15 || dy < -15 { return false; }
        let (side,along) = if dy<=dx { if y>=0 {(0,x)} else {(2,-x)} }
            else if x>=0 {(1,-y)} else {(3,y)};
        let span = if side%2==0 {l} else {d};
        let col = ((along+span)/200).clamp(0,span/100-1);
        let panel = |floor:i32| {
            let offset = [0,l,l+d,2*l+d][side];
            let i = floor*(2*l+2*d)/100 + (floor-1).max(0)*if self.shape==3 {0} else {self.len as i32};
            self.elems.get((i+offset/100+col) as usize)
        };
        if z>=top {
            if self.roof==3 && self.fort().is_some() && !matches!(self.model().unwrap().id.as_str(),"chateau"|"castel") {
                return dx.min(dy)<=40 && panel(self.floors as i32-1).is_some_and(|e| e.st==0) &&
                    (z<top+60 || z<top+132 && ((along+span)%200-100).abs()<50);
            }
            return z<self.height_cm();
        }
        dx.min(dy)<=95 && panel(z.max(0)/self.fh()).is_some_and(|e| e.st<2)
    }
    /// Ouverture ou poste de tour sur un plancher intact.
    pub fn post_ok(&self, i: usize) -> bool { let Some(e) = self.elems.get(i) else { return false }; (matches!(e.k, Ek::Window | Ek::Door) || self.tower_post(i)) && e.st < 2 && !self.fell(i) }
    /// Le plancher sous ce poste a disparu.
    pub fn fell(&self, i: usize) -> bool { self.elems.get(i).is_some_and(|e| e.f > 0 && if self.free.is_some() { let under = self.held[i][0]; self.elems.iter().zip(&self.held).any(|(s, h)| s.k == Ek::Slab && s.f == e.f && s.st == 2 && h.contains(&under)) } else { self.elems.iter().any(|s| s.k == Ek::Slab && s.f == e.f && s.st == 2 && (s.lx - e.lx).abs() <= 100) }) }
    pub fn post_dir(&self, i: usize) -> u16 { if self.free.is_some() { return self.dirs[self.elems[i].side as usize]; } (self.elems[i].side as u16 * 16384).wrapping_add(self.rot) }
    /// Position d'un homme posté à une ouverture.
    pub fn post_pos(&self, i: usize) -> (i32, i32) { if self.free.is_some() { let (p, o) = (self.elem_pos(i), polar(self.post_dir(i), cm(-55))); return (p.0 + o.0, p.1 + o.1); } let e = &self.elems[i]; let (dx, dz) = [(0, -55), (-55, 0), (0, 55), (55, 0)][e.side as usize]; let (x, y) = self.to_world(cm(e.lx as i32 + dx), cm(e.lz as i32 + dz)); (x, y) }
    pub fn height_cm(&self) -> i32 { self.floors as i32 * self.fh() + match self.shape { 1 => 210, 2 => 400, 12 if self.free.as_ref().is_some_and(|p| p.slope == 0) => 60, 4 | 11 => 0, _ => if self.roof == 3 { 60 } else { 150 } } }
    pub fn integrity(&self) -> i32 { let (mut a, mut b) = (0i32, 0i32); for e in &self.elems { a += if e.st == 2 { 0 } else { e.hp as i32 }; b += e.max as i32; } a * 100 / b.max(1) }
    /// Panneau debout ? Rang calculé d'après l'ordre de `raise`.
    fn find(&self, side: u8, f: u8, lx: i16, lz: i16) -> Option<bool> {
        let (l, d, n) = (self.len as usize, self.dep as usize, f as usize); let i = n * 2 * (l + d) + if self.shape == 3 { 0 } else { n.saturating_sub(1) * l } + [0, l, l + d, 2 * l + d][side as usize & 3] + self.place(side, lx, lz);
        self.elems.get(i).filter(|e| e.f == f && e.side == side && e.lx == lx && e.lz == lz && e.wall()).map(|e| e.st < 2)
    }
    /// Propage la perte d'appuis ; renvoie les éléments tombés.
    pub fn settle(&mut self) -> Vec<usize> {
        let mut fell = self.sink(); let base = |st: u8| (0..self.elems.len()).filter(|i| self.grounded(*i) && self.elems[*i].st < st).count();
        if !self.down && base(2) * 100 < base(3) * 40 { self.crumble(&mut fell); } fell
    }
    /// Élément posé au sol.
    fn grounded(&self, i: usize) -> bool { if self.free.is_some() { self.held[i][0] == NONE } else { self.elems[i].f == 0 } }
    /// Plus de deux fois plus haut que large : bascule au lieu de s'affaisser.
    pub fn tall(&self) -> bool { self.height_cm() > self.len.min(self.dep) as i32 * 400 }
    /// Durée d'une bascule, en tics.
    pub fn topple(&self) -> u32 { 30 + self.height_cm() as u32 / 40 }
    /// L'élément peut-il brûler ?
    pub fn fuel(&self, i: usize) -> bool { let e = &self.elems[i]; e.st < 2 && (self.shape < 4 || self.free.as_ref().is_some_and(|p| !p.monument())) && (e.k == Ek::Slab && family(self.skin) != "conc" || e.k == Ek::Roof && !matches!(self.roof, 2..=4) || matches!(family(self.coat(i)), "wood" | "half")) }
    /// Effondrement final. Les appuis restants fixent le cap de chute ; ils décident, avec l'état du bâtiment, de ce qui reste debout.
    fn crumble(&mut self, fell: &mut Vec<usize>) {
        let seed = self.elems.iter().fold(mix(2166136261, self.id), |h, e| mix(h, e.hp as u32)); let (mut x, mut z, mut all) = (0i64, 0i64, 0i64); let mut side = [0i64; 4];
        for e in self.elems.iter().filter(|e| e.f == 0 && e.st < 2 && e.wall()) { let h = e.hp as i64; x += e.lx as i64 * h; z += e.lz as i64 * h; all += h; side[self.quad(e) as usize] += h; }
        let clear = isqrt(x * x + z * z) > all * self.len.min(self.dep) as i64 * 20; let (wx, wz) = self.to_world((x / all.max(1)) as i32, (z / all.max(1)) as i32); self.lean = if clear { heading(self.x - wx, self.y - wz) } else { seed as u16 };
        let best = |l: [usize; 2]| if side[l[1]] > side[l[0]] { l[1] } else { l[0] } as u8; let (a, b) = (best([0, 2]), best([1, 3])); let top = best([a as usize, b as usize]);
        self.wreck = if self.tall() && (clear || seed % 3 > 0) { ruin::TOPPLE } else if (4..12).contains(&self.shape) || self.free.as_ref().is_some_and(|p| p.monument()) { ruin::HEAP } else if self.soot > 60 { ruin::SHELL } else { [ruin::HEAP, ruin::HEAP, ruin::FRONT, ruin::FRONT, ruin::FRONT, ruin::ANGLE, ruin::ANGLE, ruin::GABLE, ruin::GABLE, ruin::SPREAD][(seed >> 8) as usize % 10] };
        let (n, l, d) = (self.floors as i32, self.len as i32, self.dep as i32); self.down = true; let quads: Vec<u8> = self.elems.iter().map(|e| self.quad(e)).collect();
        for (i, e) in self.elems.iter_mut().enumerate() {
            let at = quads[i]; let r = (mix(mix(seed, e.side as u32), (e.lx as i32 * 7 + e.lz as i32) as u32) >> 4) as i32 % 30; let low = (r % 3 == 0) as i32;
            // étages conservés dans cette travée
            let h = match self.wreck {
                ruin::FRONT if at == top => (n - r % 3).max(1), ruin::GABLE if at == b => n, ruin::SHELL => (n - r % 2).max(1),
                ruin::ANGLE if at == a || at == b => { let (cx, cz) = (if b == 1 { l } else { -l } * 100, if a == 0 { d } else { -d } * 100); (n - ((cx - e.lx as i32).abs().max((cz - e.lz as i32).abs()) - 100) / 200 - r % 2).max(low) }
                _ => low };
            let keep = if e.k == Ek::Gable { self.wreck == ruin::GABLE && at == b || self.wreck == ruin::FRONT && at == top || self.wreck == ruin::SHELL && r % 2 == 0 } else { e.wall() && (e.f as i32) < h };
            if e.st < 2 && !keep { e.st = 2; e.hp = 0; fell.push(i); }
        }
        fell.extend(self.sink());
    }
    /// Tient encore, d'après ses appuis déclarés.
    fn borne(&self, i: usize) -> bool {
        let e = &self.elems[i]; let up = |i: u16| self.elems.get(i as usize).is_some_and(|e| e.st < 2); let h = self.held[i]; if h[0] == NONE { return true; } let n = h.iter().filter(|i| up(**i)).count();
        // relais des voisins portés : linteau, plancher ou panne
        let pal = |d: isize| { let Some(j) = i.checked_add_signed(d).filter(|j| *j < self.elems.len()) else { return false }; let q = &self.elems[j]; q.k.wall() == e.k.wall() && (q.k == e.k || q.k.wall()) && q.side == e.side && q.f == e.f && q.st < 2 && self.held[j].iter().all(|i| *i == NONE || up(*i)) };
        match e.k { Ek::Slab => n == 2 || n == 1 && (pal(1) || pal(-1)), Ek::Gable | Ek::Spire => n > 0, _ if self.face.is_empty() => n > 0, Ek::Roof => n > 0 || pal(2) && pal(-2), _ => n > 0 || pal(1) && pal(-1) }
    }
    fn sink(&mut self) -> Vec<usize> {
        let mut fell = vec![];
        if self.free.is_some() { loop { let drop: Vec<usize> = (0..self.elems.len()).filter(|i| self.elems[*i].st < 2 && !self.borne(*i)).collect(); if drop.is_empty() { return fell; } for i in drop { self.elems[i].st = 2; self.elems[i].hp = 0; fell.push(i); } } }
        loop {
            let mut drop = vec![]; let (l, d) = (self.len as i16 * 100, self.dep as i16 * 100);
            for (i, e) in self.elems.iter().enumerate() {
                if e.st == 2 { continue; }
                let ok = match e.k {
                    Ek::Solid | Ek::Window | Ek::Door => e.f == 0 || self.find(e.side, e.f - 1, e.lx, e.lz) == Some(true) || {
                        let (ax, az) = if e.side % 2 == 0 { (200, 0) } else { (0, 200) }; // linteau : deux voisins portés
                        [1, -1].iter().all(|s| self.find(e.side, e.f, e.lx + s * ax, e.lz + s * az) == Some(true) && self.find(e.side, e.f - 1, e.lx + s * ax, e.lz + s * az) == Some(true)) },
                    Ek::Slab => { let n = [(0u8, d), (2, -d)].iter().filter(|(s, z)| self.find(*s, e.f - 1, e.lx, *z) == Some(true)).count(); n == 2 || n == 1 && [(1u8, l), (3, -l)].iter().any(|(s, x)| (x - e.lx).abs() <= 100 && self.elems.iter().any(|w| w.side == *s && w.f == e.f - 1 && w.st < 2 && w.wall())) }
                    Ek::Roof => self.find(e.side, e.f - 1, e.lx, if e.side == 0 { d } else { -d }) == Some(true) || [200, -200].iter().all(|o| self.elems.iter().any(|r| r.k == Ek::Roof && r.side == e.side && r.lx == e.lx + o && r.st < 2 && self.find(e.side, e.f - 1, r.lx, if e.side == 0 { d } else { -d }) == Some(true))),
                    Ek::Gable => self.elems.iter().filter(|w| w.side == e.side && w.f + 1 == e.f && w.st < 2 && !matches!(w.k, Ek::Roof | Ek::Slab)).count() * 2 > self.dep as usize,
                    Ek::Spire => self.elems.iter().filter(|w| w.f + 1 == e.f && w.st < 2 && w.k != Ek::Slab).count() >= 5,
                };
                if !ok { drop.push(i); }
            }
            if drop.is_empty() { break; }
            for i in drop { self.elems[i].st = 2; self.elems[i].hp = 0; fell.push(i); }
        }
        fell
    }
}
#[cfg(test)]
mod t {
    use super::*;
    /// Les ruines varient, restent portées, et une cheminée tombe du côté sapé.
    #[test] fn ruines() {
        let mut seen = [0; 7];
        for id in 1..200 { let mut b = Building::new(id, 0, 0, 0, 0, 5, 3, 0, 0); if id % 4 == 0 { b.soot = 90; } for e in &mut b.elems { if e.f == 0 && e.side != 2 { e.st = 2; e.hp = 0; } } b.settle(); assert!(b.down); seen[b.wreck as usize] += 1; assert!(b.clone().settle().is_empty(), "ruine instable"); if b.wreck == ruin::FRONT { assert!(b.elems.iter().any(|e| e.st < 2 && e.f > 0)); } }
        assert!(seen.iter().enumerate().all(|(i, n)| *n > 0 || i as u8 == ruin::TOPPLE), "{seen:?}");
        for (side, lean) in [(0, 0), (1, 16384), (2, 32768), (3, 49152)] { let mut b = Building::new(1, 5, 0, 0, 0, 1, 1, 0, 0); for e in &mut b.elems { if e.side != (side + 2) % 4 { e.st = 2; e.hp = 0; } } b.settle(); assert!(b.wreck == ruin::TOPPLE && adiff(b.lean, lean) < 100, "{side} {}", b.lean); }
    }
    #[test] fn portance() {
        let mut b = Building::new(1, 0, 0, 0, 0, 4, 2, 0, 0); assert!(b.settle().is_empty());
        for e in &mut b.elems { if e.f == 0 && e.side == 0 && e.lx > 0 { e.st = 2; } }
        let n = b.settle(); assert!(n.iter().any(|&i| b.elems[i].f == 1 && b.elems[i].side == 0)); assert!(n.iter().any(|&i| b.elems[i].k == Ek::Roof)); assert!(!b.down);
        for e in &mut b.elems { if e.f == 0 && e.side != 2 { e.st = 2; } } b.settle(); assert!(b.down);
        assert!(b.lean == 0 || adiff(b.lean, 32768) > 16384, "chute vers le côté sans appui : {}", b.lean);
        assert!(!Building::new(1, 2, 0, 0, 0, 2, 4, 3, 0).settle().iter().any(|_| true));
    }
}
