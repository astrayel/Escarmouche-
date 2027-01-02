//! Pont GDExtension : session réseau, fil de simulation, requêtes de l'interface.
#![recursion_limit = "256"]
mod body;
mod bake;
mod eglise;
mod roads;
mod fx;
mod scene;
use godot::{classes::{image::Format, Image, MultiMeshInstance3D}, prelude::*};
use net::{Ev as Nev, Finder, Kind, Replay, Session};
use bake::{dye, rough, tangent};
use body::Blast;
use scene::*;
use serde_json::{json, Value};
use sim::{build::{area_of, Building, Ek}, catalog::{catalog, materials, works}, drill::*, edit::{under, Put}, fx::*, look::*, map::*, mapgen, osm, rules::*, world::*};
use std::{collections::{HashSet, VecDeque}, sync::{mpsc::{channel, Receiver, Sender}, Arc, Mutex}};
struct Ext;
#[gdextension]
unsafe impl ExtensionLibrary for Ext {}
struct Frame { team: u8, tick: u32, units: Vec<Us>, ev: Vec<Ev>, hash: Option<u64>, ms: f32 }
struct Worker { tx: Sender<Vec<(u8, Cmd)>>, rx: Receiver<Frame>, busy: usize }
type Shared = Arc<Mutex<World>>;
// Les lignes de vue peuvent déjà se croiser pendant le placement.
fn hidden_deployment(w: &World, team: u8, owner: u8) -> bool {
    w.begun == 0 && w.setup.fog && team != NONE && owner != NONE && w.team(owner) != team
}
fn visible_unit(w: &World, team: u8, u: &Unit) -> bool {
    team == NONE || (!hidden_deployment(w, team, u.owner) && w.spots(team, u))
}
fn snap(w: &World, team: u8) -> Vec<Us> {
    w.units.iter().map(|u| { if !u.alive || hidden_deployment(w, team, u.owner) { return Us::default(); } let d = unit(u.kind); let z = w.unit_z(u) as f32 / 100.0; let slope = if d.class.foot() || d.class.craft() { [0.0; 2] } else { let l = cm(d.radius); let g = |a: u16| { let (dx, dy) = polar(u.dir.wrapping_add(a), l); (w.foot_z(u.x + dx, u.y + dy) - w.foot_z(u.x - dx, u.y - dy)) as f32 / (2.0 * d.radius as f32) }; [g(0).atan(), g(16384).atan()] };
        let q = (u.in_b != 0).then(|| &w.buildings[u.in_b as usize - 1]).filter(|b| u.post > 0 && b.shape < 4 || b.free.is_some()); let (ox, oy) = if q.is_some() { polar(u.dir, M / 5 * 2) } else { (0, 0) }; let z = q.map_or(z, |b| (w.bz(b) + b.elems[u.post as usize - 1].f as i32 * b.fh()) as f32 / 100.0 + 0.05);
        let tdir = if u.kind == k::FLAK {
            let air = w.strikes.iter().filter(|s| s.hp > 0 && w.foe(s.owner, u.owner)).map(|s| w.plane(s))
                .chain(w.units.iter().filter(|a| a.alive && unit(a.kind).class.air() && w.foe(a.owner, u.owner) && w.spots(w.team(u.owner), a)).map(|a| (a.x, a.y)))
                .filter(|p| dist(p.0, p.1, u.x, u.y) < 140 * M).min_by_key(|p| dist(p.0, p.1, u.x, u.y));
            air.map_or(u.dir, |p| heading(p.0 - u.x, p.1 - u.y))
        } else { u.tdir };
        let reload = d.w.iter().enumerate().find_map(|(i, w)| (w.mag > 0 && w.magreload > 0 && u.mag[i] == w.mag && u.cool[i] > 0).then(|| (1.0 - u.cool[i] as f32 / w.magreload as f32).clamp(0.0, 1.0))).unwrap_or(-1.0);
        Us { supported: w.supported(u), id: u.id, kind: u.kind, owner: u.owner, x: (u.x + ox) as f32 * F, y: z, z: (u.y + oy) as f32 * F, post: q.is_some(), dir: u.dir, tdir, hp: u.hp as f32 / d.hp as f32, show: team == NONE || w.spots(team, u), inside: u.in_b != 0 && q.is_none() || u.in_u != 0, moving: u.moving, still: u.still, fire: u.fire, fk: u.fk, ord: u.q.first().map_or(Ok_::Idle, |o| if matches!(o.k, Ok_::Mine | Ok_::Charge | Ok_::Dig | Ok_::Bridge) && u.moving { Ok_::Move } else { o.k }), mines: u.mines, tgt: u.tgt != 0, rout: u.rout, slope, supp: u.supp as f32, reload, magic_cd: u.magic_cd } }).collect()
}
// Le point de vue change sans remplacer le joueur de la session ni son équipe au bilan.
fn vision(w: &World, me: u8) -> u8 {
    w.players.get(me as usize).filter(|p| p.alive && w.winner == NONE).map_or(NONE, |p| p.team)
}
fn slow_mass_tick(mass:bool,ms:f32)->bool {mass && ms>1000.}

#[test]
fn mass_guard() {
    assert!(!slow_mass_tick(false,1200.));
    assert!(!slow_mass_tick(true,1000.));
    assert!(slow_mass_tick(true,1000.1));
    assert_eq!(slot_index(131072,true),65536);
    assert_eq!(slot_index(131072,false),0);
}

