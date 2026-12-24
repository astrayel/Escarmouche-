//! État et boucle de simulation. Aucun flottant, aucune itération non ordonnée.
use crate::{build::*, fx::*, map::*, nav::*, rules::*};
use serde::{Deserialize, Serialize};
pub const NONE: u8 = 255;
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct PSetup { pub name: String, pub team: u8, pub ai: u8, /* 0 humain, 1..3 niveau */ pub color: u8, pub army: u8, pub start: u8 }
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Setup { pub mode: u8, /* 0 armée fixe, 1 ressources */ pub players: Vec<PSetup>, pub size: u16, pub fog: bool, pub res: [i32; 2], pub seed: u64, pub minutes: u16 }
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
pub enum Ok_ { #[default] Idle, Move, AMove, Attack, AttackB, Ground, Hold, Patrol, Garrison, Board, Unload, Mine, Bridge }
#[derive(Clone, Copy, Serialize, Deserialize, Debug, Default, PartialEq)]
pub struct Order { pub k: Ok_, pub x: i32, pub y: i32, pub gx: i32, pub gy: i32, pub id: u32 }
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub enum Cmd {
    Order { units: Vec<u32>, k: Ok_, x: i32, y: i32, id: u32, queue: bool, form: u8, face: Option<u16> },
    Stop { units: Vec<u32> }, Produce { b: u32, kind: u8 }, Cancel { b: u32 }, Rally { b: u32, x: i32, y: i32 }, Build { def: u8, x: i32, y: i32, rot: u8 }, Defense { k: u8, x: i32, y: i32, rot: u16 },
    Air { x: i32, y: i32, dir: u16 }, Eject { id: u32 }, Surrender, ToAi,
}
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct Unit { pub id: u32, pub alive: bool, pub kind: u8, pub owner: u8, pub squad: u32, pub x: i32, pub y: i32, pub px: i32, pub py: i32, pub dir: u16, pub tdir: u16, pub pdir: u16, pub ptdir: u16, pub hp: i32, pub spd: i32, pub q: Vec<Order>, pub tgt: u32, pub cool: [u16; 2], pub mag: [u16; 2], pub supp: i32, pub wx: i32, pub wy: i32, pub wt: u32, pub stuck: u16, pub in_b: u32, pub in_u: u32, pub cargo: Vec<u32>, pub mines: u8, pub fire: u32, pub fk: u8, pub still: u16, pub moving: bool, pub work: u16 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Tree { pub x: i32, pub y: i32, pub k: u8, pub hp: i16, pub fall: u16, pub down: u32 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Prop { pub k: u8, pub x: i32, pub y: i32, pub rot: u16, pub hp: i16 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Bridge { pub x: i32, pub y: i32, pub rot: u8, pub z: i32, pub spans: Vec<i16>, pub temp: bool }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Shell { pub x: i32, pub y: i32, pub z: i32, pub tx: i32, pub ty: i32, pub tz: i32, pub t: u16, pub n: u16, pub dmg: i32, pub pen: i32, pub splash: i32, pub owner: u8, pub arc: bool, pub id: u32 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Mine { pub x: i32, pub y: i32, pub owner: u8, pub armed: u32, pub seen: u8 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Strike { pub x: i32, pub y: i32, pub dir: u16, pub at: u32, pub owner: u8, pub n: u8 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Zone { pub k: u8, pub x: i32, pub y: i32, pub team: u8, pub owner: u8, pub prog: i32, pub by: u8 }
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct Player { pub team: u8, pub ai: u8, pub alive: bool, pub res: [i32; 2], pub pop: i32, pub popmax: i32, pub air_at: u32, pub air_left: i32, pub made: u32, pub lost: u32, pub kills: u32, pub razed: u32, pub mem: [i32; 8] }
#[derive(Clone, Debug)]
pub enum Ev {
    Shot { id: u32, k: Wk, x: i32, y: i32, z: i32, tx: i32, ty: i32, tz: i32, hit: bool }, Boom { x: i32, y: i32, z: i32, r: i32, k: u8 }, Crater { x: i32, y: i32, r: i32 }, Death { id: u32, kind: u8, owner: u8, x: i32, y: i32, dir: u16, blast: bool },
    Elem { b: u32, e: u16, dead: bool }, Collapse { b: u32 }, TreeFall { i: u32 }, Prop { i: u32 }, Span { b: u16, s: u8 }, Plane { x: i32, y: i32, dir: u16 }, Capture { z: u8, team: u8 }, Built { b: u32 }, Spawn { id: u32 }, Msg { p: u8, k: u8 }, Defeat { p: u8 }, Nav, Obj { k: u8 },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct World {
    pub setup: Setup, pub map: MapData, pub w: i32, pub h: i32, pub height: Vec<i16>, pub tick: u32, pub rng: Rng, pub units: Vec<Unit>, pub free: Vec<u32>, pub buildings: Vec<Building>, pub trees: Vec<Tree>, pub props: Vec<Prop>, pub bridges: Vec<Bridge>, pub shells: Vec<Shell>, pub mines: Vec<Mine>, pub strikes: Vec<Strike>, pub zones: Vec<Zone>, pub players: Vec<Player>,
    pub cover: Vec<u8>, pub vis: Vec<Vec<u8>>, pub winner: u8, pub next_squad: u32, pub hold: (u8, u32),
    #[serde(skip)] pub nav: Nav, #[serde(skip)] raw: [Vec<u8>; 4], #[serde(skip)] bcell: Vec<u16>, #[serde(skip)] tcell: Vec<u16>, #[serde(skip)] pcell: Vec<u16>, #[serde(skip)] deck: Vec<u16>, #[serde(skip)] pub ev: Vec<Ev>, #[serde(skip)] gs: Vec<u32>, #[serde(skip)] gi: Vec<u32>, #[serde(skip)] hits: Vec<(u32, i32, i32, u8, bool)>, pub ai_cmds: Vec<(u8, Cmd)>,
}
const G: i32 = 4 * M; // maille du voisinage et de la vision
pub const ARMIES: [[i32; 13]; 4] = [[10, 32, 12, 8, 4, 10, 4, 6, 6, 4, 2, 1, 1], [12, 40, 16, 12, 4, 12, 4, 0, 0, 1, 1, 2, 0], [0, 24, 12, 8, 4, 10, 4, 0, 0, 12, 6, 2, 2], [12, 16, 6, 4, 4, 6, 4, 26, 20, 1, 2, 0, 1]];
impl World {
    pub fn new(setup: Setup, map: MapData) -> Self {
        let (w, h) = (map.w, map.h); let n = (w * h) as usize;
        let mut s = Self { w, h, height: map.height.clone(), tick: 0, rng: Rng(setup.seed ^ 0x5DEECE66D), units: vec![], free: vec![], buildings: vec![], trees: vec![], props: vec![], bridges: vec![], shells: vec![], mines: vec![], strikes: vec![], zones: vec![], players: vec![], cover: vec![0; n], vis: vec![vec![0; ((w / 4 + 1) * (h / 4 + 1)) as usize]; 8], winner: NONE, next_squad: 1, hold: (NONE, 0), nav: Nav::default(), raw: Default::default(), bcell: vec![], tcell: vec![], pcell: vec![], deck: vec![], ev: vec![], gs: vec![], gi: vec![], hits: vec![], ai_cmds: vec![], setup, map };
        for ob in s.map.objs.clone() { let (x, y) = (cm(ob.x), cm(ob.y)); match ob.k {
            0..=4 => s.trees.push(Tree { x, y, k: ob.k, hp: 60, fall: 0, down: 0 }), o::WIRE..=o::HEDGEHOG => s.add_prop(ob.k, x, y, ob.rot),
            o::HOUSE..=o::TOWER => { let id = s.buildings.len() as u32 + 1; let b = Building::new(id, ob.k - o::HOUSE, x / M * M, y / M * M, (ob.rot >> 14) as u8, ob.v & 15, ob.v >> 4, ob.w & 15, ob.w >> 4); s.buildings.push(b); }
            o::BRIDGE => { let r = (ob.rot >> 14) as u8 % 2; let l = ob.v.clamp(1, 12) as i32 * 2 * M; let (dx, dy) = if r == 0 { (l, 0) } else { (0, l) }; let z = (s.z(x - dx, y - dy) + s.z(x + dx, y + dy)) / 2; s.bridges.push(Bridge { x: x / M * M, y: y / M * M, rot: r, z: z.max(WATER + 90), spans: vec![700; ob.v.clamp(1, 12) as usize], temp: false }); }
            o::CRATER => s.crater(x, y, cm(150 + ob.v as i32 * 10)), _ => {} } }
        s.zones = s.map.zones.iter().map(|z| Zone { k: z.k, x: cm(z.x), y: cm(z.y), team: NONE, owner: NONE, prog: 0, by: NONE }).collect();
        s.rebuild(); let ps = s.setup.players.clone();
        for (i, p) in ps.iter().enumerate() { s.players.push(Player { team: p.team, ai: p.ai, alive: true, res: [s.setup.res[0] * 10, s.setup.res[1] * 10], air_left: if s.setup.mode == 0 { rules().airstrike.fixed_count } else { 0 }, air_at: 600, ..Default::default() }); s.deploy(i as u8, p); }
        s.vision(); s.ev.clear(); s
    }
    /// Reconstruit les index non sérialisés.
    pub fn rebuild(&mut self) {
        let n = (self.w * self.h) as usize; self.bcell = vec![0; n]; self.tcell = vec![0; n]; self.pcell = vec![0; n]; self.deck = vec![0; n]; self.raw = std::array::from_fn(|_| vec![0; n]); self.nav = Nav { w: self.w, h: self.h, cost: std::array::from_fn(|_| vec![0; n]), ver: 1, flows: vec![] };
        for i in 0..self.trees.len() { if self.trees[i].hp > 0 { if let Some(c) = self.cell(self.trees[i].x, self.trees[i].y) { self.tcell[c] = i as u16 + 1; } } }
        for i in 0..self.props.len() { if self.props[i].hp > 0 { self.mark_prop(i); } }
        for i in 0..self.buildings.len() { self.mark_building(i); }
        for i in 0..self.bridges.len() { self.mark_bridge(i); }
        self.renav(0, 0, self.w - 1, self.h - 1);
    }
    pub fn load(mut self) -> Self { self.rebuild(); self }
    pub fn cell(&self, x: i32, y: i32) -> Option<usize> { let (cx, cy) = (x.div_euclid(M), y.div_euclid(M)); (cx >= 0 && cy >= 0 && cx < self.w && cy < self.h).then(|| (cy * self.w + cx) as usize) }
    /// Altitude du sol en cm (bilinéaire).
    pub fn z(&self, x: i32, y: i32) -> i32 {
        let x = x.clamp(0, self.w * M - 1); let y = y.clamp(0, self.h * M - 1); let (cx, cy, fx, fy) = (x / M, y / M, (x % M) as i64, (y % M) as i64); let g = |a: i32, b: i32| self.height[(b * (self.w + 1) + a) as usize] as i64; let m = M as i64;
        (((g(cx, cy) * (m - fx) + g(cx + 1, cy) * fx) * (m - fy) + (g(cx, cy + 1) * (m - fx) + g(cx + 1, cy + 1) * fx) * fy) / (m * m)) as i32
    }
    pub fn deck_at(&self, x: i32, y: i32) -> Option<(usize, usize)> { let c = self.cell(x, y)?; let b = self.deck[c]; if b == 0 { return None; } let br = &self.bridges[b as usize - 1]; let l = br.spans.len() as i32; let along = if br.rot == 0 { x - br.x } else { y - br.y }; let s = (along + l * 2 * M).div_euclid(4 * M); (s >= 0 && s < l && br.spans[s as usize] > 0).then(|| (b as usize - 1, s as usize)) }
    pub fn foot_z(&self, x: i32, y: i32) -> i32 { match self.deck_at(x, y) { Some((b, _)) => self.bridges[b].z + 25, None => self.z(x, y).max(WATER - 45) } }
    fn mark_prop(&mut self, i: usize) { let p = self.props[i].clone(); for t in [-M * 2 / 3, 0, M * 2 / 3] { let (dx, dy) = polar(p.rot, t); let k = if p.k == o::HEDGEHOG { 0 } else { 1 }; if let Some(c) = self.cell(p.x + dx * k, p.y + dy * k) { self.pcell[c] = if p.hp > 0 { i as u16 + 1 } else if self.pcell[c] == i as u16 + 1 { 0 } else { self.pcell[c] }; } } }
    fn mark_building(&mut self, i: usize) { let (x, y, (hx, hy), down) = { let b = &self.buildings[i]; (b.x, b.y, b.half(), b.down) }; for cy in (y - hy).div_euclid(M)..(y + hy).div_euclid(M) { for cx in (x - hx).div_euclid(M)..(x + hx).div_euclid(M) { if cx >= 0 && cy >= 0 && cx < self.w && cy < self.h { let c = (cy * self.w + cx) as usize; self.bcell[c] = i as u16 + 1; if down { self.cover[c] = 45; } } } } }
    fn mark_bridge(&mut self, i: usize) { let b = self.bridges[i].clone(); let l = b.spans.len() as i32 * 2; let wd = if b.temp { 2 } else { 3 }; for a in -l..l { for t in -wd..wd { let (cx, cy) = if b.rot == 0 { (b.x / M + a, b.y / M + t) } else { (b.x / M + t, b.y / M + a) }; if cx >= 0 && cy >= 0 && cx < self.w && cy < self.h { self.deck[(cy * self.w + cx) as usize] = i as u16 + 1; } } } }
    pub fn renav(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(self.w - 1), y1.min(self.h - 1)); let w1 = self.w + 1;
        for y in y0..=y1 { for x in x0..=x1 { let c = (y * self.w + x) as usize; let h = [0, 1, w1, w1 + 1].map(|d| self.height[(y * w1 + x + d) as usize] as i32); let sl = h.iter().max().unwrap() - h.iter().min().unwrap(); let gr = self.map.ground[c];
            let b = match gr { g::ROAD | g::COBBLE => 4, g::MUD => 7, g::FIELD => 6, g::FORD => 11, g::DEEP | g::ROCK => BLOCK, _ => 5u8 }; let mut v = [b; 4];
            if gr == g::MUD { v[2] = 9; } if v[0] != BLOCK { if sl > 60 { for q in &mut v { *q += 3; } } if sl > 150 { v[1] = BLOCK; v[2] = BLOCK; v[3] = BLOCK; } if sl > 260 { v[0] = BLOCK; } }
            let mut put = |a: [u8; 4]| for i in 0..4 { if v[i] != BLOCK { v[i] = v[i].max(a[i]); } };
            if self.tcell[c] > 0 { put([7, 10, BLOCK, 10]); }
            if self.pcell[c] > 0 { put(match self.props[self.pcell[c] as usize - 1].k { o::WIRE => [16, BLOCK, BLOCK, 7], o::SANDBAG => [8, 10, BLOCK, 8], o::WALL => [10, 10, BLOCK, 8], _ => [6, 8, BLOCK, BLOCK] }); }
            if self.deck_at(x * M + 512, y * M + 512).is_some() { v = [4; 4]; }
            if self.bcell[c] > 0 { let b = &self.buildings[self.bcell[c] as usize - 1]; v = if b.down { [9, BLOCK, BLOCK, 9] } else { [BLOCK; 4] }; }
            if x == 0 || y == 0 || x == self.w - 1 || y == self.h - 1 { v = [BLOCK; 4]; }
            for i in 0..4 { self.raw[i][c] = v[i]; } } }
        for y in (y0 - 1).max(0)..=(y1 + 1).min(self.h - 1) { for x in (x0 - 1).max(0)..=(x1 + 1).min(self.w - 1) { let c = (y * self.w + x) as usize; for i in 0..4 { let mut v = self.raw[i][c]; if i >= 2 && v != BLOCK { for (dx, dy) in D8 { let (a, b) = (x + dx, y + dy); if a >= 0 && b >= 0 && a < self.w && b < self.h && self.raw[i][(b * self.w + a) as usize] == BLOCK { v = BLOCK; } } } self.nav.cost[i][c] = v; } } }
        self.nav.ver += 1; self.ev.push(Ev::Nav);
    }
    fn renav_at(&mut self, x: i32, y: i32, r: i32) { self.renav((x - r) / M - 1, (y - r) / M - 1, (x + r) / M + 1, (y + r) / M + 1); }
    fn add_prop(&mut self, k: u8, x: i32, y: i32, rot: u16) { self.props.push(Prop { k, x, y, rot, hp: match k { o::WIRE => 60, o::SANDBAG => 160, o::WALL => 180, _ => 500 } }); }
    // ---------------------------------------------------------------- création
    fn deploy(&mut self, p: u8, s: &PSetup) {
        let st = self.map.starts.get(s.start as usize).copied().unwrap_or((self.w * 50, self.h * 50)); let (sx, sy) = (cm(st.0), cm(st.1)); let dir = heading(self.w * M / 2 - sx, self.h * M / 2 - sy);
        let mut squads: Vec<u8> = vec![];
        if self.setup.mode == 0 { for (k, share) in ARMIES[(s.army % 4) as usize].iter().enumerate() { let q = unit(k as u8).squad; let n = (share * self.setup.size as i32 / 100 + q / 2) / q; for _ in 0..n.max((*share > 0 && self.setup.size >= 60) as i32) { squads.push(k as u8); } } }
        else {
            let f = |a: u16, r: i32| { let (x, y) = polar(a, r); (sx + x, sy + y) }; let (hx, hy) = f(dir.wrapping_add(32768), 9 * M); self.place(0, hx, hy, 0, p, true); let (bx, by) = f(dir.wrapping_add(16384), 17 * M); self.place(1, bx, by, 0, p, true); squads = vec![k::RIFLE, k::RIFLE, k::SMG, k::SAPPER, k::CAV_RIFLE];
        }
        squads.sort_by_key(|&k| match unit(k).class { Class::Foot => 0, Class::Horse => 2, _ => 1 }); let (mut row, mut col) = (0, 0); let cols = isqrt(squads.len() as i64) as i32 + 2;
        for k in squads { let (ox, oy) = ((col - cols / 2) * 7 * M + 3 * M, 8 * M - row * 6 * M); let (ax, ay) = polar(dir.wrapping_add(16384), ox); let (bx, by) = polar(dir, oy); self.squad(k, p, sx + ax + bx, sy + ay + by, dir); col += 1; if col >= cols { col = 0; row += 1; } }
    }
    pub fn squad(&mut self, kind: u8, p: u8, x: i32, y: i32, dir: u16) -> Vec<u32> {
        let d = unit(kind); let sq = self.next_squad; self.next_squad += 1; let sp = if d.class == Class::Horse { 230 } else { 130 }; let cols = isqrt(d.squad as i64 * 2) as i32;
        (0..d.squad).map(|i| { let (a, b) = (cm((i % cols) * sp - (cols - 1) * sp / 2), cm(-(i / cols) * sp)); let (ax, ay) = polar(dir.wrapping_add(16384), a); let (bx, by) = polar(dir, b); let (ux, uy) = self.nav.snap(ci(d.class), x + ax + bx, y + ay + by); self.spawn(kind, p, sq, ux, uy, dir) }).collect()
    }
    fn spawn(&mut self, kind: u8, owner: u8, squad: u32, x: i32, y: i32, dir: u16) -> u32 {
        let d = unit(kind); let slot = self.free.pop().unwrap_or_else(|| { self.units.push(Unit::default()); self.units.len() as u32 - 1 }) as usize; let gen = (self.units[slot].id >> 16) + 1; let id = gen << 16 | slot as u32;
        self.units[slot] = Unit { id, alive: true, kind, owner, squad, x, y, px: x, py: y, dir, tdir: dir, pdir: dir, ptdir: dir, hp: d.hp, mines: d.mines, mag: [d.w.first().map_or(0, |w| w.mag), d.w.get(1).map_or(0, |w| w.mag)], ..Default::default() };
        self.players[owner as usize].pop += 1; self.players[owner as usize].made += 1; self.ev.push(Ev::Spawn { id }); id
    }
    pub fn get(&self, id: u32) -> Option<&Unit> { self.units.get((id & 0xffff) as usize).filter(|u| u.alive && u.id == id) }
    fn get_mut(&mut self, id: u32) -> Option<&mut Unit> { self.units.get_mut((id & 0xffff) as usize).filter(|u| u.alive && u.id == id) }
    pub fn building(&self, id: u32) -> Option<&Building> { self.buildings.get(id.wrapping_sub(1) as usize) }
    pub fn can_place(&self, def: u8, x: i32, y: i32, rot: u8, p: u8) -> bool {
        let Some(d) = rules().buildings.get(def as usize) else { return false }; let b = Building::new(0, 0, x / M * M, y / M * M, rot % 4, d.len, d.floors, d.skin, d.roof); let (hx, hy) = b.half(); let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        for cy in (b.y - hy) / M - 2..(b.y + hy) / M + 2 { for cx in (b.x - hx) / M - 2..(b.x + hx) / M + 2 { if cx < 3 || cy < 3 || cx > self.w - 4 || cy > self.h - 4 { return false; } let c = (cy * self.w + cx) as usize; if self.bcell[c] > 0 || self.deck[c] > 0 || self.tcell[c] > 0 || matches!(self.map.ground[c], g::FORD | g::DEEP | g::ROCK) { return false; } let z = self.height[(cy * (self.w + 1) + cx) as usize] as i32; lo = lo.min(z); hi = hi.max(z); } }
        hi - lo < 260 && (p == NONE || self.buildings.iter().any(|b| b.owner == p && !b.down && d2(b.x, b.y, x, y) < (45 * M as i64).pow(2)))
    }
    fn place(&mut self, def: u8, x: i32, y: i32, rot: u8, p: u8, done: bool) -> bool {
        let (mut x, mut y) = (x, y); if done { 'f: for r in 0..14 { for a in 0..16u16 { let (dx, dy) = polar(a * 4096, r * 3 * M); if self.can_place(def, x + dx, y + dy, rot, NONE) { x += dx; y += dy; break 'f; } } } } else if !self.can_place(def, x, y, rot, p) { return false; }
        let d = &rules().buildings[def as usize]; let id = self.buildings.len() as u32 + 1; let mut b = Building::new(id, 0, x / M * M, y / M * M, rot % 4, d.len, d.floors, d.skin, d.roof); b.def = def; b.owner = p; b.need = d.time; b.done = if done { d.time } else { 0 };
        let (hx, hy) = b.half(); let z = self.z(b.x, b.y) as i16; for vy in (b.y - hy) / M - 1..=(b.y + hy) / M + 1 { for vx in (b.x - hx) / M - 1..=(b.x + hx) / M + 1 { if vx >= 0 && vy >= 0 && vx <= self.w && vy <= self.h { self.height[(vy * (self.w + 1) + vx) as usize] = z; } } }
        let (bx, by, r) = (b.x, b.y, hx.max(hy)); self.buildings.push(b); let i = self.buildings.len() - 1; self.mark_building(i); self.renav_at(bx, by, r + M);
        for j in 0..self.units.len() { let u = &self.units[j]; if u.alive && (u.x - bx).abs() < hx && (u.y - by).abs() < hy { let p = self.nav.snap(ci(unit(u.kind).class), u.x, u.y); let u = &mut self.units[j]; u.x = p.0; u.y = p.1; } }
        self.ev.push(Ev::Built { b: id }); true
    }
    // ---------------------------------------------------------------- ordres
    pub fn apply(&mut self, p: u8, c: Cmd) {
        if p as usize >= self.players.len() || !self.players[p as usize].alive { return; }
        let pay = |s: &mut Self, c: [i32; 2]| { let r = &mut s.players[p as usize].res; if r[0] >= c[0] * 10 && r[1] >= c[1] * 10 { r[0] -= c[0] * 10; r[1] -= c[1] * 10; true } else { s.ev.push(Ev::Msg { p, k: 0 }); false } };
        let lim = |x: i32, m: i32| x.clamp(M, m * M - M - 1);
        match c {
            Cmd::Order { mut units, k, x, y, id, queue, form, face } => { units.truncate(4096); units.sort_unstable(); units.dedup(); units.retain(|&u| self.get(u).is_some_and(|u| u.owner == p && u.in_u == 0)); self.order(&units, k, lim(x, self.w), lim(y, self.h), id, queue, form, face); }
            Cmd::Stop { units } => for u in units { if let Some(u) = self.get_mut(u) { if u.owner == p { u.q.clear(); u.tgt = 0; } } },
            Cmd::Produce { b, kind } => { let Some(d) = rules().units.get(kind as usize) else { return }; let ok = self.building(b).is_some_and(|b| b.owner == p && !b.down && b.done >= b.need && b.queue.len() < 8 && (rules().buildings[b.def as usize].id == d.at || b.def == 0 && d.class.foot() && kind < 2)); let pl = &self.players[p as usize]; if ok && pl.pop + d.squad > pl.popmax { self.ev.push(Ev::Msg { p, k: 1 }); return; } if ok && pay(self, d.cost) { self.buildings[b as usize - 1].queue.push(kind); } }
            Cmd::Cancel { b } => if let Some(q) = self.buildings.get_mut(b.wrapping_sub(1) as usize).filter(|b| b.owner == p) { if let Some(k) = q.queue.pop() { if q.queue.is_empty() { q.prog = 0; } let c = unit(k).cost; let r = &mut self.players[p as usize].res; r[0] += c[0] * 10; r[1] += c[1] * 10; } },
            Cmd::Rally { b, x, y } => { let (x, y) = (lim(x, self.w), lim(y, self.h)); if let Some(q) = self.buildings.get_mut(b.wrapping_sub(1) as usize).filter(|b| b.owner == p) { q.rally = Some((x, y)); } }
            Cmd::Build { def, x, y, rot } => { let Some(d) = rules().buildings.get(def as usize) else { return }; if self.setup.mode == 1 && self.can_place(def, x, y, rot, p) && pay(self, d.cost) { self.place(def, x, y, rot, p, false); } else { self.ev.push(Ev::Msg { p, k: 2 }); } }
            Cmd::Defense { k, x, y, rot } => { let Some(d) = rules().defenses.get(k as usize) else { return }; let (x, y) = (lim(x, self.w), lim(y, self.h)); let near = self.units.iter().any(|u| u.alive && u.owner == p && unit(u.kind).class.foot() && d2(u.x, u.y, x, y) < (25 * M as i64).pow(2)); let c = self.cell(x, y).unwrap_or(0); if self.setup.mode == 1 && near && self.bcell[c] == 0 && self.pcell[c] == 0 && self.deck[c] == 0 && self.map.ground[c] != g::DEEP && self.props.len() < 60000 && pay(self, d.cost) { self.add_prop(if k == 0 { o::WIRE } else { o::SANDBAG }, x, y, rot); let i = self.props.len() - 1; self.mark_prop(i); self.renav_at(x, y, 2 * M); self.ev.push(Ev::Obj { k: 0 }); } else { self.ev.push(Ev::Msg { p, k: 2 }); } }
            Cmd::Air { x, y, dir } => { let a = &rules().airstrike; let pl = &self.players[p as usize]; if self.tick < pl.air_at || self.setup.mode == 0 && pl.air_left <= 0 { self.ev.push(Ev::Msg { p, k: 3 }); return; } if self.setup.mode == 0 || pay(self, a.cost) { let pl = &mut self.players[p as usize]; pl.air_left -= 1; pl.air_at = self.tick + a.cooldown; let (x, y) = (lim(x, self.w), lim(y, self.h)); self.strikes.push(Strike { x, y, dir, at: self.tick + a.delay, owner: p, n: 0 }); self.ev.push(Ev::Plane { x, y, dir }); } }
            Cmd::Eject { id } => { if id < 65536 { let l = self.buildings.get(id.wrapping_sub(1) as usize).map(|b| b.inside.clone()).unwrap_or_default(); for u in l { if self.get(u).is_some_and(|u| u.owner == p) { self.leave(u); } } } else if self.get(id).is_some_and(|u| u.owner == p) { self.unload(id); } }
            Cmd::Surrender => self.defeat(p), Cmd::ToAi => self.players[p as usize].ai = 2,
        }
    }
    pub fn order(&mut self, ids: &[u32], k: Ok_, x: i32, y: i32, id: u32, queue: bool, form: u8, face: Option<u16>) {
        if ids.is_empty() { return; }
        let n = ids.len() as i32; let (mut mx, mut my) = (0i64, 0i64); for &u in ids { let u = self.get(u).unwrap(); mx += u.x as i64; my += u.y as i64; } let (mx, my) = ((mx / n as i64) as i32, (my / n as i64) as i32);
        let dir = face.unwrap_or_else(|| if d2(mx, my, x, y) < (M as i64).pow(2) { self.get(ids[0]).unwrap().dir } else { heading(x - mx, y - my) }); let r = dir.wrapping_add(16384); let posn = matches!(k, Ok_::Move | Ok_::AMove | Ok_::Patrol | Ok_::Hold | Ok_::Mine);
        // Emplacements triés par profondeur puis largeur pour limiter les croisements.
        let mut v: Vec<(i32, i32, u32)> = ids.iter().map(|&i| { let u = self.get(i).unwrap(); let (dx, dy) = ((u.x - mx) as i64, (u.y - my) as i64); let rank = match unit(u.kind).class { Class::Track => 0, Class::Foot => 1, Class::Horse => 2, Class::Wheel => 3 }; (((dx * sin(r) as i64 + dy * cos(r) as i64) >> 14) as i32, rank, i) }).collect();
        v.sort_by_key(|a| (a.1, a.0, a.2)); let mut slots = vec![]; let (mut i, mut depth) = (0usize, 0i32);
        while i < v.len() { let rk = v[i].1; let sp = match rk { 0 | 3 => 520, 2 => 260, _ if k == Ok_::Mine => 350, _ => 150 }; let cnt = v[i..].iter().take_while(|a| a.1 == rk).count() as i32; let cols = match form { 1 => cnt.min(40), 2 => 3.min(cnt), _ => (isqrt(cnt as i64 * 3) as i32).max(1) }; let mut left = cnt;
            while left > 0 { let c = left.min(cols); let s = i + (cnt - left) as usize; let mut row: Vec<_> = v[s..s + c as usize].to_vec(); row.sort_by_key(|a| (a.0, a.2)); for (j, a) in row.iter().enumerate() { slots.push((a.2, cm(j as i32 * sp - (c - 1) * sp / 2), cm(-depth))); } left -= c; depth += sp; } i += cnt as usize; }
        let off = cm(depth / 2 - 75);
        for (uid, a, b) in slots {
            let cl = ci(unit(self.get(uid).unwrap().kind).class); let (sx, sy) = if posn && n > 1 { let (p, q) = (polar(r, a), polar(dir, b + off)); (x + p.0 + q.0, y + p.1 + q.1) } else { (x, y) }; let (sx, sy) = if posn { self.nav.snap(cl, sx, sy) } else { (sx, sy) }; let g = self.nav.snap(cl, x, y);
            let was = self.get(uid).unwrap().in_b; if was != 0 && !matches!(k, Ok_::Attack | Ok_::AttackB | Ok_::Ground) { self.leave(uid); }
            let u = self.get_mut(uid).unwrap(); let old = (u.x, u.y); if !queue { u.q.clear(); u.tgt = 0; u.work = 0; } u.wt = 0; u.stuck = 0; let od = Order { k, x: sx, y: sy, gx: g.0, gy: g.1, id }; if k == Ok_::Idle { continue; } if u.q.len() < 16 { u.q.push(od); if k == Ok_::Patrol { let s = self.nav.snap(cl, old.0, old.1); self.units[(uid & 0xffff) as usize].q.push(Order { k, x: s.0, y: s.1, gx: s.0, gy: s.1, id: 0 }); } }
        }
    }
    pub fn leave(&mut self, id: u32) { let Some(b) = self.get(id).map(|u| u.in_b) else { return }; if b == 0 { return; } let bl = &mut self.buildings[b as usize - 1]; bl.inside.retain(|&u| u != id); if bl.inside.is_empty() && bl.def == 255 { bl.owner = 255; } let (dx, dy) = bl.to_world(cm(100), cm(bl.dep as i32 * 100 + 140)); let j = self.rng.range(-M, M); let p = self.nav.snap(0, dx + j, dy + j / 2); let u = self.get_mut(id).unwrap(); u.in_b = 0; u.x = p.0; u.y = p.1; u.px = p.0; u.py = p.1; }
    fn unload(&mut self, id: u32) { let Some(u) = self.get(id) else { return }; let (l, x, y, d) = (u.cargo.clone(), u.x, u.y, u.dir); self.get_mut(id).unwrap().cargo.clear(); for (i, c) in l.iter().enumerate() { let (a, b) = (polar(d.wrapping_add(32768), 3 * M + (i as i32 / 3) * M), polar(d.wrapping_add(16384), (i as i32 % 3 - 1) * M)); let p = self.nav.snap(0, x + a.0 + b.0, y + a.1 + b.1); if let Some(u) = self.get_mut(*c) { u.in_u = 0; u.x = p.0; u.y = p.1; u.px = p.0; u.py = p.1; u.q.clear(); } } }
    // ---------------------------------------------------------------- boucle
    pub fn step(&mut self, cmds: &[(u8, Cmd)]) {
        self.ev.clear(); self.tick += 1;
        for (p, c) in std::mem::take(&mut self.ai_cmds) { self.apply(p, c); }
        for (p, c) in cmds { self.apply(*p, c.clone()); }
        for u in &mut self.units { u.px = u.x; u.py = u.y; u.pdir = u.dir; u.ptdir = u.tdir; }
        self.index(); for i in 0..self.units.len() { if self.units[i].alive { self.tick_unit(i); } }
        self.tick_shells(); self.tick_strikes(); self.tick_mines(); self.apply_hits();
        if self.tick % 2 == 0 { self.tick_buildings(); }
        if self.tick % 10 == 0 { self.tick_zones(); self.vision(); }
        if self.tick % 20 == 0 { self.check_end(); }
        if self.winner == NONE { for p in 0..self.players.len() as u8 { if self.players[p as usize].ai > 0 && self.players[p as usize].alive { crate::ai::think(self, p); } } }
    }
    fn index(&mut self) {
        let (gw, gh) = (self.w / 4 + 1, self.h / 4 + 1); let n = (gw * gh) as usize; let mut c = vec![0u32; n + 1]; let key = |u: &Unit| ((u.y / G).clamp(0, gh - 1) * gw + (u.x / G).clamp(0, gw - 1)) as usize;
        for u in &self.units { if u.alive && u.in_u == 0 { c[key(u) + 1] += 1; } } for i in 0..n { c[i + 1] += c[i]; } self.gi.clear(); self.gi.resize(c[n] as usize, 0); let mut f = c.clone();
        for (i, u) in self.units.iter().enumerate() { if u.alive && u.in_u == 0 { let k = key(u); self.gi[f[k] as usize] = i as u32; f[k] += 1; } } self.gs = c;
    }
    pub fn near(&self, x: i32, y: i32, r: i32, mut f: impl FnMut(usize, &Unit, i64)) {
        let (gw, gh) = (self.w / 4 + 1, self.h / 4 + 1); if self.gs.len() < (gw * gh) as usize { return; } let r2 = (r as i64).pow(2);
        for cy in ((y - r) / G).max(0)..=((y + r) / G).min(gh - 1) { for cx in ((x - r) / G).max(0)..=((x + r) / G).min(gw - 1) { let k = (cy * gw + cx) as usize; for j in self.gs[k]..self.gs[k + 1] { let i = self.gi[j as usize] as usize; let u = &self.units[i]; if u.alive { let d = d2(x, y, u.x, u.y); if d <= r2 { f(i, u, d); } } } } }
    }
    pub fn team(&self, p: u8) -> u8 { self.players.get(p as usize).map_or(NONE, |p| p.team) }
    pub fn foe(&self, a: u8, b: u8) -> bool { a != b && a != NONE && b != NONE && self.team(a) != self.team(b) }
    pub fn seen(&self, team: u8, x: i32, y: i32) -> bool { !self.setup.fog || self.vis[team as usize & 7][((y / G).clamp(0, self.h / 4) * (self.w / 4 + 1) + (x / G).clamp(0, self.w / 4)) as usize] == 2 }
    fn vision(&mut self) {
        if !self.setup.fog { return; } let gw = self.w / 4 + 1; let gh = self.h / 4 + 1; for v in &mut self.vis { for c in v.iter_mut() { *c = (*c).min(1); } }
        let mut src: Vec<(u8, i32, i32, i32)> = self.units.iter().filter(|u| u.alive).map(|u| (self.team(u.owner), u.x / G, u.y / G, unit(u.kind).sight / 4)).collect(); src.extend(self.buildings.iter().filter(|b| b.def != 255 && !b.down).map(|b| (self.team(b.owner), b.x / G, b.y / G, 11))); src.sort_unstable(); src.dedup();
        for (t, cx, cy, r) in src { let v = &mut self.vis[t as usize & 7]; for dy in -r..=r { let y = cy + dy; if y < 0 || y >= gh { continue; } let hw = isqrt((r * r - dy * dy) as i64) as i32; for x in (cx - hw).max(0)..=(cx + hw).min(gw - 1) { v[(y * gw + x) as usize] = 2; } } }
    }
    /// Ligne de tir : relief et bâtiments.
    pub fn los(&self, ax: i32, ay: i32, az: i32, bx: i32, by: i32, bz: i32, skip: u32) -> bool {
        let n = dist(ax, ay, bx, by) / M; if n <= 1 { return true; }
        for i in 1..n { let x = ax + ((bx - ax) as i64 * i as i64 / n as i64) as i32; let y = ay + ((by - ay) as i64 * i as i64 / n as i64) as i32; let z = az + (bz - az) * i / n; let Some(c) = self.cell(x, y) else { return false }; let b = self.bcell[c]; if b > 0 && b as u32 != skip { let bl = &self.buildings[b as usize - 1]; if !bl.down && z < self.z(bl.x, bl.y) + bl.height_cm() { return false; } } if i > 1 && z < self.z(x, y) - 30 { return false; } }
        true
    }
    pub fn cover_of(&self, u: &Unit) -> i32 {
        if u.in_b != 0 { return 68; } let d = unit(u.kind); if !d.class.foot() { return 0; } let mut c = 0; let (cx, cy) = (u.x.div_euclid(M), u.y.div_euclid(M));
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { if let Some(i) = self.cell((cx + dx) * M, (cy + dy) * M) { if self.pcell[i] > 0 && matches!(self.props[self.pcell[i] as usize - 1].k, o::SANDBAG | o::WALL) { c = c.max(48); } if dx == 0 && dy == 0 { c = c.max(self.cover[i] as i32); if self.tcell[i] > 0 { c = c.max(28); } } } }
        if u.still > 40 { c += 14; } c.min(72)
    }
    fn weapon_for(&self, u: &Unit, t: &Unit, d: i32) -> Option<usize> {
        let (df, dt) = (unit(u.kind), unit(t.kind)); let mut b = None; let mut bs = 0;
        for (i, w) in df.w.iter().enumerate() { if d > cm(w.range) + if w.k == Wk::Sabre { cm(dt.radius) } else { 0 } || d < cm(w.min) { continue; } let mut e = w.dmg * if w.pen >= dt.armor { 100 } else { w.pen * 50 / dt.armor.max(1) } * w.acc / w.reload.max(1) as i32; if w.splash > 0 && !dt.class.vehicle() { e = e * 3 / 2; } if dt.class.vehicle() && w.splash > 0 { e *= 3; } if u.cool[i] > 0 && w.reload > 20 { e = e * 2 / 3; } if e > bs { bs = e; b = Some(i); } } b
    }
    fn reach(u: &Unit) -> i32 { unit(u.kind).w.iter().map(|w| cm(w.range)).max().unwrap_or(0) }
    fn acquire(&self, u: &Unit, r: i32) -> u32 {
        let team = self.team(u.owner); let uz = self.eye(u); let mut best: Vec<(i64, u32)> = vec![]; let melee = unit(u.kind).w.first().is_some_and(|w| w.k == Wk::Sabre);
        self.near(u.x, u.y, r, |_, t, d| { if !self.foe(u.owner, t.owner) || !self.seen(team, t.x, t.y) { return; } let td = unit(t.kind); let ds = isqrt(d) as i32; let mut s = d / 1024; let pen = unit(u.kind).w.iter().map(|w| w.pen).max().unwrap_or(0); if td.armor > pen * 2 { s = s * 6 + (1 << 22); } if melee && t.in_b != 0 || melee && td.armor > 20 { return; } if td.w.is_empty() { s *= 2; } if self.weapon_for(u, t, ds).is_none() && !melee && r <= Self::reach(u) { return; } if t.id == u.tgt { s = s * 2 / 3; } best.push((s, t.id)); });
        best.sort_unstable(); for (_, id) in best.iter().take(5) { let t = self.get(*id).unwrap(); if melee || self.los(u.x, u.y, uz, t.x, t.y, self.eye(t), t.in_b.max(u.in_b)) || u.in_b != 0 && t.in_b != 0 && u.in_b == t.in_b { return *id; } } 0
    }
    pub fn eye(&self, u: &Unit) -> i32 { if u.in_b != 0 { let b = &self.buildings[u.in_b as usize - 1]; return self.z(b.x, b.y) + b.floors as i32 * FLOOR_CM - 100; } self.foot_z(u.x, u.y) + if unit(u.kind).class == Class::Foot { 150 } else { 220 } }
    /// Déplacement ; vrai à l'arrivée.
    fn go(&mut self, u: &mut Unit, x: i32, y: i32, gx: i32, gy: i32, tol: i32) -> bool {
        let d = dist(u.x, u.y, x, y); if d <= tol || u.stuck > 60 && d < 9 * M { return true; } if u.stuck > 220 { u.stuck = 0; return true; }
        let cl = ci(unit(u.kind).class);
        if u.wt <= self.tick || d2(u.x, u.y, u.wx, u.wy) < (M as i64 * 5 / 4).pow(2) { let (tx, ty) = if d > 15 * M && d2(x, y, gx, gy) < (40 * M as i64).pow(2) { (gx, gy) } else { (x, y) }; match self.nav.way(cl, u.x, u.y, tx, ty, self.tick) { Some(p) => { u.wx = p.0; u.wy = p.1; } None => return true } u.wt = self.tick + 8 + (u.id % 5); }
        let want = heading(u.wx - u.x, u.wy - u.y); self.drive(u, want, d); false
    }
    fn drive(&mut self, u: &mut Unit, want: u16, left: i32) {
        let d = unit(u.kind); let cl = ci(d.class); let c = self.cell(u.x, u.y).unwrap_or(0); let cost = self.raw[cl][c]; let mut v = cm(d.speed) / TPS as i32;
        v = v * match cost { 0..=4 => 115, 5 | 6 => 100, 7..=8 => 85, 9..=11 => 62, BLOCK => 60, _ => 28 } / 100; if d.class.foot() { v = v * (100 - u.supp.min(100) / 2) / 100; }
        let rate = match d.class { Class::Foot => 5000, Class::Horse => 2200, Class::Wheel => 1000, Class::Track => 700 }; u.dir = turn(u.dir, want, rate); let off = adiff(u.dir, want);
        if d.class.vehicle() { let m = if off > 12000 { 0 } else if off > 5000 { v / 3 } else { v }; let m = m.min(left / 6 + 14); u.spd += (m - u.spd).clamp(-4, 2); v = u.spd; } else if off > 14000 { v /= 3; }
        let (dx, dy) = polar(u.dir, v); self.shift(u, dx, dy); u.moving = v > 3; u.still = 0;
    }
    fn shift(&mut self, u: &mut Unit, dx: i32, dy: i32) {
        let cl = ci(unit(u.kind).class); let cur = self.nav.free(cl, u.x, u.y); let lim = |v: i32, m: i32| v.clamp(M, m * M - M - 1); let (nx, ny) = (lim(u.x + dx, self.w), lim(u.y + dy, self.h)); let (ox, oy) = (u.x, u.y);
        if !cur || self.nav.free(cl, nx, ny) { u.x = nx; u.y = ny; } else if self.nav.free(cl, nx, u.y) { u.x = nx; } else if self.nav.free(cl, u.x, ny) { u.y = ny; }
        if d2(ox, oy, u.x, u.y) * 9 < (dx as i64 * dx as i64 + dy as i64 * dy as i64) { u.stuck += 1; }
    }
    fn tick_unit(&mut self, i: usize) {
        let mut u = std::mem::take(&mut self.units[i]); let d = unit(u.kind); let t = self.tick;
        for w in 0..2 { u.cool[w] = u.cool[w].saturating_sub(1); } u.supp = (u.supp - 1 - (t % 2) as i32).max(0); u.moving = false; u.still = u.still.saturating_add(1);
        if u.in_u != 0 { if let Some(c) = self.get(u.in_u) { u.x = c.x; u.y = c.y; } else { u.in_u = 0; } self.units[i] = u; return; }
        if d.class.vehicle() && u.spd > 0 { u.spd -= 1; }
        let od = u.q.first().copied().unwrap_or_default(); let mut done = false; let staggered = (t + u.id * 7) % 10 == 0; let reach = Self::reach(&u); let melee = d.w.first().is_some_and(|w| w.k == Wk::Sabre);
        if u.tgt != 0 && self.get(u.tgt).is_none_or(|q| q.in_u != 0 || !self.foe(u.owner, q.owner)) { u.tgt = 0; }
        let fighting = !matches!(od.k, Ok_::Attack | Ok_::Garrison | Ok_::Board | Ok_::Bridge) && !(od.k == Ok_::Move && !d.turret && !melee); if staggered && fighting && !d.w.is_empty() { u.tgt = self.acquire(&u, if melee { cm(if od.k == Ok_::Move { 300 } else if od.k == Ok_::Hold { 400 } else { 2600 }) } else { reach }); }
        match od.k {
            Ok_::Idle | Ok_::Hold => { let mut m = false; if od.k == Ok_::Hold && !(u.in_b != 0) && u.still < 65535 && u.work == 0 { if self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5) { u.work = 1; } else { m = true; } } if !m { if u.tgt != 0 { self.engage(&mut u, melee && od.k == Ok_::Idle); } else { self.yield_(&mut u); } } }
            Ok_::Move => { done = u.in_b != 0 || self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5); if u.tgt != 0 { self.fire(&mut u); } }
            Ok_::AMove | Ok_::Patrol => if u.tgt != 0 { self.engage(&mut u, true); u.wt = 0; } else if self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5) { done = true; if od.k == Ok_::Patrol && u.q.len() < 16 { u.q.push(od); } },
            Ok_::Attack => if od.id < 65536 { done = true; } else if self.get(od.id).is_some_and(|q| q.in_u == 0 && self.seen(self.team(u.owner), q.x, q.y)) { u.tgt = od.id; self.engage(&mut u, true); } else { done = true; u.tgt = 0; },
            Ok_::AttackB => { let b = self.building(od.id).filter(|b| !b.down && (b.owner == NONE || self.foe(u.owner, b.owner))).map(|b| (b.x, b.y, b.half())); if let Some((bx, by, (hx, hy))) = b { let (px, py) = (u.x.clamp(bx - hx, bx + hx), u.y.clamp(by - hy, by + hy)); let w = d.w.iter().position(|w| w.splash > 0); let r = if melee { cm(260) } else { w.map_or(reach, |w| cm(d.w[w].range)) * 9 / 10 }; if dist(u.x, u.y, px, py) > r { let p = self.nav.snap(ci(d.class), px, py); self.go(&mut u, p.0, p.1, p.0, p.1, M); } else { self.fire_at(&mut u, w.unwrap_or(0), bx, by, Some(od.id)); } } else { done = true; } }
            Ok_::Ground => { let w = d.w.iter().position(|w| w.splash > 0).unwrap_or(0); if d.w.is_empty() { done = true; } else { let q = dist(u.x, u.y, od.x, od.y); if q > cm(d.w[w].range) { self.go(&mut u, od.x, od.y, od.gx, od.gy, M); } else if self.fire_at(&mut u, w, od.x, od.y, None) { u.work += 1; done = u.work >= if d.class.foot() { 1 } else { 5 }; } } }
            Ok_::Garrison => { let b = self.building(od.id).filter(|b| !b.down && b.inside.len() < b.cap() && d.class.foot() && (b.owner == NONE || b.owner == u.owner)).map(|b| (b.x, b.y, b.half())); if let Some((bx, by, (hx, hy))) = b { let (px, py) = (u.x.clamp(bx - hx, bx + hx), u.y.clamp(by - hy, by + hy)); if dist(u.x, u.y, px, py) < 2 * M { let id = u.id; let bl = &mut self.buildings[od.id as usize - 1]; bl.inside.push(id); if bl.def == 255 { bl.owner = u.owner; } u.in_b = od.id; u.x = bx; u.y = by; u.px = bx; u.py = by; done = true; } else { let p = self.nav.snap(0, px, py); if self.go(&mut u, p.0, p.1, p.0, p.1, M / 3) { done = true; } } } else { done = true; } }
            Ok_::Board => { let c = self.get(od.id).filter(|c| c.owner == u.owner && d.class.foot() && c.cargo.len() < unit(c.kind).cargo as usize).map(|c| (c.x, c.y)); if let Some((x, y)) = c { if dist(u.x, u.y, x, y) < 4 * M { let id = u.id; self.get_mut(od.id).unwrap().cargo.push(id); u.in_u = od.id; done = true; } else { self.go(&mut u, x, y, x, y, M); } } else { done = true; } }
            Ok_::Unload => if self.go(&mut u, od.x, od.y, od.gx, od.gy, 2 * M) { done = true; u.work = 9999; },
            Ok_::Mine => if u.mines == 0 { done = true; } else if self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5) { u.work += 1; if u.work > 50 { u.work = 0; u.mines -= 1; done = true; if self.mines.iter().all(|m| d2(m.x, m.y, u.x, u.y) > (M as i64 * 3 / 2).pow(2)) { self.mines.push(Mine { x: u.x, y: u.y, owner: u.owner, armed: t + 60, seen: 1 << self.team(u.owner) }); self.ev.push(Ev::Obj { k: 1 }); } } },
            Ok_::Bridge => done = self.lay(&mut u, od),
        }
        if d.class == Class::Track && u.moving { self.crush(&u); }
        if d.turret { let want = if let Some(q) = self.get(u.tgt) { heading(q.x - u.x, q.y - u.y) } else if matches!(od.k, Ok_::Ground | Ok_::AttackB) { heading(od.x - u.x, od.y - u.y) } else { u.dir }; u.tdir = turn(u.tdir, want, 650); } else { u.tdir = u.dir; }
        if u.in_b == 0 { // écartement
            let (mut px, mut py) = (0, 0); let ra = cm(d.radius); self.near(u.x, u.y, ra + cm(180), |_, q, dd| { if q.in_b != 0 { return; } let qd = unit(q.kind); let s = ra + cm(qd.radius); if dd >= (s as i64).pow(2) { return; } if d.class.vehicle() && !qd.class.vehicle() { return; } let l = isqrt(dd) as i32; let push = ((s - l) / 3).min(if qd.class.vehicle() && !d.class.vehicle() { 160 } else { 70 }); let (dx, dy) = if l < 8 { polar((u.id.wrapping_mul(40503) >> 3) as u16, push) } else { (((u.x - q.x) as i64 * push as i64 / l as i64) as i32, ((u.y - q.y) as i64 * push as i64 / l as i64) as i32) }; px += dx; py += dy; });
            if px != 0 || py != 0 { let s = u.stuck; self.shift(&mut u, px.clamp(-170, 170), py.clamp(-170, 170)); u.stuck = s; }
        }
        if !u.moving && u.stuck > 0 && u.q.is_empty() { u.stuck = 0; }
        if done { if !u.q.is_empty() { u.q.remove(0); } let un = od.k == Ok_::Unload && u.work == 9999; u.work = 0; u.stuck = 0; u.wt = 0; u.tgt = 0; let id = u.id; self.units[i] = u; if un { self.unload(id); } return; }
        self.units[i] = u;
    }
    /// Laisse passer les véhicules amis et sort des obstacles.
    fn yield_(&mut self, u: &mut Unit) { if u.in_b == 0 && !self.nav.free(ci(unit(u.kind).class), u.x, u.y) && (self.tick + u.id) % 4 == 0 { let p = self.nav.snap(ci(unit(u.kind).class), u.x, u.y); let (dx, dy) = ((p.0 - u.x).clamp(-120, 120), (p.1 - u.y).clamp(-120, 120)); u.x += dx; u.y += dy; } }
    fn engage(&mut self, u: &mut Unit, chase: bool) {
        let Some(t) = self.get(u.tgt) else { return }; let (tx, ty, tid, tb) = (t.x, t.y, t.id, t.in_b); let d = dist(u.x, u.y, tx, ty); let can = self.weapon_for(u, t, d).is_some(); let ez = self.eye(t); let melee = unit(u.kind).w.first().is_some_and(|w| w.k == Wk::Sabre);
        let see = melee || u.in_b != 0 && u.in_b == tb || self.los(u.x, u.y, self.eye(u), tx, ty, ez, tb.max(u.in_b)); let _ = tid;
        if can && see { self.fire(u); } else if chase && u.in_b == 0 { let g = if d > 12 * M { (tx / (4 * M) * 4 * M + 2 * M, ty / (4 * M) * 4 * M + 2 * M) } else { (tx, ty) }; let g = self.nav.snap(ci(unit(u.kind).class), g.0, g.1); if self.go(u, g.0, g.1, g.0, g.1, M / 2) && !melee { u.tgt = 0; } } else { u.tgt = 0; }
    }
    fn fire(&mut self, u: &mut Unit) {
        let Some(t) = self.get(u.tgt).cloned() else { return }; let d = unit(u.kind); let ds = dist(u.x, u.y, t.x, t.y); let Some(wi) = self.weapon_for(u, &t, ds) else { return }; let h = heading(t.x - u.x, t.y - u.y);
        if !d.turret && u.in_b == 0 && !u.moving { u.dir = turn(u.dir, h, if d.class.foot() { 6000 } else { 3500 }); if adiff(u.dir, h) > 7000 { return; } } if d.turret && adiff(u.tdir, h) > 2500 { return; }
        let w = &d.w[wi]; if u.cool[wi] > 0 { return; } if u.moving && !matches!(w.k, Wk::Sabre | Wk::Smg) && !d.turret { return; }
        u.cool[wi] = w.reload + self.rng.below(w.reload as i32 / 5 + 1) as u16; if w.mag > 0 { u.mag[wi] = u.mag[wi].saturating_sub(1); if u.mag[wi] == 0 { u.mag[wi] = w.mag; u.cool[wi] = w.magreload; } }
        u.fire = self.tick; u.fk = wi as u8; let (sx, sy, sz) = (u.x, u.y, self.eye(u)); let tz = self.eye(&t) - 40;
        if w.splash > 0 { let mut e = cm(60 + ds / M * 3) * (130 - w.acc) / 60; if u.moving { e *= 2; } let (ex, ey) = polar(self.rng.next() as u16, self.rng.below(e)); let lead = if t.moving { polar(t.dir, cm(unit(t.kind).speed) / 20 * (ds / (if w.arc { 700 } else { 3500 }))) } else { (0, 0) }; self.shell(u, w, t.x + ex + lead.0, t.y + ey + lead.1, if t.in_b != 0 { tz } else { self.foot_z(t.x, t.y) + 30 }, sz, t.id); return; }
        let td = unit(t.kind); let mut acc = w.acc; if w.k != Wk::Sabre { acc = acc * (100 - ds / (cm(w.range) / 45).max(1)) / 100; acc = acc * (100 - self.cover_of(&t)) / 100; if t.moving { acc = acc * 82 / 100; } if u.moving { acc = acc * 60 / 100; } if u.in_b != 0 { acc = acc * 115 / 100; } acc = acc * (100 - u.supp.min(100) / 2) / 100; if td.class.vehicle() { acc = acc * 3 / 2; } }
        let hit = self.rng.pct(acc); if hit { let mut dm = w.dmg; if w.pen < td.armor { dm = dm * w.pen / td.armor.max(1) / 2; } if w.k == Wk::Sabre && d.class == Class::Horse && u.moving { dm = dm * 3 / 2; } self.hits.push((t.id, dm * self.rng.range(80, 120) / 100, w.supp, u.owner, false)); } else if w.supp > 0 { self.hits.push((t.id, 0, w.supp / 2 + 1, u.owner, false)); }
        self.ev.push(Ev::Shot { id: u.id, k: w.k, x: sx, y: sy, z: sz, tx: t.x, ty: t.y, tz, hit });
    }
    fn shell(&mut self, u: &Unit, w: &Weapon, tx: i32, ty: i32, tz: i32, sz: i32, id: u32) { let ds = dist(u.x, u.y, tx, ty); let n = (ds / if w.arc { 700 } else { 3500 }).max(3) as u16; self.shells.push(Shell { x: u.x, y: u.y, z: sz, tx, ty, tz, t: 0, n, dmg: w.dmg, pen: w.pen, splash: cm(w.splash), owner: u.owner, arc: w.arc, id }); self.ev.push(Ev::Shot { id: u.id, k: w.k, x: u.x, y: u.y, z: sz, tx, ty, tz, hit: true }); }
    /// Tir sur un point ou un bâtiment.
    fn fire_at(&mut self, u: &mut Unit, wi: usize, x: i32, y: i32, b: Option<u32>) -> bool {
        let d = unit(u.kind); if d.w.is_empty() { return false; } let h = heading(x - u.x, y - u.y); if d.turret { u.tdir = turn(u.tdir, h, 650); if adiff(u.tdir, h) > 1500 { return false; } } else if u.in_b == 0 { u.dir = turn(u.dir, h, 5000); if adiff(u.dir, h) > 5000 { return false; } } if u.cool[wi] > 0 { return false; }
        let w = &d.w[wi]; u.cool[wi] = w.reload; u.fire = self.tick; u.fk = wi as u8; let sz = self.eye(u);
        if let Some(b) = b { let bl = &self.buildings[b as usize - 1]; let mut c: Vec<(i64, usize)> = (0..bl.elems.len()).filter(|&i| bl.elems[i].st < 2 && !matches!(bl.elems[i].k, Ek::Slab)).map(|i| { let p = bl.elem_pos(i); (d2(u.x, u.y, p.0, p.1) + (p.2 as i64 * M as i64 / 100).pow(2) / 2, i) }).collect(); c.sort_unstable(); if c.is_empty() { return true; } let i = c[self.rng.below(c.len().min(7) as i32) as usize].1; let p = bl.elem_pos(i); let tz = self.z(bl.x, bl.y) + p.2;
            if w.splash > 0 { self.shell(u, w, p.0, p.1, tz, sz, 0); } else { let dm = if w.k == Wk::Sabre { 10 } else { w.dmg / 8 }; self.damage_elem(b, i, dm, u.owner); self.settle(b, u.owner); self.ev.push(Ev::Shot { id: u.id, k: w.k, x: u.x, y: u.y, z: sz, tx: p.0, ty: p.1, tz, hit: false }); } return true; }
        if w.splash > 0 { let e = self.rng.below(cm(90)); let (ex, ey) = polar(self.rng.next() as u16, e); let z = self.foot_z(x, y); self.shell(u, w, x + ex, y + ey, z, sz, 0); } true
    }
    fn lay(&mut self, u: &mut Unit, od: Order) -> bool {
        // Cherche l'eau devant le point visé et pose une travée temporaire dans l'axe dominant.
        if u.mines == 99 { return true; } let near = self.nav.snap(ci(Class::Track), od.x, od.y); if dist(u.x, u.y, near.0, near.1) > 6 * M { return self.go(u, near.0, near.1, near.0, near.1, M) && dist(u.x, u.y, near.0, near.1) > 9 * M; }
        let mut best: Option<(i32, i32, i32, u8, i32)> = None; let wet = |s: &Self, x: i32, y: i32| s.cell(x, y).is_none_or(|c| matches!(s.map.ground[c], g::DEEP | g::FORD) && s.deck_at(x, y).is_none());
        for r in 0..2u8 { let st = |k: i32| if r == 0 { (od.x + k * M, od.y) } else { (od.x, od.y + k * M) }; let mut c = None; for k in 0..9 { for s in [k, -k] { let p = st(s); if wet(self, p.0, p.1) { c = Some(s); break; } } if c.is_some() { break; } } let Some(c) = c else { continue }; let (mut a, mut b) = (c, c); while a > c - 26 && { let p = st(a - 1); wet(self, p.0, p.1) } { a -= 1; } while b < c + 26 && { let p = st(b + 1); wet(self, p.0, p.1) } { b += 1; } let len = b - a + 1; if len <= 20 && best.is_none_or(|q| len < q.4) { let m = st((a + b) / 2); best = Some((m.0, m.1, len, r, len)); } }
        let Some((x, y, len, r, _)) = best else { self.ev.push(Ev::Msg { p: u.owner, k: 2 }); return true }; u.work += 1; if u.work < 120 { return false; }
        let n = ((len + 6) / 4).max(1); let l = n * 2 * M; let (dx, dy) = if r == 0 { (l, 0) } else { (0, l) }; let z = ((self.z(x - dx, y - dy) + self.z(x + dx, y + dy)) / 2).max(WATER + 70); self.bridges.push(Bridge { x: x / M * M, y: y / M * M, rot: r, z, spans: vec![420; n as usize], temp: true }); let i = self.bridges.len() - 1; self.mark_bridge(i); self.renav_at(x, y, l + 3 * M); u.mines = 99; self.ev.push(Ev::Obj { k: 2 }); true
    }
    fn crush(&mut self, u: &Unit) {
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { let (x, y) = (u.x + dx * M, u.y + dy * M); let Some(c) = self.cell(x, y) else { continue }; if self.tcell[c] > 0 { let i = self.tcell[c] as usize - 1; self.fell(i, u.dir); } if self.pcell[c] > 0 && self.props[self.pcell[c] as usize - 1].k != o::HEDGEHOG { let i = self.pcell[c] as usize - 1; self.kill_prop(i); } }
    }
    fn fell(&mut self, i: usize, dir: u16) { if self.trees[i].hp <= 0 { return; } let t = &mut self.trees[i]; t.hp = 0; t.fall = dir; t.down = self.tick; let (x, y) = (t.x, t.y); if let Some(c) = self.cell(x, y) { self.tcell[c] = 0; } self.renav_at(x, y, 0); self.ev.push(Ev::TreeFall { i: i as u32 }); }
    fn kill_prop(&mut self, i: usize) { if self.props[i].hp <= 0 { return; } self.props[i].hp = 0; self.mark_prop(i); let (x, y) = (self.props[i].x, self.props[i].y); self.renav_at(x, y, M); self.ev.push(Ev::Prop { i: i as u32 }); }
    // ---------------------------------------------------------------- destruction
    fn tick_shells(&mut self) {
        let mut l = std::mem::take(&mut self.shells); let mut boom = vec![];
        l.retain_mut(|s| { s.t += 1; if !s.arc && s.t < s.n { let x = s.x + ((s.tx - s.x) as i64 * s.t as i64 / s.n as i64) as i32; let y = s.y + ((s.ty - s.y) as i64 * s.t as i64 / s.n as i64) as i32; let z = s.z + (s.tz - s.z) * s.t as i32 / s.n as i32; if s.t > 1 { if let Some(c) = self.cell(x, y) { let b = self.bcell[c]; if b > 0 { let bl = &self.buildings[b as usize - 1]; if !bl.down && z < self.z(bl.x, bl.y) + bl.floors as i32 * FLOOR_CM { boom.push((x, y, z, s.clone())); return false; } } } } } if s.t >= s.n { let (x, y, z) = match self.get(s.id).filter(|t| t.in_b == 0 && d2(t.x, t.y, s.tx, s.ty) < (cm(unit(t.kind).radius) as i64).pow(2)) { Some(t) => (t.x, t.y, s.tz), None => (s.tx, s.ty, s.tz) }; boom.push((x, y, z, s.clone())); return false; } true });
        self.shells = l; for (x, y, z, s) in boom { self.explode(x, y, z, s.splash, s.dmg, s.pen, s.owner, if s.arc { 0 } else { 1 }); }
    }
    pub fn explode(&mut self, x: i32, y: i32, z: i32, r: i32, dmg: i32, pen: i32, owner: u8, kind: u8) {
        self.ev.push(Ev::Boom { x, y, z, r, k: kind }); let mut h = vec![];
        self.near(x, y, r + 2 * M, |_, u, d| { if u.in_b != 0 || (self.foot_z(u.x, u.y) - z).abs() > 350 { return; } let def = unit(u.kind); let l = (isqrt(d) as i32 - cm(def.radius)).max(0); if l >= r { return; } let mut v = dmg * (r - l / 2) / r; if def.armor > pen { v = v * pen / def.armor / 3; } else if def.class.vehicle() && l > M / 2 { v /= 3; } v = v * (100 - self.cover_of(u) / 2) / 100; h.push((u.id, v, 60, owner, true)); }); self.hits.extend(h);
        let rm = r + M;
        for i in 0..self.trees.len() { let t = &self.trees[i]; if t.hp > 0 && (t.x - x).abs() < rm && (t.y - y).abs() < rm { let l = dist(t.x, t.y, x, y); if l < r { let dv = (dmg * (r - l) / r) as i16; self.trees[i].hp -= dv; if self.trees[i].hp <= 0 { self.trees[i].hp = 1; let d = heading(self.trees[i].x - x, self.trees[i].y - y); self.fell(i, d); } } } }
        for i in 0..self.props.len() { let p = &self.props[i]; if p.hp > 0 && (p.x - x).abs() < rm && (p.y - y).abs() < rm { let l = dist(p.x, p.y, x, y); if l < r { let dv = (dmg * (r - l * 2 / 3) / r) as i16; if self.props[i].hp <= dv { self.kill_prop(i); } else { self.props[i].hp -= dv; } } } }
        for b in 0..self.buildings.len() { let bl = &self.buildings[b]; let (hx, hy) = bl.half(); if bl.down || (bl.x - x).abs() > hx + r + M || (bl.y - y).abs() > hy + r + M { continue; } let bz = self.z(bl.x, bl.y); let l: Vec<(usize, i32)> = (0..bl.elems.len()).filter(|&i| bl.elems[i].st < 2).filter_map(|i| { let p = bl.elem_pos(i); let dz = (p.2 + bz - z) as i64 * M as i64 / 100; let d = isqrt(d2(p.0, p.1, x, y) + dz * dz) as i32; let rr = r + cm(80); (d < rr).then(|| (i, dmg * (rr - d) / rr * pen.min(100) / 60)) }).collect(); let id = b as u32 + 1; let any = !l.is_empty(); for (i, v) in l { self.damage_elem(id, i, v, owner); } if any { let ins = self.buildings[b].inside.clone(); for u in ins { if self.rng.pct(38) { self.hits.push((u, dmg / 3, 40, owner, true)); } } self.settle(id, owner); } }
        for b in 0..self.bridges.len() { let br = self.bridges[b].clone(); for s in 0..br.spans.len() { if br.spans[s] <= 0 { continue; } let a = (s as i32 * 4 + 2) * M - br.spans.len() as i32 * 2 * M; let (sx, sy) = if br.rot == 0 { (br.x + a, br.y) } else { (br.x, br.y + a) }; let l = dist(sx, sy, x, y); if l < r + 2 * M { self.bridges[b].spans[s] -= (dmg * (r + 2 * M - l) / (r + 2 * M) * pen.min(100) / 100) as i16; if self.bridges[b].spans[s] <= 0 { self.ev.push(Ev::Span { b: b as u16, s: s as u8 }); self.renav_at(sx, sy, 5 * M); let mut dead = vec![]; self.near(sx, sy, 3 * M, |_, u, _| if u.in_b == 0 && self.cell(u.x, u.y).is_some_and(|c| self.map.ground[c] == g::DEEP) && self.deck_at(u.x, u.y).is_none() { dead.push((u.id, 9999, 0, owner, true)); }); self.hits.extend(dead); } } } }
        if r >= cm(250) && self.deck_at(x, y).is_none() && self.cell(x, y).is_some_and(|c| self.bcell[c] == 0 && !matches!(self.map.ground[c], g::DEEP | g::FORD)) && z - self.z(x, y) < 120 { self.crater(x, y, r * 2 / 3); self.renav_at(x, y, r); }
    }
    fn crater(&mut self, x: i32, y: i32, r: i32) {
        let q = r * 3 / 2; let w1 = self.w + 1;
        for vy in ((y - q) / M).max(0)..=((y + q) / M + 1).min(self.h) { for vx in ((x - q) / M).max(0)..=((x + q) / M + 1).min(self.w) { let l = dist(vx * M, vy * M, x, y); let i = (vy * w1 + vx) as usize; let dz = if l < r { -(((r - l) as i64 * 60 / M as i64) as i32) - 8 } else if l < q { 14 * (q - l) / (q - r) } else { 0 }; let o = self.map.height[i] as i32; self.height[i] = (self.height[i] as i32 + dz).clamp((o - 170).max(WATER + 12).min(o), o + 40) as i16; if l < r { if let Some(c) = self.cell(vx * M, vy * M) { self.cover[c] = self.cover[c].max(38); } } } }
        self.ev.push(Ev::Crater { x, y, r });
    }
    fn damage_elem(&mut self, b: u32, i: usize, v: i32, _p: u8) { let e = &mut self.buildings[b as usize - 1].elems[i]; if e.st == 2 || v <= 0 { return; } e.hp = (e.hp as i32 - v).max(0) as i16; let st = if e.hp == 0 { 2 } else if e.hp * 3 < e.max * 2 { 1 } else { 0 }; if st != e.st { e.st = st; self.ev.push(Ev::Elem { b, e: i as u16, dead: st == 2 }); } }
    fn settle(&mut self, b: u32, p: u8) {
        let i = b as usize - 1; let was = self.buildings[i].down; let f = self.buildings[i].settle(); for e in &f { self.ev.push(Ev::Elem { b, e: *e as u16, dead: true }); }
        if self.buildings[i].down && !was { let ins = std::mem::take(&mut self.buildings[i].inside); for u in ins { let v = self.rng.range(40, 170); self.buildings[i].inside.push(u); self.leave_force(u, i); self.hits.push((u, v, 100, p, true)); } self.buildings[i].queue.clear(); self.mark_building(i); let (x, y, (hx, hy)) = (self.buildings[i].x, self.buildings[i].y, self.buildings[i].half()); self.renav_at(x, y, hx.max(hy)); if let Some(q) = self.players.get_mut(p as usize) { q.razed += 1; } self.ev.push(Ev::Collapse { b }); }
    }
    fn leave_force(&mut self, id: u32, b: usize) { let (x, y, (hx, hy)) = (self.buildings[b].x, self.buildings[b].y, self.buildings[b].half()); self.buildings[b].inside.retain(|&u| u != id); let (a, c) = (self.rng.range(-hx, hx), self.rng.range(-hy, hy)); if let Some(u) = self.get_mut(id) { u.in_b = 0; u.x = x + a; u.y = y + c; u.px = u.x; u.py = u.y; } }
    fn tick_strikes(&mut self) {
        let mut l = std::mem::take(&mut self.strikes); let t = self.tick; let mut b = vec![]; l.retain_mut(|s| { if t < s.at { return true; } if (t - s.at) % 3 == 0 { let (dx, dy) = polar(s.dir, (s.n as i32 * 5 - 20) * M); b.push((s.x + dx, s.y + dy, s.owner)); s.n += 1; } s.n < 9 }); l.append(&mut self.strikes); self.strikes = l;
        for (x, y, o) in b { let (ex, ey) = polar(self.rng.next() as u16, self.rng.below(5 * M / 2)); let (x, y) = ((x + ex).clamp(M, self.w * M - M), (y + ey).clamp(M, self.h * M - M)); let mut z = self.foot_z(x, y); if let Some(c) = self.cell(x, y) { if self.bcell[c] > 0 && !self.buildings[self.bcell[c] as usize - 1].down { z += self.buildings[self.bcell[c] as usize - 1].floors as i32 * FLOOR_CM * 2 / 3; } } self.explode(x, y, z, cm(520), 330, 110, o, 2); }
    }
    fn tick_mines(&mut self) {
        let mut boom = vec![]; for i in 0..self.mines.len() { let m = self.mines[i].clone(); if self.tick < m.armed || (self.tick + i as u32) % 3 != 0 { continue; } let mut hit = false; let mut seen = 0u8; let mut def = false; self.near(m.x, m.y, 9 * M, |_, u, d| if u.in_b == 0 && self.foe(m.owner, u.owner) { if u.kind == k::SAPPER { seen |= 1 << self.team(u.owner); if d < (2 * M as i64).pow(2) { def = true; } } else if d < (cm(unit(u.kind).radius + 60) as i64).pow(2) { hit = true; } }); self.mines[i].seen |= seen; if hit { boom.push((i, true)); } else if def { boom.push((i, false)); } }
        for (i, e) in boom.into_iter().rev() { let m = self.mines.remove(i); if e { let z = self.foot_z(m.x, m.y); self.explode(m.x, m.y, z, cm(300), 260, 90, m.owner, 3); } }
    }
    fn apply_hits(&mut self) {
        for (id, v, sup, o, blast) in std::mem::take(&mut self.hits) { let me = self.tick; let Some(u) = self.get_mut(id) else { continue }; u.hp -= v; u.supp = (u.supp + sup).min(130); if u.hp > 0 { let _ = me; continue; } let (kind, ow, x, y, dir, b, cargo) = (u.kind, u.owner, u.x, u.y, u.dir, u.in_b, std::mem::take(&mut u.cargo)); u.alive = false; u.in_b = 0; self.free.push(id & 0xffff); if b != 0 { let bl = &mut self.buildings[b as usize - 1]; bl.inside.retain(|&q| q != id); if bl.inside.is_empty() && bl.def == 255 { bl.owner = NONE; } }
            let p = &mut self.players[ow as usize]; p.pop -= 1; p.lost += 1; if self.foe(o, ow) { self.players[o as usize].kills += 1; } self.ev.push(Ev::Death { id, kind, owner: ow, x, y, dir, blast }); for (i, c) in cargo.iter().enumerate() { if let Some(u) = self.get_mut(*c) { u.in_u = 0; u.x = x + (i as i32 % 4 - 2) * 500; u.y = y + (i as i32 / 4 - 1) * 900; u.px = u.x; u.py = u.y; u.hp -= 45; if u.hp <= 0 { u.hp = 5; } } } if unit(kind).class.vehicle() { self.ev.push(Ev::Boom { x, y, z: 100 + self.foot_z(x, y), r: cm(250), k: 4 }); } }
    }
    // ---------------------------------------------------------------- bases, zones, fin
    fn tick_buildings(&mut self) {
        let mut cap = vec![0; self.players.len()];
        for i in 0..self.buildings.len() { let b = &mut self.buildings[i]; if b.def == 255 || b.down || b.owner == NONE { continue; } let id = b.id; if b.done < b.need { b.done += 2; if b.done >= b.need { self.ev.push(Ev::Built { b: id }); } continue; } cap[b.owner as usize] += rules().buildings[b.def as usize].pop; if let Some(&k) = b.queue.first() { b.prog += 2; if b.prog >= unit(k).time { b.prog = 0; b.queue.remove(0); let (o, r) = (b.owner, b.rally); let (x, y) = b.to_world(cm(100), cm(b.dep as i32 * 100 + 350)); let (cx, cy) = (b.x, b.y); let p = self.nav.snap(ci(unit(k).class), x, y); let l = self.squad(k, o, p.0, p.1, heading(x - cx, y - cy)); let (rx, ry) = r.unwrap_or_else(|| { let d = polar(heading(x - cx, y - cy), 6 * M); (p.0 + d.0, p.1 + d.1) }); self.order(&l, Ok_::AMove, rx, ry, 0, false, 0, None); self.ev.push(Ev::Msg { p: o, k: 4 }); } } }
        for (p, c) in self.players.iter_mut().zip(cap) { p.popmax = if self.setup.mode == 0 { 9999 } else { c.min(self.setup.size as i32) }; }
    }
    fn tick_zones(&mut self) {
        for i in 0..self.zones.len() { let z = self.zones[i].clone(); let mut n = [0i32; 8]; let mut who = [NONE; 8]; self.near(z.x, z.y, 12 * M, |_, u, _| { if u.in_b != 0 { return; } let t = self.team(u.owner) as usize & 7; n[t] += 1; if who[t] == NONE || u.owner < who[t] { who[t] = u.owner; } }); let present: Vec<usize> = (0..8).filter(|&t| n[t] > 0).collect(); let zz = &mut self.zones[i]; if present.len() == 1 { let t = present[0] as u8; let v = 4 + n[t as usize].min(12) / 2; if zz.team == t { zz.prog = (zz.prog + v).min(100); } else if zz.by == t || zz.prog == 0 { zz.by = t; if zz.team != NONE { zz.prog -= v; if zz.prog <= 0 { zz.team = NONE; zz.owner = NONE; zz.prog = 0; } } else { zz.prog += v; if zz.prog >= 100 { zz.prog = 100; zz.team = t; zz.owner = who[t as usize]; self.ev.push(Ev::Capture { z: i as u8, team: t }); } } } else { zz.prog -= v; if zz.prog <= 0 { zz.prog = 0; zz.by = t; if zz.team != NONE { zz.team = NONE; zz.owner = NONE; } } } } }
        if self.setup.mode == 1 && self.tick % 20 == 0 { for p in 0..self.players.len() { if !self.players[p].alive { continue; } let hq = self.buildings.iter().any(|b| b.def == 0 && b.owner == p as u8 && !b.down); let t = self.players[p].team; let mates = self.players.iter().filter(|q| q.alive && q.team == t).count().max(1) as i32; let mut r = if hq { [50, 12] } else { [10, 0] }; for z in &self.zones { if z.team == t { match z.k { 1 => r[0] += 36 / mates, 2 => r[1] += 22 / mates, _ => { r[0] += 14 / mates; r[1] += 4 / mates; } } } } self.players[p].res[0] += r[0]; self.players[p].res[1] += r[1]; } }
    }
    fn defeat(&mut self, p: u8) { if !self.players[p as usize].alive { return; } self.players[p as usize].alive = false; self.ev.push(Ev::Defeat { p }); for i in 0..self.units.len() { if self.units[i].alive && self.units[i].owner == p { let id = self.units[i].id; self.hits.push((id, 9999, 0, NONE, false)); } } for b in &mut self.buildings { if b.owner == p && b.def != 255 { b.queue.clear(); b.owner = NONE; } } }
    fn check_end(&mut self) {
        if self.winner != NONE || self.tick < 40 { return; }
        for p in 0..self.players.len() as u8 { if !self.players[p as usize].alive { continue; } let ok = if self.setup.mode == 0 { self.units.iter().any(|u| u.alive && u.owner == p && !unit(u.kind).w.is_empty()) } else { self.buildings.iter().any(|b| b.owner == p && b.def != 255 && !b.down) }; if !ok { self.defeat(p); } }
        let mut t: Vec<u8> = self.players.iter().filter(|p| p.alive).map(|p| p.team).collect(); t.sort_unstable(); t.dedup(); let teams = { let mut a: Vec<u8> = self.players.iter().map(|p| p.team).collect(); a.sort_unstable(); a.dedup(); a.len() };
        if t.len() == 1 && teams > 1 { self.winner = t[0]; return; } if t.is_empty() { self.winner = 254; return; }
        if teams > 1 && !self.zones.is_empty() && self.zones.iter().all(|z| z.team != NONE && z.team == self.zones[0].team) { let q = self.zones[0].team; if self.hold.0 == q { self.hold.1 += 20; if self.hold.1 >= 2400 { self.winner = q; } } else { self.hold = (q, 0); } } else { self.hold = (NONE, 0); }
        if self.setup.minutes > 0 && self.tick >= self.setup.minutes as u32 * 60 * TPS { let mut b: Vec<(i64, u8)> = t.iter().map(|&q| (self.score(q), q)).collect(); b.sort_unstable(); self.winner = b.last().unwrap().1; }
    }
    pub fn score(&self, team: u8) -> i64 { let mut s = 0i64; for u in &self.units { if u.alive && self.team(u.owner) == team { let d = unit(u.kind); s += ((d.cost[0] + d.cost[1] * 2) / d.squad) as i64; } } for z in &self.zones { if z.team == team { s += 300; } } for b in &self.buildings { if b.def != 255 && !b.down && self.team(b.owner) == team { s += 300; } } s }
    pub fn hash(&self) -> u64 { let mut h = 0xcbf29ce484222325u64; let mut a = |v: u64| { h = (h ^ v).wrapping_mul(0x100000001b3); }; a(self.rng.0); for u in &self.units { if u.alive { a(u.id as u64); a((u.x as u64) << 32 | u.y as u32 as u64); a((u.hp as u64) << 16 | u.dir as u64); } } for p in &self.players { a(p.res[0] as u64 ^ (p.res[1] as u64) << 32); } for b in &self.buildings { a(b.integrity() as u64); } h }
    pub fn save(&self) -> Vec<u8> { postcard::to_stdvec(self).unwrap() }
    pub fn restore(b: &[u8]) -> Option<Self> { postcard::from_bytes::<Self>(b).ok().map(|w| w.load()) }
}
