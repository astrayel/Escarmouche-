//! Quartiers des années 1930-1940 : une trame de rues pavées dont chaque îlot est une lettre de QUARTERS.
use crate::{build::foot, catalog::{catalog, find}, fx::Rng, map::*, mapgen::stamp};
/// Nom, puis plan : c commerces, h ouvriers, m immeubles, K église, P place, M mairie, E école, L lycée, S scierie, Y dépôt de bois, F fonderie, I ateliers, W entrepôts, N centrale, G gare, H hôpital, R jardin.
pub const QUARTERS: [(&str, &[&str]); 10] = [
    ("CENTRE", &["cMc", "KPm"]), ("COMMERCES", &["cc", "cP"]), ("RESIDENTIEL", &["mm", "Rm"]), ("OUVRIER", &["hh", "Eh"]), ("ECOLES", &["EL", "mR"]),
    ("INDUSTRIE", &["IW", "NI"]), ("FONDERIE", &["FI", "WF"]), ("SCIERIE", &["SY"]), ("GARE", &["Wc", "Gm"]), ("VILLE", &["hEcm", "FcKP", "IcMc", "WhRH"]),
];
pub const VILLE: u8 = 9;
const W: i32 = 32; const H: i32 = 26; const ST: i32 = 7; // îlot et rue, en mètres
pub fn half(k: usize) -> (i32, i32) { let q = QUARTERS[k].1; ((q[0].len() as i32 * (W + ST) + ST) / 2, (q.len() as i32 * (H + ST) + ST) / 2) }

