//! Pose d'objets dans l'éditeur. L'aperçu et la pose partagent les mêmes règles.
use crate::{build::{foot, snug}, fx::*, look::*, map::*, mapgen::quarter_fits, plan::Plan, quarter};
/// Genres propres à l'éditeur, au-delà de ceux de `map::o` : zones 100 à 102, départ, quartier `v`.
pub mod kind { pub const ZONE: i32 = 100; pub const START: i32 = 110; pub const QUARTER: i32 = 120; }
/// Demande de pose, en cm. `v` et `w` comme dans `Obj` ; pour `o::PLAN`, `v` est la nature du monument ; pour un quartier, `w` est la graine. Au-delà de l'octet bas, réglages propres (0 : aucun) : `v` porte les étages << 8, `w` le matériau + 1 << 8 et le toit + 1 << 16.
#[derive(Clone, Copy, Debug)]
pub struct Put { pub k: i32, pub x: i32, pub y: i32, pub rot: u16, pub v: u32, pub w: u32 }
const APRON: f32 = 8.0; // raccord du terrain autour d'un monument, en mètres
/// Emprise en mètres d'un bâtiment ou d'un pont.
fn area(b: &Obj) -> [i32; 4] { if b.k != o::BRIDGE { return foot(b); } let (x, y, l) = (b.x / 100, b.y / 100, b.v as i32 * 2); if (b.rot >> 14) % 2 == 0 { [x - l, y - 3, x + l, y + 3] } else { [x - 3, y - l, x + 3, y + l] } }
fn plan<'a>(m: &'a MapData, b: &Obj) -> Option<&'a Plan> { m.plans.get(b.rot as usize).filter(|_| b.k == o::PLAN) }
/// Le point (cm) est-il dans l'emprise ?
fn covers(b: &Obj, p: Option<&Plan>, x: i32, y: i32) -> bool { let f = area(b); x >= f[0] * 100 && y >= f[1] * 100 && x < f[2] * 100 && y < f[3] * 100 && p.is_none_or(|p| p.has(x, y)) }
/// Bâtiment de la carte sous ce point.
pub fn under(m: &MapData, b: &Obj, x: i32, y: i32) -> bool { o::built(b.k) && covers(b, plan(m, b), x, y) }
impl Put {
    pub fn turn(&self) -> u8 { (self.rot.wrapping_add(8192) >> 14) as u8 }
    fn obj(&self) -> (Obj, Option<Plan>) {
        let (k, cap) = (self.k as u8, self.turn() as u16 * 16384); let (x, y) = (self.x / 100 * 100, self.y / 100 * 100);
        if k == o::PLAN { let p = Plan::special(self.v as u8, x, y, self.rot); let (v, w) = p.half(); return (Obj { k, x, y, rot: 0, v, w }, Some(p)); }
        (if o::built(k) { Obj { k, x, y, rot: cap, v: self.v as u8, w: self.w as u8 } } else { Obj { k, x: self.x, y: self.y, rot: if k == o::BRIDGE { cap } else { self.rot }, v: self.v as u8, w: self.w as u8 } }, None)
    }
    /// La pose est-elle possible ?
    pub fn fits(&self, m: &MapData) -> bool {
        let (x, y) = (self.x, self.y); if x < 200 || y < 200 || x > m.w * 100 - 200 || y > m.h * 100 - 200 || m.objs.len() > 50000 { return false; }
        match self.k { kind::QUARTER => return quarter_fits(m, self.v as usize, x / 100, y / 100, self.turn()), kind::START => return true, kind::ZONE.. => return m.zones.len() < 24, _ => {} }
        let (b, p) = self.obj(); if o::WHEELS.contains(&b.k) { return [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|d| m.hv(x / 100 + d.0, y / 100 + d.1) <= WATER - 25) && !m.objs.iter().any(|q| o::WHEELS.contains(&q.k) && (q.x - x).abs() < 400 && (q.y - y).abs() < 400 || under(m, q, x, y)); }
        if !o::built(b.k) && b.k != o::BRIDGE { return b.k > o::HOUSE || !m.objs.iter().any(|q| q.k < o::HOUSE && (q.x - x).abs() < 70 && (q.y - y).abs() < 70 || under(m, q, x, y)); }
        let f = area(&b); let cells = || -> Vec<(i32, i32)> { p.as_ref().map_or_else(|| (f[1]..f[3]).flat_map(|y| (f[0]..f[2]).map(move |x| (x, y))).collect(), Plan::cells) };
        if let Some(p) = &p { if f[0] < 2 || f[1] < 2 || f[2] > m.w - 2 || f[3] > m.h - 2 || m.plans.len() > 3990 || p.cells().iter().any(|c| matches!(m.ground[(c.1 * m.w + c.0) as usize], g::DEEP | g::FORD)) || m.starts.iter().any(|s| p.has(s.0, s.1)) || m.zones.iter().any(|z| p.has(z.x, z.y)) { return false; } }
        !m.objs.iter().filter(|q| o::built(q.k) || q.k == o::BRIDGE && b.k != o::BRIDGE).any(|q| { let g = area(q); let r = plan(m, q); f[0] < g[2] && g[0] < f[2] && f[1] < g[3] && g[1] < f[3] && (p.is_none() && r.is_none() || cells().iter().any(|c| covers(q, r, c.0 * 100 + 50, c.1 * 100 + 50))) })
    }
    /// La même pose, collée aux bâtiments voisins ; monuments, quartiers et mobilier restent où ils sont.
    pub fn snug(mut self, m: &MapData) -> Self {
        if self.k == o::PLAN as i32 || !(0..kind::ZONE).contains(&self.k) || !o::built(self.k as u8) { return self; }
        let near: Vec<_> = m.objs.iter().filter(|q| o::built(q.k)).map(|q| (foot(q), plan(m, q))).collect(); let to = |x: i32, y: i32| Put { x: (self.x / 100 + x) * 100 + 50, y: (self.y / 100 + y) * 100 + 50, ..self };
        let (x, y) = snug(foot(&self.obj().0), &near, 0, |x, y| to(x, y).fits(m)); self = to(x, y); self
    }
    /// Pose l'objet si c'est possible ; un bâtiment aplanit son terrain et écarte ce qui s'y trouvait.
    pub fn add(&self, m: &mut MapData) -> bool {
        if !self.fits(m) { return false; } let (x, y) = (self.x, self.y);
        match self.k {
            kind::QUARTER => { let mut occ = vec![false; m.ground.len()]; quarter::lay(m, &mut occ, &mut Rng(self.w as u64), self.v as usize, (x / 100, y / 100), 0.0, self.turn()); return true; }
            kind::START => { if m.starts.len() >= 8 { m.starts.remove(0); } m.starts.push((x, y)); return true; }
            kind::ZONE.. => { m.zones.push(ZoneDef { k: (self.k - kind::ZONE) as u8, x, y }); return true; } _ => {} }
        let (b, p) = self.obj(); if !o::built(b.k) { m.objs.push(b); return true; }
        let l = Look { floors: ((self.v >> 8) as u8).min(FLOORS), skin: ((self.w >> 8) as u8).wrapping_sub(1), roof: ((self.w >> 16) as u8).wrapping_sub(1), flue: ((self.w >> 24) as u8).wrapping_sub(1), ..PLAIN.clone() }; m.looks.remove(&(b.x, b.y)); if l != PLAIN { m.looks.insert((b.x, b.y), l); }
        let f = area(&b); let h = m.hv(b.x / 100, b.y / 100); m.objs.retain(|q| o::built(q.k) || q.k == o::BRIDGE || !covers(&b, p.as_ref(), q.x, q.y));
        let Some(mut p) = p else { // le sol des voisins mitoyens ne bouge pas
            let near: Vec<[i32; 4]> = m.objs.iter().filter(|q| o::built(q.k)).map(area).filter(|g| g[0] <= f[2] + 1 && f[0] - 1 <= g[2] && g[1] <= f[3] + 1 && f[1] - 1 <= g[3]).collect();
            for j in f[1] - 1..=f[3] + 1 { for i in f[0] - 1..=f[2] + 1 { if i >= 0 && j >= 0 && i <= m.w && j <= m.h && !near.iter().any(|g| i >= g[0] && i <= g[2] && j >= g[1] && j <= g[3]) { m.height[(j * (m.w + 1) + i) as usize] = h as i16; } } } m.objs.push(b); return true; };
        p.z = h as i16; let r = APRON as i32; let shape = p.raise(0); let near: Vec<Obj> = m.objs.iter().filter(|q| { let g = area(q); o::built(q.k) && g[0] < f[2] + r && f[0] - r < g[2] && g[1] < f[3] + r && f[1] - r < g[3] }).cloned().collect();
        for j in (f[1] - r).max(0)..=(f[3] + r).min(m.h) { for i in (f[0] - r).max(0)..=(f[2] + r).min(m.w) {
            let d = if p.has(i * 100, j * 100) { 0.0 } else { let e = shape.edge(i * M, j * M); dist(e.0, e.1, i * M, j * M) as f32 / M as f32 }; let c = (j * (m.w + 1) + i) as usize; let z = m.height[c] as i32;
            if d > 1.5 && (z < WATER + 60 || near.iter().any(|q| { let g = area(q); i >= g[0] && i <= g[2] && j >= g[1] && j <= g[3] })) { continue; } let t = ((d - 1.5) / (APRON - 1.5)).clamp(0.0, 1.0); m.height[c] = (h as f32 + (z - h) as f32 * t * t * (3.0 - 2.0 * t)) as i16;
        } }
        for (x, y) in p.cells() { m.ground[(y * m.w + x) as usize] = g::COBBLE; } m.add_plan(p); true
    }
}
#[cfg(test)]
mod t {
    use super::*; use crate::{plan::kind::BASILICA, world::*};
    fn at(k: u8, x: i32, y: i32, rot: u16, v: u8) -> Put { Put { k: k as i32, x: x * 100, y: y * 100, rot, v: v as u32, w: 4 } }
    #[test] fn basilique_posee() {
        for rot in [0u16, 5000, 16384, 41000] {
            let mut m = MapData::blank("b", 192, 192); for (i, h) in m.height.iter_mut().enumerate() { *h = (i % 193) as i16; } m.objs.push(Obj { k: 0, x: 9600, y: 9700, rot: 0, v: 0, w: 0 }); let b = at(o::PLAN, 96, 96, rot, BASILICA);
            assert!(b.add(&mut m) && !b.fits(&m)); assert!(m.objs.len() == 1 && m.plans.len() == 1, "l'arbre reste dans la nef"); assert!(!at(o::PLAN, 10, 96, rot, BASILICA).fits(&m), "hors carte");
            let q = MapData::from_bytes(&m.to_bytes()).expect("carte relisible"); let w = World::new(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, q); let c = &w.buildings[0]; assert!(!c.down && c.free.as_ref().unwrap().yaw == rot); for (x, y) in m.plans[0].cells() { assert_eq!(w.z(x * M + 512, y * M + 512), w.bz(c)); }
        }
        // de biais, l'angle libre du rectangle englobant reste constructible
        let mut m = MapData::blank("b", 192, 192); assert!(at(o::PLAN, 96, 96, 8192, BASILICA).add(&mut m)); assert_eq!(at(o::HOUSE, 126, 126, 0, 3 | 1 << 4).fits(&m), !m.plans[0].has(12600, 12600)); assert_ne!(at(o::HOUSE, 126, 126, 0, 3).fits(&m), at(o::HOUSE, 126, 66, 0, 3).fits(&m));
    }
    #[test] fn collage() {
        let h = |x, y, rot| at(o::HOUSE, x, y, rot, 5 | 2 << 4); let mut m = MapData::blank("c", 128, 128); assert!(h(64, 64, 0).add(&mut m)); // emprise [59, 61, 69, 67]
        let go = |m: &MapData, p: Put| { let q = p.snug(m); (q.x / 100, q.y / 100) };
        assert_eq!(go(&m, h(76, 65, 0)), (74, 64), "écart et décalage repris"); assert_eq!(go(&m, h(72, 63, 0)), (74, 64), "chevauchement"); assert_eq!(go(&m, h(66, 72, 0)), (64, 70), "dos à dos"); assert_eq!(go(&m, h(90, 64, 0)), (90, 64), "trop loin"); assert_eq!(go(&m, h(74, 69, 16384)), (72, 66), "tournée, façades au même nu");
        assert_eq!(go(&m, at(o::WIRE, 71, 64, 0, 0)), (71, 64)); assert!(h(74, 64, 0).add(&mut m)); let p = h(80, 71, 0).snug(&m); assert!(p.fits(&m) && p.y / 100 == 70, "{p:?}");
        // contre un monument de biais : au contact, sans chevaucher
        let mut m = MapData::blank("c", 192, 192); assert!(at(o::PLAN, 96, 96, 5000, BASILICA).add(&mut m)); let c = m.plans[0].cells(); let top = c.iter().filter(|c| (91..101).contains(&c.0)).map(|c| c.1).max().unwrap() + 1; let p = h(96, top + 6, 0).snug(&m); assert!(p.fits(&m) && !Put { y: p.y - 100, ..p }.fits(&m), "{p:?} {top}");
    }
    #[test] fn mitoyens_en_pente() { let mut m = MapData::blank("p", 128, 128); for (i, h) in m.height.iter_mut().enumerate() { *h = (i % 129) as i16 * 10; } for x in [64, 74] { assert!(at(o::HOUSE, x, 64, 0, 5 | 2 << 4).add(&mut m)); } assert!((61..=67).all(|y| (59..=69).all(|x| m.hv(x, y) == 640)) && m.hv(74, 64) == 740); }
    #[test] fn roues_a_eau() {
        let mut m = MapData::blank("e", 128, 128); let w = |x| at(o::WHEEL, x, 64, 5000, 0); assert!(!w(64).fits(&m), "à sec"); for y in 0..=128 { for x in 60..80 { m.height[y * 129 + x] = -260; } }
        assert!(w(66).add(&mut m) && !w(68).fits(&m) && w(72).fits(&m) && !w(60).fits(&m)); let q = MapData::from_bytes(&m.to_bytes()).unwrap(); let w = World::new(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, q); assert_eq!((w.props.len(), w.props[0].k, w.props[0].rot), (1, o::WHEEL, 5000));
    }
    #[test] fn regles() {
        let mut m = MapData::blank("r", 128, 128); assert!(at(o::HOUSE, 64, 64, 0, 5 | 2 << 4).add(&mut m)); assert!(!at(o::HOUSE, 72, 64, 0, 5).fits(&m)); assert!(at(o::HOUSE, 72, 64, 16384, 5).fits(&m), "tournée, elle tient"); assert!(!at(o::WIRE, 64, 64, 0, 0).fits(&m)); assert!(!at(o::BRIDGE, 64, 70, 16384, 3).fits(&m)); assert!(at(o::BRIDGE, 64, 100, 0, 3).add(&mut m) && !at(o::HOUSE, 69, 100, 0, 3).fits(&m)); assert!(under(&m, &m.objs[0], 6800, 6400) && !under(&m, &m.objs[0], 7000, 6400));
    }
}
