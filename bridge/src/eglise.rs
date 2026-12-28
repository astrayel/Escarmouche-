//! Églises et clochers : pièces d'assetgen/eglise.py choisies d'après le bâtiment simulé, sans effet sur celui-ci.
use crate::scene::*;
use sim::{build::*, catalog::family, plan::{self, kind}};
/// Largeur des pièces d'origine : nef de 6 m, clocher de 4 m ; pignon et toit de nef montent à 4,2 m.
const RISE: f32 = 4.2; const ROOF: f32 = 2.2; const APSE: f32 = 2.25;
type Wall = (plan::V, plan::V);
/// Lecture d'un bâtiment comme édifice religieux.
pub struct Church { pub tower: bool, walls: Vec<Wall>, /* murs à portail et rosace */ fronts: Vec<usize> }
fn mid(w: &Wall) -> plan::V { ((w.0.0 + w.1.0) / 2.0, (w.0.1 + w.1.1) / 2.0) }
impl Church {
    pub fn of(b: &Building) -> Option<Self> {
        let Some(p) = &b.free else { let (l, d) = (b.len as f32, b.dep as f32); return matches!(b.shape, 1 | 2).then(|| Self { tower: b.shape == 2, walls: vec![((-l, d), (l, d)), ((l, d), (l, -d)), ((l, -d), (-l, -d)), ((-l, -d), (-l, d))], fronts: if b.shape == 1 { vec![3] } else { vec![] } }) };
        if !matches!(p.kind, kind::CHURCH | kind::TOWER) { return None; } let walls: Vec<Wall> = p.edges().collect(); let ends = p.roofs().1; let same = |a: plan::V, b: plan::V| plan::len((a.0 - b.0, a.1 - b.1)) < 0.1;
        let fronts = (0..walls.len()).filter(|&i| { let (a, c) = walls[i]; p.sides[i] != plan::wall::PARTY && plan::panels(a, c) > 2 && ends.iter().any(|g| same(g.a, a) && same(g.b, c)) }).collect(); Some(Self { tower: p.kind == kind::TOWER, walls, fronts })
    }
    /// Modèle d'un panneau debout ; `None` : panneau ordinaire.
    pub fn panel(&self, b: &Building, e: &Elem, skin: &str) -> Option<String> {
        let n = b.floors; let side = e.side as usize; if b.shape == 1 && e.side == 1 && e.lz != 0 { return Some(format!("contrefort{}", (e.f + 1 == n) as u8)); } if !matches!(skin, "stone" | "plaster" | "brick") { return None; }
        let m = mid(&self.walls[side]); let near = self.fronts.contains(&side) && plan::len((e.lx as f32 / 100.0 - m.0, e.lz as f32 / 100.0 - m.1)) < 1.5;
        let k = match (self.tower, e.k) { (true, _) if e.f + 1 == n => "baie", (true, Ek::Window) if e.f > 0 => "fente", (true, _) => "solid", _ if near => "solid", (_, Ek::Door) => "porte", (_, Ek::Window) if e.f > 0 => if n == 2 { "vit" } else if e.f == 1 { "vitb" } else if e.f + 1 == n { "vith" } else { "vitm" }, _ => "solid" }; Some(format!("{k}_{skin}{}", e.st))
    }
    /// Couverture du clocher, d'après le toit choisi.
    pub fn cap(b: &Building) -> &'static str { match b.roof { 1 => "fleche", 2 | 5 => "bulbe", 3 => "terrasse", 4 => "batiere", _ => if hash(b.id * 43) < 0.5 { "batiere" } else { "pavillon" } } }
    /// Couverture de nef.
    pub fn roof(b: &Building) -> &'static str { if matches!(b.roof, 1 | 2 | 5) { "ardoise" } else { "tuile" } }
    /// Facteur de hauteur d'un pan ou d'un pignon, prévu pour un toit de 2,2 m.
    pub fn steep() -> f32 { ROOF / RISE }
    /// Nef droite : repère de chaque élément. La dernière travée devient un chevet à trois pans, inscrit dans l'emprise.
    pub fn chevet(b: &Building, root: &[f32; 12]) -> Vec<[f32; 12]> {
        let (l, d) = (b.len as f32, b.dep as f32); let (k, fh) = (d / 3.0, b.fh() as f32 / 100.0); let c = l - APSE * k; let at = |x: f32, y: f32, z: f32, a: f32, s: [f32; 3]| mul(*root, xf([x, y, z], a, s)); let rad = f32::to_radians;
        b.elems.iter().map(|e| {
            let (x, z, y, a) = (e.lx as f32 / 100.0, e.lz as f32 / 100.0, e.f as f32 * fh, e.side as f32 * rad(90.0)); let last = x > l - 1.5; let pan = [30.0, 90.0, 150.0][(e.side as usize).min(2)];
            let face = |deg: f32, r: f32, s: [f32; 3]| { let (sn, cs) = rad(deg).sin_cos(); at(c + sn * r * k, y, cs * r * k, rad(deg), s) };
            match e.k {
                Ek::Slab => at(x, y, 0.0, 0.0, [1.0, 1.0, k * if last { 0.45 } else { 0.95 }]), Ek::Roof if last => face(pan, 0.0, [k; 3]), Ek::Roof => at(x, y, 0.0, a, [1.0, RISE / ROOF, k]), Ek::Gable => at(if e.side == 1 { l - 2.0 } else { x }, y, 0.0, a, [k, RISE / ROOF, 1.0]), Ek::Spire => at(0.0, y, 0.0, 0.0, [1.0; 3]),
                _ if e.side == 1 && z != 0.0 => face(if z > 0.0 { 60.0 } else { 120.0 }, 2.55, [1.0; 3]), _ if last => face(pan, APSE, [1.3 * k, 1.0, 1.0]), _ => at(x, y, z, a, [1.0; 3]) }
        }).collect()
    }
    /// Pièces rapportées : contreforts, portails, rosaces, cordons, horloges et pan axial du chevet ; chacune tombe avec le panneau qui la porte.
    pub fn trim(&self, s: &Scene, b: &Building, root: [f32; 12], tone: &impl Fn(usize) -> [f32; 4], v: &mut Vec<Inst>) {
        let (fh, n) = (b.fh() as f32 / 100.0, b.floors); let put = |v: &mut Vec<Inst>, name: &str, own: Option<usize>, p: [f32; 3], a: f32, k: [f32; 3]| if let Some(i) = own.filter(|i| b.elems[*i].st < 2) { v.extend(s.vary(name, b.id * 131 + i as u32, mul(root, xf(p, a, k)), tone(i)).map(|q| Inst { src: TRIM + i as u32, ..q })); };
        for (side, w) in self.walls.iter().enumerate() {
            let d = (w.1.0 - w.0.0, w.1.1 - w.0.1); let len = plan::len(d).max(0.01); let u = (d.0 / len, d.1 / len); let out = (-u.1, u.0); let a = out.0.atan2(out.1); let m = mid(w); let on = |t: f32| (m.0 + u.0 * t, m.1 + u.1 * t);
            let own = |f: u8, t: f32| { let p = on(t); let far = |i: &usize| { let e = &b.elems[*i]; plan::len((e.lx as f32 / 100.0 - p.0, e.lz as f32 / 100.0 - p.1)) }; (0..b.elems.len()).filter(|i| { let e = &b.elems[*i]; e.wall() && e.f == f && e.side as usize == side }).min_by(|i, j| far(i).total_cmp(&far(j))) };
            let party = b.free.as_ref().is_some_and(|p| p.sides[side] == plan::wall::PARTY); let props = |v: &mut Vec<Inst>, t: f32, top: u8| for f in 0..top { let p = on(t); put(v, &format!("contrefort{}", (f + 1 == top) as u8), own(f, t), [p.0, f as f32 * fh, p.1], a, [1.0, fh / 2.6, 1.0 + 0.22 * (top - 1 - f).min(3) as f32]); };
            if self.tower {
                if n > 2 { for t in [-1.0, 1.0] { props(v, t * (len / 2.0 - 0.3), n - 1); } }
                let k = len / 4.0; let door = b.elems.iter().position(|e| e.k == Ek::Door && e.side as usize == side); if door.is_some() { put(v, "portail", door, [m.0, 0.0, m.1], a, [1.0; 3]); }
                if n > 3 { put(v, "horloge", own(n - 2, 0.0), [m.0 + out.0 * 0.03, (n as f32 - 1.0) * fh - 0.95, m.1 + out.1 * 0.03], a, [k; 3]); }
                if side == 0 { for f in [1, n - 1] { put(v, "ceinture", own(f, 0.0), [0.0, f as f32 * fh, 0.0], a, [k, 1.0, k]); } } continue;
            }
            if self.fronts.contains(&side) {
                put(v, "portail", own(0, 0.0), [m.0, 0.0, m.1], a, [1.0; 3]); if n > 2 { put(v, "rose", own(n - 2, 0.0), [m.0 + out.0 * 0.02, ((n - 1) as f32 * fh + 0.35).max(5.2), m.1 + out.1 * 0.02], a, [(len / 6.0).clamp(1.0, 1.5); 3]); } if !party { for t in [-1.0, 1.0] { props(v, t * (len / 2.0 - 0.3), n); } } continue;
            }
            if b.shape == 1 { if side != 1 { let q = if side == 0 { 1.0 } else { -1.0 }; for j in 0..b.len as i32 { props(v, (j * 2 - b.len as i32) as f32 * q, n); }
                // épaulement entre la nef et le chevet, plus étroit
                let x = b.len as f32 - 2.0; for f in 0..n { let own = own(f, (x - 1.0) * q); put(v, &format!("solid_{}0", family(own.map_or(b.skin, |i| b.coat(i)))), own, [x, f as f32 * fh, q * (b.dep as f32 - 0.24)], std::f32::consts::FRAC_PI_2, [0.25, 1.0, 1.0]); } } }
            else if !party { let k = plan::panels(w.0, w.1); for i in (2..k.saturating_sub(2)).step_by(2) { let t = ((i as f32 + 0.5) / k as f32 - 0.5) * len; if own(0, t).is_some_and(|i| b.elems[i].k == Ek::Solid) { props(v, t, n); } } }
        }
        if b.shape == 1 { let k = b.dep as f32 / 3.0; put(v, &format!("croupe_{}0", Self::roof(b)), b.elems.iter().position(|e| e.k == Ek::Gable && e.side == 1), [b.len as f32 - APSE * k, n as f32 * fh, 0.0], std::f32::consts::FRAC_PI_2, [k; 3]); }
    }
}
