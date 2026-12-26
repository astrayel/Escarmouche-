//! Bâtiments à emprise réelle : murs le long d'un polygone quelconque, toits par corps de bâtiment. Et la basilique, assemblée de pièces dédiées.
//! Calculé par chaque joueur : opérations flottantes de base et racines seulement, donc même résultat partout.
use crate::{build::{wall_hp, Building, Ek, Elem}, catalog::role, fx::*};
use serde::{Deserialize, Serialize};
pub type V = (f32, f32);
/// Nature d'un mur. PARTY : mitoyen, sans ouverture.
pub mod wall { pub const STREET: u8 = 0; pub const YARD: u8 = 1; pub const PARTY: u8 = 2; }
pub mod kind { pub const HOUSE: u8 = 0; pub const SHOP: u8 = 1; pub const WORKS: u8 = 2; pub const BARN: u8 = 3; pub const PUBLIC: u8 = 4; pub const CHURCH: u8 = 5; /* clocher : flèche au lieu d'un toit */ pub const TOWER: u8 = 6; /* monuments : pièces de `parts` au lieu de murs et de toits */ pub const BASILICA: u8 = 7; pub const MANSARD: u8 = 8; pub const N: u8 = 9; }
pub const NONE: u16 = u16::MAX;
/// Emprise relative à (x, y), en cm, l'extérieur à droite du sens de parcours vu du ciel ; `sides` : nature de chaque mur, anneaux mis bout à bout.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Plan { pub x: i32, pub y: i32, /* altitude du rez-de-chaussée */ pub z: i16, pub rings: Vec<Vec<(i16, i16)>>, pub sides: Vec<u8>, pub kind: u8, pub floors: u8, /* hauteur d'étage, cm */ pub fh: u16, /* pente du toit, % */ pub slope: u8, pub skin: u8, pub roof: u8, /* cap de la façade d'un monument */ pub yaw: u16 }
/// Travée de toit : faîte (points, hauteurs), égouts avant et arrière. `over` : prolonge le toit dans le corps voisin.
#[derive(Clone, Copy, Debug)] pub struct Bay { pub r: [V; 2], pub h: [f32; 2], pub e: [[V; 2]; 2], pub over: bool }
#[derive(Clone, Copy, Debug)] pub struct Gable { pub a: V, pub b: V, pub h: f32 }

fn sub(a: V, b: V) -> V { (a.0 - b.0, a.1 - b.1) }
fn mix(a: V, b: V, t: f32) -> V { (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) }
fn dot(a: V, b: V) -> f32 { a.0 * b.0 + a.1 * b.1 }
fn cross(a: V, b: V) -> f32 { a.0 * b.1 - a.1 * b.0 }
pub fn len(a: V) -> f32 { dot(a, a).sqrt() }
fn unit(a: V) -> V { let l = len(a).max(1e-6); (a.0 / l, a.1 / l) }
/// Double de l'aire signée ; négative pour un contour extérieur.
pub fn area2(p: &[V]) -> f32 { (0..p.len()).map(|i| cross(p[i], p[(i + 1) % p.len()])).sum() }
/// Morceau convexe ; `cut[i]` : l'arête i est une coupe interne. `w[i]` : mur d'origine.
#[derive(Clone, Debug)] struct Piece { p: Vec<V>, w: Vec<Option<usize>> }

