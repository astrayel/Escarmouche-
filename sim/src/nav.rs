//! Navigation : grilles de coût par classe, champs de flux partagés par groupe.
use crate::{fx::*, rules::Class};
pub const BLOCK: u8 = 255;
pub fn ci(c: Class) -> usize { match c { Class::Foot | Class::Air => 0, Class::Horse => 1, Class::Wheel | Class::Gun => 2, Class::Track => 3, Class::Boat => 4 } }
#[derive(Clone, Default)]
pub struct Nav { pub w: i32, pub h: i32, pub cost: [Vec<u8>; 5], pub ver: u32, pub flows: Vec<Flow>, pub(crate) evicted: std::collections::VecDeque<Flow>, /* grandes cartes seulement */ pub wide: Option<Wide> }
/// Champ de flux calculé à la demande : l'onde s'arrête dès que la case interrogée est atteinte.
/// `dist` vaut coût + 1, modulo 65536 (deux cases voisines diffèrent de 112 au plus), `dir` direction + 1 ; 0 = inconnu, ce qui laisse les pages vierges non allouées.
#[derive(Clone)]
pub struct Flow { pub cl: usize, pub gx: i32, pub gy: i32, pub ver: u32, pub born: u32, pub used: u32, /* fenêtre couverte : toute la carte, ou 512 m autour du but sur une grande */ win: [i32; 4], dist: Vec<u16>, dir: Vec<u8>, bk: Vec<Vec<u32>>, d: u32, empty: u32 }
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
        let (gx, gy) = ((x / M).clamp(0, self.w - 1), (y / M).clamp(0, self.h - 1)); let new = |s: &Self| { let side = if s.wide.is_some() { 512 } else { s.w.max(s.h) }; let win = [(gx - side / 2).clamp(0, (s.w - side).max(0)), (gy - side / 2).clamp(0, (s.h - side).max(0)), side.min(s.w), side.min(s.h)]; let n = (win[2] * win[3]) as usize; let g = ((gy - win[1]) * win[2] + gx - win[0]) as usize; let mut f = Flow { cl, gx, gy, ver: s.ver, born: tick, used: tick, win, dist: vec![0; n], dir: vec![0; n], bk: vec![vec![]; 256], d: 1, empty: 0 }; f.dist[g] = 1; f.dir[g] = 9; f.bk[1].push(g as u32); f };
        if let Some(i) = self.flows.iter().position(|f| f.cl == cl && f.gx == gx && f.gy == gy) { if self.flows[i].ver != self.ver && tick >= self.flows[i].born + keep { self.flows[i] = new(self); } self.flows[i].used = tick; return i; }
        // Des fronts très larges revisitent les mêmes buts après leur éviction.
        // Préserver les 400 entrées et leur politique de vieillissement (replays).
        // Une onde évincée sur terrain inchangé est identique à une onde neuve
        // déjà développée. Repartir avec la date de la nouvelle demande.
        self.flows.retain(|f| f.used + 600 > tick);
        let hit = self.evicted.iter().position(|f| {
            f.ver == self.ver && f.cl == cl && f.gx == gx && f.gy == gy
        });
        let f = if let Some(i) = hit {
            let mut f = self.evicted.remove(i).unwrap();
            f.born = tick;
            f.used = tick;
            f
        } else { new(self) };
        if self.flows.len() < 400 {
            self.flows.push(f);
            return self.flows.len()-1;
        }
        let i = (0..self.flows.len()).min_by_key(|&i| (self.flows[i].used, i)).unwrap();
        let old = std::mem::replace(&mut self.flows[i], f);
        if old.ver == self.ver {
            // Au plus 128 Mio de grilles supplémentaires, uniquement à saturation.
            let cap = (128 * 1024 * 1024 / (old.dir.len() * 3)).min(160);
            if self.evicted.len() >= cap { self.evicted.pop_front(); }
            self.evicted.push_back(old);
        }
        i
    }
    /// Direction vers le but depuis une case (8 = arrivé, BLOCK = inaccessible).
    fn dir(&mut self, i: usize, cx: i32, cy: i32) -> u8 { let Self { w, cost, flows, .. } = self; let f = &mut flows[i]; let (x, y) = (cx - f.win[0], cy - f.win[1]); if x < 0 || y < 0 || x >= f.win[2] || y >= f.win[3] { return BLOCK; } let c = (y * f.win[2] + x) as usize; if f.dir[c] == 0 || (1..=112).contains(&f.dist[c].wrapping_sub(f.d as u16)) { f.expand(*w, &cost[f.cl], c); } match f.dir[c] { 0 => BLOCK, d => d - 1 } }
    pub fn reachable(&mut self, cl: usize, ax: i32, ay: i32, bx: i32, by: i32, tick: u32) -> bool { if let Some(l) = self.trek(cl, ax, ay, bx, by, tick) { return l.is_some(); } let f = self.flow(cl, bx, by, tick, 60); self.dir(f, ax.div_euclid(M).clamp(0, self.w - 1), ay.div_euclid(M).clamp(0, self.h - 1)) != BLOCK }
    /// Point de passage à quelques cases sur le flux, raccourci si la voie est directe.
    pub fn way(&mut self, cl: usize, x: i32, y: i32, gx: i32, gy: i32, tick: u32) -> Option<(i32, i32)> {
        if d2(x, y, gx, gy) < (60 * M as i64).pow(2) && self.clear(cl, x, y, gx, gy) { return Some((gx, gy)); }
        if !self.free(cl, x, y) { let p = self.snap(cl, x, y); return if p != (x, y) { Some(p) } else { None }; }
        // De loin, les buts voisins partagent un même champ (mailles de 16 puis 48 m) ; le but exact ne sert qu'à l'approche.
        // Au-delà de 220 m sur une grande carte, on vise d'abord une étape du trajet grossier.
        let mut step = if dist(x, y, gx, gy) > 220 * M { match self.trek(cl, x, y, gx, gy, tick) { Some(None) => return None, q => q.flatten() } } else { None }; let (mut gx, mut gy) = step.unwrap_or((gx, gy)); let (cx, cy) = (x.div_euclid(M).clamp(0, self.w - 1), y.div_euclid(M).clamp(0, self.h - 1));
        let mut i = usize::MAX; let far = dist(x, y, gx, gy) / M; if far > 40 && step.is_none() { let g = if far > 110 { 48 } else { 16 }; let q = |v: i32| (v / M / g * g + g / 2) * M; let (qx, qy) = self.snap(cl, q(gx), q(gy)); i = self.flow(cl, qx, qy, tick, 400); if self.dir(i, cx, cy) == BLOCK { i = usize::MAX; } } if i == usize::MAX { i = self.flow(cl, gx, gy, tick, 60); }
        // Détour plus large que la fenêtre du champ : une étape plus proche.
        if self.wide.is_some() && step.is_none() && self.dir(i, cx, cy) == BLOCK { step = self.trek(cl, x, y, gx, gy, tick).flatten(); if let Some(p) = step { (gx, gy) = p; i = self.flow(cl, gx, gy, tick, 60); } }
        let (mut cx, mut cy) = (x.div_euclid(M), y.div_euclid(M)); let mut best = None;
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h { return Some(self.snap(cl, x, y)); }
        for s in 0..14 { let d = self.dir(i, cx, cy); if d == 8 { return Some(best.map_or((gx, gy), |b| b)); } if d == BLOCK { if s == 0 { let p = self.snap(cl, x, y); return if p != (x, y) { Some(p) } else { None }; } break; }
            cx += D8[d as usize].0; cy += D8[d as usize].1; let p = (cx * M + M / 2, cy * M + M / 2); if s < 2 || self.clear(cl, x, y, p.0, p.1) { best = Some(p); } else { break; } }
        best
    }
}
impl Flow {
    /// Dijkstra à seaux jusqu'à fixer la case `to`, plus une marge pour les voisins du groupe.
    fn expand(&mut self, mw: i32, c: &[u8], to: usize) {
        let mut stop = u32::MAX; let [ox, oy, w, h] = self.win; let c = |x: i32, y: i32| c[((oy + y) * mw + ox + x) as usize];
        while self.empty < 256 && self.d <= stop {
            let q = std::mem::take(&mut self.bk[(self.d & 255) as usize]); if q.is_empty() { self.empty += 1; self.d += 1; continue; } self.empty = 0;
            for p in q { let p = p as usize; if self.dist[p] != self.d as u16 { continue; } if p == to { stop = self.d + 120; } let (x, y) = (p as i32 % w, p as i32 / w);
                for (k, (dx, dy)) in D8.iter().enumerate() { let (nx, ny) = (x + dx, y + dy); if nx < 0 || ny < 0 || nx >= w || ny >= h { continue; }
                    let q = (ny * w + nx) as usize; let v = c(nx, ny); if v == BLOCK { continue; }
                    if k >= 4 && (c(nx, y) == BLOCK || c(x, ny) == BLOCK) { continue; }
                    let nd = self.d + (v.min(16) as u32) * if k < 4 { 5 } else { 7 };
                    if self.dir[q] == 0 || (nd as u16).wrapping_sub(self.dist[q]) as i16 >> 15 != 0 { self.dist[q] = nd as u16; self.dir[q] = (if k < 4 { (k + 2) % 4 } else { 4 + (k - 4 + 2) % 4 }) as u8 + 1; self.bk[(nd & 255) as usize].push(q as u32); } } }
        }
    }
}
/// Côté d'une tuile et nombre maximal de poches libres distinctes par tuile.
const TILE: i32 = 8; const POCKETS: usize = 8;
/// Trajets grossiers des grandes cartes : un nœud par poche libre de chaque tuile de 8 m, relié aux poches voisines par les cases en vis-à-vis. La connexité est celle de la grille fine.
#[derive(Clone, Default)]
pub struct Wide { tw: i32, th: i32, /* poche + 1 par case ; 0 : bloquée ou poche en trop */ pocket: [Vec<u8>; 5], /* par nœud : coût de traversée, 0 si absent, et case la plus commode */ node: [Vec<(u16, u32)>; 5], /* change quand la connexité ou un coût change */ ver: [u32; 5], ways: Vec<Trek> }
/// Distances de tous les nœuds à un but, calculées à la demande comme `Flow`.
#[derive(Clone)]
struct Trek { cl: usize, goal: u32, ver: u32, born: u32, used: u32, dist: Vec<u32>, next: Vec<u32>, open: std::collections::BinaryHeap<std::cmp::Reverse<(u32, u32)>> }
const ETAPE: u32 = 4 * 5 * 96; // étape : environ 96 m de route
impl Wide {
    /// Recalcule les tuiles touchées par un rectangle de cases.
    fn update(&mut self, w: i32, h: i32, cost: &[Vec<u8>; 5], r: [i32; 4]) {
        let tw = self.tw; let one = |cost: &[u8], pocket: &mut [u8], node: &mut [(u16, u32)], ver: &mut u32| { let mut chg = false; for ty in r[1] / TILE..=r[3] / TILE { for tx in r[0] / TILE..=r[2] / TILE {
            let (x0, y0, x1, y1) = (tx * TILE, ty * TILE, (tx * TILE + TILE).min(w), (ty * TILE + TILE).min(h)); let base = (ty * tw + tx) as usize * POCKETS; let old: Vec<u8> = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (y * w + x) as usize)).map(|c| std::mem::take(&mut pocket[c])).collect(); let was = node[base..base + POCKETS].to_vec(); node[base..base + POCKETS].fill((0, 0)); let mut n = 0;
            for y in y0..y1 { for x in x0..x1 { let c = (y * w + x) as usize; if cost[c] == BLOCK || pocket[c] > 0 || n == POCKETS { continue; } n += 1; pocket[c] = n as u8; let mut st = vec![(x, y)]; let (mut sum, mut num, mut low, mut best) = (0u32, 0u32, 255u32, (u32::MAX, 0));
                while let Some((x, y)) = st.pop() { let c = (y * w + x) as usize; let v = cost[c] as u32; sum += v; num += 1; low = low.min(v); let k = v * 64 + ((x * 2 - x0 * 2 - TILE + 1).pow(2) + (y * 2 - y0 * 2 - TILE + 1).pow(2)) as u32; best = best.min((k, c as u32)); for (dx, dy) in &D8[..4] { let (a, b) = (x + dx, y + dy); if a < x0 || b < y0 || a >= x1 || b >= y1 { continue; } let d = (b * w + a) as usize; if cost[d] != BLOCK && pocket[d] == 0 { pocket[d] = n as u8; st.push((a, b)); } } }
                node[base + n - 1] = ((((sum / num).min(16) + low.min(16)) * 5 * TILE as u32 / 2) as u16, best.1); } }
            chg |= was != node[base..base + POCKETS] || !old.iter().copied().eq((y0..y1).flat_map(|y| (x0..x1).map(move |x| (y * w + x) as usize)).map(|c| pocket[c]));
        } } if chg { *ver += 1; } };
        let l = cost.iter().zip(&mut self.pocket).zip(&mut self.node).zip(&mut self.ver); // carte entière : une classe par cœur
        if (r[2] - r[0]) * (r[3] - r[1]) > 1 << 18 { std::thread::scope(|t| for (((c, p), n), v) in l { t.spawn(|| one(c, p, n, v)); }); } else { for (((c, p), n), v) in l { one(c, p, n, v); } }
    }
    fn at(&self, w: i32, cl: usize, x: i32, y: i32) -> Option<u32> { let p = self.pocket[cl][(y * w + x) as usize]; (p > 0).then(|| ((y / TILE * self.tw + x / TILE) as usize * POCKETS + p as usize - 1) as u32) }
    fn expand(&self, w: i32, h: i32, t: &mut Trek, to: u32) {
        while let Some(&std::cmp::Reverse((d, n))) = t.open.peek() { if t.dist[to as usize] < d { break; } t.open.pop(); if d > t.dist[n as usize] { continue; }
            let k = n as usize / POCKETS; let (tx, ty) = (k as i32 % self.tw, k as i32 / self.tw); let p = (n as usize % POCKETS) as u8 + 1; let pk = &self.pocket[t.cl]; let mut last = u32::MAX;
            for (dx, dy) in &D8[..4] { let (nx, ny) = (tx + dx, ty + dy); if nx < 0 || ny < 0 || nx >= self.tw || ny >= self.th { continue; } for i in 0..TILE {
                let (x, y) = match (dx, dy) { (1, _) => (tx * TILE + TILE - 1, ty * TILE + i), (-1, _) => (tx * TILE, ty * TILE + i), (_, 1) => (tx * TILE + i, ty * TILE + TILE - 1), _ => (tx * TILE + i, ty * TILE) }; let (a, b) = (x + dx, y + dy); if x >= w || y >= h || a >= w || b >= h || pk[(y * w + x) as usize] != p { continue; }
                let Some(m) = self.at(w, t.cl, a, b) else { continue }; if m == last { continue; } last = m; let e = d + (self.node[t.cl][n as usize].0 as u32 + self.node[t.cl][m as usize].0 as u32) / 2; if e < t.dist[m as usize] { t.dist[m as usize] = e; t.next[m as usize] = n; t.open.push(std::cmp::Reverse((e, m))); } } } }
    }
}
impl Nav {
    /// À appeler après toute modification des coûts dans le rectangle.
    pub fn touch(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let n = (self.w * self.h) as usize; if n <= 768 * 768 { return; } let (w, h) = (self.w, self.h); let q = self.wide.get_or_insert_with(|| { let (tw, th) = ((w + TILE - 1) / TILE, (h + TILE - 1) / TILE); Wide { tw, th, pocket: std::array::from_fn(|_| vec![0; n]), node: std::array::from_fn(|_| vec![(0, 0); (tw * th) as usize * POCKETS]), ver: [1; 5], ways: vec![] } }); q.update(w, h, &self.cost, [x0, y0, x1, y1]);
    }
    /// Étape suivante vers un but lointain. `None` : pas de trajet grossier ici ; `Some(None)` : but inaccessible.
    fn trek(&mut self, cl: usize, x: i32, y: i32, gx: i32, gy: i32, tick: u32) -> Option<Option<(i32, i32)>> {
        let (w, h) = (self.w, self.h); let q = self.wide.as_mut()?; let c = |v: i32, m: i32| v.div_euclid(M).clamp(0, m - 1); let (a, goal) = (q.at(w, cl, c(x, w), c(y, h))?, q.at(w, cl, c(gx, w), c(gy, h))?);
        let new = |v: u32| { let n = q.node[cl].len(); let mut t = Trek { cl, goal, ver: v, born: tick, used: tick, dist: vec![u32::MAX; n], next: vec![goal; n], open: Default::default() }; t.dist[goal as usize] = 0; t.open.push(std::cmp::Reverse((0, goal))); t }; let ver = q.ver[cl];
        let i = match q.ways.iter().position(|t| t.cl == cl && t.goal == goal) { Some(i) => { if q.ways[i].ver != ver && tick >= q.ways[i].born + 200 { q.ways[i] = new(ver); } i } None => { let t = new(ver); q.ways.retain(|t| t.used + 600 > tick); if q.ways.len() >= 64 { let i = (0..q.ways.len()).min_by_key(|&i| (q.ways[i].used, i)).unwrap(); q.ways[i] = t; i } else { q.ways.push(t); q.ways.len() - 1 } } };
        let mut t = std::mem::replace(&mut q.ways[i], Trek { cl: 9, goal: 0, ver: 0, born: 0, used: 0, dist: vec![], next: vec![], open: Default::default() }); t.used = tick; q.expand(w, h, &mut t, a); let mut n = a; let d = t.dist[a as usize];
        // Étapes communes à tous ceux qui suivent la même route : la première au-delà de 64 m dont la distance au but passe un multiple d'ETAPE.
        let out = (d < u32::MAX).then(|| { while n != goal { let (was, k) = (t.dist[n as usize], t.next[n as usize]); n = k; let e = t.dist[n as usize]; if d - e > ETAPE * 2 / 3 && was / ETAPE != e / ETAPE { break; } } if n == goal { (gx, gy) } else { let c = q.node[cl][n as usize].1 as i32; if c == 0 { (gx, gy) } else { (c % w * M + M / 2, c / w * M + M / 2) } } }); q.ways[i] = t; Some(out)
    }
}

#[cfg(test)]
mod mass_tests {
    use super::*;

    #[test]
    fn reuses_only_unchanged_fields() {
        let mut nav = Nav {
            w: 32, h: 32, cost: std::array::from_fn(|_| vec![1;1024]),
            ..Nav::default()
        };
        let idx = nav.flow(0,0,0,1,60);
        let direction = nav.dir(idx,10,10);
        for n in 1..=400 {
            nav.flow(0,(n%32)*M,(n/32)*M,1,60);
        }
        assert_eq!(nav.evicted.len(),1);
        let idx = nav.flow(0,0,0,2,60);
        assert!(nav.flows[idx].d > 1);
        assert_eq!(nav.flows[idx].born,2);
        assert_eq!(nav.dir(idx,10,10),direction);
        let (x,y) = (nav.evicted[0].gx,nav.evicted[0].gy);
        nav.ver += 1;
        nav.cost[0].fill(BLOCK);
        let idx = nav.flow(0,x*M,y*M,3,60);
        assert_eq!(nav.flows[idx].d,1);
        assert_eq!(nav.dir(idx,10,10),BLOCK);
    }
}
