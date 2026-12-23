//! Du monde simulé vers des lots d'instances : tri par visibilité, niveaux de détail, animations.
use godot::{classes::{MultiMesh, RenderingServer}, prelude::*};
use sim::{build::*, fx::*, map::o, rules::*, world::*};
use std::collections::HashMap;
pub const F: f32 = 1.0 / M as f32;
pub const ANG: f32 = std::f32::consts::TAU / 65536.0;
const STRIDE: usize = 20;
pub fn rgb(i: u8) -> [f32; 3] { [[0.16, 0.34, 0.78], [0.72, 0.13, 0.09], [0.16, 0.52, 0.17], [0.86, 0.58, 0.06], [0.46, 0.18, 0.62], [0.05, 0.52, 0.55], [0.82, 0.34, 0.08], [0.42, 0.44, 0.46]][i as usize % 8] }
/// Teinte de tissu ou de peinture : couleur du joueur désaturée.
fn cloth(i: u8) -> [f32; 3] { let c = rgb(i); let g = (c[0] + c[1] + c[2]) / 3.0 * 1.15; c.map(|v| v + (g - v) * 0.38) }
pub struct Batch { pub lods: Vec<(Gd<MultiMesh>, f32)>, data: Vec<Vec<f32>>, cap: Vec<usize>, pub radius: f32 }
#[derive(Clone, Copy)]
pub struct Inst { pub b: u16, pub m: [f32; 12], pub col: [f32; 4], pub cus: [f32; 4] }
/// Repère : colonnes x, y, z puis origine -> lignes 3x4 attendues par MultiMesh.
pub fn xf(p: [f32; 3], yaw: f32, s: [f32; 3]) -> [f32; 12] { let (sn, cs) = yaw.sin_cos(); [cs * s[0], 0.0, sn * s[2], p[0], 0.0, s[1], 0.0, p[1], -sn * s[0], 0.0, cs * s[2], p[2]] }
pub fn mul(a: [f32; 12], b: [f32; 12]) -> [f32; 12] { let mut r = [0.0; 12]; for i in 0..3 { for j in 0..4 { r[i * 4 + j] = (0..3).map(|k| a[i * 4 + k] * b[k * 4 + j]).sum::<f32>() + if j == 3 { a[i * 4 + 3] } else { 0.0 }; } } r }
pub fn tilt(axis: f32, a: f32) -> [f32; 12] { let (x, z) = (axis.cos(), -axis.sin()); let (s, c) = a.sin_cos(); let t = 1.0 - c; [t * x * x + c, -s * z, t * x * z, 0.0, s * z, c, -s * x, 0.0, t * x * z, s * x, t * z * z + c, 0.0] }
fn hash(i: u32) -> f32 { ((i.wrapping_mul(2654435761) >> 12) & 1023) as f32 / 1023.0 }
#[derive(Clone, Copy, Default)]
pub struct Us { pub id: u32, pub kind: u8, pub owner: u8, pub x: f32, pub y: f32, pub z: f32, pub dir: u16, pub tdir: u16, pub hp: f32, pub show: bool, pub inside: bool, pub moving: bool, pub still: u16, pub fire: u32, pub fk: u8, pub ord: Ok_, pub mines: u8, pub tgt: bool, pub slope: [f32; 2] }
#[derive(Clone, Copy, Default)]
struct An { id: u32, clip: u8, t: f32, phase: f32, row: f32, blend: f32, old: f32, wheel: f32, trail: f32, y: f32, slope: [f32; 2], tur: f32 }
struct Corpse { kind: u8, owner: u8, m: [f32; 12], t: f32, clip: u8, tdir: f32 }
#[derive(serde::Deserialize, Clone)]
pub struct Table { pub clips: HashMap<String, [usize; 2]> }
#[derive(Default)]
pub struct Scene { pub batches: Vec<Batch>, pub names: HashMap<String, u16>, pub tabs: HashMap<String, Table>, pub trees: Vec<Vec<Inst>>, pub props: Vec<Vec<Inst>>, pub builds: Vec<Vec<Inst>>, pub bridges: Vec<Vec<Inst>>, pub extra: Vec<Inst>, falling: Vec<(usize, f32)>, pub trails: Vec<f32>, corpses: Vec<Corpse>, an: Vec<An>, clips: Vec<[usize; 2]>, pub drawn: usize, pub time: f32 }
const FC: [&str; 12] = ["idle", "run", "aim", "kneel", "prone", "throw", "dig", "deathb", "deathf", "sidle", "srun", "sstrike"];
const HC: [&str; 9] = ["sidle", "sgallop", "sstrike", "sgstrike", "ridle", "rgallop", "raim", "rgaim", "death"];
pub const BURN: f32 = 1.0;
impl Scene {
    pub fn reset(&mut self) { self.trees.clear(); self.props.clear(); self.builds.clear(); self.bridges.clear(); self.extra.clear(); self.falling.clear(); self.corpses.clear(); self.an.clear(); self.clips = FC.iter().map(|c| self.tabs.get("foot").and_then(|t| t.clips.get(*c)).copied().unwrap_or([0, 1])).chain(HC.iter().map(|c| self.tabs.get("horse").and_then(|t| t.clips.get(*c)).copied().unwrap_or([0, 1]))).collect(); }
    pub fn add_batch(&mut self, name: String, lods: Vec<(Gd<MultiMesh>, f32)>, radius: f32) { let n = lods.len(); self.names.insert(name, self.batches.len() as u16); self.batches.push(Batch { lods, data: vec![vec![]; n], cap: vec![0; n], radius }); }
    fn inst(&self, n: &str, m: [f32; 12], col: [f32; 4]) -> Option<Inst> { self.names.get(n).map(|&b| Inst { b, m, col, cus: [0.0; 4] }) }
    pub fn build_all(&mut self, w: &World) { self.reset(); self.trees = vec![vec![]; w.trees.len()]; self.props = vec![vec![]; w.props.len()]; for i in 0..w.trees.len() { self.tree(w, i, 9.0); } for i in 0..w.props.len() { self.prop(w, i); } for i in 0..w.buildings.len() { self.building(w, i); } for i in 0..w.bridges.len() { self.bridge(w, i); } self.extras(w); }
    pub fn tree(&mut self, w: &World, i: usize, t: f32) {
        let q = &w.trees[i]; let (x, z) = (q.x as f32 * F, q.y as f32 * F); let y = w.z(q.x, q.y) as f32 / 100.0; let h = hash(i as u32); let s = 0.82 + 0.4 * h; let base = xf([x, y, z], h * 6.28, [s; 3]); let mut v = vec![];
        let m = if q.hp > 0 { base } else { let k = (t / 1.5).min(1.0); let a = (k * k * 1.2).min(1.0) * 1.42 + if k >= 1.0 { 0.0 } else { (k * 9.0).sin() * 0.02 }; let mut r = tilt(q.fall as f32 * ANG, a); r[3] = x; r[7] = y + 0.12 * k; r[11] = z; mul(r, xf([0.0; 3], h * 6.28, [s; 3])) };
        let pal = [[0.27, 0.36, 0.10], [0.50, 0.36, 0.09], [0.33, 0.39, 0.13], [0.15, 0.20, 0.07]]; let c = pal[(q.k % 4) as usize]; let j = 0.85 + 0.3 * hash(i as u32 * 7 + 3); let dead = if q.hp > 0 { 0.0 } else { 0.35 };
        v.extend(self.inst(&format!("tree{}", q.k.min(4)), m, [1.0, 1.0, 1.0, dead])); if q.k < 4 { v.extend(self.inst(&format!("tree{}_f", q.k), m, [c[0] * j, c[1] * j * (0.95 + 0.1 * h), c[2] * j, dead])); } if q.hp <= 0 { v.extend(self.inst("stump", xf([x, y, z], h * 6.28, [s * 0.9; 3]), [1.0, 1.0, 1.0, 0.2])); }
        if self.trees.len() <= i { self.trees.resize(i + 1, vec![]); } self.trees[i] = v;
    }
    pub fn fell(&mut self, i: usize) { self.falling.push((i, 0.0)); }
    pub fn prop(&mut self, w: &World, i: usize) {
        let q = &w.props[i]; let p = [q.x as f32 * F, w.z(q.x, q.y) as f32 / 100.0 - 0.03, q.y as f32 * F]; let n = match q.k { o::WIRE => "wire", o::SANDBAG => "sandbag", o::WALL => "wall", _ => "hedgehog" }; let live = q.hp > 0; let mut v = vec![]; let yaw = q.rot as f32 * ANG;
        if live { v.extend(self.inst(n, xf(p, yaw, [1.0; 3]), [1.0, 1.0, 1.0, 0.0])); } else { match q.k { o::WIRE => v.extend(self.inst(n, xf(p, yaw, [1.25, 0.16, 1.0]), [1.0, 1.0, 1.0, 0.3])), o::SANDBAG => v.extend(self.inst("sandbag_x", xf(p, yaw, [1.0; 3]), [1.0, 1.0, 1.0, 0.25])), o::WALL => v.extend(self.inst("wall_x", xf(p, yaw, [1.0; 3]), [1.0, 1.0, 1.0, 0.2])), _ => {} } }
        if self.props.len() <= i { self.props.resize(i + 1, vec![]); } self.props[i] = v;
    }
    pub fn building(&mut self, w: &World, i: usize) {
        let b = &w.buildings[i]; let yaw = b.rot as f32 * std::f32::consts::FRAC_PI_2; let (bx, bz) = (b.x as f32 * F, b.y as f32 * F); let by = w.z(b.x, b.y) as f32 / 100.0; let root = xf([bx, by, bz], yaw, [1.0; 3]); let mut v = vec![]; let fh = FLOOR_CM as f32 / 100.0;
        let skin = match b.skin { 3 => "stone", 4 => "brick", 5 => "wood", _ => "plaster" }; let mat = match b.roof { 1 => "slate", 2 => "iron", _ => "tile" }; let tint = [[0.86, 0.74, 0.50], [0.82, 0.50, 0.32], [0.62, 0.68, 0.55]][b.skin as usize % 3]; let hv = hash(b.id * 31); let col = [tint[0] * (0.9 + 0.2 * hv), tint[1] * (0.9 + 0.2 * hv), tint[2] * (0.9 + 0.2 * hv), 0.0]; let own = if b.owner != 255 && b.def != 255 { let c = rgb(w.setup.players[b.owner as usize].color); [c[0], c[1], c[2], 0.0] } else { [1.0, 1.0, 1.0, 0.0] };
        let shown = if b.done >= b.need { usize::MAX } else { b.elems.len() * b.done.max(0) as usize / b.need.max(1) as usize }; let (l, d) = (b.len as f32, b.dep as f32); let mut rub = [0u8; 64]; let pile = match b.skin { 3 => "stone", 5 => "wood", _ => "brick" };
        let at = |x: f32, y: f32, z: f32, a: f32, s: [f32; 3]| mul(root, xf([x, y, z], a, s)); let mut first = true;
        for (n, e) in b.elems.iter().enumerate() {
            let (x, z) = (e.lx as f32 / 100.0, e.lz as f32 / 100.0); let y = e.f as f32 * fh; let a = e.side as f32 * std::f32::consts::FRAC_PI_2; let kind = match e.k { Ek::Solid => "solid", Ek::Window => "window", Ek::Door => "door", _ => "" };
            if n >= shown { if kind != "" && e.f == 0 { v.extend(self.inst("plinth", at(x, 0.05, z, a, [1.0; 3]), col)); } continue; }
            if kind != "" { if e.f == 0 { v.extend(self.inst("plinth", at(x, 0.0, z, a, [1.0; 3]), col)); } if e.st < 2 { v.extend(self.inst(&format!("{kind}_{skin}{}", e.st), at(x, y, z, a, [1.0; 3]), col)); } else if e.f == 0 { v.extend(self.inst(&format!("solid_{skin}2"), at(x, 0.0, z, a, [1.0; 3]), col)); } }
            else { match e.k {
                Ek::Slab if e.st < 2 => v.extend(self.inst(&format!("slab{}", e.st), at(x, y, 0.0, 0.0, [1.0, 1.0, d / 3.0 * 0.95]), col)),
                Ek::Roof if e.st < 2 => { v.extend(self.inst(&format!("roof_{mat}{}", e.st), at(x, y, 0.0, a, [1.0, 1.0, d / 3.0]), col)); if first && b.roof != 2 && hv > 0.2 { first = false; v.extend(self.inst("chimney", at(x, y + 1.9, 0.9, 0.0, [0.9; 3]), col)); } }
                Ek::Gable if e.st < 2 => v.extend(self.inst(&format!("gable_{skin}{}", e.st), at(x, y, 0.0, a, [d / 3.0, 1.0, 1.0]), col)), Ek::Spire if e.st < 2 => v.extend(self.inst(&format!("spire{}", e.st), at(0.0, y, 0.0, 0.0, [1.0; 3]), col)), _ => {} } }
            if e.st == 2 { let s = (e.side as usize * 8 + ((x + z).abs() as usize / 2) % 8) & 31; rub[s] += 1; if rub[s] <= 2 && matches!(e.k, Ek::Solid | Ek::Window | Ek::Door | Ek::Gable) { let (sa, ca) = a.sin_cos(); let r = hash(n as u32 * 13 + b.id); let o = if rub[s] == 1 { 0.75 } else { -0.9 }; v.extend(self.inst(&format!("pile_{pile}"), at(x + sa * o, 0.0, z + ca * o, a + r * 0.6 - 0.3, [1.0, 0.65 + 0.6 * r + if b.down { 0.35 } else { 0.0 }, 1.0]), [1.0, 1.0, 1.0, 0.25])); } }
        }
        if !b.down || b.shape == 2 { for c in 0..4 { let (sx, sz) = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)][c]; for f in 0..b.floors { let live = b.elems.iter().enumerate().any(|(n, e)| n < shown && e.f == f && e.st < 2 && !matches!(e.k, Ek::Slab | Ek::Roof | Ek::Gable | Ek::Spire) && { let (ex, ez) = (e.lx as f32 / 100.0, e.lz as f32 / 100.0); (ex - sx * l).abs() < 1.1 && (ez - sz * d).abs() < 1.1 }); if live { v.extend(self.inst(if b.skin == 5 { "corner_beam" } else { "corner_stone" }, at(sx * l, f as f32 * fh, sz * d, [0.0, 1.5708, 3.1416, -1.5708][c], [1.0; 3]), col)); } } } }
        if b.down { let n = (l / 2.4).ceil().max(1.0) as i32; for k in 0..n { v.extend(self.inst(&format!("ruin_{pile}"), at((k as f32 + 0.5) * 2.0 * l / n as f32 - l, -0.1, 0.0, hash(k as u32 + b.id) * 6.28, [0.95, 0.8 + 0.25 * b.floors as f32, 0.95]), [1.0, 1.0, 1.0, 0.2])); } }
        else if b.def != 255 { v.extend(self.inst("pole", at(l + 1.2, 0.0, d + 1.0, 0.0, [1.0; 3]), own)); v.extend(self.inst("flag", at(l + 1.2, 0.0, d + 1.0, 0.0, [1.0; 3]), own)); match b.def { 3 => v.extend(self.inst("barrels", at(-l - 1.6, 0.0, d - 1.0, 0.3, [1.0; 3]), own)), 1 | 0 => v.extend(self.inst("crates", at(-l - 1.7, 0.0, d - 0.8, 0.2, [1.0; 3]), own)), _ => {} } }
        if self.builds.len() <= i { self.builds.resize(i + 1, vec![]); } self.builds[i] = v;
    }
    pub fn bridge(&mut self, w: &World, i: usize) {
        let b = &w.bridges[i]; let n = b.spans.len() as f32; let yaw = if b.rot == 0 { 0.0 } else { -std::f32::consts::FRAC_PI_2 }; let y = b.z as f32 / 100.0; let mut v = vec![];
        for (s, &hp) in b.spans.iter().enumerate() { let a = (s as f32 + 0.5) * 4.0 - n * 2.0; let p = if b.rot == 0 { [b.x as f32 * F + a, y, b.y as f32 * F] } else { [b.x as f32 * F, y, b.y as f32 * F + a] }; if b.temp { if hp > 0 { v.extend(self.inst("span_t", xf(p, yaw, [1.0; 3]), [1.0, 1.0, 1.0, 0.0])); } } else { v.extend(self.inst(if hp <= 0 { "span2" } else if hp < 400 { "span1" } else { "span0" }, xf(p, yaw, [1.0; 3]), [1.0, 1.0, 1.0, 0.0])); } }
        if self.bridges.len() <= i { self.bridges.resize(i + 1, vec![]); } self.bridges[i] = v;
    }
    /// Drapeaux de zone, dépôts ; recalculé à chaque capture.
    pub fn extras(&mut self, w: &World) {
        let mut v = vec![]; for z in &w.zones { let p = [z.x as f32 * F, w.z(z.x, z.y) as f32 / 100.0, z.y as f32 * F]; let c = if z.owner == 255 { [0.62, 0.60, 0.55, 0.0] } else { let c = rgb(w.setup.players[z.owner as usize].color); [c[0], c[1], c[2], 0.0] }; v.extend(self.inst("pole", xf(p, 0.0, [1.0; 3]), c)); v.extend(self.inst("flag", xf(p, 0.0, [1.0; 3]), c)); if z.k > 0 { v.extend(self.inst(if z.k == 1 { "crates" } else { "barrels" }, xf([p[0] + 1.7, p[1], p[2] + 0.8], 0.4, [1.0; 3]), c)); } } self.extra = v;
    }
    pub fn mines(&mut self, w: &World, team: u8) { let v: Vec<Inst> = w.mines.iter().filter(|m| team == 255 || m.seen >> team & 1 == 1).filter_map(|m| self.inst("mine", xf([m.x as f32 * F, w.z(m.x, m.y) as f32 / 100.0 - 0.03, m.y as f32 * F], 0.0, [1.3; 3]), [1.0, 1.0, 1.0, 0.0])).collect(); let k = self.names.get("mine").copied(); self.extra.retain(|i| Some(i.b) != k); self.extra.extend(v); }
    pub fn model(kind: u8, color: u8) -> String { let f = if color % 2 == 0 { "b" } else { "r" }; match kind { k::TRUCK => "truck".into(), k::ACAR => "acar".into(), _ => format!("{}_{f}", unit(kind).id) } }
    pub fn corpse(&mut self, w: &World, kind: u8, owner: u8, x: i32, y: i32, dir: u16, slot: usize) { let v = unit(kind).class.vehicle(); let n = self.corpses.iter().filter(|c| unit(c.kind).class.vehicle() == v).count(); if n > if v { 60 } else { 500 } { if let Some(i) = self.corpses.iter().position(|c| unit(c.kind).class.vehicle() == v) { self.corpses.remove(i); } } let td = self.an.get(slot).map_or(0.0, |a| a.tur); let h = hash(x as u32 ^ y as u32); self.corpses.push(Corpse { kind, owner, m: xf([x as f32 * F, w.foot_z(x, y) as f32 / 100.0, y as f32 * F], dir as f32 * ANG + if v { 0.0 } else { h - 0.5 }, [1.0; 3]), t: 0.0, clip: if unit(kind).class == Class::Horse { 20 } else if h > 0.5 { 7 } else { 8 }, tdir: td }); }
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, w_colors: &[u8], prev: &[Us], cur: &[Us], alpha: f32, dt: f32, tick: u32, cam: Vector3, planes: &[Plane], out: &mut Vec<(u32, f32, f32, f32, f32)>) {
        self.time += dt; for b in &mut self.batches { for d in &mut b.data { d.clear(); } } self.drawn = 0; if self.an.len() < cur.len() { self.an.resize(cur.len(), An::default()); }
        let vis = |x: f32, y: f32, z: f32, r: f32| planes.iter().all(|p| p.normal.x * x + p.normal.y * y + p.normal.z * z - p.d <= r);
        let put = |bs: &mut Vec<Batch>, i: &Inst, m: &[f32; 12], cus: [f32; 4]| { let b = &mut bs[i.b as usize]; let d2 = (m[3] - cam.x).powi(2) + (m[7] - cam.y).powi(2) + (m[11] - cam.z).powi(2); let l = b.lods.iter().position(|l| d2 < l.1 * l.1).unwrap_or(b.lods.len()); if l < b.lods.len() { let v = &mut b.data[l]; v.extend_from_slice(m); v.extend_from_slice(&i.col); v.extend_from_slice(&cus); } };
        for l in [&self.trees, &self.props, &self.builds, &self.bridges] { for g in l { let Some(f) = g.first() else { continue }; if g.len() < 6 && !vis(f.m[3], f.m[7], f.m[11], 14.0) { continue; } for i in g { if vis(i.m[3], i.m[7], i.m[11], self.batches[i.b as usize].radius + 9.0) { put(&mut self.batches, i, &i.m, i.cus); self.drawn += 1; } } } }
        for i in &self.extra { if vis(i.m[3], i.m[7], i.m[11], 9.0) { put(&mut self.batches, i, &i.m, [self.time, 0.0, 0.0, 0.0]); } }
        let names = |s: &Self, kind: u8, col: u8| s.names.get(&Self::model(kind, col)).copied();
        let mut cs = std::mem::take(&mut self.corpses); cs.retain_mut(|c| { c.t += dt; unit(c.kind).class.vehicle() || c.t < 100.0 });
        for c in &cs { if !vis(c.m[3], c.m[7], c.m[11], 4.0) { continue; } let col = w_colors[c.owner as usize]; let Some(b) = names(self, c.kind, col) else { continue }; let k = cloth(col); let v = unit(c.kind).class.vehicle(); let mut m = c.m; if v { let a = tilt(m[3], 0.06); m = mul(m, a); m[7] -= 0.08; } else { m[7] -= ((c.t - 85.0) / 15.0).max(0.0) * 0.5; } let [s, n] = if v { [0, 1] } else { self.clips[c.clip as usize] }; let f = (c.t * 15.0).min(n as f32 - 1.001).max(0.0); let i = Inst { b, m, col: [k[0], k[1], k[2], if v { BURN } else { 0.12 }], cus: [0.0; 4] }; put(&mut self.batches, &i, &m, [s as f32 + f.floor(), s as f32 + (f.floor() + 1.0).min(n as f32 - 1.0), f.fract(), c.tdir]); }
        self.corpses = cs;
        for i in 0..cur.len() {
            let c = &cur[i]; if c.id == 0 || !c.show || c.inside { continue; } let p = prev.get(i).filter(|p| p.id == c.id && !p.inside && (p.x - c.x).abs() < 3.0 && (p.z - c.z).abs() < 3.0).unwrap_or(c); let l = |a: f32, b: f32| a + (b - a) * alpha; let (x, y, z) = (l(p.x, c.x), l(p.y, c.y), l(p.z, c.z)); let d = unit(c.kind); let aa = |a: u16, b: u16| (a as f32 + (b.wrapping_sub(a) as i16) as f32 * alpha) * ANG; let yaw = aa(p.dir, c.dir);
            let v = ((c.x - p.x).powi(2) + (c.z - p.z).powi(2)).sqrt() * TPS as f32; let mut a = self.an[i]; if a.id != c.id { a = An { id: c.id, phase: hash(c.id), y, slope: c.slope, ..Default::default() }; } let since = (tick.wrapping_sub(c.fire) as f32 + alpha - 1.0) / TPS as f32; let firing = c.fire > 0 && since < 0.45; let mut row; a.t += dt;
            if d.class.vehicle() { let r = if d.class == Class::Track { 0.27 } else { 0.5 }; a.wheel = (a.wheel + v * dt / r / 6.2832 * if d.class == Class::Track { 0.5 } else { 1.0 }).fract(); let f = a.wheel * 16.0; row = (f.floor() % 16.0, (f.floor() + 1.0) % 16.0, f.fract()); }
            else {
                let horse = d.class == Class::Horse; let sab = c.kind == k::SABRE || c.kind == k::CAV_SABRE; let mv = c.moving && v > 0.3; let engaged = c.tgt || c.fire > 0 && since < 3.0;
                let clip = if horse { 12 + match (sab, mv) { (true, true) => if firing { 3 } else { 1 }, (true, false) => if firing { 2 } else { 0 }, (false, true) => if engaged && since < 0.6 { 7 } else { 5 }, _ => if engaged { 6 } else { 4 } } }
                    else if mv { if sab { 10 } else { 1 } } else if sab { if firing { 11 } else { 9 } } else if matches!(c.ord, Ok_::Mine) { 6 } else if c.kind == k::GRENADIER && c.fk == 0 && since < 0.95 && c.fire > 0 { 5 } else if engaged { if matches!(c.kind, k::LMG | k::SNIPER) && c.still > 12 { 4 } else if c.still > 30 && hash(c.id) > 0.35 { 3 } else { 2 } } else if c.still > 200 && c.kind == k::LMG { 4 } else { 0 };
                let [s, n] = self.clips[clip]; if clip as u8 != a.clip { a.old = a.row; a.blend = 0.0; a.clip = clip as u8; } let cyc = matches!(clip, 0 | 1 | 6 | 9 | 10 | 12 | 13 | 16 | 17); if mv { a.phase = (a.phase + v * dt / if horse { 5.2 } else { 1.95 }).fract(); } else if cyc { a.phase = (a.phase + dt / if clip == 6 { 0.8 } else { 3.2 }).fract(); }
                let f = if cyc || mv { a.phase * n as f32 } else { (since.max(0.0) * match clip { 11 | 14 | 15 => 20.0, 5 => 15.0, _ => 18.0 }).min(n as f32 - 1.001) }; let f0 = f.floor(); let f1 = if cyc || mv { (f0 + 1.0) % n as f32 } else { (f0 + 1.0).min(n as f32 - 1.0) }; row = (s as f32 + f0, s as f32 + f1, f - f0); a.row = if row.2 < 0.5 { row.0 } else { row.1 }; a.blend += dt / 0.16; if a.blend < 1.0 { row = (a.old, a.row, a.blend * a.blend * (3.0 - 2.0 * a.blend)); }
            }
            if c.moving { a.trail += v * dt; if a.trail > 0.42 { a.trail = 0.0; self.trails.extend([c.kind as f32, x, y, z, yaw]); } }
            let sm = (dt * 9.0).min(1.0); a.y += (y - a.y) * sm; for k in 0..2 { a.slope[k] += (c.slope[k] - a.slope[k]) * sm; } let gy = if d.class.foot() { y } else { a.y }; out.push((c.id, x, gy, z, c.hp)); if !vis(x, gy, z, 6.0) { self.an[i] = a; continue; }
            let k = cloth(w_colors[c.owner as usize]); let mut m = xf([x, gy, z], yaw, [1.0; 3]); let Some(b) = names(self, c.kind, w_colors[c.owner as usize]) else { continue }; if !d.class.foot() { m = mul(m, mul(tilt(0.0, -a.slope[0]), tilt(std::f32::consts::FRAC_PI_2, -a.slope[1]))); }
            let tur = if c.kind == k::BRIDGER { if c.mines == 99 { 100.0 } else { 0.0 } } else if d.class.vehicle() { let t = aa(p.tdir, c.tdir) - yaw; t.sin().atan2(t.cos()) } else { 0.0 }; if firing && c.fk == 0 && c.kind == k::TANK { m = mul(m, tilt(0.0, -(1.0 - since / 0.45).max(0.0).powi(2) * 0.035)); }
            self.drawn += 1; a.tur = tur; self.an[i] = a; put(&mut self.batches, &Inst { b, m, col: [k[0], k[1], k[2], 0.0], cus: [0.0; 4] }, &m, [row.0, row.1, row.2, tur]);
        }
    }
    pub fn push(&mut self, b: u16, m: &[f32; 12], col: [f32; 4], cus: [f32; 4]) { let v = &mut self.batches[b as usize].data[0]; v.extend_from_slice(m); v.extend_from_slice(&col); v.extend_from_slice(&cus); }
    pub fn raw(&mut self, b: u16, i: &[f32; 20]) { self.batches[b as usize].data[0].extend_from_slice(i); }
    /// Envoie les lots au serveur de rendu.
    pub fn flush(&mut self) {
        let mut rs = RenderingServer::singleton(); for b in &mut self.batches { for (l, (mm, _)) in b.lods.iter_mut().enumerate() { let n = b.data[l].len() / STRIDE; if n > b.cap[l] { b.cap[l] = (n * 3 / 2).max(16); mm.set_instance_count(b.cap[l] as i32); } if b.cap[l] > 0 && n > 0 { b.data[l].resize(b.cap[l] * STRIDE, 0.0); rs.multimesh_set_buffer(mm.get_rid(), &PackedFloat32Array::from(b.data[l].as_slice())); } mm.set_visible_instance_count(n as i32); } }
    }
    pub fn animate(&mut self, w: &World, dt: f32) { let mut f = std::mem::take(&mut self.falling); f.retain_mut(|(i, t)| { *t += dt; self.tree(w, *i, *t); *t < 1.6 }); self.falling = f; }
}
