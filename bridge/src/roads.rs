//! Rubans des routes : maillages posés sur le terrain par `road.gdshader`, découpés en tuiles pour l'affichage.
use godot::prelude::*;
use sim::map::{Road, WALK};
use std::collections::{BTreeMap, HashMap};
const TILE: f32 = 128.0; const EDGE: f32 = 0.45; // bord effrité, au-delà de la chaussée
/// UV : écart à l'axe et abscisse, m ; UV2 : direction de l'écart ; couleur : surface / 2, demi-largeur / 8, trottoirs, opacité.
#[derive(Default)]
struct Mesh { at: Vec<Vector3>, uv: Vec<Vector2>, dir: Vec<Vector2>, col: Vec<Color>, idx: Vec<i32> }
impl Mesh {
    fn arrays(self) -> VarArray {
        let mut a = VarArray::new(); a.resize(13, &Variant::nil()); let l = |v: &[Vector2]| PackedVector2Array::from(v).to_variant();
        a.set(0, &PackedVector3Array::from(self.at.as_slice()).to_variant()); a.set(3, &PackedColorArray::from(self.col.as_slice()).to_variant()); a.set(4, &l(&self.uv)); a.set(5, &l(&self.dir)); a.set(12, &PackedInt32Array::from(self.idx.as_slice()).to_variant()); a
    }
}
/// Chaussées par cases de 8 m, pour savoir si un point est sur une autre route.
struct Near(HashMap<(i32, i32), Vec<(usize, f32, f32, f32)>>);
impl Near {
    fn new(l: &[(&Road, Vec<(f32, f32)>)]) -> Self { let mut m: HashMap<_, Vec<_>> = HashMap::new(); for (i, (r, p)) in l.iter().enumerate() { for q in p { m.entry(((q.0 / 8.0) as i32, (q.1 / 8.0) as i32)).or_default().push((i, q.0, q.1, r.half())); } } Self(m) }
    fn on(&self, i: usize, x: f32, y: f32) -> bool { let (a, b) = ((x / 8.0) as i32, (y / 8.0) as i32); (-1..=1).any(|d| (-1..=1).any(|e| self.0.get(&(a + d, b + e)).is_some_and(|v| v.iter().any(|q| q.0 != i && (q.1 - x).hypot(q.2 - y) < q.3 + 0.2)))) }
}
/// Tableaux de surface, un jeu par tuile. Macadam dessous, puis pavés, puis goudron.
pub fn parts(roads: &[Road]) -> Vec<VarArray> {
    let mut l: Vec<(&Road, Vec<(f32, f32)>)> = roads.iter().map(|r| (r, r.line(0.7))).collect(); l.sort_by_key(|r| std::cmp::Reverse(r.0.k)); let near = Near::new(&l); let mut out: BTreeMap<(i32, i32), Mesh> = BTreeMap::new();
    for (i, (r, line)) in l.iter().enumerate() {
        let h = r.half(); let n = line.len(); let mut p = line.clone(); let dir = |a: (f32, f32), b: (f32, f32)| { let d = (b.0 - a.0, b.1 - a.1); let l = d.0.hypot(d.1).max(1e-3); (d.0 / l, d.1 / l) };
        // Une extrémité posée sur une autre route s'y prolonge ; toutes s'effacent en frange.
        let (a, b) = (dir(p[1], p[0]), dir(p[n - 2], p[n - 1])); let joint = [near.on(i, p[0].0, p[0].1), near.on(i, p[n - 1].0, p[n - 1].1)]; if joint[1] { p.push((p[n - 1].0 + b.0 * h * 1.3, p[n - 1].1 + b.1 * h * 1.3)); } if joint[0] { p.insert(0, (p[0].0 + a.0 * h * 1.3, p[0].1 + a.1 * h * 1.3)); } let n = p.len();
        let e = h + EDGE; let k = (e * 2.0 / 0.9).ceil() as i32;
        // Chaque bande liste (u en m, hauteur locale y en m) ; les trottoirs s'élèvent de 16 cm avec bordure chanfreinée et retombée douce côté champ.
        let mut strips: Vec<Vec<(f32, f32)>> = vec![(0..=k).map(|j| (e * (2.0 * j as f32 / k as f32 - 1.0), 0.0)).collect()];
        if r.kerb {
            let w = h + WALK + 0.16;
            let right = vec![(h, 0.0), (h + 0.04, 0.16), (h + 0.16, 0.165), (h + WALK * 0.55, 0.175), (h + WALK - 0.10, 0.16), (w, 0.0)];
            let left: Vec<(f32, f32)> = right.iter().rev().map(|&(u, y)| (-u, y)).collect();
            let road: Vec<(f32, f32)> = strips.remove(0).into_iter().map(|(u, _)| (u * h / e, 0.0)).collect();
            strips = vec![left, road, right];
        }
        let flags = ((r.kerb as u8) | ((r.mark.min(5)) << 1)) as f32 / 15.0;
        for (s, cols) in strips.iter().enumerate() {
            let walk = r.kerb && s != 1; let mut v = 0.0; let mut last: Option<((i32, i32), i32)> = None;
            for j in 0..n {
                let q = p[j]; let t = dir(p[j.saturating_sub(1)], p[(j + 1).min(n - 1)]); let nrm = (-t.1, t.0); if j > 0 { v += (q.0 - p[j - 1].0).hypot(q.1 - p[j - 1].1); }
                let free = j == 0 || j == n - 1;
                let ring = |m: &mut Mesh| -> i32 {
                    let at = m.at.len() as i32;
                    let on_cross = walk && cols.iter().any(|&(u, _)| near.on(i, q.0 + nrm.0 * u, q.1 + nrm.1 * u));
                    for &(u, lift) in cols {
                        let (x, y) = (q.0 + nrm.0 * u, q.1 + nrm.1 * u);
                        let hide = free || walk && near.on(i, x, y);
                        let h_y = if hide || on_cross { 0.0 } else { lift };
                        m.at.push(Vector3::new(x, h_y, y)); m.uv.push(Vector2::new(u, v)); m.dir.push(Vector2::new(nrm.0, nrm.1));
                        m.col.push(Color::from_rgba(r.k as f32 / 2.0, h / 8.0, flags, if hide { 0.0 } else { 1.0 }));
                    } at
                };
                let key = ((q.0 / TILE) as i32, (q.1 / TILE) as i32); let m = out.entry(key).or_default(); let at = ring(m); let c = cols.len() as i32;
                let from = match last { Some((k, a)) if k == key => Some((key, a, at)), Some((k, a)) => { let b = ring(out.get_mut(&k).unwrap()); Some((k, a, b)) } None => None };
                if let Some((k, a, b)) = from { let m = out.get_mut(&k).unwrap(); for j in 0..c - 1 { m.idx.extend([a + j, a + j + 1, b + j, b + j, a + j + 1, b + j + 1]); } } last = Some((key, at));
            }
        }
    }
    out.into_iter().filter(|m| !m.1.idx.is_empty()).map(|(_, m)| m.arrays()).collect()
}
