//! Bâtiments modulaires : panneaux de 2 m, étages de 2,6 m, graphe de portance.
use crate::{catalog::{catalog, role, Model}, fx::*, map::{o, Obj}};
use serde::{Deserialize, Serialize};
pub const FLOOR_CM: i32 = 260;
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[repr(u8)]
pub enum Ek { Solid, Window, Door, Slab, Roof, Gable, Spire }
/// État : 0 intact, 1 endommagé, 2 détruit.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Elem { pub k: Ek, pub lx: i16, pub lz: i16, pub f: u8, pub side: u8, pub hp: i16, pub max: i16, pub st: u8 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Building { pub id: u32, pub def: u8, /* 255 = civil, sinon index de rules.buildings */ pub shape: u8, /* 0 maison, 1 nef, 2 clocher, 3 halle d'usine, puis blocs d'un seul tenant : 4 casemate, 5 cheminée, 6 château d'eau, 7 moulin, 8 haut fourneau, 9 silo, 10 gazomètre, 11 fontaine */ pub x: i32, pub y: i32, pub rot: u8, pub len: u8, pub dep: u8, pub floors: u8, pub skin: u8, pub roof: u8, pub owner: u8, pub elems: Vec<Elem>, pub inside: Vec<u32>, pub queue: Vec<u8>, pub prog: i32, pub rally: Option<(i32, i32)>, pub done: i32, pub need: i32, pub down: bool, /* profil de ruine, voir `ruin` */ pub wreck: u8, /* cap de la chute */ pub lean: u16, /* incendie : secondes restantes */ pub burn: u16, /* secondes brûlées */ pub soot: u8, /* rang dans le catalogue + 1 ; 0 : gabarit libre */ pub plan: u8 }
/// Profils de ruine d'un bâtiment à terre.
pub mod ruin { pub const HEAP: u8 = 0; /* basculé d'un bloc */ pub const TOPPLE: u8 = 1; pub const FRONT: u8 = 2; pub const ANGLE: u8 = 3; pub const GABLE: u8 = 4; /* murs calcinés */ pub const SHELL: u8 = 5; /* affaissé d'un côté */ pub const SPREAD: u8 = 6; }
fn mix(a: u32, b: u32) -> u32 { let h = (a ^ b).wrapping_mul(16777619); h ^ h >> 13 }
impl Elem { pub fn wall(&self) -> bool { matches!(self.k, Ek::Solid | Ek::Window | Ek::Door) } }
fn wall_hp(skin: u8) -> i16 { match skin { 3 => 900, 4 => 720, 5 => 360, 6 => 460, 7 => 980, _ => 580 } }
/// Emprise au sol en mètres, bornes hautes exclues.
pub fn foot(b: &Obj) -> [i32; 4] { let (hx, hy) = Building::of(0, b).half(); let (x, y, hx, hy) = (b.x / 100, b.y / 100, hx / M, hy / M); [x - hx, y - hy, x + hx, y + hy] }
impl Building {
    pub fn new(id: u32, shape: u8, x: i32, y: i32, rot: u8, len: u8, floors: u8, skin: u8, roof: u8) -> Self {
        let (len, dep, floors) = match shape { 2 => (2, 2, floors.clamp(4, 7)), 1 => (len.clamp(3, 7), 3, 2), 3 => (len.clamp(4, 10), 5, floors.clamp(2, 3)), 4 => (2, 2, 1), 5 => (1, 1, 6), 6 => (2, 2, 4), 7 => (2, 2, 4), _ => (len.clamp(2, 7), 3, floors.clamp(1, 6)) };
        Self::raise(id, shape, x, y, rot, (len, dep, floors), skin, roof, 0)
    }
    /// Bâtiment du catalogue ; `w` choisit l'habillage (4 bits bas) et le toit (4 bits hauts) parmi ceux du modèle.
    pub fn civil(id: u32, n: u8, w: u8, x: i32, y: i32, rot: u8) -> Self {
        let n = (n as usize).min(catalog().len() - 1); let m = &catalog()[n]; let pick = |l: &[u8], i: u8| if l.is_empty() { 0 } else { l[i as usize % l.len()] };
        let (shape, size) = match m.block { 0 => (if m.hall { 3 } else { 0 }, (m.len(), m.dep, m.floors)), 8 => (8, (3, 3, 4)), 9 => (9, (2, 2, 5)), 10 => (10, (4, 4, 3)), k => (k, (2, 2, 1)) };
        Self::raise(id, shape, x, y, rot, size, pick(&m.skin, w & 15), pick(&m.roof, w >> 4), n as u8 + 1)
    }
    pub fn of(id: u32, b: &Obj) -> Self { let (x, y, r) = (cm(b.x) / M * M, cm(b.y) / M * M, (b.rot >> 14) as u8); if b.k == o::CIVIL { Self::civil(id, b.v, b.w, x, y, r) } else { Self::new(id, b.k - o::HOUSE, x, y, r, b.v & 15, b.v >> 4, b.w & 15, b.w >> 4) } }
    pub fn model(&self) -> Option<&'static Model> { catalog().get((self.plan as usize).wrapping_sub(1)) }
    /// Rang d'un panneau dans sa façade, vue de l'extérieur.
    pub fn rank(&self, e: &Elem) -> usize { let (u, n) = match e.side { 0 => (e.lx, self.len), 1 => (-e.lz, self.dep), 2 => (-e.lx, self.len), _ => (e.lz, self.dep) }; ((u / 100 + n as i16 - 1) / 2).max(0) as usize }
    /// Lettre du catalogue pour ce panneau.
    pub fn letter(&self, i: usize) -> Option<u8> { let e = &self.elems[i]; self.model().filter(|m| m.block == 0 && matches!(e.k, Ek::Solid | Ek::Window | Ek::Door)).map(|m| m.panel(e.side, e.f, self.rank(e))) }
    #[allow(clippy::too_many_arguments)]
    fn raise(id: u32, shape: u8, x: i32, y: i32, rot: u8, (len, dep, floors): (u8, u8, u8), skin: u8, roof: u8, plan: u8) -> Self {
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
        Self { id, def: 255, shape, x, y, rot, len, dep, floors, skin, roof, owner: 255, elems: e, inside: vec![], queue: vec![], prog: 0, rally: None, done: 1, need: 1, down: false, wreck: 0, lean: 0, burn: 0, soot: 0, plan }
    }
    pub fn half(&self) -> (i32, i32) { let (a, b) = (self.len as i32 * M, self.dep as i32 * M); if self.rot % 2 == 0 { (a, b) } else { (b, a) } }
    pub fn to_world(&self, lx: i32, lz: i32) -> (i32, i32) { let (x, z) = match self.rot % 4 { 0 => (lx, lz), 1 => (lz, -lx), 2 => (-lx, -lz), _ => (-lz, lx) }; (self.x + x, self.y + z) }
    pub fn elem_pos(&self, i: usize) -> (i32, i32, i32) {
        let e = &self.elems[i]; let mut lz = e.lz as i32; if e.k == Ek::Roof { lz = self.dep as i32 * if e.side == 0 { 50 } else { -50 }; }
        let (x, y) = self.to_world(cm(e.lx as i32), cm(lz)); (x, y, e.f as i32 * FLOOR_CM + if e.k == Ek::Slab { 0 } else { 130 })
    }
    pub fn cap(&self) -> usize { match self.shape { 4 => 8, 7 => 6, 5.. => 0, _ => self.len as usize * self.floors as usize * 2 } }
    /// Poste de tir utilisable : ouverture debout sur un plancher intact.
    pub fn post_ok(&self, i: usize) -> bool { let Some(e) = self.elems.get(i) else { return false }; matches!(e.k, Ek::Window | Ek::Door) && e.st < 2 && !self.fell(i) }
    /// Le plancher sous ce poste a disparu.
    pub fn fell(&self, i: usize) -> bool { self.elems.get(i).is_some_and(|e| e.f > 0 && self.elems.iter().any(|s| s.k == Ek::Slab && s.f == e.f && s.st == 2 && (s.lx - e.lx).abs() <= 100)) }
    pub fn post_dir(&self, i: usize) -> u16 { (self.elems[i].side + self.rot) as u16 % 4 * 16384 }
    /// Position d'un homme posté à une ouverture.
    pub fn post_pos(&self, i: usize) -> (i32, i32) { let e = &self.elems[i]; let (dx, dz) = [(0, -55), (-55, 0), (0, 55), (55, 0)][e.side as usize]; let (x, y) = self.to_world(cm(e.lx as i32 + dx), cm(e.lz as i32 + dz)); (x, y) }
    pub fn height_cm(&self) -> i32 { self.floors as i32 * FLOOR_CM + match self.shape { 2 => 300, 4 | 11 => 0, _ => if self.roof == 3 { 60 } else { 150 } } }
    pub fn integrity(&self) -> i32 { let (mut a, mut b) = (0i32, 0i32); for e in &self.elems { a += if e.st == 2 { 0 } else { e.hp as i32 }; b += e.max as i32; } a * 100 / b.max(1) }
    fn find(&self, side: u8, f: u8, lx: i16, lz: i16) -> Option<bool> { self.elems.iter().find(|e| e.f == f && e.side == side && e.lx == lx && e.lz == lz && e.wall()).map(|e| e.st < 2) }
    /// Propage la perte d'appuis ; renvoie les éléments tombés.
    pub fn settle(&mut self) -> Vec<usize> {
        let mut fell = self.sink(); let g = |f: &dyn Fn(&Elem) -> bool| self.elems.iter().filter(|e| e.f == 0 && f(e)).count();
        if !self.down && g(&|e| e.st < 2) * 100 < g(&|_| true) * 40 { self.crumble(&mut fell); } fell
    }
    /// Plus de deux fois plus haut que large : bascule au lieu de s'affaisser.
    pub fn tall(&self) -> bool { self.height_cm() > self.len.min(self.dep) as i32 * 400 }
    /// Durée d'une bascule, en tics.
    pub fn topple(&self) -> u32 { 30 + self.height_cm() as u32 / 40 }
    /// L'élément peut-il brûler ?
    pub fn fuel(&self, e: &Elem) -> bool { e.st < 2 && self.shape < 4 && (e.k == Ek::Slab && self.skin != 7 || e.k == Ek::Roof && !matches!(self.roof, 2..=4) || matches!(self.skin, 5 | 6)) }
    /// Effondrement final. Les appuis restants fixent le cap de chute ; ils décident, avec l'état du bâtiment, de ce qui reste debout.
    fn crumble(&mut self, fell: &mut Vec<usize>) {
        let seed = self.elems.iter().fold(mix(2166136261, self.id), |h, e| mix(h, e.hp as u32)); let (mut x, mut z, mut all) = (0i64, 0i64, 0i64); let mut side = [0i64; 4];
        for e in self.elems.iter().filter(|e| e.f == 0 && e.st < 2 && e.wall()) { let h = e.hp as i64; x += e.lx as i64 * h; z += e.lz as i64 * h; all += h; side[e.side as usize & 3] += h; }
        let clear = isqrt(x * x + z * z) > all * self.len.min(self.dep) as i64 * 20; let (wx, wz) = self.to_world((x / all.max(1)) as i32, (z / all.max(1)) as i32); self.lean = if clear { heading(self.x - wx, self.y - wz) } else { seed as u16 };
        let best = |l: [usize; 2]| if side[l[1]] > side[l[0]] { l[1] } else { l[0] } as u8; let (a, b) = (best([0, 2]), best([1, 3])); let top = best([a as usize, b as usize]);
        self.wreck = if self.tall() && (clear || seed % 3 > 0) { ruin::TOPPLE } else if self.shape > 3 { ruin::HEAP } else if self.soot > 60 { ruin::SHELL } else { [ruin::HEAP, ruin::HEAP, ruin::FRONT, ruin::FRONT, ruin::FRONT, ruin::ANGLE, ruin::ANGLE, ruin::GABLE, ruin::GABLE, ruin::SPREAD][(seed >> 8) as usize % 10] };
        let (n, l, d) = (self.floors as i32, self.len as i32, self.dep as i32); self.down = true;
        for (i, e) in self.elems.iter_mut().enumerate() {
            let r = (mix(mix(seed, e.side as u32), (e.lx as i32 * 7 + e.lz as i32) as u32) >> 4) as i32 % 30; let low = (r % 3 == 0) as i32;
            // étages conservés dans cette travée
            let h = match self.wreck {
                ruin::FRONT if e.side == top => (n - r % 3).max(1), ruin::GABLE if e.side == b => n, ruin::SHELL => (n - r % 2).max(1),
                ruin::ANGLE if e.side == a || e.side == b => { let (cx, cz) = (if b == 1 { l } else { -l } * 100, if a == 0 { d } else { -d } * 100); (n - ((cx - e.lx as i32).abs().max((cz - e.lz as i32).abs()) - 100) / 200 - r % 2).max(low) }
                _ => low };
            let keep = if e.k == Ek::Gable { self.wreck == ruin::GABLE && e.side == b || self.wreck == ruin::FRONT && e.side == top || self.wreck == ruin::SHELL && r % 2 == 0 } else { e.wall() && (e.f as i32) < h };
            if e.st < 2 && !keep { e.st = 2; e.hp = 0; fell.push(i); }
        }
        fell.extend(self.sink());
    }
    fn sink(&mut self) -> Vec<usize> {
        let mut fell = vec![];
        loop {
            let mut drop = vec![]; let (l, d) = (self.len as i16 * 100, self.dep as i16 * 100);
            for (i, e) in self.elems.iter().enumerate() {
                if e.st == 2 { continue; }
                let ok = match e.k {
                    Ek::Solid | Ek::Window | Ek::Door => e.f == 0 || self.find(e.side, e.f - 1, e.lx, e.lz) == Some(true) || {
                        let (ax, az) = if e.side % 2 == 0 { (200, 0) } else { (0, 200) }; // linteau : deux voisins portés
                        [1, -1].iter().all(|s| self.find(e.side, e.f, e.lx + s * ax, e.lz + s * az) == Some(true) && self.find(e.side, e.f - 1, e.lx + s * ax, e.lz + s * az) == Some(true)) },
                    Ek::Slab => { let n = [(0u8, d), (2, -d)].iter().filter(|(s, z)| self.find(*s, e.f - 1, e.lx, *z) == Some(true)).count(); n == 2 || n == 1 && [(1u8, l), (3, -l)].iter().any(|(s, x)| (x - e.lx).abs() <= 100 && self.find(*s, e.f - 1, *x, 0) == Some(true)) }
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
