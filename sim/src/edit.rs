//! Pose d'objets dans l'éditeur. L'aperçu et la pose partagent les mêmes règles.
use crate::{build::{area_of, snug, Quad}, catalog::catalog, fx::*, look::*, map::*, mapgen::{grade, quarter_fits}, plan::Plan, quarter};
/// Genres propres à l'éditeur, au-delà de ceux de `map::o` : zones 100 à 102, départ, quartier `v`.
pub mod kind { pub const ZONE: i32 = 100; pub const START: i32 = 110; pub const QUARTER: i32 = 120; }
/// Demande de pose, en cm. `v` et `w` comme dans `Obj` ; pour `o::PLAN`, `v` est la nature du monument ; pour un quartier, `w` est la graine ; pour ce qui s'empile, `v` = 1 au-dessus de l'existant et `w` compte les assises en plus. Pour un bâtiment, au-delà de l'octet bas, réglages propres (0 : aucun) : `v` porte les étages << 8, la largeur `dep` (1..4) << 16 et le clocher d'église << 20 ; `w` porte le matériau + 1 << 8, le toit + 1 << 16 et les cheminées + 1 << 24.
#[derive(Clone, Copy, Debug)]
pub struct Put { pub k: i32, pub x: i32, pub y: i32, pub rot: u16, pub v: u32, pub w: u32 }
/// Assez proches pour se toucher, hors emprises réelles.
fn near(a: &Obj, b: &Obj) -> bool { (a.x - b.x).abs() < 6000 && (a.y - b.y).abs() < 6000 }
const APRON: f32 = 8.0; // raccord du terrain autour d'un monument, en mètres
fn plan<'a>(m: &'a MapData, b: &Obj) -> Option<&'a Plan> { m.plans.get(b.rot as usize).filter(|_| b.k == o::PLAN) }
/// Emprise d'un objet de la carte en tenant compte de son `Look` (notamment sa largeur `dep`).
fn box_of(m: &MapData, b: &Obj) -> Quad { area_of(b, m.look(b)) }
/// Le point (cm) est-il dans l'emprise ?
fn covers(b: &Obj, l: &Look, p: Option<&Plan>, x: i32, y: i32) -> bool { area_of(b, l).has(cm(x), cm(y)) && p.is_none_or(|p| p.has(x, y)) }
/// Assises déjà posées en ce point exact.
fn courses(m: &MapData, x: i32, y: i32) -> impl Iterator<Item = &Obj> { m.objs.iter().filter(move |q| (q.x, q.y) == (x, y) && o::tall(q.k) > 0) }
/// Bâtiment de la carte sous ce point.
pub fn under(m: &MapData, b: &Obj, x: i32, y: i32) -> bool { o::built(b.k) && covers(b, m.look(b), plan(m, b), x, y) }
/// Emprise de contact d'une roue à eau : l'arbre est selon l'axe local Z (demi-largeur 1,05 m, 2,0 m en X).
fn wheel_quad(q: &Obj, hy_cm: i32) -> Quad { Quad { x: cm(q.x), y: cm(q.y), hx: cm(200), hy: cm(hy_cm), rot: q.rot } }
/// Bâtiment modulaire rectangulaire pouvant s'accoler à une roue à eau (maison, halle, moulin/scierie/atelier du catalogue).
fn wheel_friendly(b: &Obj) -> bool {
    matches!(b.k, o::HOUSE | o::FACTORY) || b.k == o::CIVIL && catalog().get(b.v as usize).is_some_and(|m| m.block == 0)
}
/// Sur un quai ou un ponton ?
fn on_deck(m: &MapData, x: i32, y: i32) -> bool { m.objs.iter().any(|q| o::deck_prop(q.k) && area_of(q, &PLAIN).has(cm(x), cm(y))) }
impl Put {
    pub fn turn(&self) -> u8 { (self.rot.wrapping_add(8192) >> 14) as u8 }
    fn look_of(&self) -> Look {
        Look { floors: ((self.v >> 8) as u8).min(FLOORS), dep: (((self.v >> 16) & 7) as u8).min(4), skin: ((self.w >> 8) as u8).wrapping_sub(1), roof: ((self.w >> 16) as u8).wrapping_sub(1), flue: ((self.w >> 24) as u8).wrapping_sub(1), ..PLAIN.clone() }
    }
    /// Clocher accolé à l'ouest de la nef lorsque l'option clocher (bit 20 de `v`) est active.
    fn steeple(&self, b: &Obj, l: &Look) -> Option<(Obj, Look)> {
        if b.k != o::NAVE || (self.v >> 20) & 1 == 0 { return None; }
        let len = (b.v & 15 | b.v >> 3 & 16).clamp(3, LEN) as i32;
        let off = spin(b.rot, -((len + 2) * 100), 0);
        let (tx, ty) = if square(b.rot) { ((b.x + off.0) / 100 * 100, (b.y + off.1) / 100 * 100) } else { (b.x + off.0, b.y + off.1) };
        let nf = ((self.v >> 8) as u8).max(((b.v >> 4) & 7) as u8);
        let tf = nf.saturating_add(3).clamp(5, FLOORS);
        let tv = 2 | tf.min(7) << 4;
        let tl = Look { floors: if tf > 7 { tf } else { 0 }, dep: 0, skin: l.skin, roof: l.roof, flue: KEEP, faces: Default::default() };
        Some((Obj { k: o::TOWER, x: tx, y: ty, rot: b.rot, v: tv, w: b.w }, tl))
    }
    fn obj(&self) -> (Obj, Option<Plan>) {
        let k = self.k as u8; let cap = if o::built(k) { self.rot } else { self.turn() as u16 * 16384 }; let (x, y) = if square(cap) { (self.x / 100 * 100, self.y / 100 * 100) } else { (self.x, self.y) };
        if k == o::PLAN { let (x, y) = (self.x / 100 * 100, self.y / 100 * 100); let p = Plan::special(self.v as u8, x, y, self.rot); let (v, w) = p.half(); return (Obj { k, x, y, rot: 0, v, w }, Some(p)); }
        (if o::built(k) { Obj { k, x, y, rot: cap, v: self.v as u8, w: self.w as u8 } } else { Obj { k, x: self.x, y: self.y, rot: if k == o::BRIDGE { cap } else { self.rot }, v: self.v as u8, w: self.w as u8 } }, None)
    }
    fn built_fits(&self, m: &MapData, b: &Obj, l: &Look, p: Option<&Plan>) -> bool {
        let a = area_of(b, l); let f = a.foot(); let cells = || p.map_or_else(|| a.cells(), Plan::cells);
        if f[0] < 2 || f[1] < 2 || f[2] > m.w - 2 || f[3] > m.h - 2 { return false; }
        if let Some(p) = p { if m.plans.len() > 3990 || p.cells().iter().any(|c| matches!(m.ground[(c.1 * m.w + c.0) as usize], g::DEEP | g::FORD)) || m.starts.iter().any(|s| p.has(s.0, s.1)) || m.zones.iter().any(|z| p.has(z.x, z.y)) { return false; } }
        // Évite de recouvrir le cœur d'une roue à eau tout en permettant le collage franc à son arbre.
        if m.objs.iter().filter(|q| o::WHEELS.contains(&q.k) && near(b, q)).any(|q| a.hits(&wheel_quad(q, 85))) { return false; }
        !m.objs.iter().filter(|q| o::built(q.k) || q.k == o::BRIDGE && b.k != o::BRIDGE).filter(|q| p.is_some() || q.k == o::PLAN || near(b, q)).any(|q| { let r = plan(m, q); a.hits(&box_of(m, q)) && (p.is_none() && r.is_none() || cells().iter().any(|c| covers(q, m.look(q), r, c.0 * 100 + 50, c.1 * 100 + 50))) })
    }
    /// La pose est-elle possible ?
    pub fn fits(&self, m: &MapData) -> bool {
        let (x, y) = (self.x, self.y); if x < 200 || y < 200 || x > m.w * 100 - 200 || y > m.h * 100 - 200 || m.objs.len() > OBJS - 5000 { return false; }
        match self.k { kind::QUARTER => return quarter_fits(m, self.v as usize, x / 100, y / 100, self.turn()), kind::START => return true, kind::ZONE.. => return m.zones.len() < 72, _ => {} }
        let (b, p) = self.obj();
        if o::WHEELS.contains(&b.k) {
            return [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|d| m.hv(x / 100 + d.0, y / 100 + d.1) <= m.water_at(cm(x) + d.0 * M, cm(y) + d.1 * M) - 25)
                && !m.objs.iter().any(|q| o::WHEELS.contains(&q.k) && (q.x - x).abs() < 400 && (q.y - y).abs() < 400 || under(m, q, x, y));
        }
        if o::PORTS.contains(&b.k) {
            return match b.k {
                o::BARGE | o::BUOY => {
                    let r = if b.k == o::BARGE { 2 } else { 1 };
                    [(0, 0), (r, 0), (-r, 0), (0, r), (0, -r)].iter().all(|d| m.hv(x / 100 + d.0, y / 100 + d.1) <= m.water_at(cm(x) + d.0 * M, cm(y) + d.1 * M) - 20)
                        && !m.objs.iter().any(|q| (o::BARGE == q.k || o::BUOY == q.k || o::WHEELS.contains(&q.k)) && (q.x - x).abs() < (if b.k == o::BARGE { 350 } else { 150 }) && (q.y - y).abs() < (if b.k == o::BARGE { 350 } else { 150 }) || under(m, q, x, y))
                }
                o::QUAY | o::PIER => {
                    let a = area_of(&b, &PLAIN);
                    !m.objs.iter().filter(|q| o::built(q.k) || o::deck_prop(q.k)).filter(|q| near(&b, q)).any(|q| a.hits(&box_of(m, q)))
                }
                _ => {
                    let dry = m.hv(x / 100, y / 100) > m.water_at(cm(x), cm(y)) - 15 || on_deck(m, x, y);
                    let gap = if b.k == o::BOLLARD { 65 } else if b.k == o::CARGO { 140 } else { 220 };
                    dry && !m.objs.iter().any(|q| (o::PORTS.contains(&q.k) && !o::deck_prop(q.k) || q.k < o::HOUSE) && (q.x - x).abs() < gap && (q.y - y).abs() < gap || under(m, q, x, y))
                }
            };
        }
        if o::is_tree(b.k) {
            return !m.objs.iter().any(|q| (q.k < o::HOUSE || o::is_tree(q.k)) && (q.x - x).abs() < 70 && (q.y - y).abs() < 70 || under(m, q, x, y));
        }
        if !o::built(b.k) && b.k != o::BRIDGE { return b.k > o::HOUSE || (o::tall(b.k) == 0 || courses(m, x, y).count() + (self.w as usize) < o::ROWS) && !m.objs.iter().any(|q| (q.k < o::HOUSE || o::is_tree(q.k)) && !(self.v == 1 && o::tall(b.k) > 0 && o::tall(q.k) > 0 && (q.x, q.y) == (x, y)) && (q.x - x).abs() < 70 && (q.y - y).abs() < 70 || under(m, q, x, y)); }
        let l = self.look_of();
        if !self.built_fits(m, &b, &l, p.as_ref()) { return false; }
        if let Some((tb, tl)) = self.steeple(&b, &l) { return self.built_fits(m, &tb, &tl, None); }
        true
    }
    /// La même pose, collée aux bâtiments voisins, aux roues à eau, aux quais/pontons, ou sur le mur visé pour ce qui s'empile.
    pub fn snug(mut self, m: &MapData) -> Self {
        if self.k == o::PLAN as i32 || !(0..kind::ZONE).contains(&self.k) { return self; }
        let ku = self.k as u8;
        if o::tall(ku) > 0 { // même direction à 30° près, ou centre visé
            let on = |q: &&Obj| { let (x, y) = spin(q.rot.wrapping_neg(), self.x - q.x, self.y - q.y); let d = adiff(self.rot, q.rot); x.abs() < 60 && y.abs() < if d.min(32768 - d) < 5461 { 105 } else { 60 } };
            if let Some(q) = m.objs.iter().filter(|q| o::tall(q.k) > 0).filter(on).min_by_key(|q| d2(q.x, q.y, self.x, self.y)) { (self.x, self.y, self.rot, self.v) = (q.x, q.y, q.rot, 1); } return self;
        }
        // Collage d'un quai ou ponton contre un autre quai/ponton
        if o::deck_prop(ku) {
            let b = self.obj().0;
            let l: Vec<_> = m.objs.iter().filter(|q| o::deck_prop(q.k) && near(&b, q)).map(|q| (area_of(q, &PLAIN), None)).collect();
            if l.is_empty() { return self; }
            let to = |x: i32, y: i32| Put { x: self.x + (x * 100 + M / 2).div_euclid(M), y: self.y + (y * 100 + M / 2).div_euclid(M), ..self };
            let (x, y) = snug(&area_of(&b, &PLAIN), &l, 0, |x, y| to(x, y).fits(m)); return to(x, y);
        }
        // Collage d'une roue à eau contre un bâtiment adapté en bord de rivière
        if o::WHEELS.contains(&ku) {
            let best = m.objs.iter().filter(|q| wheel_friendly(q) && (q.x - self.x).abs() < 1200 && (q.y - self.y).abs() < 1200).min_by_key(|q| d2(q.x, q.y, self.x, self.y));
            if let Some(q) = best {
                let bq = box_of(m, q);
                let (lx, ly) = spin(q.rot.wrapping_neg(), cm(self.x) - bq.x, cm(self.y) - bq.y);
                let hy = cm(105);
                // Choisit la face la plus proche : mur long (±hy) -> axe Z perpendiculaire (rot = q.rot), ou pignon (±hx) -> rot = q.rot + 90°
                let candidates = [
                    (q.rot, lx.clamp(-(bq.hx - cm(160)).max(0), (bq.hx - cm(160)).max(0)), if ly >= 0 { bq.hy + hy } else { -(bq.hy + hy) }),
                    (q.rot.wrapping_add(16384), if lx >= 0 { bq.hx + hy } else { -(bq.hx + hy) }, ly.clamp(-(bq.hy - cm(160)).max(0), (bq.hy - cm(160)).max(0))),
                ];
                let mut best_cand: Option<(i64, Put)> = None;
                for (rot, ox, oy) in candidates {
                    let (wx, wy) = spin(q.rot, ox, oy);
                    let p = Put { x: ((bq.x + wx) * 100 / M), y: ((bq.y + wy) * 100 / M), rot, ..self };
                    let dd = d2(p.x, p.y, self.x, self.y);
                    if dd < 450 * 450 && p.fits(m) && best_cand.as_ref().is_none_or(|b| dd < b.0) { best_cand = Some((dd, p)); }
                }
                if let Some((_, p)) = best_cand { return p; }
            }
            return self;
        }
        if !o::built(ku) { return self; }
        let b0 = self.obj().0; let lk = self.look_of();
        // Si un bâtiment adapté est approché d'une roue à eau, on aligne son cap sur la roue et on colle sa façade sur l'extrémité de l'arbre.
        if wheel_friendly(&b0) {
            if let Some(w) = m.objs.iter().filter(|q| o::WHEELS.contains(&q.k) && near(&b0, q)).min_by_key(|q| d2(q.x, q.y, self.x, self.y)) {
                let bq0 = area_of(&b0, &lk);
                let reach = (bq0.hx.max(bq0.hy) * 100 / M) + 420;
                if (w.x - self.x).abs() < reach && (w.y - self.y).abs() < reach {
                    // Quart de tour le plus proche de l'orientation choisie par le joueur, dans le repère de la roue
                    let rel = self.rot.wrapping_sub(w.rot);
                    let qturn = (rel.wrapping_add(8192) >> 14) as u16 * 16384;
                    let arot = w.rot.wrapping_add(qturn);
                    let aligned = Put { rot: arot, ..self };
                    let ab = aligned.obj().0;
                    let abq = area_of(&ab, &lk);
                    let (lx, ly) = spin(w.rot.wrapping_neg(), cm(self.x) - cm(w.x), cm(self.y) - cm(w.y));
                    let b_half_z = if (qturn & 16384) == 0 { abq.hy } else { abq.hx };
                    // Pour la roue de pressoir (33), la plate-forme est en +Z : on colle le bâtiment côté -Z.
                    let sgn = if w.k == o::WHEEL + 2 { -1 } else if ly >= 0 { 1 } else { -1 };
                    let target_y = sgn * (cm(105) + b_half_z);
                    let (wx, wy) = spin(w.rot, lx.clamp(-abq.hx, abq.hx), target_y);
                    let p = Put { x: w.x + (wx * 100 / M), y: w.y + (wy * 100 / M), rot: arot, ..self };
                    if p.fits(m) { return p; }
                }
            }
        }
        let b = self.obj().0;
        let l: Vec<_> = m.objs.iter().filter(|q| q.k == o::PLAN || o::built(q.k) && near(&b, q)).map(|q| (box_of(m, q), plan(m, q))).collect();
        let to = |x: i32, y: i32| { let at = |v: i32, d: i32| if square(self.rot) { (v / 100 + d / M) * 100 + 50 } else { v + (d * 100 + M / 2).div_euclid(M) }; Put { x: at(self.x, x), y: at(self.y, y), ..self } };
        let (x, y) = snug(&area_of(&b, &lk), &l, 0, |x, y| to(x, y).fits(m)); to(x, y)
    }
    /// Hauteur (cm) de l'existant sous ce qui s'empile.
    pub fn lift(&self, m: &MapData) -> i32 { if self.v != 1 || !(0..kind::ZONE).contains(&self.k) || o::tall(self.k as u8) == 0 { return 0; } courses(m, self.x, self.y).map(|q| o::tall(q.k)).sum() }
    fn place_box(m: &mut MapData, b: Obj, l: Look) {
        let a = area_of(&b, &l); let f = a.foot(); let h = m.hv(b.x / 100, b.y / 100).max(WATER + 30);
        m.objs.retain(|q| o::built(q.k) || q.k == o::BRIDGE || o::WHEELS.contains(&q.k) || o::deck_prop(q.k) || !covers(&b, &l, None, q.x, q.y));
        m.looks.remove(&(b.x, b.y)); if l != PLAIN { m.looks.insert((b.x, b.y), l); }
        let wheels: Vec<(i32, i32)> = m.objs.iter().filter(|q| o::WHEELS.contains(&q.k) && near(&b, q)).map(|q| (q.x, q.y)).collect();
        let (a_g, near_b): (_, Vec<_>) = (a.grow(M * 3 / 2), m.objs.iter().filter(|q| o::built(q.k)).map(|q| box_of(m, q).grow(M / 2)).filter(|g| g.hits(&a.grow(M * 3 / 2))).collect());
        for j in f[1] - 2..=f[3] + 2 { for i in f[0] - 2..=f[2] + 2 {
            if i < 0 || j < 0 || i > m.w || j > m.h || !a_g.has(i * M, j * M) || near_b.iter().any(|g| g.has(i * M, j * M)) { continue; }
            let idx = (j * (m.w + 1) + i) as usize;
            // Préserve le lit de la rivière sous/autour des roues à eau et de l'eau profonde hors emprise.
            let near_wheel = wheels.iter().any(|&(wx, wy)| (i * 100 - wx).abs() < 260 && (j * 100 - wy).abs() < 260);
            if near_wheel || (m.height[idx] as i32 <= WATER - 15 && !a.has(i * M, j * M)) { continue; }
            m.height[idx] = h as i16;
        } }
        m.objs.push(b);
    }
    /// Pose l'objet si c'est possible ; un bâtiment aplanit son terrain et écarte ce qui s'y trouvait.
    pub fn add(&self, m: &mut MapData) -> bool {
        if !self.fits(m) { return false; } let (x, y) = (self.x, self.y);
        match self.k {
            kind::QUARTER => { let mut occ = vec![false; m.ground.len()]; quarter::level(m, self.v as usize, (x / 100, y / 100), self.turn(), i32::MAX); quarter::lay(m, &mut occ, &mut Rng(self.w as u64), self.v as usize, (x / 100, y / 100), 0.0, self.turn()); return true; }
            kind::START => { if m.starts.len() >= 8 { m.starts.remove(0); } m.starts.push((x, y)); return true; }
            kind::ZONE.. => { m.zones.push(ZoneDef { k: (self.k - kind::ZONE) as u8, x, y }); return true; } _ => {} }
        let (b, p) = self.obj(); if o::tall(b.k) > 0 { for i in 0..=self.w { m.objs.push(Obj { v: (self.v == 1 || i > 0) as u8, w: 0, ..b.clone() }); } return true; } if !o::built(b.k) { m.objs.push(b); return true; }
        let l = self.look_of();
        let Some(mut p) = p else {
            let st = self.steeple(&b, &l);
            Self::place_box(m, b, l);
            if let Some((tb, tl)) = st { Self::place_box(m, tb, tl); }
            return true;
        };
        let a = area_of(&b, &l); let f = a.foot(); let h = m.hv(b.x / 100, b.y / 100); m.objs.retain(|q| o::built(q.k) || q.k == o::BRIDGE || o::WHEELS.contains(&q.k) || !covers(&b, &l, Some(&p), q.x, q.y));
        m.looks.remove(&(b.x, b.y)); if l != PLAIN { m.looks.insert((b.x, b.y), l); }
        p.z = h as i16; let r = APRON as i32; let shape = p.raise(0); let near: Vec<Obj> = m.objs.iter().filter(|q| { let g = box_of(m, q).foot(); o::built(q.k) && g[0] < f[2] + r && f[0] - r < g[2] && g[1] < f[3] + r && f[1] - r < g[3] }).cloned().collect();
        for j in (f[1] - r).max(0)..=(f[3] + r).min(m.h) { for i in (f[0] - r).max(0)..=(f[2] + r).min(m.w) {
            let d = if p.has(i * 100, j * 100) { 0.0 } else { let e = shape.edge(i * M, j * M); dist(e.0, e.1, i * M, j * M) as f32 / M as f32 }; let c = (j * (m.w + 1) + i) as usize; let z = m.height[c] as i32;
            if d > 1.5 && (z < WATER + 60 || near.iter().any(|q| box_of(m, q).grow(M / 2).has(i * M, j * M))) { continue; } let t = ((d - 1.5) / (APRON - 1.5)).clamp(0.0, 1.0); m.height[c] = (h as f32 + (z - h) as f32 * t * t * (3.0 - 2.0 * t)) as i16;
        } }
        for (x, y) in p.cells() { m.ground[(y * m.w + x) as usize] = g::COBBLE; } m.add_plan(p); true
    }
}
// ---------------------------------------------------------------- routes
/// Aucun bâtiment sur la chaussée ni ses abords.
pub fn road_fits(m: &MapData, r: &Road) -> bool {
    let e = r.edge() + 0.3; let l = r.line(0.5); if m.roads.len() > 7900 || l.iter().any(|p| p.0 < 0.0 || p.1 < 0.0 || p.0 > m.w as f32 || p.1 > m.h as f32) { return false; }
    let b = l.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p.0 - e), b[1].min(p.1 - e), b[2].max(p.0 + e), b[3].max(p.1 + e)]);
    !m.objs.iter().filter(|q| o::built(q.k)).any(|q| { let a = box_of(m, q); let f = a.foot().map(|v| v as f32); let p = plan(m, q); let far = |x: f32, y: f32| { let (u, v) = spin(a.rot.wrapping_neg(), (x * M as f32) as i32 - a.x, (y * M as f32) as i32 - a.y); let d = |u: i32, h: i32| (u.abs() - h).max(0) as f32 / M as f32; d(u, a.hx).hypot(d(v, a.hy)) }; f[0] < b[2] && b[0] < f[2] && f[1] < b[3] && b[1] < f[3] && l.iter().any(|c| far(c.0, c.1) < e && p.is_none_or(|p| (0..12).any(|a| { let t = a as f32 * 0.5236; p.has(((c.0 + e * t.cos()) * 100.0) as i32, ((c.1 + e * t.sin()) * 100.0) as i32) }))) })
}
/// Trace une route : terrain nivelé sauf sous les bâtiments, végétation et mobilier écartés de la chaussée.
pub fn road(m: &mut MapData, k: u8, half: f32, kerb: bool, mark: u8, pts: &[(f32, f32)]) -> bool {
    let Some(r) = Road::draw(k, half, kerb, pts).map(|r| r.with_mark(mark)).filter(|r| road_fits(m, r)) else { return false }; let l = r.line(0.5); let w = m.w + 1;
    let kept: Vec<(usize, i16)> = m.objs.iter().filter(|q| o::built(q.k)).map(|q| box_of(m, q).foot()).flat_map(|f| (f[1]..=f[3]).flat_map(move |j| (f[0]..=f[2]).map(move |i| (i, j)))).filter(|c| c.0 >= 0 && c.1 >= 0 && c.0 < w && c.1 <= m.h).map(|c| { let i = (c.1 * w + c.0) as usize; (i, m.height[i]) }).collect();
    grade(m, &l, r.edge() - 1.0, true); for (i, h) in kept { m.height[i] = h; }
    let mut on = std::collections::HashSet::new(); let e = r.edge(); for p in &l { for y in (p.1 - e) as i32..=(p.1 + e) as i32 { for x in (p.0 - e) as i32..=(p.0 + e) as i32 { if (x as f32 + 0.5 - p.0).hypot(y as f32 + 0.5 - p.1) < half + 0.7 { on.insert((x, y)); } } } }
    m.objs.retain(|q| o::built(q.k) || matches!(q.k, o::BRIDGE | o::RAIL) || o::WHEELS.contains(&q.k) || o::deck_prop(q.k) || !on.contains(&(q.x / 100, q.y / 100))); m.pave(r);
    let b = l.iter().fold([i32::MAX, i32::MAX, 0, 0], |b, p| [b[0].min(p.0 as i32), b[1].min(p.1 as i32), b[2].max(p.0 as i32), b[3].max(p.1 as i32)]); m.roll(b[0] - 9, b[1] - 9, b[2] + 9, b[3] + 9); true
}
/// Point le plus proche sur l'axe d'une route, à moins de `r` mètres.
pub fn road_near(m: &MapData, x: f32, y: f32, r: f32) -> Option<(f32, f32)> { let d = |p: &(f32, f32)| (p.0 - x).hypot(p.1 - y); m.roads.iter().filter(|q| q.pts.iter().any(|p| d(&(p.0 as f32 / 100.0, p.1 as f32 / 100.0)) < r + 12.0)).flat_map(|q| q.line(1.0)).filter(|p| d(p) < r).min_by(|a, b| d(a).total_cmp(&d(b))) }
/// Efface les routes à moins de `r` mètres ; leur sol redevient de l'herbe, sauf sous les routes voisines.
pub fn unroad(m: &mut MapData, x: f32, y: f32, r: f32) {
    let far = |a: f32, b: f32| (a - x).hypot(b - y) > r; let gone: Vec<(f32, f32, f32)> = m.roads.iter().filter(|q| q.pts.iter().any(|p| !{ let (a, b) = (p.0 as f32 / 100.0, p.1 as f32 / 100.0); (a - x).hypot(b - y) > r + 12.0 })).flat_map(|q| { let e = q.edge(); q.line(0.5).into_iter().filter(|p| !far(p.0, p.1)).map(move |p| (p.0, p.1, e)) }).collect(); if gone.is_empty() { return; }
    for (a, b, e) in gone { for j in (b - e) as i32..=(b + e) as i32 { for i in (a - e) as i32..=(a + e) as i32 { if i >= 0 && j >= 0 && i < m.w && j < m.h && (i as f32 + 0.5 - a).hypot(j as f32 + 0.5 - b) < e { let c = &mut m.ground[(j * m.w + i) as usize]; if g::hard(*c) { *c = g::GRASS; } } } } }
    m.cut_roads(far); let (near, rest): (Vec<Road>, Vec<Road>) = std::mem::take(&mut m.roads).into_iter().partition(|q| q.pts.iter().any(|p| (p.0 as f32 / 100.0 - x).hypot(p.1 as f32 / 100.0 - y) < r + 20.0)); m.roads = rest; for q in near { m.pave(q); }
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
    #[test] fn routes() {
        let mut m = MapData::blank("r", 192, 192); for (i, h) in m.height.iter_mut().enumerate() { *h = ((i % 193) as f32 / 9.0).sin().mul_add(150.0, 200.0) as i16; } for x in [50, 90] { m.objs.push(Obj { k: 0, x: x * 100, y: 9600, rot: 0, v: 0, w: 0 }); } let l = [(20.0, 96.0), (100.0, 96.0), (170.0, 120.0)];
        assert!(road(&mut m, 0, 3.0, true, 1, &l)); assert_eq!(m.roads.len(), 1); let soil = |m: &MapData, x: i32, y: i32| m.ground[(y * 192 + x) as usize]; assert_eq!((soil(&m, 60, 96), soil(&m, 60, 99), soil(&m, 60, 103)), (g::TAR, g::COBBLE, g::GRASS)); assert_eq!(m.objs.len(), 0, "arbres écartés"); assert!((30..160).all(|x| (m.hv(x, 96) - m.hv(x + 1, 96)).abs() <= 40), "pente");
        let q = road_near(&m, 60.0, 99.0, 6.0).unwrap(); assert!((q.1 - 96.0).abs() < 0.6); assert!(road_near(&m, 60.0, 140.0, 6.0).is_none()); assert!(MapData::from_bytes(&m.to_bytes()).unwrap().roads == m.roads);
        assert!(at(o::HOUSE, 64, 40, 0, 5 | 2 << 4).add(&mut m)); let n = m.roads.len(); assert!(!road(&mut m, 2, 2.5, false, 0, &[(64.0, 20.0), (64.0, 60.0)]), "maison sur le tracé"); assert_eq!(m.roads.len(), n);
        unroad(&mut m, 60.0, 96.0, 10.0); assert_eq!((m.roads.len(), soil(&m, 60, 96), soil(&m, 90, 96)), (2, g::GRASS, g::TAR)); assert!(m.roads.iter().all(|r| r.line(1.0).iter().all(|p| (p.0 - 60.0).hypot(p.1 - 96.0) > 9.0)));
    }
    #[test] fn collage() {
        let h = |x, y, rot| at(o::HOUSE, x, y, rot, 5 | 2 << 4); let mut m = MapData::blank("c", 128, 128); assert!(h(64, 64, 0).add(&mut m)); // emprise [59, 61, 69, 67]
        let go = |m: &MapData, p: Put| { let q = p.snug(m); (q.x / 100, q.y / 100) };
        assert_eq!(go(&m, h(76, 65, 0)), (74, 64), "écart et décalage repris"); assert_eq!(go(&m, h(72, 63, 0)), (74, 64), "chevauchement"); assert_eq!(go(&m, h(66, 72, 0)), (64, 70), "dos à dos"); assert_eq!(go(&m, h(90, 64, 0)), (90, 64), "trop loin"); assert_eq!(go(&m, h(74, 69, 16384)), (72, 66), "tournée, façades au même nu");
        assert_eq!(go(&m, at(o::WIRE, 71, 64, 0, 0)), (71, 64)); assert!(h(74, 64, 0).add(&mut m)); let p = h(80, 71, 0).snug(&m); assert!(p.fits(&m) && p.y / 100 == 70, "{p:?}");
        // contre un monument de biais : au contact, sans chevaucher
        let mut m = MapData::blank("c", 192, 192); assert!(at(o::PLAN, 96, 96, 5000, BASILICA).add(&mut m)); let c = m.plans[0].cells(); let top = c.iter().filter(|c| (91..101).contains(&c.0)).map(|c| c.1).max().unwrap() + 1; let p = h(96, top + 6, 0).snug(&m); assert!(p.fits(&m) && !Put { y: p.y - 100, ..p }.fits(&m), "{p:?} {top}");
    }
    #[test] fn au_degre() {
        for deg in 1..90 {
            let rot = (deg * 65536 / 360) as u16; let h = |x: i32, y: i32, rot| Put { x, y, ..at(o::HOUSE, 0, 0, rot, 5 | 2 << 4) }; let mut m = MapData::blank("d", 128, 128); assert!(h(6437, 6412, rot).add(&mut m)); assert!(m.objs[0].rot == rot && m.objs[0].x == 6437);
            // contre sa voisine de même cap : façades au même nu, sans jeu ni recouvrement, en long comme en profondeur
            for (a, b, wide) in [(1130, 90, 1000), (-1130, -90, 1000), (60, 700, 600), (60, -700, 600)] {
                let (dx, dy) = spin(rot, a, b); let p = h(6437 + dx, 6412 + dy, rot).snug(&m); let q = spin(rot.wrapping_neg(), p.x - 6437, p.y - 6412); let (long, side) = if wide == 1000 { q } else { (q.1, q.0) };
                assert!(p.fits(&m) && (long.abs() - wide).abs() < 4 && side.abs() < 4, "{deg}° : {q:?}"); let (ux, uy) = spin(rot, if wide == 1000 { a.signum() * 20 } else { 0 }, if wide == 1000 { 0 } else { b.signum() * 20 }); assert!(!h(p.x - ux, p.y - uy, rot).fits(&m), "{deg}°");
            }
            let p = h(7350, 6450, 0).snug(&m); assert!(p.fits(&m) && p.x < 7700, "droite contre une maison de biais, {deg}° : {p:?}"); assert!(p.add(&mut m));
            let q = MapData::from_bytes(&m.to_bytes()).unwrap(); let w = World::new(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, q); let b = &w.buildings[0]; let n = b.cells().len(); assert!((52..=68).contains(&n), "{deg}° : {n} cases"); assert!(b.cells().iter().all(|c| !w.nav.free(0, c.0 * M, c.1 * M)));
            for i in 0..b.elems.len() { let e = b.elem_pos(i); assert!(b.area().grow(M / 4).has(e.0, e.1)); if matches!(b.elems[i].k, crate::build::Ek::Window) { let (d, o) = (b.post_pos(i), polar(b.post_dir(i), M)); assert!(b.area().has(d.0, d.1) && !b.area().has(d.0 + o.0, d.1 + o.1), "poste tourné vers l'extérieur"); } }
        }
    }
    #[test] fn empilement() {
        let mut m = MapData::blank("e", 128, 128); let wall = |k, x, y, deg: i32, w| Put { x, y, rot: (deg * 65536 / 360) as u16, w, ..at(k, 0, 0, 0, 0) }; assert!(wall(o::WALL, 6400, 6400, 90, 1).add(&mut m)); assert_eq!(m.objs.len(), 2);
        let p = wall(o::FENCE, 6480, 6420, 262, 0).snug(&m); assert_eq!((p.x, p.y, p.rot, p.v, p.lift(&m)), (6400, 6400, 16384, 1, 170)); assert!(p.add(&mut m)); assert_eq!(p.lift(&m), 275);
        assert_eq!(wall(o::WALL, 6480, 6400, 0, 0).snug(&m).v, 0, "une clôture qui croise un mur reste au sol"); assert_eq!(wall(o::WALL, 6430, 6400, 0, 0).snug(&m).v, 1, "centre visé"); assert_eq!(wall(o::WIRE, 6400, 6400, 90, 0).snug(&m).v, 0);
        assert!(!wall(o::WALL, 6400, 6400, 90, 9).snug(&m).fits(&m) && wall(o::WALL, 6400, 6400, 90, 8).snug(&m).fits(&m), "douze assises au plus");
        let w = World::new(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, MapData::from_bytes(&m.to_bytes()).unwrap()); assert_eq!(w.props.len(), 1); assert_eq!(w.props[0].rows().collect::<Vec<_>>(), [o::WALL, o::FENCE]);
    }
    #[test] fn mitoyens_en_pente() { let mut m = MapData::blank("p", 128, 128); for (i, h) in m.height.iter_mut().enumerate() { *h = (i % 129) as i16 * 10; } for x in [64, 74] { assert!(at(o::HOUSE, x, 64, 0, 5 | 2 << 4).add(&mut m)); } assert!((61..=67).all(|y| (59..=69).all(|x| m.hv(x, y) == 640)) && m.hv(74, 64) == 740); }
    #[test] fn regles() {
        let mut m = MapData::blank("r", 128, 128); assert!(at(o::HOUSE, 64, 64, 0, 5 | 2 << 4).add(&mut m)); assert!(!at(o::HOUSE, 72, 64, 0, 5).fits(&m)); assert!(at(o::HOUSE, 72, 64, 16384, 5).fits(&m), "tournée, elle tient"); assert!(!at(o::WIRE, 64, 64, 0, 0).fits(&m)); assert!(!at(o::BRIDGE, 64, 70, 16384, 3).fits(&m)); assert!(at(o::BRIDGE, 64, 100, 0, 3).add(&mut m) && !at(o::HOUSE, 69, 100, 0, 3).fits(&m)); assert!(under(&m, &m.objs[0], 6800, 6400) && !under(&m, &m.objs[0], 7000, 6400));
    }
    #[test] fn roues_a_eau() {
        let mut m = MapData::blank("e", 128, 128); let w = |x| at(o::WHEEL, x, 64, 5000, 0); assert!(!w(64).fits(&m), "à sec"); for y in 0..=128 { for x in 60..80 { m.height[y * 129 + x] = -260; } }
        assert!(w(66).add(&mut m) && !w(68).fits(&m) && w(72).fits(&m) && !w(60).fits(&m)); let q = MapData::from_bytes(&m.to_bytes()).unwrap(); let w = World::new(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, q); assert_eq!((w.props.len(), w.props[0].k, w.props[0].rot), (1, o::WHEEL, 5000));
    }
}