fn slot_index(id:u32,mass:bool)->usize {
    if mass {id.wrapping_sub(65536) as usize} else {(id & 0xffff) as usize}
}
fn spawn(w: Shared, me: u8) -> Worker {
    let (tx, jr) = channel::<Vec<(u8, Cmd)>>(); let (jt, rx) = channel(); std::thread::spawn(move || while let Ok(t) = jr.recv() { let t0 = std::time::Instant::now(); let f = { let mut w = w.lock().unwrap(); w.step(&t); let team = vision(&w, me); Frame { team, tick: w.tick, units: snap(&w, team), ev: std::mem::take(&mut w.ev), hash: w.tick.is_multiple_of(20).then(|| w.hash()), ms: t0.elapsed().as_secs_f32() * 1000.0 } }; if jt.send(f).is_err() { break; } }); Worker { tx, rx, busy: 0 }
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Save { ver: u32, world: Vec<u8>, marks: Vec<u8>, me: u8 }
#[derive(GodotClass)]
#[class(base = RefCounted, init)]
struct Core {
    mass_log: Vec<i32>,
    mass_pending: VecDeque<[i32;7]>,
    eyes: Option<usize>,
    mass_mode: bool, slow_cycle:f32, base: Base<RefCounted>, ses: Option<Session>, find: Option<Finder>, world: Option<Shared>, work: Option<Worker>, scene: Scene, fx: fx::Fx, prev: Vec<Us>, cur: Vec<Us>, next: VecDeque<Frame>, alpha: f32, acc: f32, tick: u32, #[init(val = 1.0)] speed: f32, me: u8, team: u8, colors: Vec<u8>, ev: Vec<Ev>, rep: Replay, play: Option<(Replay, usize, u32)>, pos: Vec<(u32, f32, f32, f32, f32)>, sel: HashSet<u32>, /* unités sur le point d'être sélectionnées */ hint: HashSet<u32>, /* joueurs que je peux commander */ pals: Vec<bool>, teams: Vec<u8>, /* copie du relief : jamais d'attente du simulateur pour la caméra */ land: Land, haze: Haze, pend: Vec<Ev>, miss: u32, fresh: bool, ms: f32, memo: [GString; 2], asked: (Vec<i64>, i64), /* troupe saisie : unité, écart au curseur, cap */ held: Vec<(u32, f32, f32, u16)>, drill: Option<Drill>, ed: Option<MapData>, dirty: Vec<[i32; 4]>, marks: Vec<u8> }
/// Brouillard de guerre lissé dans l'espace (maille de 2 m) et dans le temps.
#[derive(Default)]
struct Haze { w: usize, h: usize, raw: Vec<u8>, goal: Vec<f32>, now: Vec<f32> }
impl Haze {
    fn aim(&mut self, vis: &[u8], w: usize, h: usize) {
        if self.raw == vis { return; } self.raw = vis.to_vec(); let v = |x: i32, y: i32| [0.0, 0.36, 1.0][vis[y.clamp(0, h as i32 - 1) as usize * w + x.clamp(0, w as i32 - 1) as usize] as usize % 3];
        let soft: Vec<f32> = (0..h as i32).flat_map(|y| (0..w as i32).map(move |x| (x, y))).map(|(x, y)| (v(x, y) * 4.0 + (v(x - 1, y) + v(x + 1, y) + v(x, y - 1) + v(x, y + 1)) * 2.0 + v(x - 1, y - 1) + v(x + 1, y - 1) + v(x - 1, y + 1) + v(x + 1, y + 1)) / 16.0).collect();
        let (w2, h2) = (w * 2, h * 2); let s = |x: usize, y: usize| soft[y.min(h - 1) * w + x.min(w - 1)]; self.goal = (0..w2 * h2).map(|i| { let (x, y) = (i % w2, i / w2); let (a, b) = (x / 2, y / 2); let (c, d) = (a + x % 2, b + y % 2); (s(a, b) + s(c, b) + s(a, d) + s(c, d)) / 4.0 }).collect(); if self.now.len() != self.goal.len() { self.now = self.goal.clone(); } self.w = w2; self.h = h2;
    }
    fn step(&mut self, k: f32) -> Vec<u8> { self.now.iter_mut().zip(&self.goal).map(|(n, g)| { *n += (g - *n) * k; (*n * 255.0) as u8 }).collect() }
}
/// Relief et tabliers, en centimètres.
#[derive(Default)]
struct Land { w: i32, h: i32, z: Vec<i16>, decks: Vec<[i32; 5]>, top: f32 }
impl Land {
    fn of(w: &World) -> Self { let mut l = Self { w: w.w, h: w.h, z: w.height.clone(), top: w.height.iter().copied().max().unwrap_or(0) as f32 / 100.0, ..Default::default() }; l.span(w); l }
    fn span(&mut self, w: &World) { self.decks = w.bridges.iter().map(|b| { let l = b.spans.len() as i32 * 2 * M; if b.rot % 2 == 0 { [b.x, b.y, l, 2 * M, b.z + 25] } else { [b.x, b.y, 2 * M, l, b.z + 25] } }).collect(); }
    fn at(&self, x: f32, y: f32) -> f32 {
        if self.w == 0 { return 0.0; } let (mx, my) = (mi(x), mi(y)); if let Some(d) = self.decks.iter().find(|d| (mx - d[0]).abs() < d[2] && (my - d[1]).abs() < d[3]) { return d[4] as f32 / 100.0; }
        let (cx, cy) = ((x as i32).clamp(0, self.w - 1), (y as i32).clamp(0, self.h - 1)); let (fx, fy) = ((x - cx as f32).clamp(0.0, 1.0), (y - cy as f32).clamp(0.0, 1.0)); let g = |a: i32, b: i32| self.z[((cy + b) * (self.w + 1) + cx + a) as usize] as f32; (((g(0, 0) * (1.0 - fx) + g(1, 0) * fx) * (1.0 - fy) + (g(0, 1) * (1.0 - fx) + g(1, 1) * fx) * fy) / 100.0).max((WATER - 45) as f32 / 100.0)
    }
}
const NOWHERE: Vector3 = Vector3::new(0.0, -1000.0, 0.0);
fn open(b: &PackedByteArray) -> Option<(Save, World)> { let s = postcard::from_bytes::<Save>(b.as_slice()).ok().filter(|s| s.ver == 17 || s.ver == net::VERSION)?; let w = World::restore(&s.world)?; Some((s, w)) }
/// Pas entre deux sols dans leur texture, voir `soil_at` dans common.gdshaderinc.
const SHADE: u8 = 16;
fn cap(a: f32) -> u16 { (a / ANG).round() as i32 as u16 }
fn aim(a: &PackedInt32Array) -> Option<(u32, At)> { let &[id, side, f, i] = a.as_slice() else { return None }; Some((id as u32, At { side: side as u8, f: f as u8, i: i as u8 })) }
/// Objet de la carte dont est issu le bâtiment `id` de l'éditeur.
fn standing(m: &MapData, id: u32) -> Option<&Obj> { m.objs.iter().filter(|b| o::built(b.k)).nth((id as usize).checked_sub(1)?) }
/// Cadre d'un panneau ou d'un pignon : milieu de sa base, cap, largeur et hauteur.
fn pane(w: &World, b: &Building, i: usize) -> Option<[f32; 6]> {
    let (side, f) = b.band(i)?; let gable = b.elems[i].k == Ek::Gable; let (x, y, _) = b.elem_pos(i); let wall = b.free.as_ref().and_then(|p| p.edges().nth(side as usize)).map(|(p, q)| ((q.0 - p.0).hypot(q.1 - p.1), sim::plan::panels(p, q)));
    let wide = match wall { Some((l, n)) => if gable { l } else { l / n as f32 }, None => if gable { b.dep as f32 * 2.0 } else { 2.0 } }; let cap = if b.free.is_some() { b.dirs[side as usize] } else { b.post_dir(i) };
    Some([x as f32 * F, (w.bz(b) + f as i32 * b.fh()) as f32 / 100.0, y as f32 * F, cap as f32 * ANG, wide, if gable { 2.2 } else { b.fh() as f32 / 100.0 }])
}
fn put(k: i32, x: f32, z: f32, rot: f32, v: i32, w: i32) -> Put { Put { k, x: (x * 100.0) as i32, y: (z * 100.0) as i32, rot: cap(rot), v: v as u32, w: w as u32 } }
fn w_team(t: &[u8], o: u8) -> u8 { t.get(o as usize).copied().unwrap_or(NONE) }
fn flat(l: &PackedVector2Array) -> Vec<(f32, f32)> { l.as_slice().iter().map(|p| (p.x, p.y)).collect() }
fn js(v: Value) -> GString { GString::from(v.to_string().as_str()) }
fn mi(x: f32) -> i32 { (x * M as f32) as i32 }
#[godot_api]
impl Core {
    // ------------------------------------------------------------ rendu
    #[func] fn add_batch(&mut self, name: GString, mms: Array<Gd<MultiMeshInstance3D>>, dist: PackedFloat32Array, radius: f32, shades: Array<Gd<MultiMeshInstance3D>>) { self.scene.add_batch(name.to_string(), mms.iter_shared().zip(dist.as_slice().iter().copied()).enumerate().map(|(i, (m, d))| (std::iter::once(m).chain(shades.get(i)).collect(), d)), radius); }
    /// À appeler avant de recréer les lots : ceux de l'écran précédent sont libérés avec lui.
    #[func] fn drop_batches(&mut self) { self.scene.drop_batches(); }
    #[func] fn set_tables(&mut self, j: GString) { match serde_json::from_str(&j.to_string()) { Ok(t) => self.scene.set_tables(t), Err(e) => godot_error!("tables d'animation : {e}") } }
    #[func] fn set_model_table(&mut self, name: GString, j: GString) { if let Err(e) = self.scene.set_model_table(&name.to_string(), &j.to_string()) { godot_error!("table d'animation {} : {e}", name); } }
    #[func] fn played_sets(model: GString) -> PackedStringArray { scene::played_sets(&model.to_string()).into_iter().map(GString::from).collect() }
    /// Normales et rugosité entre le jeu (repère objet, rugosité en alpha) et glTF (tangentes, puis rugosité en vert). `t` : tangentes de Godot, images RGBA8 de côté `side`. `rgh` vide : jeu -> glTF, sinon glTF -> jeu.
    #[func] fn convert_normals(p: PackedVector3Array, t: PackedFloat32Array, uv: PackedVector2Array, idx: PackedInt32Array, n: PackedByteArray, rgh: PackedByteArray, side: i32) -> Array<PackedByteArray> { let back = !rgh.is_empty(); let src = if back { rough(n.as_slice(), Some(rgh.as_slice())) } else { n.to_vec() }; let o = tangent(p.as_slice(), t.as_slice(), uv.as_slice(), idx.as_slice(), &src, side as usize, back); [Some(o), (!back).then(|| rough(&src, None))].into_iter().flatten().map(|v| PackedByteArray::from(v.as_slice())).collect() }
    /// Image RGBA8 du jeu (masque d'équipe en alpha) teintée comme par le nuanceur, opaque.
    #[func] fn dyed(a: PackedByteArray, side: i32, team: Color) -> PackedByteArray { let c = team.srgb_to_linear(); PackedByteArray::from(dye(a.as_slice(), side as usize, [c.r, c.g, c.b]).as_slice()) }
    #[func] fn color_of(&self, i: i32) -> Color { let c = rgb(i as u8); Color::from_rgb(c[0], c[1], c[2]).linear_to_srgb() }
    /// Prix de chaque type d'unité au recrutement libre.
    #[func] fn points() -> PackedInt32Array { sim::rules::rules().units.iter().map(|u| u.points()).collect() }
    #[func] fn rules() -> GString { GString::from(sim::rules::rules_json().as_str()) }
    #[func] fn model_of(kind: i32, color: i32) -> GString { GString::from(Scene::model(kind as u8, color as u8).as_str()) }
    #[func] fn load_custom_units(jsons: PackedStringArray) -> i32 {
        let mut v = vec![];
        for s in jsons.as_slice() { match sim::rules::parse_custom_unit(&s.to_string()) { Ok(u) => v.push(u), Err(e) => godot_warn!("unité personnalisée ignorée : {e}") } }
        sim::rules::set_custom_units(v) as i32
    }
    #[func] fn unit_templates() -> GString { js(json!(sim::rules::templates())) }
    #[func] fn weapon_catalog() -> GString { GString::from(sim::rules::weapon_catalog_json().as_str()) }
    #[func] fn magic_catalog() -> GString { GString::from(sim::magic::magic_catalog_json().as_str()) }
    #[func] fn check_secret(code: GString) -> bool { code.to_string().trim().eq_ignore_ascii_case(sim::magic::SECRET_CODE) }
    // ------------------------------------------------------------ salon et réseau
    #[func] fn solo(&mut self, name: GString) { self.quit(); self.ses = Some(Session::solo(&name.to_string())); }
    #[func] fn host(&mut self, name: GString, title: GString, port: i32) -> GString { self.quit(); match Session::host(&name.to_string(), &title.to_string(), port as u16) { Ok(s) => { self.ses = Some(s); GString::new() } Err(e) => GString::from(e.to_string().as_str()) } }
    #[func] fn join(&mut self, addr: GString, name: GString, token: i64) -> GString { self.quit(); match Session::join(&addr.to_string(), &name.to_string(), token as u64) { Ok(s) => { self.ses = Some(s); GString::new() } Err(e) => GString::from(e.to_string().as_str()) } }
    /// Jeton de la partie en cours : permet d'y revenir après une coupure.
    #[func] fn token(&self) -> i64 { self.ses.as_ref().map_or(0, |s| s.token as i64) }
    #[func] fn quit(&mut self) { self.mass_log.clear(); self.mass_pending.clear(); self.eyes=None; self.mass_mode=false; self.slow_cycle=0.; self.ses = None; self.work = None; self.world = None; self.next.clear(); self.prev.clear(); self.cur.clear(); self.sel.clear(); self.hint.clear(); self.pend.clear(); self.land = Land::default(); self.haze = Haze::default(); self.pos.clear(); self.play = None; self.drill = None; self.ed = None; self.speed = 1.0; self.scene.reset(); self.fx.clear(); }
    #[func] fn search(&mut self, on: bool) -> GString { if !on { self.find = None; return GString::new(); } if self.find.is_none() { self.find = Finder::new().ok(); } js(json!(self.find.as_mut().map(|f| f.poll().iter().map(|i| json!({"title": i.title, "map": i.map, "players": i.players, "max": i.max, "live": i.live, "addr": i.addr})).collect::<Vec<_>>()).unwrap_or_default())) }
    #[func] fn lobby(&self) -> GString { let Some(s) = &self.ses else { return GString::from("{}") }; let mut v = serde_json::to_value(&s.lobby).unwrap(); v["me"] = json!(s.me); v["budget"] = json!(budget(s.lobby.size)); v["host"] = json!(s.is_host()); v["port"] = json!(s.port()); v["starts"] = json!(s.map.as_ref().map_or(0, |m| m.starts.len())); v["credit"] = json!(s.map.as_ref().map_or("", |m| &m.credit)); js(v) }
    #[func] fn edit_lobby(&mut self, j: GString) { if let (Some(s), Ok(v)) = (&mut self.ses, serde_json::from_str::<Value>(&j.to_string())) { let me = s.me as usize; s.edit(|l| {
        let n = |k: &str, d: i64| v.get(k).and_then(|x| x.as_f64()).map_or(d, |x| x as i64); l.mode = n("mode", l.mode as i64) as u8 % 6; l.size = n("size", l.size as i64).clamp(20, 500) as u16; l.minutes = n("minutes", l.minutes as i64).clamp(0, 240) as u16; let b = |k: &str, d: bool| v.get(k).and_then(|x| x.as_bool()).unwrap_or(d); l.fog = b("fog", l.fog); l.deploy = b("deploy", l.deploy); l.share = n("share", l.share as i64) as u8 & 3; if let Some(r) = v.get("rich").and_then(|x| x.as_f64()) { l.res = [[300, 60], [600, 150], [1500, 500]][(r as usize).min(2)]; }
        if let Some(i) = v.get("slot").and_then(|x| x.as_f64()).map(|x| x as usize).filter(|i| *i < l.slots.len()) { let s = &mut l.slots[i]; if let Some(k) = v.get("kind").and_then(|x| x.as_f64()) { if i != me && s.kind != Kind::Human { s.kind = [Kind::Closed, Kind::Open, Kind::Ai][(k as usize).min(2)]; } } let m = |k: &str, d: u8| v.get(k).and_then(|x| x.as_f64()).map_or(d, |x| x as u8); s.team = m("team", s.team); s.color = m("color", s.color); s.army = m("army", s.army); s.level = m("level", s.level); } }); } }
    #[func] fn mine(&mut self, team: i32, color: i32, army: i32, ready: bool) { if let Some(s) = &mut self.ses { s.mine(team as u8, color as u8, army as u8, ready); } }
    #[func] fn kick(&mut self, i: i32) { if let Some(s) = &mut self.ses { s.kick(i as u8); } }
    #[func] fn chat(&mut self, t: GString) { if let Some(s) = &mut self.ses { s.chat(&t.to_string()); } }
    #[func] fn start(&mut self, seed: i64) -> i32 { self.ses.as_mut().map_or(1, |s| s.start(seed as u64) as i32) }
    #[func] fn pause(&mut self, p: bool) { if let Some(s) = &mut self.ses { s.pause(p); } }
    #[func] fn set_speed(&mut self, s: f32) { self.speed = s.clamp(0.25, 8.0); }
    /// Démonstration IA contre IA (fond du menu, tests de charge).
    #[func] fn demo(&mut self, map: PackedByteArray, mode: i32, size: i32, seed: i64) -> bool { let Some(m) = MapData::from_bytes(map.as_slice()) else { return false }; self.solo(GString::from("")); let n = m.starts.len(); let st = Setup { mode: mode as u8, players: (0..n).map(|i| PSetup { name: format!("IA {}", i + 1), team: i as u8, ai: sim::rules::LEVEL, color: i as u8, army: i as u8 % 5, start: i as u8 }).collect(), size: size as u16, deploy: false, share: 0, fog: false, res: [1500, 500], seed: seed as u64, minutes: 0 }; let s = self.ses.as_mut().unwrap(); s.set_map(m); s.me = 254; s.begin(st); true }
    // ------------------------------------------------------------ cartes
    #[func] fn use_map(&mut self, b: PackedByteArray) -> bool { match (MapData::from_bytes(b.as_slice()), &mut self.ses) { (Some(m), Some(s)) => { s.set_map(m); true } _ => false } }
    #[func] fn gen_map(j: GString) -> PackedByteArray { let v: Value = serde_json::from_str(&j.to_string()).unwrap_or_default(); let n = |k: &str, d: f64| v.get(k).and_then(|x| x.as_f64()).unwrap_or(d); let p = mapgen::Params { name: v.get("name").and_then(|x| x.as_str()).unwrap_or("Carte").chars().take(40).collect(), size: (n("size", 192.0) as i32).clamp(96, sim::map::SIDE) / 4 * 4, players: (n("players", 2.0) as usize).clamp(2, 8), mountains: n("mountains", 0.0).clamp(0.0, 6.0) as f32, industry: n("industry", 0.0).clamp(0.0, 24.0) as u8, biome: n("biome", 0.0).clamp(0.0, 2.0) as u8, seed: n("seed", 1.0) as u64, rivers: n("rivers", 1.0).clamp(0.0, 8.0) as u8, hills: n("hills", 0.5).clamp(0.0, 6.0) as f32, forest: n("forest", 0.4).clamp(0.0, 6.0) as f32, villages: n("villages", 2.0).clamp(0.0, 50.0) as u8, ruins: n("ruins", 0.1).clamp(0.0, 6.0) as f32, trenches: n("trenches", 0.0).clamp(0.0, 8.0) as u8, towns: { let (k, mut r) = (n("towns", 0.0) as i32, Rng(n("seed", 1.0) as u64 ^ 0x70)); let last = sim::quarter::VILLE as i32; let mut l: Vec<u8> = if k > 36 { vec![last as u8] } else { vec![] }; l.extend((0..k.clamp(0, 36)).map(|_| r.below(last) as u8)); l } }; PackedByteArray::from(mapgen::generate(&p).to_bytes().as_slice()) }
    /// Lieu réel : requête Overpass et tuiles d'altitude à télécharger.
    #[func] fn osm_plan(lat: f64, lon: f64, size: i32) -> GString { js(osm::plan(lat, lon, size)) }
    /// Lieu réel : carte, ou code d'erreur. `plan` vient d'`osm_plan` ; `rgb` : mosaïque des tuiles, vide si indisponible ; `fr` : réponses de l'IGN, sous les clés de `plan.ign` ; `mark` : emplacement de l'immeuble mansardé, zéro sans.
    #[func] fn osm_build(name: GString, at: Vector2i, size: i32, players: i32, plan: GString, json: PackedByteArray, rgb: PackedByteArray, fr: VarDictionary, mark: Vector2i) -> Variant { let p: Value = serde_json::from_str(&plan.to_string()).unwrap_or_default(); let n = |k: &str| p[k].as_i64().unwrap_or(0); let (w, h) = ((n("nx") * 256) as usize, (n("ny") * 256) as usize); let dem = (w > 0 && rgb.len() == w * h * 3).then(|| osm::Dem { x: n("x"), y: n("y"), w, rgb: rgb.as_slice() });
        let files = |k: &str| -> Vec<PackedByteArray> { fr.get(k).and_then(|v| v.try_to::<VarArray>().ok()).map_or(vec![], |a| a.iter_shared().filter_map(|v| v.try_to().ok()).collect()) }; let [bati, routes, sol, sursol] = ["bati", "routes", "sol", "sursol"].map(files); let text = |l: &'_ [PackedByteArray]| -> Vec<String> { l.iter().map(|b| String::from_utf8_lossy(b.as_slice()).into_owned()).collect() }; let (bati, routes) = (text(&bati), text(&routes));
        let q = &p["ign"]; let side = q["n"].as_u64().unwrap_or(0) as usize; let grid = |b: &'_ PackedByteArray| (side > 0 && b.len() == side * side * 4).then(|| (q["x"].as_f64().unwrap_or(0.0), q["y"].as_f64().unwrap_or(0.0))); let grids: Vec<Vec<sim::ign::Grid>> = [&sol, &sursol].map(|l| l.iter().filter_map(|b| grid(b).map(|(x, y)| sim::ign::Grid { x, y, n: side, step: 1.0, raw: b.as_slice() })).collect()).into();
        let ign = sim::ign::Ign { bati: bati.iter().map(|s| s.as_str()).collect(), routes: routes.iter().map(|s| s.as_str()).collect(), sol: grids[0].clone(), sursol: grids[1].first().copied() };
        let name: String = name.to_string().chars().take(40).collect(); match osm::build(&name, at.x as f64 / 1e6, at.y as f64 / 1e6, size.clamp(192, sim::map::SIDE) / 4 * 4, players.clamp(2, 8) as usize, &String::from_utf8_lossy(json.as_slice()), dem.as_ref(), &ign, (mark != Vector2i::ZERO).then_some((mark.x as f64 / 1e6, mark.y as f64 / 1e6))) { Ok(m) => PackedByteArray::from(m.to_bytes().as_slice()).to_variant(), Err(e) => GString::from(e).to_variant() } }
    #[func] fn map_info(b: PackedByteArray) -> GString { js(MapData::from_bytes(b.as_slice()).map_or(Value::Null, |m| json!({"name": m.name, "w": m.w, "h": m.h, "players": m.starts.len(), "zones": m.zones.len(), "credit": m.credit}))) }
    #[func] fn preview(&self, b: PackedByteArray) -> Option<Gd<Image>> { let own; let m = if b.is_empty() { if let Some(m) = self.ses.as_ref().and_then(|s| s.map.as_ref()) { m } else { own = self.world.as_ref()?.lock().unwrap().map.clone(); &own } } else { own = MapData::from_bytes(b.as_slice())?; &own }; Some(paint(m)) }
    // ------------------------------------------------------------ partie
    fn launch(&mut self, w: World) { self.mass_mode=w.setup.mode==MASS; self.slow_cycle=0.; self.colors = w.setup.players.iter().map(|p| p.color).collect(); if self.colors.is_empty() { self.colors = (0..8).collect(); } self.team = vision(&w, self.me); self.teams = w.players.iter().map(|p| p.team).collect(); self.pals = (0..w.players.len() as u8).map(|i| self.team != NONE && w.may(self.me, i)).collect(); self.land = Land::of(&w); self.cur = snap(&w, self.team); self.prev = self.cur.clone(); self.scene.build_for(&w, self.team); for s in &w.smokes { self.fx.screen([s.x as f32 * F, w.z(s.x, s.y) as f32 / 100.0, s.y as f32 * F], s.end.saturating_sub(w.tick) as f32 / TPS as f32); } self.memo = Default::default(); self.tick = w.tick; self.alpha = 0.0; self.acc = 0.0; self.ev.clear(); self.next.clear(); self.dirty = vec![[0, 0, w.w, w.h]]; let s: Shared = Arc::new(Mutex::new(w)); self.work = Some(spawn(s.clone(), self.me)); self.world = Some(s); }
    /// Entre seul dans un monde déjà formé.
    fn enter(&mut self, w: World, me: u8) { self.solo(GString::from("")); let q = self.ses.as_mut().unwrap(); q.map = Some(w.map.clone()); q.me = w.setup.players.get(me as usize).map_or(254, |p| p.start); q.begin(w.setup.clone()); q.poll(); q.loaded(); self.me = me; self.rep = Replay::default(); self.launch(w); }
    /// Exercice `part` de l'unité `kind` (voir sim::drill).
    #[func] fn drill(&mut self, kind: i32, part: i32, seed: i64) -> bool { let Some((w, d)) = Drill::open(kind as u8, part as usize, seed as u64) else { return false }; self.enter(w, 0); self.drill = Some(d); true }
    /// Vérifie la consigne en cours ; renvoie l'état de l'exercice, ou vide si le simulateur est occupé.
    #[func] fn drill_poll(&mut self) -> GString {
        let Some(w) = self.peek(false) else { return GString::new() }; let mut w = w.lock().unwrap(); let Some(d) = &mut self.drill else { return GString::new() }; d.poll(&mut w); let (l, p) = (&lessons()[d.lesson], d.part());
        js(json!({"step": d.step, "steps": p.steps.len(), "parts": l.parts.len(), "title": p.title, "text": d.step().map(|s| &s.text), "mark": d.mark(), "fail": d.fail, "view": d.view(&w), "plus": l.plus, "minus": l.minus}))
    }
    /// Joue la solution de la consigne ; renvoie les ordres donnés : unités, x, z.
    #[func] fn drill_solve(&mut self) -> GString { let Some(w) = self.world.clone() else { return GString::from("[]") }; let l = self.drill.as_ref().map_or(vec![], |d| d.solve(&w.lock().unwrap())); let v: Vec<_> = l.iter().filter_map(|c| if let Cmd::Order { units, x, y, .. } = c { Some(json!([units, *x as f32 * F, *y as f32 * F])) } else { None }).collect(); if let Some(s) = &mut self.ses { for c in l { s.send(c); } } js(json!(v)) }
    /// À appeler après l'événement « start ».
    #[func] fn begin(&mut self) -> bool { let Some(s) = &mut self.ses else { return false }; let (Some(st), Some(m)) = (s.setup.clone(), s.map.clone()) else { return false }; self.me = s.player(); let w = s.world.take(); s.loaded(); self.rep = if w.is_some() { Replay::default() } else { Replay { ver: net::REPLAY_VERSION, setup: Some(st.clone()), map: m.clone(), turns: vec![], len: 0 } }; self.launch(w.unwrap_or_else(|| World::new(st, m))); true }
    #[func] fn save(&self, marks: PackedByteArray) -> PackedByteArray { let Some(w) = &self.world else { return PackedByteArray::new() }; PackedByteArray::from(postcard::to_stdvec(&Save { ver: net::VERSION, world: w.lock().unwrap().save(), marks: marks.to_vec(), me: self.me }).unwrap().as_slice()) }
    #[func] fn load(&mut self, b: PackedByteArray) -> bool { let Some((s, w)) = open(&b) else { return false }; self.enter(w, s.me); self.marks = s.marks; true }
    /// Ouvre une sauvegarde dans le salon LAN déjà hébergé.
    #[func] fn load_lan(&mut self, b: PackedByteArray) -> bool { let (Some((s, w)), Some(q)) = (open(&b), &mut self.ses) else { return false }; q.restore(w, s.me); self.marks = s.marks; true }
    #[func] fn saved_marks(&mut self) -> PackedByteArray { PackedByteArray::from(std::mem::take(&mut self.marks).as_slice()) }
    /// Tous les tours simulés, y compris ceux en avance sur l'affichage : la victoire s'y trouve.
    #[func] fn replay(&self) -> PackedByteArray { if self.rep.setup.is_none() { return PackedByteArray::new(); } PackedByteArray::from(self.rep.to_bytes().as_slice()) }
    /// Banc spectateur local, sans session réseau. Le lecteur limite le nombre
    /// de pas envoyés au travailleur, y compris si le rendu prend du retard.
    #[func]
    fn mass_start(&mut self, case: GString, count: i32, seed: i64, ticks: i32) -> bool {
        count%2==0 && self.mass_sides(case,count/2,count/2,seed,ticks)
    }
    #[func]
    fn mass_sides(&mut self, case: GString, a:i32, b:i32, seed: i64, ticks: i32) -> bool {
        self.mass_battle(case,PackedInt32Array::from([a,b].as_slice()),PackedByteArray::new(),seed,ticks)
    }
    #[func]
    fn mass_battle(&mut self, case:GString, counts:PackedInt32Array, map:PackedByteArray, seed:i64, ticks:i32)->bool {
        if !(1..=100000).contains(&ticks) || seed<0 || counts.as_slice().iter().any(|&v|v<1) {return false;}
        let terrain=if map.is_empty(){None} else {
            let Some(m)=MapData::from_bytes(map.as_slice()) else {return false;};
            Some(m)
        };
        let sizes=counts.as_slice().iter().map(|&v|v as usize).collect::<Vec<_>>();
        let Some(w)=mass::battle(&case.to_string(),&sizes,seed as u64,terrain) else {return false;};
        self.quit();
        self.me = 254;
        self.rep = Replay::default();
        self.launch(w);
        self.play = Some((Replay { len: ticks as u32, ..Replay::default() }, 0, 0));
        true
    }
    #[func]
    fn mass_outline(&self, spec: PackedInt32Array, group: i32) -> GString {
        let Some(world) = &self.world else { return js(json!({})) };
        let w = world.lock().unwrap();
        let Some(plan) = sim::world::mass::deployment(&w,spec.as_slice()) else { return js(json!({})) };
        let Some(f) = plan.groups.get(group as usize) else { return js(json!({})) };
        js(json!({"automatic":f.automatic,"cols":f.columns,"rows":f.rows,"corners":f.outline,"forward":f.forward,
            "valid":plan.valid(),"conflict":plan.conflict,"size":f.size,"depth":f.depth()}))
    }
    #[func]
    fn mass_place(&mut self, spec: PackedInt32Array) -> bool {
        if self.tick != 0 || !matches!(&self.play,Some((_,_,0))) { return false; }
        let Some(world) = &self.world else { return false };
        let mut w = world.lock().unwrap();
        let args=spec.as_slice();
        let ok=match args.first() {
            None=>mass::reset(&mut w),
            Some(&op) if op<0=>mass::action(&mut w,args),
            _=>mass::place(&mut w,args),
        };
        if !ok {return false;}
        self.cur = snap(&w,self.team);
        self.prev.clone_from(&self.cur);
        true
    }
    #[func]
    fn mass_order(&mut self,spec:PackedInt32Array)->bool {
        if !self.mass_mode || spec.as_slice().first().is_none_or(|&op|op>=-1) {return false;}
        let Some(world)=&self.world else {return false;};
        let mut w=world.lock().unwrap();
        if !mass::action(&mut w,spec.as_slice()) {return false;}
        self.mass_log.push(w.tick as i32);
        self.mass_log.extend_from_slice(spec.as_slice());
        true
    }
    #[func]
    fn mass_record(&self)->PackedInt32Array {
        PackedInt32Array::from(self.mass_log.as_slice())
    }
    #[func]
    fn mass_replay(&mut self, log:PackedInt32Array)->bool {
        if !self.mass_mode || self.play.as_ref().is_none_or(|p|p.2!=0) || log.len()%7!=0 {return false;}
        let mut pending=VecDeque::new();
        let mut last=0;
        for row in log.as_slice().chunks_exact(7) {
            if row[0]<last || !(-6..=-2).contains(&row[1]) {return false;}
            last=row[0];
            pending.push_back(row.try_into().unwrap());
        }
        self.mass_pending=pending;
        true
    }
    #[func]
    fn mass_eyes(&mut self,index:i32)->PackedFloat32Array {
        self.eyes=None;
        let Some(u)=self.cur.get(index as usize).filter(|u|self.mass_mode && u.id!=0 && mass::INFANTRY.contains(&u.kind)) else {
            return PackedFloat32Array::new();
        };
        self.eyes=Some(index as usize);
        let (dx,dz)=polar(u.dir,1000);
        PackedFloat32Array::from([u.x,u.y,u.z,dx as f32,dz as f32,u.hp,u.owner as f32].as_slice())
    }
    #[func]
    fn mass_sectors(&self)->PackedInt32Array {
        if !self.mass_mode {return PackedInt32Array::new();}
        let cols=(self.land.w+31)/32;
        let rows=(self.land.h+31)/32;
        let mut cells=vec![0u8;(rows*cols) as usize];
        for u in self.cur.iter().filter(|u|u.id!=0 && u.owner<8) {
            let at=(u.z as i32/32).clamp(0,rows-1)*cols+(u.x as i32/32).clamp(0,cols-1);
            cells[at as usize]|=1<<u.owner;
        }
        let mut totals=vec![0i32;self.colors.len()+2];
        for mask in cells {
            let slot=if mask.is_power_of_two(){mask.trailing_zeros() as usize}
                else {self.colors.len()+usize::from(mask==0)};
            totals[slot]+=1;
        }
        PackedInt32Array::from(totals.as_slice())
    }
    #[func]
    fn mass_unit(&self,index:i32)->Vector3 {
        self.cur.get(index as usize).filter(|u|u.id!=0).map(|u| Vector3::new(u.x,u.kind as f32,u.z))
            .unwrap_or(Vector3::new(-1.,-1.,-1.))
    }
    #[func]
    fn mass_nearest(&self,p:Vector3,radius:f32)->i32 {
        let mut best=radius*radius;
        let mut found=-1;
        for (i,u) in self.cur.iter().enumerate().filter(|(_,u)|u.id!=0) {
            let d=(p.x-u.x).powi(2)+(p.z-u.z).powi(2);
            if d<best {found=i as i32; best=d;}
        }
        found
    }
    #[func] fn mass_slow(&self)->f32 {self.slow_cycle}
    #[func] fn mass_resume(&mut self) {self.slow_cycle=0.; self.alpha=0.;}
    #[func]
    fn mass_counts(&self) -> PackedInt32Array {
        let n=self.colors.len();
        let mut alive = vec![0i32;n+1];
        for u in self.cur.iter().filter(|u| u.id != 0 && (u.owner as usize)<n) {
            alive[u.owner as usize] += 1;
            if u.owner == 0 && u.x > (sim::world::mass::CENTER+10) as f32 { alive[n] += 1; }
        }
        PackedInt32Array::from(alive.as_slice())
    }
    #[func] fn mass_tick(&self) -> i64 { self.tick as i64 }
    #[func]
    fn mass_hash(&self) -> GString {
        let Some(world) = &self.world else { return GString::new() };
        let w = world.lock().unwrap();
        GString::from(&format!("{:016x}", w.hash()))
    }
    #[func] fn watch(&mut self, b: PackedByteArray) -> bool { let Some(r) = Replay::from_bytes(b.as_slice()) else { return false }; self.quit(); self.me = 254; let mut w = World::with_deployment(r.setup.clone().unwrap(), r.map.clone(), r.ver == 18); w.legacy_craters = r.ver < 20; self.launch(w); self.play = Some((r, 0, 0)); true }
    #[func] fn watching(&self) -> bool { self.play.is_some() }
    fn mass_dispatch(&mut self) {
        let (Some(k),Some((r,_,n)))=(&mut self.work,&mut self.play) else {return;};
        if k.busy!=0 || *n>=r.len {return;}
        // Le monde simulé peut précéder l’affichage de quelques pas.
        while self.mass_pending.front().is_some_and(|row| row[0] as u32==*n) {
            let row=self.mass_pending.pop_front().unwrap();
            let mut w=self.world.as_ref().unwrap().lock().unwrap();
            if mass::action(&mut w,&row[1..]) {self.mass_log.extend(row);}
        }
        if k.tx.send(vec![]).is_ok() {
            *n+=1;
            k.busy=1;
        }
    }
    /// Avance réseau et simulation ; renvoie les événements réseau.
    #[func] fn advance(&mut self, dt: f32) -> VarArray {
        let mut out = VarArray::new();
        if self.mass_mode && self.slow_cycle>0. {return out;}
        let mut push = |a: &str, b: &str, c: &str| { let v: VarArray = varray![a, b, c]; out.push(&v.to_variant()); };
        if let Some(s) = &mut self.ses { for e in s.poll() { if matches!(e, Nev::Start) { self.work = None; } match e { Nev::Seek => push("seek", "", ""), Nev::Back(n) => push("back", &n, ""), Nev::Lobby => push("lobby", "", ""), Nev::Map => push("map", "", ""), Nev::Start => push("start", "", ""), Nev::Go => push("go", "", ""), Nev::Chat(a, b) => push("chat", &a, &b), Nev::Left(a) => push("left", &a, ""), Nev::Pause(p) => push("pause", if p { "1" } else { "" }, ""), Nev::Desync(t) => push("desync", &t.to_string(), ""), Nev::Lost => push("lost", "", ""), Nev::Refused(r) => push("refused", &r.to_string(), ""), Nev::Kicked => push("kicked", "", "") } }
            if s.wanted() { if let Some(w) = &self.world { let w = w.lock().unwrap(); s.give(w.tick, w.save()); } }
            self.acc = (self.acc + dt * TPS as f32 * self.speed).min(6.0); while self.acc >= 1.0 { self.acc -= 1.0; if s.lag() < 3 { s.tick(); } } }
        let Some(k) = &mut self.work else { return out }; while !self.mass_mode && k.busy + self.next.len() < 2 + self.speed as usize { let t = if let Some((r, i, n)) = &mut self.play { if *n >= r.len { break; } *n += 1; if r.turns.get(*i).is_some_and(|t| t.0 == *n) { *i += 1; r.turns[*i - 1].1.clone() } else { vec![] } } else if let Some(t) = self.ses.as_mut().and_then(|s| s.turns.pop_front()) { if self.rep.setup.is_some() { self.rep.len += 1; if !t.is_empty() { self.rep.turns.push((self.rep.len, t.clone())); } } t } else { break }; if k.tx.send(t).is_err() { break; } k.busy += 1; }
        while let Ok(f) = k.rx.try_recv() { k.busy -= 1; if slow_mass_tick(self.mass_mode,f.ms) {self.slow_cycle=f.ms;self.alpha=self.next.len() as f32+1.;} self.ms += (f.ms - self.ms) * 0.1; if let Some(s) = &mut self.ses { s.done(f.tick, || f.hash.unwrap_or(0)); } self.next.push_back(f); }
        let lag = self.ses.as_ref().map_or(0, |s| s.lag()); let paused = self.ses.as_ref().is_some_and(|s| s.paused); if paused && self.next.is_empty() { return out; } self.alpha += dt * TPS as f32 * self.speed * if lag > 6 { 2.0 } else if lag > 2 { 1.15 } else { 1.0 };
        while self.alpha >= 1.0 { let Some(f) = self.next.pop_front() else { self.alpha = 1.0; break }; self.alpha -= 1.0;
            if self.team != f.team {
                self.team = f.team;
                self.pals.fill(false);
            }
            self.prev = std::mem::replace(&mut self.cur, f.units); self.tick = f.tick; self.scene.note_tick(&self.prev, &self.cur, &f.ev, f.tick); self.pend.extend(f.ev); self.fresh = true; } if self.fresh { self.apply(); }
        // Relancer dès la réception du résultat, sans attendre une image supplémentaire.
        if self.mass_mode && self.slow_cycle==0. && self.next.len()<2+self.speed as usize {
            self.mass_dispatch();
        }
        out
    }
    /// Monde sans attendre le simulateur, sauf après plusieurs refus.
    fn peek(&mut self, force: bool) -> Option<Shared> { let w = self.world.clone()?; if !force && self.miss < 6 && w.try_lock().is_err() { self.miss += 1; return None; } self.miss = 0; Some(w) }
    fn apply(&mut self) {
        let Some(w) = self.peek(false) else { return }; let w = w.lock().unwrap(); self.fresh = false; let ev = std::mem::take(&mut self.pend); let mut b = HashSet::new(); let mut ex = false;
        for e in &ev { match e { Ev::Boom { x, y, z, r, k } if *k != 5 => self.scene.blasts.push(Blast { p: [*x as f32 * F, *z as f32 / 100.0, *y as f32 * F], r: *r as f32 * F }), Ev::Shot { k, x, y, tx, ty, .. } => self.scene.shots.push((*tx as f32 * F, *ty as f32 * F, heading(tx - x, ty - y) as f32 * ANG, *k)), _ => {} } }
        for e in &ev { match e { Ev::Elem { b: i, .. } | Ev::Collapse { b: i } | Ev::Built { b: i } => { b.insert(*i); } Ev::TreeFall { i } => self.scene.fell(*i as usize), Ev::Prop { i } => self.scene.prop(&w, *i as usize), Ev::Span { b, .. } => { self.scene.bridge(&w, *b as usize); ex = true; } Ev::Boom { x, y, r, .. } => self.scene.scare(*x as f32 * F, *y as f32 * F, *r as f32 * F * 0.8, 45.0), Ev::Shot { x, y, .. } if x & 7 == 0 => self.scene.scare(*x as f32 * F, *y as f32 * F, 0.0, 20.0), Ev::Crater { x, y, r } => { let r = r * 3 / 2 + M; self.dirty.push([(x - r) / M, (y - r) / M, (x + r) / M + 1, (y + r) / M + 1]); } Ev::Capture { .. } | Ev::Defeat { .. } => ex = true, Ev::Death { id, kind, owner, x, y, dir, .. } => { let s = slot_index(*id,self.mass_mode); if let Some(u) = self.prev.get(s).filter(|u| u.show && !u.inside) { self.scene.corpse(&w, *kind, self.colors[*owner as usize], *x, *y, *dir, s, u.post.then_some(u.y)); } } Ev::Obj { .. } => { for i in self.scene.fixed[PROPS].len()..w.props.len() { self.scene.prop(&w, i); } for i in self.scene.fixed[SPANS].len()..w.bridges.len() { self.scene.bridge(&w, i); } ex = true; } _ => {} } } if !self.dirty.is_empty() { self.land.z.copy_from_slice(&w.height); } if ex { self.land.span(&w); }
        if w.begun != 0 || self.team == NONE {
            b.extend(self.scene.hidden_bases.drain());
        }
        for (i, q) in w.buildings.iter().enumerate() { if q.def != 255 && q.done < q.need && self.tick.is_multiple_of(10) { b.insert(i as u32 + 1); } } for i in b { self.scene.building(&w, i as usize - 1, self.team); if w.buildings[i as usize - 1].done <= 2 { let q = &w.buildings[i as usize - 1]; let (hx, hy) = q.half(); self.dirty.push([(q.x - hx) / M - 2, (q.y - hy) / M - 2, (q.x + hx) / M + 2, (q.y + hy) / M + 2]); } }
        self.scene.blasts.clear(); self.scene.shots.clear();
        if self.tick.is_multiple_of(2) { for q in w.buildings.iter().filter(|q| q.burn > 0 && (self.team == NONE || w.seen(self.team, q.x, q.y))) { let l: Vec<usize> = (0..q.elems.len()).filter(|&i| q.fuel(i)).collect(); let i = (self.tick / 2).wrapping_mul(2654435761).wrapping_add(q.id * 7919) as usize >> 7; let (x, y, h) = if l.is_empty() || q.down { (q.x, q.y, 60) } else { q.elem_pos(l[i % l.len()]) }; self.fx.blaze([x as f32 * F, (w.bz(q) + h) as f32 / 100.0, y as f32 * F], !q.down && !l.is_empty()); } }
        if ex || self.tick.is_multiple_of(20) || (w.setup.mode == MODE_CTF && self.tick.is_multiple_of(10)) { if self.tick.is_multiple_of(100) || ex || w.setup.mode == MODE_CTF { self.scene.extras(&w); } self.scene.mines(&w, self.team); } self.ev.extend(ev);
    }
    #[func] fn render(&mut self, dt: f32, cam: Vector3, planes: Array<Plane>, right: Vector3, up: Vector3, hover: i64) {
        let p: Vec<Plane> = planes.iter_shared().collect(); if let Some(w) = self.world.clone() { if let Ok(w) = w.try_lock() { self.scene.animate(&w, dt); } } let run = if self.ses.as_ref().is_some_and(|s| s.paused) { 0.0 } else { dt * self.speed.min(2.0) }; let land = &self.land; let ground = |x: f32, z: f32| land.at(x, z); self.scene.step(run, &ground); for (p, skin, k) in std::mem::take(&mut self.scene.thuds) { self.fx.thud(&self.scene, p, skin, k); }
        let mut pos = std::mem::take(&mut self.pos); pos.clear();
        self.scene.render(&self.colors, &self.prev, &self.cur, self.alpha, dt, self.tick, cam, &p, &ground, &mut pos, self.mass_mode, self.eyes);
        self.pos = pos; self.fx.step(run, &ground); self.fx.emit(&mut self.scene, &View { cam, planes: &p, now: 0 }, right, up); let (ring, bar, rng_b) = (self.scene.names.get("ring").copied(), self.scene.names.get("bar").copied(), self.scene.names.get("range").copied());
        let mut seen_r: Vec<(u8, i32, i32)> = vec![];
        for i in 0..self.pos.len() { let q = self.pos[i]; let u = self.cur[slot_index(q.0 as u32,self.mass_mode)]; let s = self.sel.contains(&q.0); let hv = hover as u32 == q.0 || self.hint.contains(&q.0); if !s && !hv && q.4 > 0.99 && !u.rout { continue; } let df = unit(u.kind); let r = df.radius as f32 / 100.0; let far = ((Vector3::new(q.1, q.2, q.3) - cam).length() / 110.0).clamp(1.0, 2.6); let tone = |a: f32| if u.owner == self.me { [0.45, 1.0, 0.35, a] } else if self.team != NONE && w_team(&self.teams, u.owner) == self.team { [0.35, 0.75, 1.0, a] } else { [1.0, 0.3, 0.2, a] }; if s || hv { if let Some(b) = ring { let k = (r * 1.25 + 0.28) * far.sqrt(); let ry = if df.class.air() { self.land.at(q.1, q.3) + 0.08 } else { q.2 + 0.06 }; self.scene.push(b, &xf([q.1, ry, q.3], 0.0, [k, 1.0, k]), tone(if s { 1.0 } else { 0.62 }), [if s { 0.0 } else { 1.0 }, 0.0, 0.0, 0.0]); } }
            if s { if let Some(rb) = rng_b {
                let gy = self.land.at(q.1, q.3);
                if df.aura > 0 { let rad = df.aura as f32 / 100.0; self.scene.push(rb, &xf([q.1, gy, q.3], 0.0, [rad, 1.0, rad]), [1.0, 0.85, 0.28, 0.85], [0.0, 0.07, 0.0, 0.0]); }
                if df.heal > 0 { let rad = if u.kind == sim::rules::k::SAPPER { 12.0 } else { 25.0 }; self.scene.push(rb, &xf([q.1, gy, q.3], 0.0, [rad, 1.0, rad]), [0.32, 0.95, 0.55, 0.82], [0.0, 0.06, 0.0, 0.0]); }
                let (gx, gz) = ((q.1 / 6.0) as i32, (q.3 / 6.0) as i32);
                if seen_r.len() < 12 && !seen_r.iter().any(|&(k, x, z)| k == u.kind && (x - gx).abs() <= 1 && (z - gz).abs() <= 1) {
                    seen_r.push((u.kind, gx, gz));
                    if let Some(w0) = df.w.first() {
                        let rad = w0.range as f32 / 100.0;
                        if rad >= 4.0 { self.scene.push(rb, &xf([q.1, gy, q.3], 0.0, [rad, 1.0, rad]), [0.95, 0.90, 0.72, 0.55], [0.0, 0.0, 0.0, 0.0]); }
                        if w0.min > 0 { let mr = w0.min as f32 / 100.0; self.scene.push(rb, &xf([q.1, gy, q.3], 0.0, [mr, 1.0, mr]), [0.95, 0.52, 0.32, 0.50], [1.0, 0.0, 0.0, 0.0]); }
                    }
                    if df.aa_range > 0 { let ar = df.aa_range as f32 / 100.0; self.scene.push(rb, &xf([q.1, gy, q.3], 0.0, [ar, 1.0, ar]), [0.45, 0.82, 1.0, 0.55], [1.0, 0.0, 0.0, 0.0]); }
                }
            } }
            if let Some(b) = bar { let h = if df.class.foot() { 2.05 } else { 2.95 }; let w = 0.32 + r * 0.55; let c = Vector3::new(q.1, q.2 + h, q.3); let z = (c.distance_to(cam) / 38.0).clamp(0.25, 1.0) * far; let (x, y) = (right * w * z, up * 0.09 * z); self.scene.push(b, &[x.x, y.x, 0.0, c.x, x.y, y.y, 0.0, c.y, x.z, y.z, 1.0, c.z], if u.rout { [1.0, 0.95, 0.8, 1.0] } else { tone(1.0) }, [q.4, 0.0, 0.0, 0.0]); } }
        if !self.scene.ctf_carriers.is_empty() {
            let (pole, flag) = (self.scene.names.get("pole").copied(), self.scene.names.get("flag").copied());
            let carriers = self.scene.ctf_carriers.clone(); let tm = self.scene.time;
            for (col, cid) in carriers {
                if let Some(q) = self.pos.iter().find(|q| q.0 == cid) {
                    let c = rgb(col); let c = [c[0], c[1], c[2], 0.0];
                    let m = xf([q.1, q.2 + 0.45, q.3], 0.0, [0.85, 0.9, 0.85]);
                    if let Some(b) = pole { self.scene.push(b, &m, c, [tm, 0.0, 0.0, 0.0]); }
                    if let Some(b) = flag { self.scene.push(b, &m, c, [tm, 0.0, 0.0, 0.0]); }
                }
            }
        }
        self.scene.flush();
    }
    /// Reconstruit les objets fixes ; à appeler une fois les modèles déclarés.
    #[func] fn stage(&mut self) { if let Some(w) = self.world.clone() { self.scene.build_for(&w.lock().unwrap(), self.team); } }
    #[func] fn fx_quality(&mut self, q: f32) { self.fx.quality = q; self.scene.debris = (q * 260.0) as usize; }
    /// Empreintes à imprimer au sol : [genre, x, y, z, cap, ...] ; soulève aussi la poussière.
    #[func] fn trails(&mut self) -> PackedFloat32Array { let v = std::mem::take(&mut self.scene.trails); for t in v.chunks(5) { if t[0] > 1.5 { self.fx.dust(t[1] - t[4].sin() * 1.8, t[2], t[3] - t[4].cos() * 1.8, 1.0); } else if t[0] > 0.5 && (t[1] * 7.0) as i32 % 3 == 0 { self.fx.dust(t[1], t[2], t[3], 0.6); } } PackedFloat32Array::from(v.as_slice()) }
    /// Événements visuels et sonores : [type, ...] ; filtrés par la visibilité.
    #[func] fn events(&mut self) -> Array<PackedFloat32Array> {
        let mut out = Array::new(); if self.ev.is_empty() { return out; } let Some(w) = self.peek(false) else { return out }; let w = w.lock().unwrap(); let t = self.team; let c = |v: i32| v as f32 * F; let z = |v: i32| v as f32 / 100.0; let see = |x: i32, y: i32| t == NONE || w.seen(t, x, y);
        for e in std::mem::take(&mut self.ev) { let v: Vec<f32> = match e {
            Ev::Shot { id, k, x, y, z: h, tx, ty, tz, hit } if see(x, y) || see(tx, ty) => { let mut p = [c(x), z(h), c(y)]; let mut held = false; if let Some(u) = w.get(id) { let d = unit(u.kind); held = u.in_b != 0; let (r, h) = if held { (1.05, 0.0) } else { muzzle(u.kind, k) }; let a = if d.turret { u.tdir } else { u.dir } as f32 * ANG; p[0] += a.sin() * r; p[2] += a.cos() * r; p[1] += h; } vec![0.0, k as u8 as f32, p[0], p[1], p[2], c(tx), z(tz), c(ty), hit as u8 as f32, id as f32, held as u8 as f32] }
            Ev::Boom { x, y, z: h, r, k } => vec![1.0, k as f32, c(x), z(h), c(y), c(r), see(x, y) as u8 as f32], Ev::Death { kind, owner, x, y, blast, .. } if see(x, y) => { let dh = if unit(kind).class.air() { w.z(x, y) + 2100 } else if unit(kind).class.boat() { w.map.water_at(x, y) } else { w.foot_z(x, y) }; vec![2.0, kind as f32, c(x), z(dh), c(y), owner as f32, blast as u8 as f32] } Ev::Elem { b, e, dead } if dead => { let b = &w.buildings[b as usize - 1]; if !see(b.x, b.y) { continue; } let p = b.elem_pos(e as usize); vec![3.0, b.skin as f32, c(p.0), z(p.2 + w.bz(b)), c(p.1)] }
            Ev::Collapse { b } => { let b = &w.buildings[b as usize - 1]; vec![4.0, b.skin as f32, c(b.x), z(w.bz(b)), c(b.y), b.len as f32, b.floors as f32 * b.fh() as f32 / 100.0, (b.wreck == sim::build::ruin::TOPPLE) as u8 as f32, (b.burn > 0) as u8 as f32] } Ev::TreeFall { i } => { let q = &w.trees[i as usize]; if !see(q.x, q.y) { continue; } vec![5.0, q.k as f32, c(q.x), z(w.z(q.x, q.y)), c(q.y)] } Ev::Span { b, s } if s != NONE => { let b = &w.bridges[b as usize]; let a = (s as f32 + 0.5) * 4.0 - b.spans.len() as f32 * 2.0; let r = b.rot as f32; vec![6.0, 0.0, c(b.x) + a * (1.0 - r), z(b.z), c(b.y) + a * r] }
            Ev::Flak { id, x, y, down } => { let u = w.get(id).map_or([0.0; 3], |u| [c(u.x), z(w.eye(u)) + 0.4, c(u.y)]); vec![13.0, down as u8 as f32, c(x), z(w.z(x, y)) + 27.0, c(y), u[0], u[1], u[2]] } Ev::Smoke { x, y } => vec![14.0, 0.0, c(x), z(w.z(x, y)), c(y)], Ev::Rout { id } => { let Some(u) = w.get(id).filter(|u| u.owner == self.me) else { continue }; vec![15.0, u.kind as f32, c(u.x), z(w.foot_z(u.x, u.y)), c(u.y)] }
            Ev::Crater { x, y, r } if r == 2 * M => vec![16.0, 0.0, c(x), z(w.z(x, y)), c(y)],
            Ev::Plane { x, y, dir } => vec![7.0, 0.0, c(x), z(w.z(x, y)), c(y), dir as f32 * ANG, rules().airstrike.delay as f32 / TPS as f32], Ev::Capture { z: i, team } => if (i as usize) < w.zones.len() { let q = &w.zones[i as usize]; vec![8.0, if t == NONE { 2.0 } else { (team == t) as u8 as f32 }, c(q.x), z(w.z(q.x, q.y)), c(q.y)] } else { vec![8.0, if t == NONE { 2.0 } else { (team == t) as u8 as f32 }, 0.0, 0.0, 0.0, i as f32] } Ev::Built { b } => { let q = &w.buildings[b as usize - 1]; if q.owner != self.me { continue; } vec![9.0, (q.done >= q.need) as u8 as f32, c(q.x), z(w.z(q.x, q.y)), c(q.y)] } Ev::Msg { p, k } if p == self.me || p == NONE => vec![10.0, k as f32], Ev::Defeat { p } => vec![11.0, p as f32], Ev::Prop { i } => { let q = &w.props[i as usize]; if !see(q.x, q.y) { continue; } vec![12.0, q.k as f32, c(q.x), z(w.z(q.x, q.y)), c(q.y)] } _ => continue }; if v[0] != 1.0 || v[6] > 0.0 { self.fx.event(&self.scene, &v); } out.push(&PackedFloat32Array::from(v.as_slice())); } out
    }
    /// Panache d'un avion en flammes.
    #[func] fn burn(&mut self, p: Vector3) { self.fx.burn([p.x, p.y, p.z]); }
    /// Bruit de roulement : pour chaque classe [chenilles, roues, chevaux], distance de la source la plus proche et nombre.
    #[func] fn rumble(&self, at: Vector3) -> PackedFloat32Array { let mut v = [1e6f32, 0.0, 1e6, 0.0, 1e6, 0.0]; for u in &self.cur { if u.id != 0 && u.moving && u.show && !u.inside { let i = match unit(u.kind).class { Class::Track => 0, Class::Wheel => 2, Class::Horse => 4, _ => continue }; v[i] = v[i].min((Vector3::new(u.x, u.y, u.z) - at).length()); v[i + 1] += 1.0; } } PackedFloat32Array::from(&v[..]) }
    // ------------------------------------------------------------ terrain
    #[func] fn size(&self) -> Vector2i { if let Some(m) = &self.ed { return Vector2i::new(m.w, m.h); } self.world.as_ref().map_or(Vector2i::ZERO, |w| { let w = w.lock().unwrap(); Vector2i::new(w.w, w.h) }) }
    #[func] fn height_image(&mut self) -> Option<Gd<Image>> { if self.dirty.is_empty() { return None; } self.dirty.clear(); let (w, h, d) = if let Some(m) = &self.ed { if self.land.w == m.w && self.land.h == m.h && self.land.z.len() == m.height.len() { (self.land.w, self.land.h, self.land.z.clone()) } else { (m.w, m.h, m.height.clone()) } } else { (self.land.w, self.land.h, self.land.z.clone()) }; if w == 0 { return None; } let b: Vec<u8> = d.iter().flat_map(|v| (*v as f32 / 100.0).to_le_bytes()).collect(); Image::create_from_data(w + 1, h + 1, false, Format::RF, &PackedByteArray::from(b.as_slice())) }
    #[func] fn lake_surface(&self) -> PackedVector3Array {
        // Une seule bande par suite de cases contiguës à la même cote.
        let mut vertices = Vec::new();
        let mut append = |map: &MapData| {
            let width = map.w as u32;
            let mut cells = map.lakes.iter().peekable();
            while let Some((&cell, &(height, _))) = cells.next() {
                let mut end = cell + 1;
                while end % width != 0 && cells.next_if(|&(&i, &(h, _))| i == end && h == height).is_some() {
                    end += 1;
                }
                let x = (cell % width) as f32;
                let right = x + (end - cell) as f32;
                let z = (cell / width) as f32;
                for (u, v) in [(x,z), (right,z), (right,z+1.), (x,z), (right,z+1.), (x,z+1.)] {
                    vertices.push(Vector3::new(u, height as f32 / 100., v));
                }
            }
        };
        if let Some(m) = &self.ed { append(m); }
        else if let Some(world) = &self.world { append(&world.lock().unwrap().map); }
        PackedVector3Array::from(vertices.as_slice())
    }
    #[func] fn ed_water_y(&self, x: f32, z: f32) -> f32 {
        self.ed.as_ref().map_or(WATER, |m| m.water_at(mi(x), mi(z))) as f32 / 100.
    }
    #[func] fn ground_image(&self) -> Option<Gd<Image>> {
        let f = |m: &MapData, c: &[u8]| Image::create_from_data(m.w, m.h, false, Format::R8, &PackedByteArray::from(m.ground.iter().enumerate().map(|(i, g)| {
            let trench = [0, 1, -1, m.w, -m.w, 1 + m.w, 1 - m.w, m.w * 2, -m.w * 2].iter().any(|d| c.get((i as i32 + d) as usize) == Some(&TRENCH));
            let crater = !matches!(*g, g::DEEP | g::FORD | g::ROCK) && c.get(i).is_some_and(|&v| v >= 38 && v != TRENCH);
            (if trench || crater { g::MUD } else { *g }) * SHADE
        }).collect::<Vec<u8>>().as_slice()));
        if let Some(m) = &self.ed {
            let cov = self.world.as_ref().and_then(|w| w.try_lock().ok()).filter(|w| w.w == m.w && w.h == m.h).map(|w| w.cover.clone()).unwrap_or_default();
            f(m, &cov)
        } else { let w = self.world.as_ref()?.lock().unwrap(); f(&w.map, &w.cover) }
    }
    /// Rubans de route de la carte : [tableaux de surface, …].
    #[func] fn road_parts(&self) -> VarArray { let f = |m: &MapData| roads::parts(&m.roads); let l = if let Some(m) = &self.ed { f(m) } else if let Some(w) = &self.world { f(&w.lock().unwrap().map) } else { vec![] }; l.into_iter().map(|a| a.to_variant()).collect() }
    /// Ruban d'un tracé en cours ; demi-largeur en mètres.
    #[func] fn road_draft(k: i32, half: f32, kerb: bool, mark: i32, pts: PackedVector2Array) -> VarArray { Road::draw(k as u8, half, kerb, &flat(&pts)).map(|r| r.with_mark(mark.clamp(0, 5) as u8)).map_or(VarArray::new(), |r| roads::parts(&[r]).into_iter().map(|a| a.to_variant()).collect()) }
    #[func] fn fog_image(&mut self, k: f32) -> Option<Gd<Image>> { if self.team == NONE { return None; } if let Ok(w) = self.world.as_ref()?.try_lock() { if !w.setup.fog { return None; } self.haze.aim(&w.vis[self.team as usize & 7], (w.w / 4 + 1) as usize, (w.h / 4 + 1) as usize); } if self.haze.w == 0 { return None; } let b = self.haze.step(k); Image::create_from_data(self.haze.w as i32, self.haze.h as i32, false, Format::R8, &PackedByteArray::from(b.as_slice())) }
    fn zf(&self, x: f32, y: f32) -> f32 { if let Some(m) = &self.ed { let (cx, cy) = (x as i32, y as i32); let (fx, fy) = (x.fract(), y.fract()); let g = |a, b| m.hv(cx + a, cy + b) as f32; return ((g(0, 0) * (1.0 - fx) + g(1, 0) * fx) * (1.0 - fy) + (g(0, 1) * (1.0 - fx) + g(1, 1) * fx) * fy) / 100.0; } self.land.at(x, y) }
    #[func] fn ground_y(&self, x: f32, z: f32) -> f32 { self.zf(x, z) }
    #[func] fn hit_ground(&self, o: Vector3, d: Vector3) -> Vector3 { let s = self.size(); if d.y >= -0.01 || s.x == 0 { return NOWHERE; } let mut t = ((o.y - self.land.top.max(if self.ed.is_some() { 96.0 } else { 0.0 }) - 1.0) / -d.y).max(0.0); let end = (o.y + 10.0) / -d.y; let mut lo = t; while t < end { let p = o + d * t; if p.x >= 0.0 && p.z >= 0.0 && p.x < s.x as f32 && p.z < s.y as f32 && p.y <= self.zf(p.x, p.z) { let mut hi = t; for _ in 0..8 { let m = (lo + hi) / 2.0; let q = o + d * m; if q.y <= self.zf(q.x, q.z) { hi = m; } else { lo = m; } } return o + d * hi; } lo = t; t += 0.5; } NOWHERE }
    // ------------------------------------------------------------ sélection et ordres
    /// Objet sous le curseur : {t: unit|building|bridge|ground, id, x, y, z, own, foe}.
    /// `foe` : à portée égale, préfère un ennemi (clic droit).
    #[func] fn pick(&self, o: Vector3, d: Vector3, foe: bool) -> VarDictionary {
        let g = self.hit_ground(o, d); let far = if g == NOWHERE { 1e9 } else { (g - o).length() + 4.0 }; let mut best = (f32::MAX, 0u32);
        for &(id, x, y, z, _) in &self.pos { let u = &self.cur[slot_index(id as u32,self.mass_mode)]; let df = unit(u.kind); let r = (df.radius as f32 / 100.0).max(0.45); let v = Vector3::new(x, y + 0.9, z) - o; let t = v.dot(d); if t > far || (o + d * t - o - v).length() > r + 3.0 + t * 0.012 { continue; }
            let e = if df.class.foot() { [0.3, 0.9, 1.5].iter().map(|h| (d * t - v - Vector3::new(0.0, h - 0.9, 0.0)).length()).fold(9.0, f32::min) } else { (d * t - v).length() } - r; let s = e.max(0.0) + if foe && w_team(&self.teams, u.owner) == self.team { 1.0 + t * 0.012 } else { 0.0 }; if e < 0.2 + t * 0.009 && s + t * 1e-4 < best.0 { best = (s + t * 1e-4, id); } }
        let mut r = VarDictionary::new(); r.set("x", g.x); r.set("y", g.y); r.set("z", g.z); r.set("t", "ground"); r.set("id", 0); let Some(w) = &self.world else { return r }; let w = w.lock().unwrap();
        if best.1 != 0 { if let Some(u) = w.get(best.1) { r.set("t", "unit"); r.set("id", best.1 as i64); r.set("own", w.may(self.me, u.owner)); r.set("mine", u.owner == self.me); r.set("foe", w.foe(self.me, u.owner)); r.set("kind", u.kind as i32); return r; } }
        let tg = if g == NOWHERE { 1e9 } else { (g - o).length() }; let mut bb = (tg, 0u32); for b in &w.buildings { if b.down || hidden_deployment(&w, self.team, b.owner) { continue; } let (q, y0) = (b.area(), w.bz(b) as f32 / 100.0); /* rayon ramené au repère du bâtiment */ let (s, c) = (b.rot as f32 * ANG).sin_cos(); let turn = |x: f32, z: f32| (x * c - z * s, x * s + z * c); let (ox, oz) = turn(o.x - b.x as f32 * F, o.z - b.y as f32 * F); let (dx, dz) = turn(d.x, d.z); let hi = [q.hx as f32 * F, y0 + b.height_cm() as f32 / 100.0, q.hy as f32 * F]; let lo = [-hi[0], y0, -hi[2]]; let (mut a, mut z) = (0.0f32, 1e9f32); for i in 0..3 { let (oo, dd) = ([ox, o.y, oz][i], [dx, d.y, dz][i]); if dd.abs() < 1e-6 { if oo < lo[i] || oo > hi[i] { z = -1.0; } continue; } let (p, q) = ((lo[i] - oo) / dd, (hi[i] - oo) / dd); a = a.max(p.min(q)); z = z.min(p.max(q)); } if a <= z && a < bb.0 { // emprise réelle : la boîte englobante couvre aussi les voisins, on avance donc dans les cases du bâtiment
                if b.free.is_some() { while a <= z && !w.cell(((o.x + d.x * a) / F) as i32, ((o.z + d.z * a) / F) as i32).is_some_and(|c| w.bcell[c] as u32 == b.id) { a += 0.4; } if a > z || a >= bb.0 { continue; } } bb = (a, b.id); } }
        if bb.1 != 0 { let b = &w.buildings[bb.1 as usize - 1]; let fo = b.owner; r.set("t", "building"); r.set("id", b.id as i64); r.set("own", self.me < 8 && w.may(self.me, fo)); let held = b.inside.iter().find_map(|i| w.get(*i).filter(|u| visible_unit(&w, self.team, u))).map_or(NONE, |u| u.owner); r.set("held", held != NONE && w.may(self.me, held)); r.set("full", (w.begun != 0 || !w.setup.fog || self.team == NONE || held != NONE) && b.inside.len() >= b.cap()); r.set("cap", b.cap() as i32); r.set("foe", w.foe(self.me, fo) || held != NONE && w.foe(self.me, held)); r.set("def", b.def as i32); r.set("free", b.def == 255 && fo == NONE); return r; }
        if g != NOWHERE { r.set("wet", w.cell(mi(g.x), mi(g.z)).is_some_and(|c| matches!(w.map.ground[c], g::DEEP | g::FORD)) && w.deck_at(mi(g.x), mi(g.z)).is_none()); r.set("deck", w.deck_at(mi(g.x), mi(g.z)).is_some()); } r
    }
    /// Fiche de survol d'une unité (`t` = « unit »), d'un bâtiment (« building ») ou du terrain au point (x, z). Vide si le simulateur est occupé ; moral, ordre et abri seulement pour les troupes que je commande.
    #[func] fn inspect(&self, t: GString, id: i64, x: f32, z: f32) -> GString {
        let Some(w) = self.world.as_ref().and_then(|w| w.try_lock().ok()) else { return GString::new() }; let seen = |u: &Unit| visible_unit(&w, self.team, u);
        js(match t.to_string().as_str() {
            "unit" => w.get(id as u32).filter(|u| seen(u)).map_or(json!({}), |u| { let d = unit(u.kind); let mut v = json!({"kind": u.kind, "owner": u.owner, "hp": u.hp as f32 / d.hp as f32, "rout": u.rout, "inside": u.in_b != 0});
                if self.team == NONE || w.may(self.me, u.owner) { v["own"] = json!({"mor": u.mor, "supp": u.supp, "mute": u.mute, "cover": w.cover_of(u), "ord": u.q.first().map_or(0, |o| o.k as u8), "cargo": u.cargo.len(), "men": w.units.iter().filter(|q| q.alive && q.squad == u.squad).count()}); } v }),
            "building" => w.building(id as u32).filter(|b| !hidden_deployment(&w, self.team, b.owner)).map_or(json!({}), |b| { let men: Vec<_> = b.inside.iter().filter_map(|i| w.get(*i)).filter(|u| seen(u)).collect(); let m = b.model();
                json!({"def": b.def, "shape": b.shape, "plan": b.free.as_ref().map_or(0, |p| p.kind), "name": m.map(|m| [&m.fr, &m.en]), "hp": b.integrity() as f32 / 100.0, "done": b.done as f32 / b.need.max(1) as f32, "burn": b.burn > 0, "owner": men.first().map_or(b.owner, |u| u.owner), "men": men.len(), "cap": b.cap()}) }),
            _ => { let (x, y) = (mi(x), mi(z)); let Some(c) = w.cell(x, y) else { return js(json!({})) }; let near = |a: i32, b: i32, r: i32| (a - x).abs() < r && (b - y).abs() < r; let deck = w.deck_at(x, y).is_some();
                json!({"spans": w.bridges.iter().filter(|_| deck).min_by_key(|b| ((b.x - x) as i64).pow(2) + ((b.y - y) as i64).pow(2)).map(|b| [b.spans.iter().filter(|s| **s > 0).count(), b.spans.len()]), "wet": if deck { 0 } else { match w.map.ground[c] { g::DEEP => 2, g::FORD => 1, _ => 0 } }, "prop": w.props.iter().find(|p| p.hp > 0 && near(p.x, p.y, M)).map(|p| p.k), "tree": w.trees.iter().find(|p| p.hp > 0 && near(p.x, p.y, M)).map(|p| p.k), "trench": w.cover[c] == TRENCH}) }
        })
    }
    /// Unités du joueur dans le cadre (plans orientés vers l'extérieur) ; mode 0 cadre, 1 même type visible, 2 toute l'armée, 3 inactives.
    /// À défaut de mes unités, celles que mes alliés partagent.
    #[func] fn gather(&self, planes: Array<Plane>, mode: i32, kind: i32) -> PackedInt64Array {
        let pl: Vec<Plane> = planes.iter_shared().collect(); let mut v: Vec<(u8, i64)> = self.pos.iter().filter_map(|p| { let u = &self.cur[slot_index(p.0 as u32,self.mass_mode)]; let ok = self.pals.get(u.owner as usize).copied().unwrap_or(false) && (mode != 3 || u.ord == Ok_::Idle && !u.tgt && !u.moving) && (mode != 1 || u.kind as i32 == kind) && (mode >= 2 || pl.iter().all(|q| q.normal.x * p.1 + q.normal.y * (p.2 + 0.8) + q.normal.z * p.3 - q.d <= 0.3)); ok.then(|| ((u.owner != self.me) as u8 * 2 + unit(u.kind).w.is_empty() as u8, p.0 as i64)) }).collect();
        let first = v.iter().map(|a| a.0).min().unwrap_or(0); v.retain(|a| if mode == 0 { a.0 == first } else { a.0 / 2 == first / 2 }); PackedInt64Array::from(v.iter().map(|a| a.1).collect::<Vec<_>>().as_slice())
    }
    #[func] fn hint(&mut self, ids: PackedInt64Array) { self.hint = ids.as_slice().iter().map(|i| *i as u32).collect(); }
    /// Bâtiments occupés et visibles : [id, x, y du faîte, z, occupants, places, couleur, 0 moi 1 allié 2 ennemi].
    #[func] fn garrisons(&self) -> PackedFloat32Array { let Some(w) = self.world.as_ref().and_then(|w| w.try_lock().ok()) else { return PackedFloat32Array::new() }; let mut v = vec![]; for b in &w.buildings { let Some(o) = b.inside.iter().find_map(|i| w.get(*i).filter(|u| visible_unit(&w, self.team, u))).map(|u| u.owner) else { continue }; if b.down { continue; } v.extend([b.id as f32, b.x as f32 * F, (w.bz(b) + b.height_cm()) as f32 / 100.0, b.y as f32 * F, b.inside.len() as f32, b.cap() as f32, self.colors[o as usize] as f32, if o == self.me { 0.0 } else if w.team(o) == self.team { 1.0 } else { 2.0 }]); } PackedFloat32Array::from(v.as_slice()) }
    #[func] fn squad_of(&self, ids: PackedInt64Array) -> PackedInt64Array { let Some(w) = &self.world else { return ids }; let w = w.lock().unwrap(); let sq: HashSet<u32> = ids.as_slice().iter().filter_map(|i| w.get(*i as u32)).map(|u| u.squad).collect(); PackedInt64Array::from(w.units.iter().filter(|u| u.alive && w.may(self.me, u.owner) && u.in_u == 0 && sq.contains(&u.squad)).map(|u| u.id as i64).collect::<Vec<_>>().as_slice()) }
    /// Mes unités d'un type, en garnison comprises, hors transport.
    #[func] fn of_kind(&self, kind: i32) -> PackedInt64Array { let Some(w) = &self.world else { return PackedInt64Array::new() }; let w = w.lock().unwrap(); PackedInt64Array::from(w.units.iter().filter(|u| u.alive && u.owner == self.me && u.in_u == 0 && u.kind as i32 == kind).map(|u| u.id as i64).collect::<Vec<_>>().as_slice()) }
    #[func] fn select(&mut self, ids: PackedInt64Array) { self.sel = ids.as_slice().iter().map(|i| *i as u32).collect(); }
    #[func] fn alive(&self, ids: PackedInt64Array) -> PackedInt64Array { PackedInt64Array::from(ids.as_slice().iter().copied().filter(|i| self.cur.get(slot_index(*i as u32,self.mass_mode)).is_some_and(|u| u.id as i64 == *i)).collect::<Vec<_>>().as_slice()) }
    #[func] #[allow(clippy::too_many_arguments)] fn order(&mut self, ids: PackedInt64Array, k: i32, p: Vector3, id: i64, queue: bool, form: i32, face: f32) { if self.team == NONE { return; } let k = [Ok_::Idle, Ok_::Move, Ok_::AMove, Ok_::Attack, Ok_::AttackB, Ok_::Ground, Ok_::Hold, Ok_::Patrol, Ok_::Garrison, Ok_::Board, Ok_::Unload, Ok_::Mine, Ok_::Bridge, Ok_::Charge, Ok_::Retreat, Ok_::Smoke, Ok_::Dig][k.clamp(0, 16) as usize]; if let Some(s) = &mut self.ses { s.send(Cmd::Order { units: ids.as_slice().iter().map(|i| *i as u32).collect(), k, x: mi(p.x), y: mi(p.z), id: id as u32, queue, form: form as u8, face: (face > -100.0).then(|| (face / ANG) as i32 as u16) }); } }
    /// Saisit des unités autour du point `p`, puis `place` les pose, tournées de `turn` radians.
    #[func] fn grab(&mut self, ids: PackedInt64Array, p: Vector3) { self.held = ids.as_slice().iter().filter_map(|i| self.cur.get(slot_index(*i as u32,self.mass_mode)).filter(|u| u.id as i64 == *i)).map(|u| (u.id, u.x - p.x, u.z - p.z, u.dir)).collect(); }
    #[func] fn place(&mut self, p: Vector3, turn: f32) { if self.team == NONE { return; } let (s, c) = turn.sin_cos(); let units = self.held.iter().map(|&(id, x, z, d)| (id, mi(p.x + c * x + s * z), mi(p.z + c * z - s * x), d.wrapping_add((turn / ANG) as i32 as u16))).collect(); if let Some(s) = &mut self.ses { s.send(Cmd::Place { units }); } }
    /// Autres commandes, au format JSON de sim::world::Cmd ; coordonnées en mètres dans « x » et « y ».
    #[func] fn cmd(&mut self, j: GString) { if self.team == NONE { return; } let Ok(mut v) = serde_json::from_str::<Value>(&j.to_string()) else { return }; if let Some(o) = v.as_object_mut() { for (_, a) in o.iter_mut() { if let Some(a) = a.as_object_mut() { for (k, q) in a.iter_mut() { if let Some(f) = q.as_f64() { *q = json!(if k == "x" || k == "y" { (f * M as f64) as i64 } else { f as i64 }); } else if let Some(l) = q.as_array_mut() { for e in l { *e = json!(e.as_f64().unwrap_or(0.0) as i64); } } } } } } match serde_json::from_value::<Cmd>(v) { Ok(c) => if let Some(s) = &mut self.ses { s.send(c); }, Err(e) => godot_error!("commande : {e}") } }
    #[func] fn can_defend(&self, x: f32, z: f32) -> bool { self.world.as_ref().is_some_and(|w| w.lock().unwrap().can_defend(mi(x), mi(z), self.me)) }
    #[func] fn can_place(&self, def: i32, x: f32, z: f32, rot: f32) -> bool { self.world.as_ref().is_some_and(|w| w.lock().unwrap().can_place(def as u8, mi(x), mi(z), cap(rot), self.me)) }
    /// Point collé aux bâtiments voisins, en bataille puis dans l'éditeur.
    #[func] fn snug(&self, def: i32, p: Vector3, rot: f32) -> Vector3 { self.world.as_ref().map_or(p, |w| { let q = w.lock().unwrap().snug(def as u8, mi(p.x), mi(p.z), cap(rot), self.me); Vector3::new(q.0 as f32 * F, p.y, q.1 as f32 * F) }) }
    /// Dans l'éditeur : x, hauteur de l'existant sous la pose, z, cap.
    #[func] fn ed_snug(&self, k: i32, p: Vector3, rot: f32, v: i32, w: i32) -> Vector4 { self.ed.as_ref().map_or(Vector4::new(p.x, 0.0, p.z, rot), |m| { let q = put(k, p.x, p.z, rot, v, w).snug(m); Vector4::new(q.x as f32 / 100.0, q.lift(m) as f32 / 100.0, q.y as f32 / 100.0, q.rot as f32 * ANG) }) }
    // ------------------------------------------------------------ interface
    #[func] fn hud(&mut self) -> GString { if self.world.is_none() { return GString::from("{}"); } let Some(w) = self.peek(self.memo[0].is_empty()) else { return self.memo[0].clone() }; let w = w.lock().unwrap(); let me = w.players.get(self.me as usize).cloned().unwrap_or_default(); let hot = self.cur.iter().filter(|u| u.id != 0 && u.show && u.fire > 0 && self.tick < u.fire + 60).count();
        let (s, zr) = (w.start_of(self.me), if self.me < 8 && (self.me as usize) < w.players.len() { w.zone_r() } else { 0 }); let edge: Vec<f32> = if zr > 0 && w.begun == 0 { (0..64).map(|i| w.zone_edge(self.me, i * 1024) as f32 * F).collect() } else { vec![] }; let fu = if zr > 0 { w.funds(self.me) } else { [0, 0] };
        self.memo[0] = js(json!({"begun": w.begun > 0, "ready": me.ready, "left": w.limit.saturating_sub(w.tick) / TPS, "zone": [s.0 as f32 * F, s.1 as f32 * F, zr as f32 * F], "edge": edge, "funds": [fu[0] / 10, fu[1] / 10], "kit": me.kit, "recruit": (w.begun == 0 && w.recruits(self.me)).then(|| { let b = budget(w.setup.size); let mut n = vec![0; sim::rules::rules().units.len()]; for u in w.units.iter().filter(|u| u.alive && u.owner == self.me) { n[u.kind as usize] += 1; } json!({"left": me.points, "total": b[0], "max": b[1], "n": n}) }), "share": w.setup.share, "charges": w.charges.iter().filter(|c| c.owner == self.me).map(|c| json!([c.x as f32 * F, w.z(c.x, c.y) as f32 / 100.0, c.y as f32 * F, c.at > w.tick])).collect::<Vec<_>>(), "tick": w.tick, "mode": w.setup.mode, "has_water": w.has_water(), "has_econ": w.has_econ(), "fixed_army": w.fixed_army(), "ctf_flags": w.ctf_flags.iter().map(|f| json!([f.team, f.x as f32 * F, f.y as f32 * F, f.home_x as f32 * F, f.home_y as f32 * F, f.carrier != 0])).collect::<Vec<_>>(), "ctf_score": w.ctf_score, "ctf_goal": CTF_GOAL, "assault_stage": w.assault_stage, "assault_total": w.assault_order.len(), "assault_zone": w.assault_order.get(w.assault_stage as usize).copied().unwrap_or(255), "assault_tickets": w.assault_tickets, "mode_left": w.mode_end.saturating_sub(w.tick) / TPS, "wave": w.wave, "wave_max": WAVE_MAX, "wave_in": w.wave_at.saturating_sub(w.tick) / TPS, "wave_left": w.wave_left, "me": self.me, "team": w.team(self.me), "res": [me.res[0] / 10, me.res[1] / 10], "pop": me.pop, "popmax": me.popmax, "air_in": (if w.begun == 0 { w.tick + 600 } else { me.air_at.max(w.begun + 600) }).saturating_sub(w.tick) / TPS, "air_left": me.air_left, "alive": me.alive, "winner": w.winner, "hold": [w.hold.0, w.hold.1 / TPS], "minutes": w.setup.minutes, "hot": hot, "ms": self.ms, "drawn": self.scene.drawn, "zones": w.zones.iter().map(|z| json!([z.k, z.x as f32 * F, z.y as f32 * F, z.team, z.owner, z.prog, self.colors.get(z.owner as usize).copied().unwrap_or(0)])).collect::<Vec<_>>(), "players": w.players.iter().zip(&w.setup.players).map(|(p, s)| json!({"name": s.name, "team": p.team, "color": s.color, "alive": p.alive, "pop": p.pop, "made": p.made, "lost": p.lost, "kills": p.kills, "razed": p.razed, "ai": p.ai, "ready": p.ready})).collect::<Vec<_>>(), "own": w.buildings.iter().filter(|b| b.def != 255 && b.owner == self.me && !b.down).map(|b| json!([b.id, b.def, (b.done >= b.need), b.queue.len()])).collect::<Vec<_>>() })); self.memo[0].clone() }
    #[func] fn detail(&mut self, ids: PackedInt64Array, building: i64) -> GString { if self.world.is_none() { return GString::from("{}"); } let key = (ids.to_vec(), building); let Some(w) = self.peek(self.memo[1].is_empty() || key != self.asked) else { return self.memo[1].clone() }; self.asked = key; let w = w.lock().unwrap(); let tally = |l: &mut dyn Iterator<Item = &Unit>| -> Vec<Value> { let mut n = vec![(0i32, 0f32); sim::rules::rules().units.len()]; for u in l { let q = &mut n[u.kind as usize]; q.0 += 1; q.1 += u.hp as f32 / unit(u.kind).hp as f32; } n.iter().enumerate().filter(|q| q.1.0 > 0).map(|(i, q)| json!([i, q.0, q.1 / q.0 as f32])).collect() }; let army = if ids.is_empty() && building == 0 { tally(&mut w.units.iter().filter(|u| u.alive && u.owner == self.me)) } else { vec![] }; let (mut cargo, mut mines, mut cap, mut supp, mut inb, mut cov) = (0, 0, 0, 0, 0, 0); let (mut mute, mut rout, mut mor, mut smk) = (0, 0, 0, 0); for i in ids.as_slice() { if let Some(u) = w.get(*i as u32) { cargo += u.cargo.len(); cap += unit(u.kind).cargo as usize; if u.kind == sim::rules::k::SAPPER { mines += u.mines as i32; } supp += u.supp.min(100); inb += (u.in_b != 0) as i32; cov += w.cover_of(u); mute += u.mute as i32; rout += u.rout as i32; mor += u.mor; smk += u.smk as i32; } }
        let b = w.building(building as u32).filter(|b| !hidden_deployment(&w, self.team, b.owner)).map(|b| json!({"id": b.id, "def": b.def, "own": self.me < 8 && w.may(self.me, b.owner), "floors": b.floors, "charged": w.charges.iter().any(|c| c.b == b.id && c.owner == self.me), "mine": b.inside.iter().any(|i| w.get(*i).is_some_and(|u| w.may(self.me, u.owner))), "hp": b.integrity(), "inside": b.inside.len(), "cap": b.cap(), "queue": b.queue, "prog": b.queue.first().map_or(0.0, |k| b.prog as f32 / unit(*k).time as f32), "done": b.done as f32 / b.need.max(1) as f32, "x": b.x as f32 * F, "z": b.y as f32 * F, "hx": b.half().0 as f32 * F, "hz": b.half().1 as f32 * F, "rally": b.rally.map(|r| [r.0 as f32 * F, r.1 as f32 * F])})); let mut sq = ids.as_slice().iter().filter_map(|i| w.get(*i as u32)).map(|u| u.squad); let sq = sq.next().filter(|a| sq.all(|b| b == *a)); let men: Vec<_> = w.units.iter().filter(|u| u.alive && Some(u.squad) == sq && u.in_u == 0 && w.may(self.me, u.owner)).map(|u| json!([u.id, u.kind, u.hp as f32 / unit(u.kind).hp as f32])).collect(); let t = ids.len().max(1) as i32; self.memo[1] = js(json!({"kinds": tally(&mut ids.as_slice().iter().filter_map(|i| w.get(*i as u32))), "army": army, "cargo": cargo, "cap": cap, "mines": mines, "supp": supp / t, "inside": inb, "cover": cov / t, "mute": mute, "rout": rout, "mor": mor / t, "smk": smk, "men": men, "b": b})); self.memo[1].clone() }
    /// Points de la mini-carte : [x, z, couleur, taille], taille négative pour les unités du joueur.
    #[func] fn blips(&self) -> PackedFloat32Array { let mut v = vec![]; if let Some(w) = self.world.as_ref().and_then(|w| w.try_lock().ok()) { for b in &w.buildings { if b.def != 255 && !b.down && b.owner != NONE && !hidden_deployment(&w, self.team, b.owner) && (self.team == NONE || w.team(b.owner) == self.team || w.seen(self.team, b.x, b.y)) { v.extend([b.x as f32 * F, b.y as f32 * F, self.colors[b.owner as usize] as f32, 2.0]); } } } for u in &self.cur { if u.id != 0 && u.show { v.extend([u.x, u.z, self.colors[u.owner as usize] as f32, if unit(u.kind).class.vehicle() || unit(u.kind).class.craft() { 1.3 } else { 0.8 } * if u.owner == self.me { -1.0 } else { 1.0 }]); } } PackedFloat32Array::from(v.as_slice()) }
    #[func] fn home(&self) -> Vector3 { let Some(w) = &self.world else { return Vector3::ZERO }; let w = w.lock().unwrap(); let s = w.setup.players.get(self.me as usize).and_then(|p| w.map.starts.get(p.start as usize)).copied().unwrap_or((w.w * 50, w.h * 50)); Vector3::new(s.0 as f32 / 100.0, 0.0, s.1 as f32 / 100.0) }
    #[func] fn centroid(&self, ids: PackedInt64Array) -> Vector3 { let l: Vec<_> = ids.as_slice().iter().filter_map(|i| self.cur.get(slot_index(*i as u32,self.mass_mode)).filter(|u| u.id as i64 == *i)).collect(); let n = l.len().max(1) as f32; Vector3::new(l.iter().map(|u| u.x).sum::<f32>() / n, 0.0, l.iter().map(|u| u.z).sum::<f32>() / n) }
    // ------------------------------------------------------------ éditeur
    #[func] fn ed_open(&mut self, b: PackedByteArray) -> bool { let Some(m) = MapData::from_bytes(b.as_slice()) else { return false }; self.quit(); self.ed = Some(m); self.ed_refresh(); true }
    #[func] fn ed_blank(name: GString, w: i32) -> PackedByteArray { let w = w.clamp(96, sim::map::SIDE) / 4 * 4; let mut m = MapData::blank(&name.to_string(), w, w); m.starts = vec![(2400, w * 50), (w * 100 - 2400, w * 50)]; m.zones = vec![ZoneDef { k: 0, x: w * 50 + 50, y: w * 50 + 50 }]; PackedByteArray::from(m.to_bytes().as_slice()) }
    #[func] fn ed_bytes(&self) -> PackedByteArray { self.ed.as_ref().map_or(PackedByteArray::new(), |m| PackedByteArray::from(m.to_bytes().as_slice())) }
    /// Catalogue pour l'éditeur : {cat: [[rang, fr, en, bloc], …]}, quartiers, matériaux, familles de chaque ouvrage, écriteaux [code, texte], lettres de panneau et gabarit maximal.
    #[func] fn catalog() -> GString { let mut c = std::collections::BTreeMap::<&str, Vec<(usize, &str, &str, u8)>>::new(); for (i, m) in catalog().iter().enumerate() { c.entry(&m.cat).or_default().push((i, &m.fr, &m.en, m.block)); } js(json!({"cats": c, "materials": materials(), "works": (0..12).map(works).collect::<Vec<_>>(), "signs": catalog().iter().enumerate().filter(|m| !m.1.sign.is_empty()).map(|(i, m)| (i + 1, &m.sign)).collect::<Vec<_>>(), "panels": LETTERS, "max": [LEN, FLOORS], "quarters": (0..sim::quarter::QUARTERS.len()).map(|i| (sim::quarter::QUARTERS[i].0, sim::quarter::half(i))).collect::<Vec<_>>()})) }
    #[func] fn ed_name(&mut self, n: GString) { if let Some(m) = &mut self.ed { m.name = n.to_string().chars().take(40).collect(); } }
    #[func] fn ed_refresh(&mut self) { if let Some(m) = &self.ed { let w = World::bare(m.clone()); self.scene.build_all(&w); self.colors = (0..8).collect(); self.dirty = vec![[0, 0, w.w, w.h]]; self.land = Land::of(&w); self.world = Some(Arc::new(Mutex::new(w))); } }
    #[func] fn ed_reflood(&mut self) {
        if let Some(m) = &mut self.ed { m.reflood(); }
    }
    /// Pinceaux : 0 élever, 1 creuser, 2 lisser, 3 aplanir, 4 sol, 5 gomme, 6 creuser un lac, 7 remplir, 8 vider.
    #[func] fn ed_brush(&mut self, k: i32, x: f32, z: f32, r: f32, v: f32) {
        let Some(m) = &mut self.ed else { return }; let (w, h) = (m.w, m.h); let mid = m.hv(x as i32, z as i32) as f32;
        if k == 7 || k == 8 {
            if k == 7 { m.fill_basin(x.floor() as i32, z.floor() as i32); }
            else { m.drain_basin(x.floor() as i32, z.floor() as i32); }
            return;
        }
        if k == 5 { sim::edit::unroad(m, x, z, r); let (cx, cz, rr) = (x * 100.0, z * 100.0, r * 100.0); let l = std::mem::take(&mut m.objs); m.objs = l.into_iter().filter(|o| (o.x as f32 - cx).hypot(o.y as f32 - cz) > rr && !under(m, o, cx as i32, cz as i32)).collect(); m.prune(); m.zones.retain(|o| (o.x as f32 - cx).hypot(o.y as f32 - cz) > rr); return; }
        if k == 4 {
            for j in (z - r) as i32..=(z + r) as i32 { for i in (x - r) as i32..=(x + r) as i32 {
                if i < 0 || j < 0 || i >= w || j >= h || (i as f32 + 0.5 - x).hypot(j as f32 + 0.5 - z) > r { continue; }
                let c = (j * w + i) as usize; if m.lakes.contains_key(&(c as u32)) { continue; } let g = v as u8; let was = m.ground[c]; m.ground[c] = g;
                let lvl = match g { g::DEEP => Some(WATER - 170), g::FORD => Some(WATER - 32), _ if matches!(was, g::DEEP | g::FORD) => Some(20), _ => None };
                if let Some(l) = lvl { for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { m.height[((j + b) * (w + 1) + i + a) as usize] = l as i16; } }
            } }
            if self.land.z.len() == m.height.len() { self.land.z.copy_from_slice(&m.height); }
            self.dirty.push([0; 4]); return;
        }
        let old = m.height.clone();
        for j in ((z - r) as i32).max(0)..=((z + r) as i32 + 1).min(h) { for i in ((x - r) as i32).max(0)..=((x + r) as i32 + 1).min(w) {
            let q = 1.0 - (i as f32 - x).hypot(j as f32 - z) / r; if q <= 0.0 { continue; }
            let f = q * q * (3.0 - 2.0 * q); let c = (j * (w + 1) + i) as usize; let o = old[c] as f32;
            let n = match k {
                0 => o + f * v,
                1 => o - f * v,
                2 => { let mut s = 0.0; for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { s += old[((j + b).clamp(0, h) * (w + 1) + (i + a).clamp(0, w)) as usize] as f32; } o + (s / 4.0 - o) * f }
                6 => { let tgt = (WATER - 32) as f32 - 138.0 * (q / 0.65).clamp(0.0, 1.0); if o <= tgt { o } else { (o - f * (v * 8.0).max(160.0)).max(tgt) } }
                _ => o + (mid - o) * f * 0.5
            };
            m.height[c] = n.clamp(-800.0, 9600.0) as i16;
        } }
        for j in ((z - r) as i32 - 1).max(0)..=((z + r) as i32 + 1).min(h - 1) { for i in ((x - r) as i32 - 1).max(0)..=((x + r) as i32 + 1).min(w - 1) {
            let ch = (m.hv(i, j) + m.hv(i + 1, j + 1)) / 2; let c = (j * w + i) as usize;
            let level = m.water_at(i * M, j * M);
            if ch < level - 70 { m.ground[c] = g::DEEP; }
            else if ch < level + 5 { m.ground[c] = g::FORD; }
            else if matches!(m.ground[c], g::DEEP | g::FORD) { m.ground[c] = g::GRASS; }
        } }
        if self.land.z.len() == m.height.len() { self.land.z.copy_from_slice(&m.height); }
        self.dirty.push([0; 4]);
    }
    /// Pose un objet, voir `sim::edit` ; x, z en mètres, cap en radians.
    #[func] fn ed_add(&mut self, k: i32, x: f32, z: f32, rot: f32, v: i32, w: i32) -> bool { self.ed.as_mut().is_some_and(|m| put(k, x, z, rot, v, w).add(m)) }
    #[func] fn ed_can(&self, k: i32, x: f32, z: f32, rot: f32, v: i32, w: i32) -> bool { self.ed.as_ref().is_some_and(|m| put(k, x, z, rot, v, w).fits(m)) }
    /// Panneau de façade sous le curseur : [bâtiment, mur, étage, rang], vide sinon.
    #[func] fn ed_wall_at(&self, o: Vector3, d: Vector3) -> PackedInt32Array {
        let Some(w) = &self.world else { return PackedInt32Array::new() }; let w = w.lock().unwrap(); let g = self.hit_ground(o, d); let mut best = (if g == NOWHERE { 1e9 } else { (g - o).length() + 0.5 }, None);
        for b in &w.buildings {
            let r = b.half().0.max(b.half().1) as f32 * F * 1.5 + b.height_cm() as f32 / 100.0; let c = Vector3::new(b.x as f32 * F, w.bz(b) as f32 / 100.0, b.y as f32 * F) - o; if (c - d * c.dot(d)).length() > r { continue; }
            // un toit cache ce qui est derrière lui
            if d.y < -0.01 { let t = (c.y + (b.floors as i32 * b.fh()) as f32 / 100.0) / d.y; let p = o + d * t; if t < best.0 && w.cell(mi(p.x), mi(p.z)).is_some_and(|c| w.bcell[c] as u32 == b.id) { best = (t, None); } }
            if !b.fronts() { continue; }
            for i in 0..b.elems.len() { let Some((q, band)) = pane(&w, b, i).zip(b.band(i)) else { continue }; let (s, c) = q[3].sin_cos(); let n = d.x * s + d.z * c; if n > -1e-3 { continue; } let v = Vector3::new(q[0], q[1], q[2]) - o; let t = (v.x * s + v.z * c) / n; let p = d * t - v; if t > 0.0 && t < best.0 && (0.0..=q[5]).contains(&p.y) && (p.x * c - p.z * s).abs() <= q[4] / 2.0 { best = (t, Some([b.id as i32, band.0 as i32, band.1 as i32, if b.elems[i].wall() { b.rank(i) as i32 } else { 0 }])); } }
        }
        best.1.map_or(PackedInt32Array::new(), |a| PackedInt32Array::from(a.as_slice()))
    }
    /// Réglages d'un panneau rendu par `ed_wall_at`, et cadres [x, y, z, cap, largeur, hauteur] de ce que couvre la portée. 0 ou 255 : d'origine.
    #[func] fn ed_wall(&self, at: PackedInt32Array, span: i32) -> GString {
        let (Some(m), Some(w), Some((id, at))) = (&self.ed, &self.world, aim(&at)) else { return GString::from("{}") }; let w = w.lock().unwrap(); let (Some(b), Some(ob)) = (w.building(id), standing(m, id)) else { return GString::from("{}") }; let row = b.row((at.side, at.f)); let f = m.look(ob).faces.get(&(at.side, at.f)).cloned().unwrap_or_default(); let span = Span::LIST[span.clamp(0, 4) as usize];
        let mut l = std::collections::BTreeMap::<(u8, u8), Vec<[f32; 6]>>::new(); for i in 0..b.elems.len() { let Some(k) = b.band(i).filter(|k| span.takes(at, *k)) else { continue }; if span == Span::Panel && b.elems[i].wall() && b.rank(i) != at.i as usize { continue; } l.entry(k).or_default().extend(pane(&w, b, i)); }
        let quads: Vec<[f32; 6]> = l.values().filter(|l| !l.is_empty()).map(|l| { let n = l.len() as f32; let (a, z) = (l[0], l[l.len() - 1]); [(a[0] + z[0]) / 2.0, a[1], (a[2] + z[2]) / 2.0, a[3], a[4] * n, a[5]] }).collect();
        js(json!({"skin": f.skin, "base": b.skin, "panel": f.row.get(at.i as usize).copied().unwrap_or(0), "shown": row.get(at.i as usize).map_or(0, |i| b.shown(*i)), "sign": f.sign, "text": f.text, "n": row.len(), "quads": quads}))
    }
    /// Règle les façades : `what` 0 matériau, 1 panneau, 2 écriteau, 3 tout d'origine.
    #[func] fn ed_dress(&mut self, at: PackedInt32Array, span: i32, what: i32, val: i32) -> bool {
        let (Some(m), Some((id, at))) = (&mut self.ed, aim(&at)) else { return false }; let Some(b) = standing(m, id).cloned() else { return false }; let v = val as u8;
        m.restyle(&b, at, Span::LIST[span.clamp(0, 4) as usize], match what { 0 => Edit::Skin(v), 1 => Edit::Panel(v), 2 => Edit::Sign(v), _ => Edit::Reset })
    }
    /// Écriteau libre sur la façade d'étage visée (chaîne vide pour revenir à l'écriteau catalogue).
    #[func] fn ed_sign_text(&mut self, at: PackedInt32Array, span: i32, text: GString) -> bool {
        let (Some(m), Some((id, at))) = (&mut self.ed, aim(&at)) else { return false }; let Some(b) = standing(m, id).cloned() else { return false };
        m.restyle(&b, at, Span::LIST[span.clamp(0, 4) as usize], Edit::Text(text.to_string()))
    }
    /// Écriteaux libres actifs dans la scène courante : [[m0..m11, text, [r,g,b]], …].
    #[func] fn custom_signs(&self) -> GString {
        let l: Vec<_> = self.scene.sign_texts.iter().flatten().map(|s| json!({"m": s.m, "text": s.text, "col": s.col})).collect();
        js(json!(l))
    }
    /// Modèles d'un objet à poser, cap nul, origine au sol : {modèle: repères 3x4 à la suite}. Vide sans modèle.
    #[func] fn ghost(&self, k: i32, v: i32, w: i32) -> VarDictionary { let (s, c) = (192, 96.0); let mut m = MapData::blank("", s, s); let wet = u8::try_from(k).is_ok_and(o::water_prop); if wet { m.height.fill(WATER as i16 - 100); } if !put(k, c, c, 0.0, v, w).add(&mut m) { return VarDictionary::new(); } let h = if wet { WATER } else { m.hv(s / 2, s / 2) } as f32 / 100.0; let mut d = VarDictionary::new(); for (n, l) in self.scene.model_parts(&World::bare(m), [c, h, c]) { d.set(n.as_str(), &PackedFloat32Array::from(l.as_slice())); } d }
    #[func] fn ed_marks(&self) -> PackedVector3Array { let Some(m) = &self.ed else { return PackedVector3Array::new() }; PackedVector3Array::from(m.starts.iter().map(|s| Vector3::new(s.0 as f32 / 100.0, m.hv(s.0 / 100, s.1 / 100) as f32 / 100.0, s.1 as f32 / 100.0)).collect::<Vec<_>>().as_slice()) }
    /// Trace une route sur la carte ; faux si un bâtiment la barre.
    #[func] fn ed_road(&mut self, k: i32, half: f32, kerb: bool, mark: i32, pts: PackedVector2Array) -> bool { let l = flat(&pts); self.ed.as_mut().is_some_and(|m| sim::edit::road(m, k as u8, half, kerb, mark.clamp(0, 5) as u8, &l)) }
    #[func] fn ed_road_can(&self, half: f32, kerb: bool, pts: PackedVector2Array) -> bool { self.ed.as_ref().is_some_and(|m| Road::draw(0, half, kerb, &flat(&pts)).is_some_and(|r| sim::edit::road_fits(m, &r))) }
    /// Point de l'axe d'une route à moins de `r` mètres, sinon le point lui-même.
    #[func] fn ed_road_snap(&self, p: Vector2, r: f32) -> Vector2 { self.ed.as_ref().and_then(|m| sim::edit::road_near(m, p.x, p.y, r)).map_or(p, |q| Vector2::new(q.0, q.1)) }
    /// Contrôle de jouabilité : liste de codes de problèmes.
    #[func] fn ed_check(&self) -> PackedStringArray { let mut v = PackedStringArray::new(); let Some(m) = &self.ed else { return v }; if m.starts.len() < 2 { v.push("CHK_STARTS"); } if m.zones.is_empty() { v.push("CHK_ZONES"); } if let Some(w) = &self.world { let mut w = w.lock().unwrap(); w.ready(); for cl in [0, 3] { for i in 1..m.starts.len() { let (a, b) = (m.starts[0], m.starts[i]); let a = w.nav.snap(cl, cm(a.0), cm(a.1)); let b = w.nav.snap(cl, cm(b.0), cm(b.1)); if !w.nav.reachable(cl, a.0, a.1, b.0, b.1, 1) { v.push(if cl == 0 { "CHK_FOOT" } else { "CHK_TANK" }); break; } } } } v }
}
/// Bouche de l'arme dans l'axe du tireur : avance, écart de hauteur à l'œil (m).
fn muzzle(kind: u8, w: Wk) -> (f32, f32) { use sim::rules::k::*; match (kind, w) { (TANK, Wk::Cannon) => (2.75, 0.0), (TANK, _) => (2.0, -0.6), (LTANK, _) => (2.2, -0.75), (HTANK, Wk::Cannon) => (4.1, 0.05), (HTANK, _) => (2.2, -0.5), (ACAR, _) => (0.95, 0.1), (GUN, _) => (1.9, -1.0), (ATGUN, _) => (2.3, -1.4), (SIDECAR, _) => (0.9, -1.25), (MORTAR, _) => (0.4, -0.5), (HMG, _) => (0.95, -0.75), (FLAK, _) => (1.3, 0.1), (FLAMER, _) => (0.95, -0.35), (BOAT, _) => (2.1, -0.5), (GUNBOAT, Wk::Cannon) => (3.1, -0.2), (GUNBOAT, _) => (1.6, -0.3), (MONITOR, Wk::Cannon) => (3.8, 0.1), (MONITOR, _) => (1.8, -0.1), (RECON, _) => (2.1, -0.15), (FIGHTER, _) => (2.4, -0.1), (BOMBER, Wk::Mortar) => (0.0, -0.8), (BOMBER, _) => (1.8, 0.15), _ => (0.75, -0.05) } }
fn paint(m: &MapData) -> Gd<Image> {
    let mut b = vec![0u8; (m.w * m.h * 3) as usize]; for y in 0..m.h { for x in 0..m.w { let c = (y * m.w + x) as usize; let p = match m.ground[c] { g::GRASS => [112, 128, 58], g::DRY => [150, 138, 78], g::MUD => [112, 82, 54], g::ROAD => [188, 164, 122], g::FORD => [106, 146, 150], g::DEEP => [52, 88, 104], g::ROCK => [130, 124, 112], g::FIELD => [146, 112, 70], g::SAND => [206, 182, 128], g::MARSH => [84, 98, 62], g::PATH => [164, 136, 92], g::TAR => [78, 76, 78], g::SETT => [118, 108, 100], _ => [150, 142, 128] }; let s = 1.0 + ((m.hv(x, y) - m.hv(x + 1, y + 1)) as f32 / 90.0).clamp(-0.35, 0.35); for i in 0..3 { b[c * 3 + i] = (p[i] as f32 * s).clamp(0.0, 255.0) as u8; } } }
    let mut put = |x: i32, y: i32, c: [u8; 3]| if x >= 0 && y >= 0 && x < m.w && y < m.h { let i = ((y * m.w + x) * 3) as usize; b[i..i + 3].copy_from_slice(&c); };
    for q in &m.objs { let (x, y) = (q.x / 100, q.y / 100); match q.k { k if o::is_tree(k) => { put(x, y, [58, 84, 40]); put(x + 1, y, [66, 94, 44]); } o::PLAN => for (i, j) in m.plans[q.rot as usize].cells() { put(i, j, [164, 74, 48]); } o::HOUSE..=o::CIVIL => for (i, j) in area_of(q, m.look(q)).cells() { put(i, j, [164, 74, 48]); }, o::BRIDGE => { let l = q.v as i32 * 2; for a in -l..l { for t in -2..2 { if q.rot == 0 { put(x + a, y + t, [205, 196, 176]) } else { put(x + t, y + a, [205, 196, 176]) } } } } o::QUAY | o::PIER => for (i, j) in area_of(q, &PLAIN).cells() { put(i, j, if q.k == o::QUAY { [165, 158, 144] } else { [146, 118, 82] }); }, o::CRANE | o::LIGHTHOUSE | o::BARGE => for dx in -1..=1 { for dy in -1..=1 { put(x + dx, y + dy, [118, 112, 102]); } }, o::WIRE..=o::FENCE | o::BOULDER | 31..=33 | o::BOLLARD | o::CARGO | o::BUOY => put(x, y, [96, 88, 74]), _ => {} } }
    Image::create_from_data(m.w, m.h, false, Format::RGB8, &PackedByteArray::from(b.as_slice())).unwrap()
}

