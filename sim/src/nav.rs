//! Navigation : grilles de coût par classe, champs de flux partagés par groupe.
use crate::{fx::*, rules::Class};
pub const BLOCK: u8 = 255;
pub fn ci(c: Class) -> usize { match c { Class::Foot => 0, Class::Horse => 1, Class::Wheel => 2, Class::Track => 3 } }
#[derive(Clone, Default)]
pub struct Nav { pub w: i32, pub h: i32, pub cost: [Vec<u8>; 4], pub ver: u32, pub flows: Vec<Flow> }
#[derive(Clone)]
pub struct Flow { pub cl: usize, pub gx: i32, pub gy: i32, pub ver: u32, pub born: u32, pub used: u32, pub dir: Vec<u8> }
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
    pub fn flow(&mut self, cl: usize, x: i32, y: i32, tick: u32) -> usize {
        let (gx, gy) = ((x / M).clamp(0, self.w - 1), (y / M).clamp(0, self.h - 1));
        if let Some(i) = self.flows.iter().position(|f| f.cl == cl && f.gx == gx && f.gy == gy) {
            if self.flows[i].ver != self.ver && tick >= self.flows[i].born + 30 { let d = self.compute(cl, gx, gy); let v = self.ver; let f = &mut self.flows[i]; f.dir = d; f.ver = v; f.born = tick; }
            self.flows[i].used = tick; return i;
        }
        let dir = self.compute(cl, gx, gy); let f = Flow { cl, gx, gy, ver: self.ver, born: tick, used: tick, dir };
        if self.flows.len() < 96 { self.flows.push(f); self.flows.len() - 1 } else { let i = (0..self.flows.len()).min_by_key(|&i| (self.flows[i].used, i)).unwrap(); self.flows[i] = f; i }
    }
    fn compute(&self, cl: usize, gx: i32, gy: i32) -> Vec<u8> {
        let n = (self.w * self.h) as usize; let c = &self.cost[cl]; let mut dist = vec![u32::MAX; n]; let mut dir = vec![BLOCK; n]; let mut bk: Vec<Vec<u32>> = vec![vec![]; 256];
        let g = (gy * self.w + gx) as usize; dist[g] = 0; dir[g] = 8; bk[0].push(g as u32); let (mut d, mut empty) = (0u32, 0);
        while empty < 256 {
            let q = std::mem::take(&mut bk[(d & 255) as usize]); if q.is_empty() { empty += 1; d += 1; continue; } empty = 0;
            for p in q { let p = p as usize; if dist[p] != d { continue; } let (x, y) = (p as i32 % self.w, p as i32 / self.w);
                for (k, (dx, dy)) in D8.iter().enumerate() { let (nx, ny) = (x + dx, y + dy); if nx < 0 || ny < 0 || nx >= self.w || ny >= self.h { continue; }
                    let q = (ny * self.w + nx) as usize; if c[q] == BLOCK { continue; }
                    if k >= 4 && (c[(y * self.w + nx) as usize] == BLOCK || c[(ny * self.w + x) as usize] == BLOCK) { continue; }
                    let nd = d + (c[q].min(16) as u32) * if k < 4 { 5 } else { 7 };
                    if nd < dist[q] { dist[q] = nd; dir[q] = (if k < 4 { (k + 2) % 4 } else { 4 + (k - 4 + 2) % 4 }) as u8; bk[(nd & 255) as usize].push(q as u32); } } }
        }
        dir
    }
    pub fn reachable(&mut self, cl: usize, ax: i32, ay: i32, bx: i32, by: i32, tick: u32) -> bool { let f = self.flow(cl, bx, by, tick); let c = (ay.div_euclid(M).clamp(0, self.h - 1) * self.w + ax.div_euclid(M).clamp(0, self.w - 1)) as usize; self.flows[f].dir[c] != BLOCK }
    /// Point de passage à quelques cases sur le flux, raccourci si la voie est directe.
    pub fn way(&mut self, cl: usize, x: i32, y: i32, gx: i32, gy: i32, tick: u32) -> Option<(i32, i32)> {
        if d2(x, y, gx, gy) < (60 * M as i64).pow(2) && self.clear(cl, x, y, gx, gy) { return Some((gx, gy)); }
        let i = self.flow(cl, gx, gy, tick); let f = &self.flows[i]; let (mut cx, mut cy) = (x.div_euclid(M), y.div_euclid(M)); let mut best = None;
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h { return Some(self.snap(cl, x, y)); }
        for s in 0..14 { let d = f.dir[(cy * self.w + cx) as usize]; if d == 8 { return Some(best.map_or((gx, gy), |b| b)); } if d == BLOCK { if s == 0 { let p = self.snap(cl, x, y); return if p != (x, y) { Some(p) } else { None }; } break; }
            cx += D8[d as usize].0; cy += D8[d as usize].1; let p = (cx * M + M / 2, cy * M + M / 2); if s < 2 || self.clear(cl, x, y, p.0, p.1) { best = Some(p); } else { break; } }
        best
    }
}
