//! Navigation : grilles de coût par classe, champs de flux partagés par groupe.
use crate::{fx::*, rules::Class};
pub const BLOCK: u8 = 255;
pub fn ci(c: Class) -> usize { match c { Class::Foot => 0, Class::Horse => 1, Class::Wheel | Class::Gun => 2, Class::Track => 3 } }
#[derive(Clone, Default)]
pub struct Nav { pub w: i32, pub h: i32, pub cost: [Vec<u8>; 4], pub ver: u32, pub flows: Vec<Flow> }
/// Champ de flux calculé à la demande : l'onde s'arrête dès que la case interrogée est atteinte.
/// `dist` vaut coût + 1, `dir` direction + 1 ; 0 = inconnu, ce qui laisse les pages vierges non allouées.
#[derive(Clone)]
pub struct Flow { pub cl: usize, pub gx: i32, pub gy: i32, pub ver: u32, pub born: u32, pub used: u32, dist: Vec<u16>, dir: Vec<u8>, bk: Vec<Vec<u32>>, d: u32, empty: u32 }
pub const D8: [(i32, i32); 8] = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)];
impl Nav {
    pub fn at(&self, cl: usize, cx: i32, cy: i32) -> u8 { if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h { BLOCK } else { self.cost[cl][(cy * self.w + cx) as usize] } }
    pub fn free(&self, cl: usize, x: i32, y: i32) -> bool { self.at(cl, x.div_euclid(M), y.div_euclid(M)) != BLOCK }
    /// Case libre la plus proche.
    pub fn snap(&self, cl: usize, x: i32, y: i32) -> (i32, i32) {
        let x = x.clamp(M, (self.w - 1) * M - 1); let y = y.clamp(M, (self.h - 1) * M - 1);
        if self.free(cl, x, y) { return (x, y); }
        let (cx, cy) = (x / M, y / M);
        for r in 1..48 { let mut b = (i64::MAX, 0, 0);
            for dy in -r..=r { for dx in -r..=r { if (dx as i32).abs().max((dy as i32).abs()) != r { continue; } if self.at(cl, cx + dx, cy + dy) != BLOCK { let d = (dx * dx + dy * dy) as i64; if d < b.0 { b = (d, cx + dx, cy + dy); } } } }
            if b.0 != i64::MAX { return (b.1 * M + M / 2, b.2 * M + M / 2); } }
        (x, y)
    }
    /// Ligne droite praticable sans surcoût notable.
    pub fn clear(&self, cl: usize, ax: i32, ay: i32, bx: i32, by: i32) -> bool {
        let n = (dist(ax, ay, bx, by) / (M / 2)).max(1); let c0 = self.at(cl, ax.div_euclid(M), ay.div_euclid(M)); let lim = if c0 == BLOCK { 6 } else { c0.max(5) };
        for i in 1..=n { let x = ax + ((bx - ax) as i64 * i as i64 / n as i64) as i32; let y = ay + ((by - ay) as i64 * i as i64 / n as i64) as i32; if self.at(cl, x.div_euclid(M), y.div_euclid(M)) > lim { return false; } }
        true
    }
    fn flow(&mut self, cl: usize, x: i32, y: i32, tick: u32, keep: u32) -> usize {
        let (gx, gy) = ((x / M).clamp(0, self.w - 1), (y / M).clamp(0, self.h - 1)); let new = |s: &Self| { let n = (s.w * s.h) as usize; let g = (gy * s.w + gx) as usize; let mut f = Flow { cl, gx, gy, ver: s.ver, born: tick, used: tick, dist: vec![0; n], dir: vec![0; n], bk: vec![vec![]; 256], d: 1, empty: 0 }; f.dist[g] = 1; f.dir[g] = 9; f.bk[1].push(g as u32); f };
        if let Some(i) = self.flows.iter().position(|f| f.cl == cl && f.gx == gx && f.gy == gy) { if self.flows[i].ver != self.ver && tick >= self.flows[i].born + keep { self.flows[i] = new(self); } self.flows[i].used = tick; return i; }
        let f = new(self); self.flows.retain(|f| f.used + 600 > tick); if self.flows.len() < 400 { self.flows.push(f); self.flows.len() - 1 } else { let i = (0..self.flows.len()).min_by_key(|&i| (self.flows[i].used, i)).unwrap(); self.flows[i] = f; i }
    }
    /// Direction vers le but depuis une case (8 = arrivé, BLOCK = inaccessible).
    fn dir(&mut self, i: usize, c: usize) -> u8 { let Self { w, h, cost, flows, .. } = self; let f = &mut flows[i]; if f.dist[c] == 0 || f.dist[c] as u32 > f.d { f.expand(*w, *h, &cost[f.cl], c); } match f.dir[c] { 0 => BLOCK, d => d - 1 } }
    pub fn reachable(&mut self, cl: usize, ax: i32, ay: i32, bx: i32, by: i32, tick: u32) -> bool { let f = self.flow(cl, bx, by, tick, 60); let c = (ay.div_euclid(M).clamp(0, self.h - 1) * self.w + ax.div_euclid(M).clamp(0, self.w - 1)) as usize; self.dir(f, c) != BLOCK }
    /// Point de passage à quelques cases sur le flux, raccourci si la voie est directe.
    pub fn way(&mut self, cl: usize, x: i32, y: i32, gx: i32, gy: i32, tick: u32) -> Option<(i32, i32)> {
        if d2(x, y, gx, gy) < (60 * M as i64).pow(2) && self.clear(cl, x, y, gx, gy) { return Some((gx, gy)); }
        if !self.free(cl, x, y) { let p = self.snap(cl, x, y); return if p != (x, y) { Some(p) } else { None }; }
        let c0 = (y.div_euclid(M).clamp(0, self.h - 1) * self.w + x.div_euclid(M).clamp(0, self.w - 1)) as usize;
        // De loin, les buts voisins partagent un même champ (mailles de 16 puis 48 m) ; le but exact ne sert qu'à l'approche.
        let mut i = usize::MAX; let far = dist(x, y, gx, gy) / M; if far > 40 { let g = if far > 110 { 48 } else { 16 }; let q = |v: i32| (v / M / g * g + g / 2) * M; let (qx, qy) = self.snap(cl, q(gx), q(gy)); i = self.flow(cl, qx, qy, tick, 400); if self.dir(i, c0) == BLOCK { i = usize::MAX; } } if i == usize::MAX { i = self.flow(cl, gx, gy, tick, 60); }
        let (mut cx, mut cy) = (x.div_euclid(M), y.div_euclid(M)); let mut best = None;
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h { return Some(self.snap(cl, x, y)); }
        for s in 0..14 { let d = self.dir(i, (cy * self.w + cx) as usize); if d == 8 { return Some(best.map_or((gx, gy), |b| b)); } if d == BLOCK { if s == 0 { let p = self.snap(cl, x, y); return if p != (x, y) { Some(p) } else { None }; } break; }
            cx += D8[d as usize].0; cy += D8[d as usize].1; let p = (cx * M + M / 2, cy * M + M / 2); if s < 2 || self.clear(cl, x, y, p.0, p.1) { best = Some(p); } else { break; } }
        best
    }
}
impl Flow {
    /// Dijkstra à seaux jusqu'à fixer la case `to`, plus une marge pour les voisins du groupe.
    fn expand(&mut self, w: i32, h: i32, c: &[u8], to: usize) {
        let mut stop = u32::MAX;
        while self.empty < 256 && self.d <= stop.min(65000) {
            let q = std::mem::take(&mut self.bk[(self.d & 255) as usize]); if q.is_empty() { self.empty += 1; self.d += 1; continue; } self.empty = 0;
            for p in q { let p = p as usize; if self.dist[p] as u32 != self.d { continue; } if p == to { stop = self.d + 120; } let (x, y) = (p as i32 % w, p as i32 / w);
                for (k, (dx, dy)) in D8.iter().enumerate() { let (nx, ny) = (x + dx, y + dy); if nx < 0 || ny < 0 || nx >= w || ny >= h { continue; }
                    let q = (ny * w + nx) as usize; if c[q] == BLOCK { continue; }
                    if k >= 4 && (c[(y * w + nx) as usize] == BLOCK || c[(ny * w + x) as usize] == BLOCK) { continue; }
                    let nd = self.d + (c[q].min(16) as u32) * if k < 4 { 5 } else { 7 };
                    if self.dist[q] == 0 || nd < self.dist[q] as u32 { self.dist[q] = nd as u16; self.dir[q] = (if k < 4 { (k + 2) % 4 } else { 4 + (k - 4 + 2) % 4 }) as u8 + 1; self.bk[(nd & 255) as usize].push(q as u32); } } }
        }
    }
}