#[test]
fn deploiement_confidentiel() {
    let mut m = MapData::blank("Plaine", 128, 128);
    m.starts = vec![(4000, 6400), (8000, 6400), (4000, 2400)];
    let players = (0..3).map(|i| PSetup { name: format!("J{i}"), team: i % 2, ai: 0, color: i, army: 0, start: i }).collect();
    let mut w = World::new(Setup { mode: MODE_FIXED, players, size: 0, fog: true, res: [600, 150], seed: 5, minutes: 0, deploy: true, share: 0 }, m);
    for p in 0..3 {
        let (x, y) = w.start_of(p);
        w.squad(k::RIFLE, p, x, y, 0);
    }
    for _ in 0..20 { w.step(&[]); }
    let sees = |w: &World, team, owner| snap(w, team).iter().any(|u| u.id != 0 && u.owner == owner && u.show);
    assert!(w.units.iter().any(|u| u.owner == 1 && w.spots(0, u)), "lignes de vue croisées");
    assert!(sees(&w, 0, 0) && sees(&w, 0, 2));
    assert!(!sees(&w, 0, 1) && !sees(&w, 1, 0));
    assert!(sees(&w, NONE, 1));
    w.setup.fog = false;
    assert!(sees(&w, 0, 1));
    w.setup.fog = true;
    w.step(&[(0, Cmd::Ready { on: true }), (1, Cmd::Ready { on: true })]);
    assert!(!sees(&w, 0, 1));
    w.step(&[(2, Cmd::Ready { on: true })]);
    assert!(sees(&w, 0, 1) && sees(&w, 1, 0));
}