impl Plan {
    pub fn edges(&self) -> impl Iterator<Item = (V, V)> + '_ { let m = |p: (i16, i16)| (p.0 as f32 / 100.0, p.1 as f32 / 100.0); self.rings.iter().flat_map(move |r| (0..r.len()).map(move |i| (m(r[i]), m(r[(i + 1) % r.len()])))) }
    pub fn sane(&self) -> bool {
        let n: usize = self.rings.iter().map(|r| r.len()).sum(); (1..=8).contains(&self.rings.len()) && n <= 200 && self.sides.len() == n && self.rings.iter().all(|r| r.len() > 2 && r.iter().all(|p| p.0.abs().max(p.1.abs()) <= 12000)) && self.kind < kind::N && (1..=12).contains(&self.floors) && (200..=420).contains(&self.fh) && self.skin < 8 && self.roof < 6 && self.slope <= 250
            && self.edges().map(|(a, b)| len(sub(b, a))).sum::<f32>() < 900.0
    }
    /// Demi-emprise en mètres.
    pub fn half(&self) -> (u8, u8) { self.rings.iter().flatten().fold((1, 1), |a, p| (a.0.max((p.0.unsigned_abs().div_ceil(100)) as u8), a.1.max((p.1.unsigned_abs().div_ceil(100)) as u8))) }
    /// Point (cm, absolu) dans l'emprise, par parité.
    pub fn has(&self, x: i32, y: i32) -> bool { let (x, y) = ((x - self.x) as i64, (y - self.y) as i64); let mut odd = false; for r in &self.rings { for i in 0..r.len() { let (a, b) = (r[i], r[(i + 1) % r.len()]); let (ax, ay, bx, by) = (a.0 as i64, a.1 as i64, b.0 as i64, b.1 as i64); if (ay > y) != (by > y) && ((x - ax) * (by - ay) < (bx - ax) * (y - ay)) == (by > ay) { odd = !odd; } } } odd }
    /// Cases de 1 m dont le centre est couvert.
    pub fn cells(&self) -> Vec<(i32, i32)> { let (a, b) = self.half(); let (a, b, cx, cy) = (a as i32 + 1, b as i32 + 1, self.x.div_euclid(100), self.y.div_euclid(100)); (cy - b..=cy + b).flat_map(|y| (cx - a..=cx + a).map(move |x| (x, y))).filter(|(x, y)| self.has(x * 100 + 50, y * 100 + 50)).collect() }
    /// Façade principale : le plus long mur sur rue, sinon le plus long mur dégagé.
    fn main(&self) -> usize { let l: Vec<f32> = self.edges().map(|(a, b)| len(sub(b, a))).collect(); let mut k = 0; let score = |i: usize| l[i] + match self.sides[i] { wall::STREET => 1000.0, wall::YARD => 500.0, _ => 0.0 }; for i in 1..l.len() { if score(i) > score(k) { k = i; } } k }
    /// Lettre de façade (voir `catalog::Model`) du panneau `i` sur `n` de l'étage `f`.
    fn letter(&self, main: bool, side: u8, f: u8, i: usize, n: usize, r: u32) -> u8 {
        let pct = (r >> 8) % 100; let street = side == wall::STREET || main; let door = main && f == 0 && i == match self.kind { kind::HOUSE | kind::SHOP => n / 3, _ => n / 2 };
        match self.kind {
            _ if side == wall::PARTY && !main => b's', kind::WORKS => if door { b'g' } else if street || pct < 55 { b'b' } else { b's' }, kind::BARN => if door { b'g' } else if pct < 14 { b'w' } else { b's' },
            kind::SHOP if f == 0 && street => if door { b'D' } else { b'v' }, kind::PUBLIC => if door { b'd' } else if street || pct < 60 { b'a' } else { b's' }, kind::CHURCH => if door { b'd' } else if f > 0 && i % 2 == 1 { b'a' } else { b's' }, kind::TOWER => if door { b'd' } else if f + 1 == self.floors || pct < 12 && f > 0 { b'w' } else { b's' },
            _ => if door { b'd' } else if street { if pct < 8 && n > 2 { b's' } else { b'w' } } else if pct < 42 { b'w' } else { b's' } }
    }
    /// Toit : travées et pignons.
    pub fn roofs(&self) -> (Vec<Bay>, Vec<Gable>) {
        let (mut bays, mut ends) = (vec![], vec![]); if self.kind >= kind::TOWER { return (bays, ends); } let whole: Vec<(V, V)> = self.edges().collect();
        for q in self.pieces() { self.cover(&q, &whole, &mut bays, &mut ends); } (bays, ends)
    }
    /// Découpe en corps convexes, par le plus court prolongement d'un mur à chaque angle rentrant.
    fn pieces(&self) -> Vec<Piece> {
        let mut k = 0; let mut l: Vec<Piece> = self.rings.iter().map(|r| { let p: Vec<V> = r.iter().map(|p| (p.0 as f32 / 100.0, p.1 as f32 / 100.0)).collect(); let w = (0..p.len()).map(|i| Some(k + i)).collect(); k += p.len(); Piece { p, w } }).collect();
        // Une cour est reliée au contour par une coupe aller-retour.
        while l.len() > 1 { let h = l.pop().unwrap(); let o = &mut l[0]; let mut best = (f32::MAX, 0, 0); for (i, a) in o.p.iter().enumerate() { for (j, b) in h.p.iter().enumerate() { let d = len(sub(*a, *b)); if d < best.0 { best = (d, i, j); } } } let (_, i, j) = best; let n = h.p.len();
            let mut p = o.p[..=i].to_vec(); let mut w = o.w[..i].to_vec(); w.push(None); for t in 0..n { p.push(h.p[(j + t) % n]); w.push(h.w[(j + t) % n]); } p.push(h.p[j]); w.push(None); p.push(o.p[i]); w.extend(&o.w[i..]); p.extend(&o.p[i + 1..]); *o = Piece { p, w }; }
        let mut out = vec![];
        while let Some(q) = l.pop() {
            let n = q.p.len(); if n < 3 || area2(&q.p).abs() < 2.0 { continue; } let at = |i: usize| q.p[i % n]; let mut best: Option<(f32, usize, usize, V)> = None;
            if out.len() + l.len() < 24 { for i in 0..n {
                let (a, b, c) = (at(i + n - 1), at(i), at(i + 1)); let (u, v) = (unit(sub(b, a)), unit(sub(c, b))); if cross(u, v) < 0.25 { continue; } // contour parcouru à aire négative : un angle rentrant tourne à l'envers
                for d in [u, (-v.0, -v.1)] { let mut hit: Option<(f32, usize, V)> = None; for j in 0..n { if j == i || (j + 1) % n == i { continue; } let (p, e) = (at(j), sub(at(j + 1), at(j))); let k = cross(d, e); if k.abs() < 1e-5 { continue; } let w = sub(p, b); let (t, s) = (cross(w, e) / k, cross(w, d) / k); if t > 0.05 && (-1e-4..=1.0001).contains(&s) && hit.is_none_or(|h| t < h.0) { hit = Some((t, j, (b.0 + d.0 * t, b.1 + d.1 * t))); } }
                    if let Some((t, j, p)) = hit { if best.is_none_or(|b| t < b.0) { best = Some((t, i, j, p)); } } }
            } }
            let Some((_, i, j, x)) = best else { out.push(q); continue }; // arête j coupée en x : i..=j puis x, et x puis j+1..=i
            let walk = |from: usize, to: usize| { let mut v = vec![from]; let mut k = from; while k != to { k = (k + 1) % n; v.push(k); } v }; let mut a = Piece { p: vec![], w: vec![] }; for k in walk(i, j) { a.p.push(q.p[k]); a.w.push(q.w[k]); } a.p.push(x); a.w.push(None);
            let mut b = Piece { p: vec![x], w: vec![q.w[j]] }; for k in walk((j + 1) % n, i) { b.p.push(q.p[k]); b.w.push(q.w[k]); } *b.w.last_mut().unwrap() = None; for mut c in [a, b] { c.tidy(); l.push(c); }
        } out
    }
    fn cover(&self, q: &Piece, whole: &[(V, V)], bays: &mut Vec<Bay>, ends: &mut Vec<Gable>) {
        let n = q.p.len(); if n < 3 { return; } let e = |i: usize| sub(q.p[(i + 1) % n], q.p[i % n]);
        // Faîte : court en profondeur, perpendiculaire aux mitoyens et aux coupes.
        let mut best = (f32::MAX, (1.0, 0.0)); for i in 0..n { let u = unit(e(i)); for u in [u, (-u.1, u.0)] { let v = (-u.1, u.0); let w = q.p.iter().map(|p| dot(*p, v)).fold((f32::MAX, f32::MIN), |a, x| (a.0.min(x), a.1.max(x))); let mut c = (w.1 - w.0) * 0.8; for j in 0..n { let k = match q.w[j] { Some(k) if self.sides[k] == wall::PARTY => 0.9, None => 0.7, Some(k) if self.sides[k] == wall::STREET => -0.25, _ => 0.0 }; c += k * dot(e(j), u).abs(); } if c < best.0 - 1e-3 { best = (c, u); } } }
        let u = best.1; let across = |i: usize| dot(unit(e(i)), u).abs() < 0.72; let key = |i: usize| dot(mix(q.p[i], q.p[(i + 1) % n], 0.5), u);
        // Bouts : murs transversaux extrêmes, à défaut le sommet extrême (croupe).
        let pick = |s: f32| { let top = (0..n).fold(0, |a, i| if dot(q.p[i], u) * s > dot(q.p[a], u) * s { i } else { a }); let l = [(top + n - 1) % n, top]; l.into_iter().filter(|i| across(*i) && len(e(*i)) > 0.8).fold(None, |a: Option<usize>, i| if a.is_none_or(|a| key(i) * s > key(a) * s) { Some(i) } else { a }).map_or((top, top, None), |i| (i, (i + 1) % n, Some(i))) };
        let (hi, lo) = (pick(1.0), pick(-1.0)); let chain = |from: usize, to: usize| { let mut v = vec![q.p[from]]; let mut k = from; while k != to && v.len() <= n { k = (k + 1) % n; v.push(q.p[k]); } v }; let (a, mut b) = (chain(hi.1, lo.0), chain(lo.1, hi.0)); b.reverse();
        let total = |l: &[V]| l.windows(2).map(|w| len(sub(w[1], w[0]))).sum::<f32>(); let (la, lb) = (total(&a), total(&b)); let m = ((la.max(lb) / 2.1 + 0.5) as usize).clamp(1, 60);
        let along = |l: &[V], all: f32, t: f32| { let mut d = all * t; for w in l.windows(2) { let k = len(sub(w[1], w[0])); if d <= k { return mix(w[0], w[1], d / k.max(1e-6)); } d -= k; } l[l.len() - 1] };
        let mut st: Vec<(V, V)> = (0..=m).map(|i| { let t = i as f32 / m as f32; (along(&a, la, t), along(&b, lb, t)) }).collect(); let mut ws: Vec<f32> = st.iter().map(|s| len(sub(s.0, s.1))).collect(); ws.sort_by(f32::total_cmp); let k = self.slope as f32 / 100.0; let top = (ws[ws.len() / 2] / 2.0 * k).min(9.0); let h = |s: &(V, V)| (len(sub(s.0, s.1)) / 2.0 * k * 1.3).min(top);
        for (s, end) in [(0usize, hi.2), (m, lo.2)] { if let Some(i) = end { if q.w[i].is_some() { let g = Gable { a: q.p[i], b: q.p[(i + 1) % n], h: h(&st[s]) }; if len(sub(g.a, g.b)) > 0.8 { ends.push(g); } } } }
        let bay = |s: &(V, V), t: &(V, V), over: bool| Bay { r: [mix(s.0, s.1, 0.5), mix(t.0, t.1, 0.5)], h: [h(s), h(t)], e: [[s.0, t.0], [s.1, t.1]], over }; for w in st.windows(2) { bays.push(bay(&w[0], &w[1], false)); }
        // Au droit d'une coupe, le toit pénètre celui du corps voisin jusqu'à son faîte.
        if k > 0.0 { for (end, i) in [(hi.2, 0usize), (lo.2, m)] { let Some(j) = end.filter(|j| q.w[*j].is_none()) else { continue }; let d = unit(e(j)); let d = (-d.1, d.0); let c = mix(q.p[j], q.p[(j + 1) % n], 0.5); let mut far = f32::MAX; for (p, r) in whole { let f = sub(*r, *p); let x = cross(d, f); if x.abs() < 1e-5 { continue; } let w = sub(*p, c); let (t, s) = (cross(w, f) / x, cross(w, d) / x); if t > 0.05 && (0.0..=1.0).contains(&s) { far = far.min(t); } }
            if far > 100.0 { continue; } let g = (far / 2.0).min(len(e(j)) / 2.0); let s = st[i]; let t = ((s.0.0 + d.0 * g, s.0.1 + d.1 * g), (s.1.0 + d.0 * g, s.1.1 + d.1 * g)); let b = if i == 0 { bay(&t, &s, true) } else { bay(&s, &t, true) }; bays.push(b); } } st.clear();
    }
    /// Le bâtiment simulé.
    pub fn raise(&self, id: u32) -> Building {
        let (len_, dep) = self.half(); let mut b = Building::bare(id, 12, cm(self.x), cm(self.y), (len_, dep, self.floors), self.skin, self.roof); b.free = Some(Box::new(self.clone())); if self.monument() { assemble(self, &mut b); return b; }
        let hp = wall_hp(self.skin); let main = self.main(); let mut e = vec![]; let put = |k, p: V, f, side, hp: i16| Elem { k, lx: (p.0 * 100.0) as i16, lz: (p.1 * 100.0) as i16, f, side, hp, max: hp, st: 0 };
        let walls: Vec<(V, V)> = self.edges().collect(); let at: Vec<V> = walls.iter().flat_map(|(p, q)| { let n = panels(*p, *q); (0..n).map(move |i| mix(*p, *q, (i as f32 + 0.5) / n as f32)) }).collect(); let w = at.len(); b.dirs = walls.iter().map(|(a, b)| { let d = sub(*b, *a); heading((-d.1 * 1000.0) as i32, (d.0 * 1000.0) as i32) }).collect();
        for f in 0..self.floors { for (s, (p, q)) in walls.iter().enumerate() { let n = panels(*p, *q); for i in 0..n {
            let c = at[e.len() - f as usize * w]; let r = ((id.wrapping_mul(0x9E3779B1) ^ (s as u32 * 31 + i as u32)).wrapping_mul(0x85EBCA6B)) ^ (f.min(1) as u32 * 0x5F35); let l = self.letter(s == main, self.sides[s], f, i, n, r); let (k, pct) = role(l); b.face.push(l); b.held.push([if f == 0 { NONE } else { (e.len() - w) as u16 }, NONE]); e.push(put(k, c, f, s as u8, (hp as i32 * pct / 100) as i16));
        } } }
        let near = |p: V, f: u8| { let mut k = 0; for i in 1..w { if len(sub(at[i], p)) < len(sub(at[k], p)) { k = i; } } (f as usize * w + k) as u16 }; let (bays, ends) = self.roofs(); let t = self.floors - 1;
        if self.kind != kind::WORKS { for f in 1..self.floors { for q in bays.iter().filter(|q| !q.over) { let m = q.e.map(|e| mix(e[0], e[1], 0.5)); e.push(put(Ek::Slab, mix(q.r[0], q.r[1], 0.5), f, 0, 320)); b.held.push([near(m[0], f - 1), near(m[1], f - 1)]); } } }
        for q in &bays { for (s, g) in q.e.iter().enumerate() { let m = mix(g[0], g[1], 0.5); e.push(put(Ek::Roof, mix(m, mix(q.r[0], q.r[1], 0.5), 0.5), self.floors, s as u8, 280)); b.held.push([near(m, t), NONE]); } }
        for g in &ends { e.push(put(Ek::Gable, mix(g.a, g.b, 0.5), self.floors, 0, hp)); b.held.push([near(mix(g.a, g.b, 0.25), t), near(mix(g.a, g.b, 0.75), t)]); } if self.kind == kind::TOWER { e.push(put(Ek::Spire, (0.0, 0.0), self.floors, 0, 650)); b.held.push([(t as usize * w) as u16, (t as usize * w + w / 2) as u16]); }
        b.elems = e; b
    }
}
/// Panneaux de 2 m environ sur un mur.
pub fn panels(a: V, b: V) -> usize { ((len(sub(b, a)) / 2.0 + 0.5) as usize).max(1) }
impl Piece { /// Retire les arêtes nulles.
    fn tidy(&mut self) { let mut i = 0; while i < self.p.len() && self.p.len() > 2 { let j = (i + 1) % self.p.len(); if len(sub(self.p[i], self.p[j])) < 0.02 { self.p.remove(i); self.w.remove(i); } else { i += 1; } } } }