struct Lay<'a> { m: &'a mut MapData, r: &'a mut Rng, /* coin nord-ouest de l'îlot */ x: i32, y: i32, ruins: f32 }
impl Lay<'_> {
    fn obj(&mut self, k: u8, x: f32, y: f32, rot: u16) { let (x, y) = ((x * 100.0) as i32 + self.x * 100, (y * 100.0) as i32 + self.y * 100); self.m.objs.push(Obj { k, x, y, rot, v: 0, w: 0 }); }
    /// Bâtiment du catalogue, centre donné dans l'îlot ; rot 0 : façade au sud, 2 : au nord.
    fn civ(&mut self, n: usize, x: i32, y: i32, rot: u16) { let w = self.r.next() as u8; self.m.objs.push(Obj { k: o::CIVIL, x: (self.x + x) * 100, y: (self.y + y) * 100, rot: rot * 16384, v: n as u8, w }); }
    fn one(&mut self, id: &str, x: i32, y: i32, rot: u16) { self.civ(find(id), x, y, rot); }
    /// Rangée mitoyenne de `x0` à `x1`, alignée sur la rue nord ou sud, avec des passages ; jamais deux voisins identiques.
    fn row(&mut self, cats: &[&str], x0: i32, x1: i32, north: bool) {
        let mut x = x0; let mut last = usize::MAX; let mut run = 0;
        loop {
            let l: Vec<usize> = catalog().iter().enumerate().filter(|(i, m)| *i != last && m.block == 0 && m.dep <= 4 && cats.contains(&m.cat.as_str()) && x + 2 * m.len() as i32 <= x1).map(|q| q.0).collect(); if l.is_empty() { break; }
            let n = l[self.r.below(l.len() as i32) as usize]; let m = &catalog()[n]; let (len, dep) = (m.len() as i32, m.dep as i32); self.civ(n, x + len, if north { dep } else { H - dep }, if north { 2 } else { 0 }); x += 2 * len; last = n; run += 2 * len; if run > 14 && self.r.pct(60) { x += 3; run = 0; }
        }
    }
    /// Muret d'une extrémité à l'autre, ouvert au milieu.
    fn wall(&mut self, x: f32, y: f32, n: i32, along_x: bool, k: u8) { for i in 0..n { if (i - n / 2).abs() < 2 { continue; } let t = i as f32 * 2.0 + 1.0; if along_x { self.obj(k, x + t, y, 16384); } else { self.obj(k, x, y + t, 0); } } }
    fn trees(&mut self, l: &[(f32, f32)]) { let k = self.r.below(3) as u8; for (x, y) in l { let a = self.r.next() as u16; self.obj(k, *x, *y, a); } }
    fn ground(&mut self, k: u8, x0: i32, y0: i32, x1: i32, y1: i32) { for y in y0..y1 { for x in x0..x1 { let c = ((self.y + y) * self.m.w + self.x + x) as usize; self.m.ground[c] = k; } } }
    /// Cour entre deux rangées : arbres, clôtures et bricoles.
    fn yard(&mut self) { for x in [5.0f32, 13.0, 20.0, 27.0] { match self.r.below(5) { 0 | 1 => self.trees(&[(x, 13.0)]), 2 => { let a = self.r.next() as u16; self.obj(o::CART, x, 13.0, a); } 3 => self.wall(x, 9.0, 4, false, o::FENCE), _ => {} } } }
    fn block(&mut self, c: u8) {
        let f = self.r.pct(50); let a = |v: i32| v as f32;
        match c {
            b'c' => { self.row(&["commerce", "immeuble"], 0, W, true); self.row(&["commerce", "commerce", "immeuble"], 0, W, false); self.yard(); }
            b'h' => { self.row(&["ouvrier"], 0, W, true); self.row(&["ouvrier"], 0, W, false); self.yard(); }
            b'm' => { self.ground(g::GRASS, 0, 8, W, H - 8); self.row(&["immeuble"], 0, W, true); self.row(&["maison", "immeuble"], 0, W, false); self.yard(); }
            b'K' => { self.ground(g::GRASS, 0, 0, W, H); for (k, x, v, roof) in [(o::TOWER, 5, 2 | 6 << 4, if f { 1 } else { 5 }), (o::NAVE, 14, 7, 1)] { self.m.objs.push(Obj { k, x: (self.x + x) * 100, y: (self.y + 10) * 100, rot: 0, v, w: 3 | roof << 4 }); } self.one("presbytere", 27, 19, 0); self.trees(&[(2.5, 18.0), (7.5, 21.0), (13.5, 21.0), (19.5, 21.0), (27.0, 5.0)]); self.wall(1.0, 25.0, 11, true, o::WALL); }
            b'P' => { self.ground(g::COBBLE, 0, 0, W, H); self.one("fontaine", 16, 13, 0); for i in 0..6 { let (x, y) = (5.5 + (i % 3) as f32 * 3.6, if i < 3 { 6.0 } else { 10.0 }); self.obj(o::STALL, if f { x } else { a(W) - x }, y, 0); } self.trees(&[(2.5, 2.5), (9.5, 2.5), (22.5, 2.5), (29.5, 2.5), (2.5, 23.5), (9.5, 23.5), (22.5, 23.5), (29.5, 23.5)]); for (x, y) in [(12.0, 18.5), (20.0, 18.5)] { self.obj(o::LAMP, x, y, 0); } }
            b'M' => { let n = if f { "mairie" } else { "tribunal" }; self.ground(g::COBBLE, 0, 10, W, H); self.one(n, 16, 5, 0); self.one("poste", 4, 21, 0); self.one("bibliotheque", 27, 21, 0); self.trees(&[(4.0, 13.5), (28.0, 13.5), (10.5, 20.0), (19.5, 20.0)]); self.obj(o::LAMP, 11.5, 13.0, 0); self.obj(o::LAMP, 20.5, 13.0, 0); }
            b'E' => { self.ground(g::PATH, 0, 8, W, H); self.one(if f { "ecole_garcons" } else { "ecole_filles" }, 9, 4, 2); self.one("ecole_village", 25, 4, 2); self.one("preau", 7, 23, 2); self.one("maternelle", 25, 22, 0); self.trees(&[(6.5, 13.5), (13.5, 13.5), (20.5, 13.5), (6.5, 17.5)]); self.wall(0.5, 9.0, 6, false, o::WALL); self.wall(31.5, 9.0, 5, false, o::WALL); }
            b'L' => { self.ground(g::PATH, 0, 9, W, H); self.one("lycee", 11, 4, 2); self.one(if f { "college" } else { "internat" }, 8, 22, 0); self.one("gymnase", 26, 21, 0); self.trees(&[(4.5, 13.0), (11.5, 13.0), (18.5, 13.0), (26.5, 5.0), (29.0, 9.0)]); self.wall(31.5, 0.0, 7, false, o::WALL); }
            b'S' => { self.ground(g::MUD, 0, 0, W, H); self.one(if f { "scierie" } else { "scierie_rurale" }, 10, 5, 0); self.one("machine_vapeur", 23, 4, 0); self.m.objs.push(Obj { k: o::STACK, x: (self.x + 29) * 100, y: (self.y + 3) * 100, rot: 0, v: 1, w: 4 }); self.one("bureau_scierie", 3, 22, 0); self.one("menuiserie", 25, 22, 0); for i in 0..6 { self.obj(o::LOGS, 5.0 + a(i % 3) * 5.0, if i < 3 { 13.5 } else { 16.5 }, 16384); } for i in 0..4 { self.obj(o::PLANKS, 21.5 + a(i % 2) * 5.0, if i < 2 { 12.0 } else { 15.0 }, 16384); } self.obj(o::CART, 12.0, 21.5, 9000); }
            b'Y' => { self.ground(g::MUD, 0, 0, W, H); self.one("sechoir", 7, 4, 0); self.one("sechoir", 23, 4, 0); for i in 0..15 { if self.r.pct(82) { self.obj(if i < 5 { o::LOGS } else { o::PLANKS }, 5.0 + a(i % 5) * 5.4, 12.5 + a(i / 5) * 4.5, 16384); } } }
            b'F' => { self.ground(g::MUD, 0, 0, W, H); self.one("fonderie", 9, 7, 0); self.one("haut_fourneau", 22, 4, 0); self.m.objs.push(Obj { k: o::STACK, x: (self.x + 28) * 100, y: (self.y + 3) * 100, rot: 0, v: 1, w: 4 }); self.one(if f { "moulage" } else { "forge" }, 7, 21, 0); self.one("modelerie", 27, 22, 0); for (x, y) in [(20.0, 11.0), (23.5, 11.5), (27.0, 10.5)] { self.obj(o::COAL, x, y, (x * 900.0) as u16); } for (x, y) in [(17.5, 20.0), (17.5, 23.0), (20.5, 17.5)] { self.obj(o::CASTINGS, x, y, (y * 700.0) as u16); } }
            b'I' => { self.ground(g::COBBLE, 0, 0, W, H); let (l, k) = [("tissage", "bureaux"), ("atelier", "chaufferie"), ("usine_moderne", "bureaux"), ("depot_loco", "chaufferie")][self.r.below(4) as usize]; self.one(l, 9, 6, 0); self.one(k, 26, 4, 0); self.one(if f { "conserverie" } else { "imprimerie" }, 8, 21, 0); self.one("magasin_general", 25, 21, 0); for (x, y) in [(21.0, 14.0), (22.0, 14.6), (21.4, 13.0)] { self.obj(o::FUEL, x, y, 0); } self.obj(o::COAL, 28.0, 11.5, 3000); }
            b'W' => { self.ground(g::COBBLE, 0, 0, W, H); self.one("entrepot", 7, 5, 0); self.one("silo", 16, 3, 0); self.one("silo", 20, 3, 0); self.one(if f { "minoterie" } else { "chaufferie" }, 27, 4, 0); self.one(if f { "brasserie" } else { "tannerie" }, 7, 21, 0); self.one("entrepot", 23, 21, 0); self.obj(o::CART, 14.0, 13.0, 12000); self.obj(o::PLANKS, 24.0, 12.0, 16384); }
            b'N' => { self.ground(g::COBBLE, 0, 0, W, H); self.one("centrale", 7, 6, 0); self.one("gazometre", 20, 5, 0); self.one("gazometre", 28, 21, 0); self.one("sucrerie", 9, 20, 0); self.m.objs.push(Obj { k: o::STACK, x: (self.x + 28) * 100, y: (self.y + 4) * 100, rot: 0, v: 1, w: 4 }); self.obj(o::COAL, 26.0, 11.0, 5000); self.obj(o::COAL, 22.0, 12.5, 25000); }
            b'G' => { self.ground(g::COBBLE, 0, 8, W, H); self.one("gare", 16, 21, 0); self.one("halle_fret", 9, 5, 0); for i in 0..3 { self.obj(o::COAL, 21.0 + a(i) * 3.6, 6.0, i as u16 * 9000); } self.obj(o::PLANKS, 25.0, 2.5, 16384); for x in [6.0, 26.0] { self.obj(o::LAMP, x, 14.5, 0); } }
            b'H' => { self.ground(g::GRASS, 0, 8, W, H); self.one("hopital", 11, 4, 2); self.one("pompiers", 27, 3, 2); self.one("caserne", 11, 22, 0); self.one("bains", 27, 22, 0); self.trees(&[(4.5, 13.0), (11.5, 13.0), (18.5, 13.0), (25.5, 13.0)]); }
            _ => { self.ground(g::GRASS, 0, 0, W, H); for i in 0..W { self.ground(g::PATH, i, 12, i + 1, 14); } self.ground(g::PATH, 15, 0, 17, H); let l: Vec<(f32, f32)> = (0..14).map(|i| (2.5 + a(i % 7) * 4.4, if i < 7 { 5.0 } else { 20.5 })).filter(|q| (q.0 - 16.0).abs() > 2.0).collect(); self.trees(&l); self.wall(0.0, 0.5, 16, true, o::FENCE); self.wall(0.0, 25.5, 16, true, o::FENCE); }
        }
    }
}
/// Demi-emprise après `turn` quarts de tour.
pub fn turned(k: usize, turn: u8) -> (i32, i32) { let (a, b) = half(k); if turn % 2 == 0 { (a, b) } else { (b, a) } }
/// Plateau d'un quartier, à la hauteur moyenne du lieu ou au plus à `top`, raccordé au terrain sur 14 m.
pub fn level(m: &mut MapData, k: usize, c: (i32, i32), turn: u8, top: i32) {
    let s = m.w; let (hx, hy) = turned(k, turn); let (x0, y0, x1, y1) = (c.0 - hx, c.1 - hy, c.0 + hx, c.1 + hy); let mut sum = (0i64, 0i64); for y in y0..=y1 { for x in x0..=x1 { sum.0 += m.hv(x, y) as i64; sum.1 += 1; } } let z = ((sum.0 / sum.1) as i32).max(30).min(top);
    for y in (y0 - 14).max(0)..=(y1 + 14).min(s) { for x in (x0 - 14).max(0)..=(x1 + 14).min(s) { let d = (x0 - x).max(x - x1).max(y0 - y).max(y - y1).max(0) as f32 / 14.0; let i = (y * (s + 1) + x) as usize; let h = m.height[i] as i32; if d > 0.0 && h < WATER + 60 { continue; } let t = d * d * (3.0 - 2.0 * d); m.height[i] = (z as f32 + (h - z) as f32 * t) as i16; } }
    for y in y0..y1 { for x in x0..x1 { m.ground[(y * s + x) as usize] = g::COBBLE; } }
}
/// Pose le quartier sur son plateau (`level`) : rues, îlots ; remplace les objets présents. `turn` : quarts de tour, dans le sens de `rotation.y`.
pub fn lay(m: &mut MapData, occ: &mut [bool], r: &mut Rng, k: usize, c: (i32, i32), ruins: f32, turn: u8) {
    let s = m.w; let (hx, hy) = turned(k, turn); let (x0, y0, x1, y1) = (c.0 - hx, c.1 - hy, c.0 + hx, c.1 + hy);
    m.objs.retain(|b| { let f = if o::built(b.k) { foot(b) } else { [b.x / 100, b.y / 100, b.x / 100 + 1, b.y / 100 + 1] }; f[2] <= x0 || f[3] <= y0 || f[0] >= x1 || f[1] >= y1 });
    let e = WALK + 1.0; m.cut_roads(|x, y| x < x0 as f32 + e || y < y0 as f32 + e || x > x1 as f32 - e || y > y1 as f32 - e); // jusqu'à la rue de ceinture
    for y in y0..y1 { for x in x0..x1 { occ[(y * s + x) as usize] = true; } } stamp(occ, s, c.0 as f32, c.1 as f32, hx.min(hy) as f32);
    let (q, a) = (plot(r, k, ruins), turn as u16 * 16384); let spin = |x: i32, y: i32| match turn % 4 { 0 => (x, y), 1 => (y, -x), 2 => (-x, -y), _ => (-y, x) }; let (hx, hy) = half(k); // dressé à part, puis tourné autour de son centre
    for b in q.objs { let p = spin(b.x - C * 100, b.y - C * 100); m.objs.push(Obj { x: c.0 * 100 + p.0, y: c.1 * 100 + p.1, rot: b.rot.wrapping_add(a), ..b }); }
    m.roads.extend(q.roads.into_iter().map(|r| Road { pts: r.pts.iter().map(|b| { let p = spin(b.0 - C * 100, b.1 - C * 100); (c.0 * 100 + p.0, c.1 * 100 + p.1) }).collect(), ..r }));
    for y in -hy..hy { for x in -hx..hx { let p = spin(2 * x + 1, 2 * y + 1); m.ground[((c.1 + p.1.div_euclid(2)) * s + c.0 + p.0.div_euclid(2)) as usize] = q.ground[((C + y) * q.w + C + x) as usize]; } }
}
/// Centre du plan de travail de `plot`.
const C: i32 = 96;
/// Rues et îlots du quartier, sur un plan vierge.
fn plot(r: &mut Rng, k: usize, ruins: f32) -> MapData {
    let mut m = MapData::blank("", C * 2, C * 2); m.ground.fill(g::COBBLE); let (hx, hy) = half(k); let (x0, y0) = (C - hx, C - hy); let q = QUARTERS[k].1; let (nx, ny) = (q[0].len() as i32, q.len() as i32); let mid = ST as f32 / 2.0; let (a, b) = ((x0 as f32 + mid, y0 as f32 + mid), ((C + hx) as f32 - mid, (C + hy) as f32 - mid));
    // Rues pavées à trottoirs, tracées avant les îlots.
    let mut street = |a: (f32, f32), b: (f32, f32)| m.pave(Road::new(1, 2.3, true, &[a, b])); for i in 0..=nx { let x = a.0 + (i * (W + ST)) as f32; street((x, a.1), (x, b.1)); } for j in 0..=ny { let y = a.1 + (j * (H + ST)) as f32; street((a.0, y), (b.0, y)); }
    let mut l = Lay { m: &mut m, r, x: 0, y: 0, ruins };
    for (j, row) in QUARTERS[k].1.iter().enumerate() { for (i, c) in row.bytes().enumerate() {
        l.x = x0 + ST + i as i32 * (W + ST); l.y = y0 + ST + j as i32 * (H + ST); l.block(c); l.x -= ST; l.y -= ST; for (x, y) in [(5.9, 5.9), (22.0, 1.2)] { l.obj(o::LAMP, x, y, 0); }
        // Barricades le long des trottoirs : la chaussée reste ouverte aux chars.
        for _ in 0..(l.ruins * 5.0) as i32 { let (x, y) = (l.r.range(ST, W) as f32, if l.r.pct(50) { 0.5 } else { ST as f32 - 0.5 }); let k = if l.r.pct(70) { o::SANDBAG } else { o::HEDGEHOG }; l.obj(k, x, y, 16384); }
    } }
    // Aucun objet dans un mur : le mobilier cède la place aux bâtiments.
    let f: Vec<[i32; 4]> = m.objs.iter().filter(|b| o::built(b.k)).map(foot).collect(); m.objs.retain(|b| o::built(b.k) || f.iter().all(|f| b.x < f[0] * 100 - 60 || b.y < f[1] * 100 - 60 || b.x > f[2] * 100 + 60 || b.y > f[3] * 100 + 60)); m
}
#[cfg(test)]
mod t {
    use super::*; use crate::{fx::*, world::*};
    #[test] fn quartiers_sans_recouvrement() {
        for k in 0..QUARTERS.len() { for seed in 0..4 {
            let made = |turn| { let mut m = MapData::blank("q", 256, 256); lay(&mut m, &mut vec![false; 65536], &mut Rng(seed), k, (128, 128), 0.2, turn); m }; let m = made(0); let f: Vec<(&Obj, [i32; 4])> = m.objs.iter().filter(|b| o::built(b.k)).map(|b| (b, foot(b))).collect(); let (hx, hy) = half(k); assert!(f.len() > 3);
            for (i, (a, p)) in f.iter().enumerate() { assert!(p[0] >= 128 - hx && p[1] >= 128 - hy && p[2] <= 128 + hx && p[3] <= 128 + hy); for (b, q) in &f[i + 1..] { assert!(p[2] <= q[0] || q[2] <= p[0] || p[3] <= q[1] || q[3] <= p[1], "{} : {:?} {p:?} sur {:?} {q:?}", QUARTERS[k].0, a, b); } }
            // Tourné : les mêmes bâtiments et les mêmes sols, au quart de tour près.
            let t = made(1); let at = |p: (i32, i32)| (128 + p.1 - 128, 128 - (p.0 - 128)); assert_eq!(t.objs.len(), m.objs.len()); for (a, b) in m.objs.iter().zip(&t.objs).filter(|q| o::built(q.0.k)) { let (p, q) = (foot(a), foot(b)); let (u, v) = (at((p[0], p[1])), at((p[2], p[3]))); assert_eq!([u.0, v.1, v.0, u.1], q); } for y in 60..190 { for x in 60..190 { let q = at((x, y)); assert_eq!(m.ground[(y * 256 + x) as usize], t.ground[((q.1 - 1) * 256 + q.0) as usize]); } }
            // Un char traverse le quartier d'ouest en est et du nord au sud, et chaque cour reste ouverte à l'infanterie.
            let mut w = World::new(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, m.clone()); let (e, n) = ((128 - hx - 8) * M, (128 - hy - 8) * M); let (a, b) = ((128 - hx + 3) * M, (128 + hx - 4) * M); let y = (128 - hy + 3) * M; assert!(w.nav.reachable(2, a, y, b, y, 1), "{} : rue barrée", QUARTERS[k].0); assert!(w.nav.reachable(2, e, 128 * M, 128 * M, n, 1));
            for (j, r) in QUARTERS[k].1.iter().enumerate() { for i in 0..r.len() as i32 { let (x, y) = ((128 - hx + ST + i * (W + ST) + W / 2) * M, (128 - hy + ST + j as i32 * (H + ST) + H / 2) * M); let p = w.nav.snap(0, x, y); assert!(w.nav.reachable(0, p.0, p.1, a, (128 - hy + 3) * M, 1), "{} : cour {i},{j} fermée", QUARTERS[k].0); } }
        } }
    }
}