// ---------------------------------------------------------------- monuments
/// Pièce : modèle, position (mètres ; +z vers la façade, +x au sud), rotation en degrés, échelles x et y.
pub struct Part { pub name: &'static str, pub p: [f32; 3], pub deg: i32, pub s: [f32; 2], k: Ek, hp: i16, held: [u16; 2], /* du repère à la face, cm */ out: i32, /* abattu en juin 1940 */ pub lost: bool }
/// Basilique de Saint-Nicolas-de-Port. Cotes relevées sur le modèle de hauteur LiDAR HD de l'IGN, dans le repère de l'emprise : tours de 85 et 87 m, égouts à 31 m, faîtes à 42 m. Deux travées sud de la nef sont effondrées par l'artillerie de juin 1940, relevées après guerre seulement.
fn basilica() -> Vec<Part> {
        let mut v: Vec<Part> = vec![]; let mut add = |name, p, deg, s, k, hp, held, lost| { let out = match name { "bas_bas" | "bas_transept" => 1430, "bas_haut" | "bas_comble" => 650, "bas_abside" => 660, "bas_portail" => 180, "bas_fleche" | "bas_croisee" | "bas_croupe" => 200, _ => 620 }; v.push(Part { name, p, deg, s, k, hp, held, out, lost }); (v.len() - 1) as u16 };
        for (x, h) in [(-8.6, 0.86), (9.6, 1.0)] { let mut t = NONE; for (n, y, k, hp) in [("bas_tour0", 0.0, Ek::Door, 9000), ("bas_tour1", 21.0, Ek::Window, 7000), ("bas_tour2", 43.0, Ek::Window, 6000), ("bas_lanterne", 65.0, Ek::Solid, 2500), ("bas_bulbe", 73.0, Ek::Solid, 1200)] { t = add(n, [x, y, 36.4], 0, [1.0, if n == "bas_bulbe" { h } else { 1.0 }], k, hp, [t, NONE], false); } }
        let f = add("bas_portail", [0.5, 0.0, 41.5], 0, [1.0; 2], Ek::Door, 8000, [NONE; 2], false); for deg in [90, -90] { add("bas_comble", [0.3, 31.0, 35.7], deg, [1.77, 1.0], Ek::Roof, 900, [f, NONE], false); }
        // quatre travées de nef, puis trois de chœur
        for (i, (a, b)) in [(29.5, 23.8), (23.8, 17.0), (17.0, 9.8), (9.8, 4.2), (-13.6, -21.0), (-21.0, -28.2), (-28.2, -33.5)].into_iter().enumerate() { let (z, w) = ((a + b) / 2.0, (a - b) / 7.0); for deg in [90, -90] { let lost = deg == 90 && (i == 1 || i == 2);
            let a = add("bas_bas", [0.3, 0.0, z], deg, [w, 1.0], if i % 2 == 0 { Ek::Window } else { Ek::Solid }, 4200, [NONE; 2], false); let b = add("bas_haut", [0.3, 18.0, z], deg, [w, 1.0], Ek::Solid, 2600, [a, NONE], lost); add("bas_comble", [0.3, 31.0, z], deg, [w, 1.0], Ek::Roof, 900, [b, NONE], lost); } }
        // transept de deux travées, combles en croupe
        for deg in [90, -90] { let a = add("bas_transept", [0.3, 0.0, -4.7], deg, [1.0; 2], Ek::Window, 9000, [NONE; 2], false); add("bas_croisee", [0.3, 31.0, -4.7], deg, [1.0; 2], Ek::Roof, 1600, [a, NONE], false); }
        let mut c = NONE; for i in 0..5 { let a = add("bas_abside", [0.3, 0.0, -33.5], 108 + 36 * i, [1.0; 2], Ek::Solid, 4200, [NONE; 2], false); c = add("bas_croupe", [0.3, 31.0, -33.5], 108 + 36 * i, [1.0; 2], Ek::Roof, 700, [a, NONE], false); } add("bas_fleche", [0.3, 41.0, -32.0], 0, [1.0; 2], Ek::Solid, 400, [c, NONE], false); v
}
/// Immeuble mansardé : devanture de deux niveaux, étage de pierre, comble mansardé de zinc ; à gauche, bloc enduit à toit plat. L'origine est à 10 m derrière la façade.
fn mansard() -> Vec<Part> {
    let part = |name, p, deg, k, hp, held, out| Part { name, p, deg, s: [1.0; 2], k, hp, held, out, lost: false }; let free = [NONE; 2]; let (f, z) = (4.6, 10.0); let mut v = vec![part("man_bas0", [f - 3.375, 0.0, z], 0, Ek::Door, 1500, free, -40), part("man_bas1", [f + 3.375, 0.0, z], 0, Ek::Window, 1500, free, -40)];
    for (name, x, held) in [("man_etage0", -4.5, [0, NONE]), ("man_etage1", 0.0, [0, 1]), ("man_etage2", 4.5, [1, NONE])] { v.push(part(name, [f + x, 6.9, z], 0, Ek::Window, 1100, held, -40)); } for (i, name) in ["man_comble0", "man_comble1", "man_comble2"].into_iter().enumerate() { v.push(part(name, [f - 4.5 + 4.5 * i as f32, 12.0, z], 0, Ek::Roof, 420, [2 + i as u16, NONE], -200)); }
    v.extend([part("man_flanc", [11.35, 0.0, 6.5], 90, Ek::Solid, 1500, free, -40), part("man_cour", [0.85, 0.0, -10.0], 180, Ek::Window, 3200, free, -40), part("man_bloc0", [-6.75, 0.0, z], 0, Ek::Window, 2200, free, -40)]); let b = v.len() as u16 - 1; v.push(part("man_bloc1", [-6.75, 7.2, z], 0, Ek::Window, 1800, [b, NONE], -40)); v
}
/// Pièces d'un monument.
pub fn parts(kind: u8) -> &'static [Part] { static P: std::sync::OnceLock<[Vec<Part>; 2]> = std::sync::OnceLock::new(); &P.get_or_init(|| [basilica(), mansard()])[(kind - kind::BASILICA) as usize] }
/// Contours au sol avant rotation, façade vers +y.
const MANSARD: [(i16, i16); 8] = [(-1135, 1000), (1135, 1000), (1135, 300), (735, 300), (735, -1000), (-565, -1000), (-565, -800), (-1135, -800)];
pub const OUTLINE: [(i16, i16); 14] = [(-1600, 4400), (1650, 4400), (1650, 2950), (1550, 2950), (1550, -3250), (780, -3350), (700, -3800), (300, -4200), (-300, -4200), (-700, -3800), (-780, -3350), (-1550, -3250), (-1550, 2950), (-1600, 2950)];
/// Rotation entière, dans le sens de `rotation.y`.
pub fn spin(p: (i32, i32), a: u16) -> (i32, i32) { let (s, c) = (sin(a) as i64, cos(a) as i64); let (x, z) = (p.0 as i64, p.1 as i64); (((c * x + s * z) >> 14) as i32, ((-s * x + c * z) >> 14) as i32) }
impl Plan {
    pub fn monument(&self) -> bool { self.kind >= kind::BASILICA }
    /// Monument centré en (x, y) cm, façade vers le cap `yaw`.
    pub fn special(kind: u8, x: i32, y: i32, yaw: u16) -> Self { let (l, floors, fh, skin): (&[_], _, _, _) = if kind == kind::BASILICA { (&OUTLINE, 11, 280, 3) } else { (&MANSARD, 4, 300, 3) }; Self { x, y, z: 0, rings: vec![l.iter().map(|p| { let q = spin((p.0 as i32, p.1 as i32), yaw); (q.0 as i16, q.1 as i16) }).collect()], sides: vec![wall::YARD; l.len()], kind, floors, fh, slope: 0, skin, roof: 1, yaw } }
}
fn assemble(p: &Plan, b: &mut Building) {
    for (i, q) in parts(p.kind).iter().enumerate() {
        // une pièce couvre une large face : les tireurs se tiennent au droit de celle-ci
        let a = (q.deg * 65536 / 360) as u16; let o = spin((0, q.out), a); let c = spin(((q.p[0] * 100.0) as i32 + o.0, (q.p[2] * 100.0) as i32 + o.1), p.yaw);
        b.elems.push(Elem { k: q.k, lx: c.0 as i16, lz: c.1 as i16, f: (q.p[1] * 100.0 / p.fh as f32) as u8 + (q.k == Ek::Window && q.p[1] == 0.0) as u8 * 2, side: i as u8, hp: if q.lost { 0 } else { q.hp }, max: q.hp, st: if q.lost { 2 } else { 0 } }); b.dirs.push(a.wrapping_add(p.yaw)); b.held.push(q.held); }
}
#[cfg(test)]
mod t {
    use super::*;
    fn make(rings: &[&[(i16, i16)]], sides: &[u8]) -> Plan { let n: usize = rings.iter().map(|r| r.len()).sum(); Plan { x: 5000, y: 5000, z: 30, rings: rings.iter().map(|r| r.to_vec()).collect(), sides: if sides.is_empty() { vec![0; n] } else { sides.to_vec() }, kind: kind::HOUSE, floors: 2, fh: 290, slope: 60, skin: 0, roof: 0, yaw: 0 } }
    const RECT: [(i16, i16); 4] = [(-600, 400), (600, 400), (600, -400), (-600, -400)];
    const ELL: [(i16, i16); 6] = [(-800, 800), (800, 800), (800, 0), (0, 0), (0, -900), (-800, -900)];
    /// Surface couverte par les travées, hors prolongements.
    fn covered(p: &Plan) -> f32 { p.roofs().0.iter().filter(|b| !b.over).map(|b| { let q = [b.e[0][0], b.e[0][1], b.e[1][1], b.e[1][0]]; area2(&q).abs() / 2.0 }).sum() }
    fn area(p: &Plan) -> f32 { p.rings.iter().map(|r| area2(&r.iter().map(|q| (q.0 as f32 / 100.0, q.1 as f32 / 100.0)).collect::<Vec<_>>())).sum::<f32>().abs() / 2.0 }
    #[test] fn toits() {
        let court: [(i16, i16); 4] = [(-300, -300), (300, -300), (300, 300), (-300, 300)]; let big: [(i16, i16); 4] = [(-1000, 1000), (1000, 1000), (1000, -1000), (-1000, -1000)]; let skew: [(i16, i16); 4] = [(-500, 480), (420, 390), (500, -500), (-450, -420)];
        for p in [make(&[&RECT], &[]), make(&[&ELL], &[]), make(&[&big, &court], &[]), make(&[&skew], &[])] { assert!(p.sane()); let (a, b) = (covered(&p), area(&p)); assert!((a - b).abs() < b * 0.03, "{a} pour {b}"); let mut b = p.raise(1); assert!(b.settle().is_empty(), "instable"); assert!(b.elems.iter().any(|e| e.k == Ek::Door)); }
        // entre deux mitoyens, le faîte suit la rue même si la parcelle est profonde
        let p = make(&[&[(-300, 600), (300, 600), (300, -600), (-300, -600)]], &[wall::STREET, wall::PARTY, wall::YARD, wall::PARTY]); let r = p.roofs().0[0].r; assert!((r[0].1 - r[1].1).abs() < 0.01 && (r[0].0 - r[1].0).abs() > 1.0); assert!(p.raise(1).face.iter().enumerate().all(|(i, l)| p.sides[p.raise(1).elems[i].side as usize] != wall::PARTY || *l == b's'));
        assert_eq!(make(&[&RECT], &[]).cells().len(), 96);
    }
    #[test] fn ecroulement() { for ring in [&RECT[..], &ELL[..]] { for id in 1..60 { let mut b = make(&[ring], &[]).raise(id); for (i, e) in b.elems.iter_mut().enumerate() { if e.f == 0 && e.wall() && i % 5 != 0 { e.st = 2; e.hp = 0; } } b.settle(); assert!(b.down); assert!(b.clone().settle().is_empty(), "ruine instable"); } } }
    #[test] fn basilique() {
        for yaw in [0u16, 9000, 40000] { let p = Plan::special(kind::BASILICA, 9000, 9000, yaw); assert!(p.sane() && p.cells().len() > 2200, "{}", p.cells().len()); let mut b = p.raise(1); assert!(b.settle().is_empty()); assert!(b.elems.iter().filter(|e| e.st == 2).count() == 4); for (i, e) in b.elems.iter().enumerate() { let q = b.elem_pos(i); assert!(p.has(q.0 * 100 / M, q.1 * 100 / M), "{} hors emprise", parts(p.kind)[i].name); assert!(e.f as i32 * 280 < 8000); }
            let t = parts(kind::BASILICA).iter().position(|q| q.name == "bas_tour0").unwrap(); b.elems[t].st = 2; assert_eq!(b.settle().len(), 4, "une tour sapée tombe entière"); assert!(!b.down); }
    }
    #[test] fn mansarde() { for yaw in [0u16, 9000, 40000] { let p = Plan::special(kind::MANSARD, 9000, 9000, yaw); assert!(p.sane()); let mut b = p.raise(1); assert!(b.settle().is_empty()); for i in 0..b.elems.len() { let q = b.elem_pos(i); assert!(p.has(q.0 * 100 / M, q.1 * 100 / M), "{} hors emprise", parts(p.kind)[i].name); } b.elems[0].st = 2; b.elems[1].st = 2; b.settle(); assert!(b.elems[2..8].iter().all(|e| e.st == 2), "la façade sapée tombe entière"); } }
}
