//! État et boucle de simulation. Aucun flottant, aucune itération non ordonnée.
use crate::{build::*, catalog::catalog, fx::*, look::*, map::*, nav::*, rules::*};
use serde::{Deserialize, Serialize};
mod combat;
pub mod mass;
pub use combat::low_stance;
pub const NONE: u8 = 255;
pub const MODE_FIXED: u8 = 0; // armée fixe
pub const MODE_RES: u8 = 1; // ressources
pub const MODE_SIEGE: u8 = 2; // siège
pub const MODE_CTF: u8 = 3; // capture du drapeau
pub const MODE_ASSAULT: u8 = 4; // assaut par secteurs
pub const MODE_WAVES: u8 = 5; // défense par vagues
pub const MASS: u8 = 253; // prototype local de batailles massives, sans base ni victoire automatique
pub const DRILL: u8 = 254; // mode exercice : ni armée ni base au départ, ni fin de partie
pub const DRAFT: u8 = 255; // carte sans partie : navigation non calculée avant `ready`
pub const CTF_GOAL: u8 = 3;
pub const WAVE_MAX: u8 = 10;
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct PSetup { pub name: String, pub team: u8, pub ai: u8, /* 0 humain, 1..10 niveau */ pub color: u8, /* rang dans ARMIES, ou RECRUIT */ pub army: u8, pub start: u8 }
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Setup { pub mode: u8, /* 0 armée fixe, 1 ressources, 2 siège, 3 CTF, 4 assaut, 5 vagues, 254 exercice */ pub players: Vec<PSetup>, pub size: u16, pub fog: bool, pub res: [i32; 2], pub seed: u64, pub minutes: u16, pub deploy: bool, /* phase de placement */ pub share: u8 /* 1 unités, 2 ressources */ }
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
pub enum Ok_ { #[default] Idle, Move, AMove, Attack, AttackB, Ground, Hold, Patrol, Garrison, Board, Unload, Mine, Bridge, Charge, /* vers la base, sans tirer */ Retreat, Smoke, Dig }
#[derive(Clone, Copy, Serialize, Deserialize, Debug, Default, PartialEq)]
pub struct Order { pub k: Ok_, pub x: i32, pub y: i32, pub gx: i32, pub gy: i32, pub id: u32 }
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub enum Cmd {
    Order { units: Vec<u32>, k: Ok_, x: i32, y: i32, id: u32, queue: bool, form: u8, face: Option<u16> },
    Stop { units: Vec<u32> }, Produce { b: u32, kind: u8 }, Cancel { b: u32 }, Rally { b: u32, x: i32, y: i32 }, Build { def: u8, x: i32, y: i32, rot: u16 }, Defense { k: u8, x: i32, y: i32, rot: u16 },
    Air { x: i32, y: i32, dir: u16 }, Eject { id: u32 }, Surrender, ToAi, /* le joueur reprend la main */ Back, Ready { on: bool }, Give { to: u8, res: [i32; 2] }, GiveUnits { units: Vec<u32>, to: u8 }, Detonate, /* pose immédiate pendant le déploiement : unité, x, y, cap */ Place { units: Vec<(u32, i32, i32, u16)> }, /* consigne : ne pas tirer sans ordre */ Mute { units: Vec<u32>, on: bool },
    /* recrutement libre, pendant le déploiement : `n` escouades, renvoi d'escouades entières, complément selon un modèle d'ARMIES */ Recruit { kind: u8, n: u8 }, Dismiss { units: Vec<u32> }, Muster { army: u8 },
    /* déclenchement manuel du pouvoir magique d'unités personnalisées */ Magic { units: Vec<u32>, x: i32, y: i32 },
}
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct Unit { pub id: u32, pub alive: bool, pub kind: u8, pub owner: u8, pub squad: u32, pub x: i32, pub y: i32, pub px: i32, pub py: i32, pub dir: u16, pub tdir: u16, pub pdir: u16, pub ptdir: u16, pub hp: i32, pub spd: i32, pub q: Vec<Order>, pub tgt: u32, pub cool: [u16; 2], pub mag: [u16; 2], pub supp: i32, pub wx: i32, pub wy: i32, pub wt: u32, pub stuck: u16, pub in_b: u32, pub in_u: u32, pub cargo: Vec<u32>, pub mines: u8, pub fire: u32, pub fk: u8, pub still: u16, pub moving: bool, pub work: u16, /* ouverture occupée + 1 */ pub post: u16, /* commandement jusqu'au tic */ pub led: u32, pub mute: bool, /* 0 à 100 */ pub mor: i32, /* en fuite : n'obéit plus */ pub rout: bool, /* camps qui voient l'unité, un bit chacun */ pub spot: u8, pub smk: u8, #[serde(default)] pub magic_cd: u16, #[serde(default)] pub shield: i32, #[serde(default)] pub haste: u32, #[serde(default)] pub stealth: u32 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Tree { pub x: i32, pub y: i32, pub k: u8, pub hp: i16, pub fall: u16, pub down: u32 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Prop { pub k: u8, pub x: i32, pub y: i32, pub rot: u16, pub hp: i16, /* assises posées dessus, de bas en haut : genre, résistance */ pub up: Vec<(u8, i16)> }
impl Prop {
    /// Assises debout au-dessus de la première.
    pub fn rows(&self) -> impl Iterator<Item = u8> + '_ { self.up.iter().take_while(|c| c.1 > 0).map(|c| c.0) }
    /// Hauteur (cm) d'un empilement, 0 pour un objet seul.
    fn top(&self) -> i32 { let h: i32 = self.rows().map(o::tall).sum(); if h > 0 { h + o::tall(self.k) } else { 0 } }
    /// Hauteur (cm) qu'un empilement masque : une clôture laisse voir.
    fn screen(&self) -> i32 { let (mut h, mut s) = (0, 0); for k in std::iter::once(self.k).chain(self.rows()) { h += o::tall(k); if k != o::FENCE { s = h; } } if self.top() > 0 { s } else { 0 } }
}
fn toughness(k: u8) -> i16 { match k { o::WIRE => 60, o::SANDBAG => 160, o::WALL => 180, o::FENCE | o::LAMP => 40, o::HAY | o::CART | o::STALL => 90, o::LOGS | o::PLANKS => 320, o::COAL | o::CASTINGS => 600, o::FUEL => 60, o::BOULDER => 900, 32 => 700, o::QUAY => 1400, o::PIER => 450, o::CRANE => 900, o::BOLLARD => 800, o::CARGO => 300, o::BARGE => 600, o::BUOY => 200, o::LIGHTHOUSE => 1200, _ => 500 } }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Bridge { pub x: i32, pub y: i32, pub rot: u8, pub z: i32, pub spans: Vec<i16>, pub temp: bool }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Shell { pub x: i32, pub y: i32, pub z: i32, pub tx: i32, pub ty: i32, pub tz: i32, pub t: u16, pub n: u16, pub dmg: i32, pub pen: i32, pub splash: i32, pub owner: u8, pub arc: bool, pub id: u32, pub smoke: bool }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Mine { pub x: i32, pub y: i32, pub owner: u8, pub armed: u32, pub seen: u8 }
/// Charge posée par un sapeur sur un bâtiment (`b`) ou un tablier de pont.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Charge { pub b: u32, pub x: i32, pub y: i32, pub owner: u8, pub at: u32 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Strike { pub x: i32, pub y: i32, pub dir: u16, pub at: u32, pub owner: u8, pub n: u8, pub hp: i32 }
/// Bâtiment qui bascule : il s'abat au tic `at`.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Fall { pub b: u32, pub at: u32, pub owner: u8 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Smoke { pub x: i32, pub y: i32, pub end: u32 }
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Zone { pub k: u8, pub x: i32, pub y: i32, pub team: u8, pub owner: u8, pub prog: i32, pub by: u8 }
/// Drapeau du mode Capture du drapeau (CTF).
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct CtfFlag { pub team: u8, pub home_x: i32, pub home_y: i32, pub x: i32, pub y: i32, pub carrier: u32, pub drop_tick: u32 }
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct Player { pub team: u8, pub ai: u8, pub alive: bool, pub res: [i32; 2], pub pop: i32, pub popmax: i32, pub air_at: u32, pub air_left: i32, pub made: u32, pub lost: u32, pub kills: u32, pub razed: u32, pub mem: [i32; 8], pub ready: bool, /* obstacles offerts en armée fixe */ pub kit: i32, /* recrutement libre : reste à dépenser */ pub points: i32 }
#[derive(Clone, Debug)]
pub enum Ev {
    Shot { id: u32, k: Wk, x: i32, y: i32, z: i32, tx: i32, ty: i32, tz: i32, hit: bool }, Boom { x: i32, y: i32, z: i32, r: i32, k: u8 }, Crater { x: i32, y: i32, r: i32 }, Death { id: u32, kind: u8, owner: u8, x: i32, y: i32, dir: u16, blast: bool },
    Elem { b: u32, e: u16, dead: bool }, Collapse { b: u32 }, TreeFall { i: u32 }, Prop { i: u32 }, Span { b: u16, s: u8 }, Plane { x: i32, y: i32, dir: u16 }, Capture { z: u8, team: u8 }, Built { b: u32 }, Spawn { id: u32 }, Msg { p: u8, k: u8 }, Defeat { p: u8 }, Nav, Obj { k: u8 }, /* tir sur avion ; `down` : abattu */ Flak { id: u32, x: i32, y: i32, down: bool }, Smoke { x: i32, y: i32 }, Rout { id: u32 },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct World {
    pub setup: Setup, pub map: MapData, pub w: i32, pub h: i32, pub height: Vec<i16>, pub tick: u32, pub rng: Rng, pub units: Vec<Unit>, pub free: Vec<u32>, pub buildings: Vec<Building>, pub trees: Vec<Tree>, pub props: Vec<Prop>, pub bridges: Vec<Bridge>, pub shells: Vec<Shell>, pub mines: Vec<Mine>, pub charges: Vec<Charge>, pub strikes: Vec<Strike>, pub falls: Vec<Fall>, pub smokes: Vec<Smoke>, pub zones: Vec<Zone>, pub players: Vec<Player>,
    pub cover: Vec<u8>, pub vis: Vec<Vec<u8>>, pub winner: u8, pub next_squad: u32, pub hold: (u8, u32), /* tic du début des combats, 0 pendant le déploiement */ pub begun: u32, /* fin forcée du déploiement */ pub limit: u32,
    #[serde(default)] pub ctf_flags: Vec<CtfFlag>, #[serde(default)] pub ctf_score: [u8; 8], #[serde(default)] pub assault_stage: u8, #[serde(default)] pub assault_order: Vec<u8>, #[serde(default)] pub assault_tickets: i32, #[serde(default)] pub mode_end: u32, #[serde(default)] pub wave: u8, #[serde(default)] pub wave_at: u32, #[serde(default)] pub wave_left: u32,
    #[serde(skip)] auto_bridger: bool,
    #[serde(skip)] pub legacy_craters: bool,
    #[serde(skip)] mass_layouts: [Vec<i32>;8],
    #[serde(skip)] mass_origins: Vec<(i32,i32,u16)>,
    #[serde(skip)] mass_radius: i32,
    #[serde(skip)] pub nav: Nav, #[serde(skip)] raw: [Vec<u8>; 5], #[serde(skip)] pub bcell: Vec<u16>, #[serde(skip)] towers: Vec<u16>, #[serde(skip)] tcell: Vec<u32>, #[serde(skip)] pcell: Vec<u32>, #[serde(skip)] deck: Vec<u16>, #[serde(skip)] pub ev: Vec<Ev>, /* par maille de 4 m : sol, sommet opaque, bâtiment, arbres */ #[serde(skip)] block: Vec<(i16, i16, u16, u8)>, #[serde(skip)] gs: Vec<u32>, #[serde(skip)] gi: Vec<u32>, #[serde(skip)] gt: Vec<u8>, #[serde(skip)] hits: Vec<(u32, i32, i32, u8, bool)>, pub ai_cmds: Vec<(u8, Cmd)>,
}
const BRIDGE_MAX: i32 = 20; // portée en mètres du char poseur de pont

// Écarter les bassins de l’éditeur. Pour les autres cases d’eau, la carte
// ne précise pas s’il s’agit d’un cours d’eau.
// Chercher deux berges à portée sur un tronçon continu plus long que la
// portée du pont. Un petit bassin ou un grand lac ne suffit pas.
fn bridgeable_river(map: &MapData) -> bool {
    if !map.ground.iter().any(|&v| matches!(v, g::DEEP | g::FORD)) { return false; }
    let (w, h) = (map.w as usize, map.h as usize);
    for (width, height, dx, dy) in [(w, h, 1, w), (h, w, w, 1)] {
        let mut lengths = vec![0; width];
        for y in 0..height {
            let wet = |x: usize| matches!(map.ground[y * dy + x * dx], g::DEEP | g::FORD);
            let mut x = 0;
            while x < width {
                if !wet(x) { lengths[x] = 0; x += 1; continue; }
                let start = x;
                while x < width && wet(x) { x += 1; }
                let run = &mut lengths[start..x];
                if start == 0 || x == width || run.len() > BRIDGE_MAX as usize
                    || (!map.lakes.is_empty() && (start..x).any(|i| map.lakes.contains_key(&((y * dy + i * dx) as u32)))) {
                    run.fill(0);
                    continue;
                }
                let length = 1 + *run.iter().max().unwrap();
                if length > BRIDGE_MAX { return true; }
                run.fill(length);
            }
        }
    }
    false
}

const G: i32 = 4 * M; // maille du voisinage et de la vision
const B: i32 = 4; // maille grossière : B mailles de voisinage
const WOOD: i32 = 7; // arbres traversés avant de masquer la vue
pub const TRENCH: u8 = 74; // couvert d'une tranchée
const CRUSH: i32 = 350; // hauteur (cm) de mur qu'un char peut abattre
pub const PUFF: i32 = 7 * M; // rayon d'un écran de fumée
pub const FLY: i32 = 5 * M / 3; // course d'un avion par tic
pub const FALL: u32 = 36; // chute d'un avion abattu, en tics
/// Part de chaque type (%) : équilibrée, infanterie, blindée, cavalerie, artillerie (fluvial & aérien dosés en cohérence).
pub const ARMIES: [[i32; k::N]; 5] = [
    [6, 25, 11, 8, 3, 9, 4, 5, 4, 2, 2, 1, 1, 2, 1, 2, 3, 2, 2, 2, 2, 1, 2, 1, 1, 1, 0, 1, 1, 0],
    [6, 28, 13, 10, 4, 11, 5, 0, 0, 1, 2, 2, 1, 3, 1, 3, 4, 2, 2, 3, 2, 0, 1, 1, 1, 0, 0, 1, 0, 0],
    [0, 28, 13, 8, 3, 10, 4, 0, 0, 5, 3, 1, 1, 2, 0, 1, 2, 3, 2, 2, 5, 1, 2, 1, 0, 1, 1, 0, 1, 1],
    [6, 17, 8, 7, 4, 8, 4, 17, 15, 2, 3, 1, 1, 2, 0, 2, 2, 0, 2, 2, 3, 1, 3, 1, 1, 1, 0, 1, 1, 0],
    [0, 28, 9, 9, 4, 9, 6, 0, 5, 1, 1, 2, 1, 3, 2, 2, 5, 1, 2, 3, 1, 0, 2, 2, 0, 1, 1, 1, 0, 1]];
/// Choix d'armée « recrutement libre », après les modèles.
pub const RECRUIT: u8 = ARMIES.len() as u8;
/// Recrutement libre, pour un effectif réglé : points (valeur moyenne des modèles) et nombre maximal d'unités.
pub fn budget(size: u16) -> [i32; 2] { [size as i32 * 70, size as i32 * 5 / 4] }
impl World {
    pub fn has_econ(&self) -> bool { matches!(self.setup.mode, MODE_RES | MODE_WAVES) }
    pub fn fixed_army(&self) -> bool { matches!(self.setup.mode, MODE_FIXED | MODE_SIEGE | MODE_CTF | MODE_ASSAULT) }
    pub fn new(setup: Setup, map: MapData) -> Self {
        Self::with_deployment(setup, map, false)
    }
    /// Les anciens replays doivent retrouver les mêmes unités et identifiants.
    pub fn with_deployment(setup: Setup, map: MapData, legacy: bool) -> Self {
        let auto_bridger = legacy || (!setup.players.is_empty() && bridgeable_river(&map));
        let (w, h) = (map.w, map.h); let n = (w * h) as usize;
        let mut s = Self { mass_layouts: Default::default(), mass_origins: vec![], mass_radius: cm(32), auto_bridger, legacy_craters: false, w, h, height: map.height.clone(), tick: 0, rng: Rng(setup.seed ^ 0x5DEECE66D), units: vec![], free: vec![], buildings: vec![], trees: vec![], props: vec![], bridges: vec![], shells: vec![], mines: vec![], charges: vec![], strikes: vec![], falls: vec![], smokes: vec![], zones: vec![], players: vec![], cover: vec![0; n], vis: vec![vec![0; ((w / 4 + 1) * (h / 4 + 1)) as usize]; 8], winner: NONE, next_squad: 1, hold: (NONE, 0), begun: 0, limit: 0, ctf_flags: vec![], ctf_score: [0; 8], assault_stage: 0, assault_order: vec![], assault_tickets: 0, mode_end: 0, wave: 0, wave_at: 0, wave_left: 0, nav: Nav::default(), raw: Default::default(), bcell: vec![], towers: vec![], tcell: vec![], pcell: vec![], deck: vec![], ev: vec![], block: vec![], gs: vec![], gi: vec![], gt: vec![], hits: vec![], ai_cmds: vec![], setup, map };
        let mut piles = std::collections::BTreeMap::new();
        for ob in s.map.objs.clone() { let (x, y) = (cm(ob.x), cm(ob.y)); match ob.k {
            k if o::is_tree(k) => s.trees.push(Tree { x, y, k: o::tree(k).unwrap(), hp: 60, fall: 0, down: 0 }), o::LOGS..=o::FUEL | o::WHEEL..=33 | o::QUAY..=o::LIGHTHOUSE => match piles.get(&(ob.x, ob.y)).filter(|_| ob.v == 1 && o::tall(ob.k) > 0) { Some(&i) => { let p: &mut Prop = &mut s.props[i]; if p.up.len() + 1 < o::ROWS { p.up.push((ob.k, toughness(ob.k))); } } None => { if o::tall(ob.k) > 0 { piles.insert((ob.x, ob.y), s.props.len()); } s.add_prop(ob.k, x, y, ob.rot); } },
            o::HOUSE..=o::PLAN => { let id = s.buildings.len() as u32 + 1; let b = s.map.raise(id, &ob); s.buildings.push(b); }
            o::BRIDGE => { let r = (ob.rot >> 14) as u8 % 2; let l = ob.v.clamp(1, 12) as i32 * 2 * M; let (dx, dy) = if r == 0 { (l, 0) } else { (0, l) }; let z = (s.z(x - dx, y - dy) + s.z(x + dx, y + dy)) / 2; s.bridges.push(Bridge { x: x / M * M, y: y / M * M, rot: r, z: z.max(s.map.water_at(x, y) + 90), spans: vec![700; ob.v.clamp(1, 12) as usize], temp: false }); }
            o::CRATER => s.crater(x, y, cm(150 + ob.v as i32 * 10), false), _ => {} } }
        s.zones = s.map.zones.iter().map(|z| Zone { k: z.k, x: cm(z.x), y: cm(z.y), team: NONE, owner: NONE, prog: 0, by: NONE }).collect();
        s.rebuild(); let ps = s.setup.players.clone();
        for (i, p) in ps.iter().enumerate() {
            let air_left = match s.setup.mode { MODE_FIXED | MODE_CTF => rules().airstrike.fixed_count, MODE_SIEGE => if p.team == 0 { 2 } else { 5 }, MODE_ASSAULT => if p.team == 0 { 2 } else { 4 }, _ => 0 };
            let kit = match s.setup.mode { MODE_FIXED | MODE_CTF => 6 + s.setup.size as i32 / 12, MODE_SIEGE => if p.team == 0 { 14 + s.setup.size as i32 / 10 } else { 4 }, MODE_ASSAULT => if p.team == 0 { 12 + s.setup.size as i32 / 12 } else { 4 }, MODE_WAVES => if p.team == 0 { 10 } else { 0 }, _ => 0 };
            let pts = if s.fixed_army() && p.army == RECRUIT { let b = budget(s.setup.size)[0]; if s.setup.mode == MODE_SIEGE { if p.team == 0 { b * 85 / 100 } else { b * 130 / 100 } } else { b } } else { 0 };
            let res = if s.setup.mode == MODE_WAVES && p.team == 0 { [s.setup.res[0].max(600) * 10, s.setup.res[1].max(160) * 10] } else { [s.setup.res[0] * 10, s.setup.res[1] * 10] };
            s.players.push(Player { team: p.team, ai: p.ai, alive: true, res, air_left, air_at: 1200, kit, points: pts, ..Default::default() });
            s.deploy(i as u8, p);
        }
        s.setup_modes();
        // Recruter exige un déploiement, même s'il est désactivé.
        s.setup.deploy |= (0..ps.len()).any(|p| ps[p].ai == 0 && s.recruits(p as u8)); if !s.setup.deploy { s.begun = 1; s.arm_mode_clocks(); } s.index(); s.vision(); s.ev.clear(); s
    }
    /// Initialise les éléments propres aux modes Siège, CTF, Assaut et Vagues.
    fn setup_modes(&mut self) {
        match self.setup.mode {
            MODE_CTF => {
                let mut seen = [false; 8];
                for p in 0..self.players.len() as u8 {
                    let t = self.players[p as usize].team & 7; if seen[t as usize] { continue; } seen[t as usize] = true;
                    let st = self.start_of(p); let (hx, hy) = self.nav.snap(0, st.0, st.1);
                    self.ctf_flags.push(CtfFlag { team: t, home_x: hx, home_y: hy, x: hx, y: hy, carrier: 0, drop_tick: 0 });
                }
            }
            MODE_ASSAULT => {
                let atk = (0..self.players.len() as u8).find(|&p| self.players[p as usize].team != 0).map_or((self.w * M / 4, self.h * M / 2), |p| self.start_of(p));
                let def = (0..self.players.len() as u8).find(|&p| self.players[p as usize].team == 0).map_or((self.w * M * 3 / 4, self.h * M / 2), |p| self.start_of(p));
                if self.zones.is_empty() {
                    for f in [40, 75] { let (zx, zy) = self.nav.snap(0, atk.0 + (def.0 - atk.0) * f / 100, atk.1 + (def.1 - atk.1) * f / 100); self.zones.push(Zone { k: 0, x: zx, y: zy, team: 0, owner: 0, prog: 100, by: 0 }); }
                }
                let def_p = (0..self.players.len() as u8).find(|&p| self.players[p as usize].team == 0).unwrap_or(0);
                for z in &mut self.zones { z.team = 0; z.owner = def_p; z.prog = 100; z.by = 0; }
                let mut ord: Vec<(i64, u8)> = self.zones.iter().enumerate().map(|(i, z)| (d2(z.x, z.y, atk.0, atk.1), i as u8)).collect();
                ord.sort_unstable();
                self.assault_order = ord.into_iter().map(|a| a.1).collect();
                self.assault_stage = 0;
                self.assault_tickets = (self.setup.size as i32 * 3 / 2).max(90);
                if let Some(&last_z) = self.assault_order.last() {
                    let (zx, zy) = (self.zones[last_z as usize].x, self.zones[last_z as usize].y);
                    let dir = heading(atk.0 - zx, atk.1 - zy); let (dx, dy) = polar(dir, 9 * M);
                    self.place(4, zx + dx, zy + dy, dir, def_p, true);
                }
            }
            _ => {}
        }
    }
    /// Arme les chronos propres aux modes une fois le déploiement achevé.
    fn arm_mode_clocks(&mut self) {
        let mins = self.setup.minutes as u32;
        match self.setup.mode {
            MODE_SIEGE => self.mode_end = self.begun + (if mins > 0 { mins } else { 15 }) * 60 * TPS,
            MODE_ASSAULT => self.mode_end = self.begun + (if mins > 0 { mins } else { 6 }) * 60 * TPS,
            MODE_WAVES => self.wave_at = self.begun + 400,
            _ => {}
        }
    }
    /// Reconstruit les index non sérialisés.
    pub fn rebuild(&mut self) {
        let n = (self.w * self.h) as usize; self.bcell = vec![0; n]; self.towers.clear(); self.tcell = vec![0; n]; self.pcell = vec![0; n]; self.deck = vec![0; n]; self.block = vec![(0, 0, 0, 0); ((self.w / 4 + 1) * (self.h / 4 + 1)) as usize]; self.raw = std::array::from_fn(|_| vec![0; n]); self.nav = Nav { w: self.w, h: self.h, cost: std::array::from_fn(|_| vec![0; n]), ver: 1, flows: vec![], evicted: Default::default(), wide: None };
        for i in 0..self.trees.len() { if self.trees[i].hp > 0 { if let Some(c) = self.cell(self.trees[i].x, self.trees[i].y) { self.tcell[c] = i as u32 + 1; } } }
        for i in 0..self.props.len() { if self.props[i].hp > 0 { self.mark_prop(i); } }
        for i in 0..self.buildings.len() { self.mark_building(i); }
        for i in 0..self.bridges.len() { self.mark_bridge(i); }
        if self.setup.mode != DRAFT { self.renav(0, 0, self.w - 1, self.h - 1); }
    }
    /// Carte seule, pour l'éditeur et les aperçus.
    pub fn bare(m: MapData) -> Self { Self::new(Setup { mode: DRAFT, players: vec![], size: 20, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, m) }
    /// Calcule la navigation d'une carte ouverte par `draft`.
    pub fn ready(&mut self) { if self.setup.mode == DRAFT { self.setup.mode = 0; self.renav(0, 0, self.w - 1, self.h - 1); } }
    pub fn load(mut self) -> Self {
        if self.setup.mode == MASS { mass::refresh_radius(&mut self); }
        self.auto_bridger = self.begun == 0 && bridgeable_river(&self.map);
        self.rebuild();
        self
    }
    pub fn cell(&self, x: i32, y: i32) -> Option<usize> { let (cx, cy) = (x.div_euclid(M), y.div_euclid(M)); (cx >= 0 && cy >= 0 && cx < self.w && cy < self.h).then(|| (cy * self.w + cx) as usize) }
    /// Altitude du sol en cm (bilinéaire).
    pub fn z(&self, x: i32, y: i32) -> i32 {
        let x = x.clamp(0, self.w * M - 1); let y = y.clamp(0, self.h * M - 1); let (cx, cy, fx, fy) = (x / M, y / M, (x % M) as i64, (y % M) as i64); let g = |a: i32, b: i32| self.height[(b * (self.w + 1) + a) as usize] as i64; let m = M as i64;
        (((g(cx, cy) * (m - fx) + g(cx + 1, cy) * fx) * (m - fy) + (g(cx, cy + 1) * (m - fx) + g(cx + 1, cy + 1) * fx) * fy) / (m * m)) as i32
    }
    pub fn deck_at(&self, x: i32, y: i32) -> Option<(usize, usize)> { let c = self.cell(x, y)?; let b = self.deck[c]; if b == 0 { return None; } let br = &self.bridges[b as usize - 1]; let l = br.spans.len() as i32; let along = if br.rot == 0 { x - br.x } else { y - br.y }; let s = (along + l * 2 * M).div_euclid(4 * M); (s >= 0 && s < l && br.spans[s as usize] > 0).then(|| (b as usize - 1, s as usize)) }
    pub fn port_deck_z(&self, x: i32, y: i32) -> Option<i32> { let c = self.cell(x, y)?; let i = self.pcell[c]; if i == 0 { return None; } let p = &self.props[i as usize - 1]; if p.hp <= 0 { return None; } match p.k { o::QUAY => Some(self.map.water_at(x, y) + 115), o::PIER => Some(self.map.water_at(x, y) + 95), _ => None } }
    pub fn foot_z(&self, x: i32, y: i32) -> i32 { match self.deck_at(x, y) { Some((b, _)) => self.bridges[b].z + 25, None => self.port_deck_z(x, y).map_or_else(|| self.z(x, y).max(self.map.water_at(x, y) - 45), |h| h.max(self.z(x, y))) } }
    /// Altitude (cm) d'une unité selon son domaine (sol, eau, ciel).
    pub fn unit_z(&self, u: &Unit) -> i32 {
        let d = unit(u.kind);
        if d.class.boat() { return self.map.water_at(u.x, u.y); }
        if d.class.air() { return self.z(u.x, u.y).max(self.map.water_at(u.x, u.y)) + match role(u.kind) { k::RECON => 2100, k::FIGHTER => 2400, _ => 2200 }; }
        self.foot_z(u.x, u.y)
    }
    /// La carte offre-t-elle un plan d'eau navigable pour les unités fluviales ?
    pub fn has_water(&self) -> bool { self.nav.cost[4].iter().filter(|&&c| c != BLOCK).take(60).count() >= 60 }
    /// Point navigable en eau le plus proche de `(hx, hy)` (et côté départ de `p` si disponible).
    pub fn water_spot(&self, _p: u8, hx: i32, hy: i32) -> Option<(i32, i32)> {
        if self.nav.free(4, hx, hy) { return Some((hx, hy)); }
        let s = self.nav.snap(4, hx, hy); if self.nav.free(4, s.0, s.1) { return Some(s); }
        let mut best = (i64::MAX, 0, 0);
        for cy in (1..self.h - 1).step_by(2) { for cx in (1..self.w - 1).step_by(2) {
            if self.nav.cost[4][(cy * self.w + cx) as usize] != BLOCK {
                let (wx, wy) = (cx * M + M / 2, cy * M + M / 2); let d = d2(wx, wy, hx, hy);
                if d < best.0 { best = (d, wx, wy); }
            }
        } }
        (best.0 != i64::MAX).then_some((best.1, best.2))
    }
    fn mark_prop(&mut self, i: usize) {
        let p = self.props[i].clone();
        if o::deck_prop(p.k) {
            let q = Quad { x: p.x, y: p.y, hx: 2 * M, hy: if p.k == o::QUAY { 2 * M } else { M * 3 / 2 }, rot: p.rot };
            for (cx, cy) in q.cells() { if let Some(c) = self.cell(cx * M + M / 2, cy * M + M / 2) { self.pcell[c] = if p.hp > 0 { i as u32 + 1 } else if self.pcell[c] == i as u32 + 1 { 0 } else { self.pcell[c] }; } }
            return;
        }
        for t in [-M * 2 / 3, 0, M * 2 / 3] { let (dx, dy) = polar(p.rot, t); let k = if matches!(p.k, o::WIRE | o::SANDBAG | o::WALL | o::FENCE | o::LOGS | o::PLANKS | o::BARGE) { 1 } else { 0 }; if let Some(c) = self.cell(p.x + dx * k, p.y + dy * k) { self.pcell[c] = if p.hp > 0 { i as u32 + 1 } else if self.pcell[c] == i as u32 + 1 { 0 } else { self.pcell[c] }; } }
    }
    fn mark_building(&mut self, i: usize) { let b = &self.buildings[i]; let down = b.down;
        if !down && b.fort().is_some() {
            if self.towers.is_empty() { self.towers.resize(self.bcell.len(),0); }
            for (x,y) in b.area().grow(M*2).cells() {
                if let Some(c) = self.cell(x*M,y*M) { self.towers[c]=i as u16+1; }
            }
        }
        for (x, y) in b.cells() { if let Some(c) = self.cell(x * M, y * M) { self.bcell[c] = i as u16 + 1; if down { self.cover[c] = 45; } } } }
    fn mark_bridge(&mut self, i: usize) { let b = self.bridges[i].clone(); let l = b.spans.len() as i32 * 2; let wd = if b.temp { 2 } else { 3 }; for a in -l..l { for t in -wd..wd { let (cx, cy) = if b.rot == 0 { (b.x / M + a, b.y / M + t) } else { (b.x / M + t, b.y / M + a) }; if cx >= 0 && cy >= 0 && cx < self.w && cy < self.h { self.deck[(cy * self.w + cx) as usize] = i as u16 + 1; } } } }
    pub fn renav(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(self.w - 1), y1.min(self.h - 1)); let w1 = self.w + 1;
        for y in y0..=y1 { for x in x0..=x1 { let c = (y * self.w + x) as usize; let h = [0, 1, w1, w1 + 1].map(|d| self.height[(y * w1 + x + d) as usize] as i32); let sl = h.iter().max().unwrap() - h.iter().min().unwrap(); let gr = self.map.ground[c];
            let mut v = match gr { g::ROAD | g::COBBLE | g::PATH | g::TAR | g::SETT => [4, 4, 4, 4, BLOCK], g::MUD => [7, 7, 9, 7, BLOCK], g::FIELD => [6, 6, 6, 6, BLOCK], g::SAND => [6, 6, 9, 6, BLOCK], g::MARSH => [10, 12, 16, 14, BLOCK], g::ROCK => [6, 8, 9, 8, BLOCK], g::FORD => [22, 18, BLOCK, BLOCK, 9], g::DEEP => [BLOCK, BLOCK, BLOCK, BLOCK, 4], _ => [5u8, 5, 5, 5, BLOCK] };
            if v[0] != BLOCK { if sl > 60 { for q in &mut v[..4] { *q += 3; } } if sl > 150 { v[1] = BLOCK; v[2] = BLOCK; v[3] = BLOCK; } if sl > 260 { v[0] = BLOCK; } }
            let mut put = |a: [u8; 4]| for i in 0..4 { if v[i] != BLOCK { v[i] = v[i].max(a[i]); } };
            if self.tcell[c] > 0 { put([7, 10, BLOCK, 10]); }
            if self.pcell[c] > 0 { let pk = self.props[self.pcell[c] as usize - 1].k;
                if o::deck_prop(pk) { v[0] = 4; v[1] = 4; v[2] = 4; v[3] = 4; v[4] = BLOCK; }
                else {
                    put(match pk { o::WIRE => [16, BLOCK, BLOCK, 7], o::SANDBAG => [8, 10, BLOCK, 8], o::WALL => [10, 10, BLOCK, 8], o::FENCE => [8, 8, 8, 5], o::HAY | o::CART | o::STALL | o::CARGO | o::BOLLARD => [8, 10, BLOCK, 7], o::LOGS | o::PLANKS | o::COAL | o::CASTINGS => [12, BLOCK, BLOCK, BLOCK], o::LAMP => [5, 6, 9, 6], _ => [6, 8, BLOCK, BLOCK] });
                    if matches!(pk, o::BOULDER | o::WHEEL..=33 | o::CRANE | o::LIGHTHOUSE | o::BARGE | o::BUOY) { v = [BLOCK; 5]; }
                    /* trop haut pour être enjambé ; un char l'abat jusqu'à CRUSH */ let h = self.props[self.pcell[c] as usize - 1].top(); if h > 150 { for i in 0..4 { v[i] = if i < 3 || h > CRUSH { BLOCK } else { v[i].max(12) }; } }
                }
            }
            if let Some((bi, _)) = self.deck_at(x * M + 512, y * M + 512) {
                v[0] = 4; v[1] = 4; v[2] = 4; v[3] = 4;
                if self.bridges[bi].temp { v[4] = BLOCK; } // pont roulant bas : bloque la rivière ; pont permanent : les bateaux passent dessous
            }
            if self.bcell[c] > 0 { let b = &self.buildings[self.bcell[c] as usize - 1]; v = if b.down { [9, BLOCK, BLOCK, 9, BLOCK] } else { [BLOCK; 5] }; }
            if x == 0 || y == 0 || x == self.w - 1 || y == self.h - 1 { v = [BLOCK; 5]; }
            for i in 0..5 { self.raw[i][c] = v[i]; } } }
        let mut chg = false; for y in (y0 - 1).max(0)..=(y1 + 1).min(self.h - 1) { for x in (x0 - 1).max(0)..=(x1 + 1).min(self.w - 1) { let c = (y * self.w + x) as usize; for i in 0..5 { let mut v = self.raw[i][c]; if i >= 2 && v != BLOCK { for (dx, dy) in D8 { let (a, b) = (x + dx, y + dy); if a >= 0 && b >= 0 && a < self.w && b < self.h && self.raw[i][(b * self.w + a) as usize] == BLOCK { v = BLOCK; } } } chg |= (self.nav.cost[i][c] == BLOCK) != (v == BLOCK); self.nav.cost[i][c] = v; } } }
        self.nav.touch((x0 - 1).max(0), (y0 - 1).max(0), (x1 + 1).min(self.w - 1), (y1 + 1).min(self.h - 1)); if chg { self.nav.evicted.clear(); self.nav.ver += 1; self.ev.push(Ev::Nav); }
        for gy in y0 / 4..=y1 / 4 { for gx in x0 / 4..=x1 / 4 { let z = self.z(gx * G + G / 2, gy * G + G / 2); let (mut t, mut n, mut b) = (0u8, 0, 0); for y in gy * 4..(gy * 4 + 4).min(self.h) { for x in gx * 4..(gx * 4 + 4).min(self.w) { let c = (y * self.w + x) as usize; t += (self.tcell[c] > 0) as u8; let i = self.bcell[c]; if i > 0 && !self.buildings[i as usize - 1].down { n += 1; b = i; } } }
            self.block[(gy * (self.w / 4 + 1) + gx) as usize] = (z as i16, if n > 5 { let q = &self.buildings[b as usize - 1]; (self.z(q.x, q.y) + q.height_cm()) as i16 } else { b = 0; z as i16 }, b, t); } }
    }
    /// Les pieds dans l'eau : ni tir ni abri (hors unités fluviales et aériennes).
    fn wet(&self, u: &Unit) -> bool { !unit(u.kind).class.craft() && self.cell(u.x, u.y).is_some_and(|c| self.map.ground[c] == g::FORD) && self.deck_at(u.x, u.y).is_none() }
    fn renav_at(&mut self, x: i32, y: i32, r: i32) { self.renav((x - r) / M - 1, (y - r) / M - 1, (x + r) / M + 1, (y + r) / M + 1); }
    fn add_prop(&mut self, k: u8, x: i32, y: i32, rot: u16) { self.props.push(Prop { k, x, y, rot, hp: toughness(k), up: vec![] }); }
    // ---------------------------------------------------------------- création
    fn deploy(&mut self, p: u8, s: &PSetup) {
        if matches!(self.setup.mode, DRILL | MASS) { return; }
        let st = self.map.starts.get(s.start as usize).copied().unwrap_or((self.w * 50, self.h * 50)); let (sx, sy) = (cm(st.0), cm(st.1)); let dir = heading(self.w * M / 2 - sx, self.h * M / 2 - sy);
        if self.setup.mode == MODE_WAVES && s.team != 0 { return; } // vagues : l'ennemi arrive par vagues successives
        let water = self.has_water();
        if self.setup.mode == MODE_SIEGE && s.team == 0 {
            let f = |a: u16, r: i32| { let (x, y) = polar(a, r); (sx + x, sy + y) };
            let (hx, hy) = f(dir.wrapping_add(32768), 9 * M); self.place(0, hx, hy, 0, p, true);
            for da in [-9000i32, 9000] { let a = dir.wrapping_add(da as u16); let (bx, by) = f(a, 18 * M); self.place(4, bx, by, a, p, true); }
            for i in -3..=3 { let a = dir.wrapping_add((i * 3200) as u16); let (px, py) = f(a, 24 * M); if self.can_defend(px, py, p) { self.add_prop(if i % 2 == 0 { o::SANDBAG } else { o::WIRE }, px, py, a); let id = self.props.len() - 1; self.mark_prop(id); } }
            self.renav_at(sx, sy, 28 * M);
        }
        if self.recruits(p) { if s.ai > 0 { let l = &skill(s.ai).armies; self.muster(p, l[(self.setup.seed + p as u64) as usize % l.len()]); } return; }
        let mut squads: Vec<u8> = vec![];
        if self.fixed_army() {
            let eff = if self.setup.mode == MODE_SIEGE { if s.team == 0 { self.setup.size as i32 * 85 / 100 } else { self.setup.size as i32 * 135 / 100 } } else { self.setup.size as i32 };
            for (k, share) in ARMIES[s.army as usize % ARMIES.len()].iter().enumerate() {
                if (k == k::BRIDGER as usize && !self.auto_bridger) || (unit(k as u8).class.boat() && !water) { continue; }
                let q = unit(k as u8).squad; let n = (share * eff / 100 + q / 2) / q;
                for _ in 0..n.max((*share > 0 && eff >= 60) as i32) { squads.push(k as u8); }
            }
        } else {
            let f = |a: u16, r: i32| { let (x, y) = polar(a, r); (sx + x, sy + y) }; let (hx, hy) = f(dir.wrapping_add(32768), 9 * M); self.place(0, hx, hy, 0, p, true); let (bx, by) = f(dir.wrapping_add(16384), 17 * M); self.place(1, bx, by, 0, p, true);
            if self.setup.mode == MODE_WAVES { let (fx, fy) = f(dir.wrapping_sub(16384), 18 * M); self.place(3, fx, fy, 0, p, true); squads = vec![k::RIFLE, k::RIFLE, k::SMG, k::HMG, k::SAPPER, k::ATGUN]; }
            else { squads = vec![k::RIFLE, k::RIFLE, k::SMG, k::SAPPER, k::CAV_RIFLE]; }
        }
        squads.sort_by_key(|&k| match (unit(k).class, unit(k).crew) { (Class::Foot, 0) => 0, (Class::Horse, _) => 3, (Class::Boat, _) => 4, (Class::Air, _) => 5, (_, 0) => 2, _ => 1 }); let (mut row, mut col) = (0, 0); let cols = isqrt(squads.len() as i64 * 3 / 2) as i32 + 1;
        for k in squads { let (x, y) = self.rank(p, dir, col - cols / 2, row); self.squad(k, p, x, y, dir); col += 1; if col >= cols { col = 0; row += 1; } }
    }
    /// Place d'une escouade dans l'armée rangée devant le départ.
    fn rank(&self, p: u8, dir: u16, col: i32, row: i32) -> (i32, i32) { let s = self.start_of(p); let a = polar(dir.wrapping_add(16384), col * 6 * M + 3 * M); let b = polar(dir, 10 * M - row * 5 * M); (s.0 + a.0 + b.0, s.1 + a.1 + b.1) }
    // ---------------------------------------------------------------- recrutement libre
    pub fn recruits(&self, p: u8) -> bool { self.fixed_army() && self.setup.players.get(p as usize).is_some_and(|s| s.army == RECRUIT) }
    fn affords(&self, p: u8, k: u8) -> bool { let (d, q) = (unit(k), &self.players[p as usize]); (!d.class.boat() || self.has_water()) && q.points >= d.points() && q.pop + d.squad <= budget(self.setup.size)[1] }
    /// Achète une escouade et la range à la première place libre de la zone.
    fn recruit(&mut self, p: u8, k: u8) -> bool {
        if !self.affords(p, k) { return false; } let s = self.start_of(p); let dir = heading(self.w * M / 2 - s.0, self.h * M / 2 - s.1); let d = unit(k); let cl = ci(d.class); let cols = isqrt(self.setup.size as i64 / 4) as i32 + 4;
        let near: Vec<(i32, i32)> = self.units.iter().filter(|u| u.alive && u.in_u == 0 && dist(u.x, u.y, s.0, s.1) < self.zone_r() + 4 * M).map(|u| (u.x, u.y)).collect();
        let at = if d.class.boat() {
            let Some(w) = self.water_spot(p, s.0, s.1) else { return false }; w
        } else if d.class.air() {
            (0..cols * cols * 2).map(|i| { let c = i % cols; self.rank(p, dir, (c + 1) / 2 * if c % 2 == 0 { 1 } else { -1 }, i / cols) }).find(|&(x, y)| self.zone(p, x, y) == (x, y) && near.iter().all(|u| d2(u.0, u.1, x, y) > (4 * M as i64).pow(2))).unwrap_or(s)
        } else {
            (0..cols * cols * 2).map(|i| { let c = i % cols; self.rank(p, dir, (c + 1) / 2 * if c % 2 == 0 { 1 } else { -1 }, i / cols) }).find(|&(x, y)| self.zone(p, x, y) == (x, y) && self.nav.snap(cl, x, y) == (x, y) && near.iter().all(|u| d2(u.0, u.1, x, y) > (3 * M as i64).pow(2))).unwrap_or(s)
        };
        self.players[p as usize].points -= d.points(); self.squad(k, p, at.0, at.1, dir); true
    }
    /// Dépense le reste en suivant les proportions d'un modèle, recrues présentes comprises.
    fn muster(&mut self, p: u8, army: u8) {
        let mut n = vec![0; rules().units.len()]; for u in &self.units { if u.alive && u.owner == p { n[u.kind as usize] += 1; } }
        while let Some(k) = ARMIES[army as usize % ARMIES.len()].iter().enumerate().filter(|(k, s)| **s > 0 && (*k != k::BRIDGER as usize || self.auto_bridger) && self.affords(p, *k as u8)).min_by_key(|(k, s)| ((n[*k] + unit(*k as u8).squad) * 1000 / **s, *k)).map(|q| q.0) { n[k] += unit(k as u8).squad; self.recruit(p, k as u8); }
    }
    /// Renvoie et rembourse les escouades des unités données, sauf celles qui ont déjà posé des mines ou des charges.
    fn dismiss(&mut self, p: u8, ids: &[u32]) {
        let mut sq: Vec<u32> = ids.iter().filter_map(|&i| self.get(i)).filter(|u| u.owner == p).map(|u| u.squad).collect(); sq.sort_unstable(); sq.dedup();
        for s in sq { let l: Vec<(u32, u32, bool)> = self.units.iter().filter(|u| u.alive && u.owner == p && u.squad == s).map(|u| (u.id, u.in_u, u.mines < unit(u.kind).mines)).collect(); let k = self.get(l[0].0).unwrap().kind; if l.iter().any(|u| u.2) { self.ev.push(Ev::Msg { p, k: 7 }); continue; }
            for &(id, truck, _) in &l { self.unload(id); self.leave(id); if let Some(t) = self.get_mut(truck) { t.cargo.retain(|&c| c != id); } self.remove(id); }
            self.players[p as usize].points += unit(k).points() * l.len() as i32 / unit(k).squad; }
    }
    /// Lance les combats ; un joueur pas prêt, ou sans troupe armée, reçoit le complément d'une armée équilibrée.
    fn open(&mut self) {
        for p in 0..self.players.len() as u8 { if self.players[p as usize].alive && self.recruits(p) && !(self.players[p as usize].ready && self.units.iter().any(|u| u.alive && u.owner == p && !unit(u.kind).w.is_empty())) { self.muster(p, 0); } }
        self.begun = self.tick; self.arm_mode_clocks(); self.ev.push(Ev::Msg { p: NONE, k: 5 });
    }
    pub fn squad(&mut self, kind: u8, p: u8, x: i32, y: i32, dir: u16) -> Vec<u32> {
        let d = unit(kind); let sq = self.next_squad; self.next_squad += 1; let sp = if d.class == Class::Horse { 230 } else if d.crew > 0 { 300 } else { 130 }; let cols = isqrt(d.squad as i64 * 2) as i32;
        let (x, y) = if d.class.boat() { self.water_spot(p, x, y).unwrap_or((x, y)) } else { (x, y) };
        (0..d.squad).map(|i| { let (a, b) = (cm((i % cols) * sp - (cols - 1) * sp / 2), cm(-(i / cols) * sp)); let (ax, ay) = polar(dir.wrapping_add(16384), a); let (bx, by) = polar(dir, b); let (ux, uy) = if d.class.air() { ((x + ax + bx).clamp(3 * M, (self.w - 3) * M), (y + ay + by).clamp(3 * M, (self.h - 3) * M)) } else { self.nav.snap(ci(d.class), x + ax + bx, y + ay + by) }; self.spawn(kind, p, sq, ux, uy, dir) }).collect()
    }
    fn fresh_unit(id:u32, kind:u8, owner:u8, squad:u32, x:i32, y:i32, dir:u16) -> Unit {
        let d = unit(kind);
        Unit { id, alive: true, kind, owner, squad, x, y, px: x, py: y, wx: x, wy: y, dir, tdir: dir, pdir: dir, ptdir: dir, hp: d.hp, mines: d.mines, smk: d.smoke, mor: 100, mag: [d.w.first().map_or(0, |w| w.mag), d.w.get(1).map_or(0, |w| w.mag)], ..Default::default() }
    }
    fn spawn(&mut self, kind: u8, owner: u8, squad: u32, x: i32, y: i32, dir: u16) -> u32 {
        let slot = self.free.pop().unwrap_or_else(|| { self.units.push(Unit::default()); self.units.len() as u32 - 1 }) as usize; let gen = (self.units[slot].id >> 16) + 1; let id = if self.setup.mode==MASS { 65536+slot as u32 } else { gen << 16 | slot as u32 };
        self.units[slot] = Self::fresh_unit(id,kind,owner,squad,x,y,dir);
        self.players[owner as usize].pop += 1; self.players[owner as usize].made += 1; self.ev.push(Ev::Spawn { id }); id
    }
    /// Retire une unité sans perte ni cadavre.
    pub fn remove(&mut self, id: u32) { if let Some(u) = self.get_mut(id) { u.alive = false; let o = u.owner as usize; if self.setup.mode!=MASS { self.free.push(id & 0xffff); }; let q = &mut self.players[o]; q.pop -= 1; q.made = q.made.saturating_sub(1); } }
    // Aucun recyclage des places dans les batailles massives.
    fn unit_index(&self, id:u32) -> usize {
        if self.setup.mode==MASS { id.wrapping_sub(65536) as usize } else { (id & 0xffff) as usize }
    }
    pub fn get(&self, id: u32) -> Option<&Unit> { self.units.get(self.unit_index(id)).filter(|u| u.alive && u.id == id) }
    fn get_mut(&mut self, id: u32) -> Option<&mut Unit> { let i=self.unit_index(id); self.units.get_mut(i).filter(|u| u.alive && u.id == id) }
    pub fn building(&self, id: u32) -> Option<&Building> { self.buildings.get(id.wrapping_sub(1) as usize) }
    /// Bâtiment de `rules.buildings` prêt à poser : calé au mètre, sauf de biais.
    fn draft(id: u32, def: u8, x: i32, y: i32, rot: u16) -> Option<Building> { let d = rules().buildings.get(def as usize)?; let at = |v: i32| if square(rot) { v / M * M } else { v }; Some(Building::new(id, d.shape, at(x), at(y), rot, d.len, d.floors, d.skin, d.roof)) }
    pub fn can_place(&self, def: u8, x: i32, y: i32, rot: u16, p: u8) -> bool {
        let Some(b) = Self::draft(0, def, x, y, rot).filter(|_| self.cell(x, y).is_some()) else { return false };
        if def == 5 && !self.has_water() { return false; }
        let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        for (cx, cy) in b.area().grow(2 * M).cells() { if cx < 3 || cy < 3 || cx > self.w - 4 || cy > self.h - 4 { return false; } let c = (cy * self.w + cx) as usize; if self.bcell[c] > 0 || self.deck[c] > 0 || self.tcell[c] > 0 || matches!(self.map.ground[c], g::FORD | g::DEEP | g::ROCK | g::MARSH) { return false; } let z = self.height[(cy * (self.w + 1) + cx) as usize] as i32; lo = lo.min(z); hi = hi.max(z); }
        if def == 5 { // chantier naval : proche d'une eau navigable
            let (cx, cy) = (x / M, y / M);
            let mut near_w = false;
            'w: for dy in -14..=14 { for dx in -14..=14 {
                if dx * dx + dy * dy <= 196 && self.nav.at(4, cx + dx, cy + dy) != BLOCK { near_w = true; break 'w; }
            } }
            if !near_w { return false; }
        }
        let max_d = if def == 5 { 120 * M as i64 } else { 45 * M as i64 };
        hi - lo < 260 && (p == NONE || self.buildings.iter().any(|b| b.owner == p && !b.down && d2(b.x, b.y, x, y) < max_d.pow(2)))
    }
    /// Même point, ou celui qui serre ce bâtiment contre ses voisins : `can_place` impose 2 m de passage.
    pub fn snug(&self, def: u8, x: i32, y: i32, rot: u16, p: u8) -> (i32, i32) {
        let Some(d) = Self::draft(0, def, x, y, rot) else { return (x, y) };
        let near: Vec<_> = self.buildings.iter().map(|b| (b.area(), b.free.as_deref())).collect(); let to = |dx: i32, dy: i32| if square(rot) { (x / M * M + dx + M / 2, y / M * M + dy + M / 2) } else { (x + dx, y + dy) };
        let (dx, dy) = snug(&d.area(), &near, 2, |a, b| { let q = to(a, b); self.can_place(def, q.0, q.1, rot, p) }); to(dx, dy)
    }
    /// Un obstacle se pose près de l'infanterie, ou dans la zone pendant le déploiement.
    pub fn can_defend(&self, x: i32, y: i32, p: u8) -> bool {
        let Some(c) = self.cell(x, y) else { return false }; let near = || self.units.iter().any(|u| u.alive && u.owner == p && unit(u.kind).class.foot() && d2(u.x, u.y, x, y) < (25 * M as i64).pow(2));
        self.bcell[c] == 0 && self.pcell[c] == 0 && self.deck[c] == 0 && self.map.ground[c] != g::DEEP && self.props.len() < OBJS && if self.begun == 0 { self.zone(p, x, y) == (x, y) } else { near() }
    }
    fn place(&mut self, def: u8, x: i32, y: i32, rot: u16, p: u8, done: bool) -> bool {
        let (mut x, mut y) = (x, y); if done { 'f: for r in 0..14 { for a in 0..16u16 { let (dx, dy) = polar(a * 4096, r * 3 * M); if self.can_place(def, x + dx, y + dy, rot, NONE) { x += dx; y += dy; break 'f; } } } } else if !self.can_place(def, x, y, rot, p) { return false; }
        let id = self.buildings.len() as u32 + 1; let (d, Some(mut b)) = (&rules().buildings[def as usize], Self::draft(id, def, x, y, rot)) else { return false }; b.def = def; b.owner = p; b.need = d.time; b.done = if done { d.time } else { 0 };
        let (q, _) = (b.area(), b.half()); let z = self.z(b.x, b.y) as i16; let (a, f) = (q.grow(M * 3 / 2), q.foot()); for vy in f[1] - 2..=f[3] + 2 { for vx in f[0] - 2..=f[2] + 2 { if vx >= 0 && vy >= 0 && vx <= self.w && vy <= self.h && a.has(vx * M, vy * M) { self.height[(vy * (self.w + 1) + vx) as usize] = z; } } }
        self.buildings.push(b); let i = self.buildings.len() - 1; self.mark_building(i); self.renav(f[0] - 3, f[1] - 3, f[2] + 3, f[3] + 3);
        for j in 0..self.units.len() { let u = &self.units[j]; if u.alive && !unit(u.kind).class.air() && q.has(u.x, u.y) { let p = self.nav.snap(ci(unit(u.kind).class), u.x, u.y); let u = &mut self.units[j]; u.x = p.0; u.y = p.1; } }
        self.ev.push(Ev::Built { b: id }); true
    }
    // ---------------------------------------------------------------- ordres
    pub fn apply(&mut self, p: u8, c: Cmd) {
        if self.begun == 0 && matches!(c, Cmd::Produce { .. } | Cmd::Build { .. }) { return; }
        if p as usize >= self.players.len() || !self.players[p as usize].alive { return; }
        let pay = |s: &mut Self, c: [i32; 2]| { let ok = s.pay(p, c); if !ok { s.ev.push(Ev::Msg { p, k: 0 }); } ok };
        let lim = |x: i32, m: i32| x.clamp(M, m * M - M - 1);
        match c {
            Cmd::Order { mut units, k, x, y, id, queue, form, face } => { units.truncate(4096); units.sort_unstable(); units.dedup(); units.retain(|&u| self.get(u).is_some_and(|u| self.may(p, u.owner) && u.in_u == 0 && !u.rout)); let (k, (x, y)) = if self.begun == 0 { if matches!(k, Ok_::Attack | Ok_::AttackB | Ok_::Ground | Ok_::Bridge | Ok_::Smoke | Ok_::Retreat) || self.building(id).is_some_and(|b| k == Ok_::Garrison && self.zone(p, b.x, b.y) != (b.x, b.y)) { return; } (if matches!(k, Ok_::AMove | Ok_::Patrol) { Ok_::Move } else { k }, self.zone(p, x, y)) } else { (k, (x, y)) }; self.order(&units, k, lim(x, self.w), lim(y, self.h), id, queue, form, face); }
            Cmd::Mute { units, on } => for u in units { if self.get(u).is_some_and(|u| self.may(p, u.owner)) { let u = self.get_mut(u).unwrap(); u.mute = on; u.tgt = 0; } },
            Cmd::Stop { units } => for u in units { if self.get(u).is_some_and(|u| self.may(p, u.owner) && !u.rout) { let u = self.get_mut(u).unwrap(); u.q.clear(); u.tgt = 0; } },
            Cmd::Produce { b, kind } => { let Some(d) = rules().units.get(kind as usize) else { return }; let ok = self.building(b).is_some_and(|b| self.may(p, b.owner) && !b.down && b.done >= b.need && b.queue.len() < 8 && (rules().buildings[b.def as usize].id == d.at || b.def == 0 && d.class.foot() && kind < 2)); let pl = &self.players[p as usize]; if ok && pl.pop + d.squad > pl.popmax { self.ev.push(Ev::Msg { p, k: 1 }); return; } if ok && pay(self, d.cost) { self.buildings[b as usize - 1].queue.push(kind); } }
            Cmd::Cancel { b } => if !self.building(b).is_some_and(|b| self.may(p, b.owner)) {} else if let Some(q) = self.buildings.get_mut(b.wrapping_sub(1) as usize) { if let Some(k) = q.queue.pop() { if q.queue.is_empty() { q.prog = 0; } let c = unit(k).cost; let r = &mut self.players[p as usize].res; r[0] += c[0] * 10; r[1] += c[1] * 10; } },
            Cmd::Rally { b, x, y } => { let (x, y) = (lim(x, self.w), lim(y, self.h)); if self.building(b).is_some_and(|b| self.may(p, b.owner)) { let q = &mut self.buildings[b as usize - 1]; q.rally = Some((x, y)); } }
            Cmd::Build { def, x, y, rot } => { let Some(d) = rules().buildings.get(def as usize) else { return }; if self.has_econ() && !(self.setup.mode == MODE_WAVES && self.team(p) != 0) && self.can_place(def, x, y, rot, p) && pay(self, d.cost) { self.place(def, x, y, rot, p, false); } else { self.ev.push(Ev::Msg { p, k: 2 }); } }
            Cmd::Defense { k, x, y, rot } => { let Some(d) = rules().defenses.get(k as usize) else { return }; let (x, y) = (lim(x, self.w), lim(y, self.h)); let kit = self.players[p as usize].kit > 0; if self.can_defend(x, y, p) && (kit || self.has_econ() && pay(self, d.cost)) { if kit { self.players[p as usize].kit -= 1; } self.add_prop(if k == 0 { o::WIRE } else { o::SANDBAG }, x, y, rot); let i = self.props.len() - 1; self.mark_prop(i); self.renav_at(x, y, 2 * M); self.ev.push(Ev::Obj { k: 0 }); } else { self.ev.push(Ev::Msg { p, k: 2 }); } }
            Cmd::Air { x, y, dir } => { let a = &rules().airstrike; let pl = &self.players[p as usize]; if self.begun == 0 || self.tick < pl.air_at.max(self.begun + 600) || !self.has_econ() && pl.air_left <= 0 { self.ev.push(Ev::Msg { p, k: 3 }); return; } if !self.has_econ() || pay(self, a.cost) { let pl = &mut self.players[p as usize]; pl.air_left -= 1; pl.air_at = self.tick + a.cooldown; self.strike(p, lim(x, self.w), lim(y, self.h), dir); } }
            Cmd::Eject { id } => { if id < 65536 { let l = self.buildings.get(id.wrapping_sub(1) as usize).map(|b| b.inside.clone()).unwrap_or_default(); for u in l { if self.get(u).is_some_and(|u| self.may(p, u.owner)) { self.leave(u); } } } else if self.get(id).is_some_and(|u| self.may(p, u.owner)) { self.unload(id); } }
            Cmd::Surrender => { let ally = (0..self.players.len() as u8).find(|&q| q != p && self.players[q as usize].alive && self.team(q) == self.team(p)); if let Some(q) = ally { let l = self.units.iter().filter(|u| u.alive && u.owner == p).map(|u| u.id).collect(); self.apply(p, Cmd::GiveUnits { units: l, to: q }); } self.defeat(p); }
            Cmd::Place { units } => if self.begun == 0 { for (id, x, y, dir) in units.into_iter().take(4096) {
                let Some(u) = self.get(id).filter(|u| self.may(p, u.owner) && u.in_u == 0) else { continue }; let d = unit(u.kind); let cl = ci(d.class); let o = u.owner; self.leave(id); let (lx, ly) = (lim(x, self.w), lim(y, self.h));
                let (x, y) = if d.class.air() { self.zone(o, lx, ly) } else if d.class.boat() { self.nav.snap(4, lx, ly) } else { let q = self.zone(o, lx, ly); self.nav.snap(cl, q.0, q.1) };
                let st = self.start_of(o);
                let ok = if d.class.boat() { self.nav.free(4, x, y) && d2(x, y, st.0, st.1) < (self.zone_r() as i64 * 2).pow(2) } else { self.zone(o, x, y) == (x, y) };
                if ok { let u = self.get_mut(id).unwrap(); (u.x, u.y, u.wx, u.wy, u.dir, u.tdir, u.wt, u.spd) = (x, y, x, y, dir, dir, 0, 0); u.q.clear(); }
            } },
            Cmd::ToAi => self.players[p as usize].ai = LEVEL, Cmd::Back => self.players[p as usize].ai = 0, Cmd::Ready { on } => if self.begun == 0 { self.players[p as usize].ready = on; if on && self.limit == 0 { self.limit = self.tick + if self.setup.players.iter().any(|s| s.army == RECRUIT) { 3600 } else { 2400 }; } },
            Cmd::Recruit { .. } | Cmd::Dismiss { .. } | Cmd::Muster { .. } if self.begun > 0 || !self.recruits(p) => {}
            Cmd::Recruit { kind, n } => if (kind as usize) < rules().units.len() { for _ in 0..n.min(20) { if !self.recruit(p, kind) { self.ev.push(Ev::Msg { p, k: 6 }); break; } } },
            Cmd::Dismiss { units } => self.dismiss(p, &units[..units.len().min(4096)]), Cmd::Muster { army } => self.muster(p, army),
            Cmd::Magic { units, x, y } => if self.begun > 0 { let (tx, ty) = (lim(x, self.w), lim(y, self.h)); for id in units.into_iter().take(64) { if self.get(id).is_some_and(|u| self.may(p, u.owner) && u.in_u == 0 && !u.rout) { self.cast_magic(id, tx, ty); } } },
            Cmd::Give { to, res } => if to != p && self.players.get(to as usize).is_some_and(|q| q.alive) && self.team(to) == self.team(p) { for i in 0..2 { let v = (res[i].clamp(0, 100000) * 10).min(self.players[p as usize].res[i]); self.players[p as usize].res[i] -= v; self.players[to as usize].res[i] += v; } },
            Cmd::GiveUnits { units, to } => if to != p && self.players.get(to as usize).is_some_and(|q| q.alive) && self.team(to) == self.team(p) { for id in units { let Some(u) = self.get_mut(id).filter(|u| u.owner == p) else { continue }; u.owner = to; let (b, l) = (u.in_b, u.cargo.clone()); self.players[p as usize].pop -= 1; self.players[to as usize].pop += 1; if b != 0 { self.buildings[b as usize - 1].owner = to; } self.apply(p, Cmd::GiveUnits { units: l, to }); } },
            Cmd::Detonate => for c in &mut self.charges { if c.owner == p { c.at = c.at.min(self.tick); } },
        }
    }
    pub fn strike(&mut self, p: u8, x: i32, y: i32, dir: u16) { self.strikes.push(Strike { x, y, dir, at: self.tick + rules().airstrike.delay, owner: p, n: 0, hp: 170 }); self.ev.push(Ev::Plane { x, y, dir }); }
    /// Un joueur dirige ses unités, et celles de ses alliés si le partage est actif.
    pub fn may(&self, p: u8, owner: u8) -> bool { p == owner || self.setup.share & 1 > 0 && owner != NONE && self.team(p) == self.team(owner) }
    /// Joueurs dont les réserves sont communes à celles de `p`, lui en tête.
    pub fn purse(&self, p: u8) -> Vec<usize> { let mut v = vec![p as usize]; if self.setup.share & 2 > 0 { v.extend((0..self.players.len()).filter(|&q| q != p as usize && self.players[q].alive && self.team(q as u8) == self.team(p))); } v }
    pub fn funds(&self, p: u8) -> [i32; 2] { let l = self.purse(p); [0, 1].map(|i| l.iter().map(|&q| self.players[q].res[i]).sum()) }
    fn pay(&mut self, p: u8, c: [i32; 2]) -> bool { let f = self.funds(p); if (0..2).any(|i| f[i] < c[i] * 10) { return false; } for i in 0..2 { let mut left = c[i] * 10; for q in self.purse(p) { let r = &mut self.players[q].res[i]; let v = left.min((*r).max(0)); *r -= v; left -= v; } } true }
    pub fn start_of(&self, p: u8) -> (i32, i32) { let s = self.setup.players.get(p as usize).and_then(|s| self.map.starts.get(s.start as usize)).copied().unwrap_or((self.w * 50, self.h * 50)); (cm(s.0), cm(s.1)) }
    /// Rayon maximal de la zone de déploiement.
    pub fn zone_r(&self) -> i32 { (48 + isqrt(self.setup.size as i64 * 14) as i32) * M }
    /// Étendue de la zone vers un cap : agrandie sur les flancs/arrière, tout en gardant un large no man's land face aux ennemis.
    pub fn zone_edge(&self, p: u8, a: u16) -> i32 {
        let o = self.start_of(p); let foes: Vec<_> = (0..self.players.len() as u8).filter(|&q| self.foe(p, q)).map(|q| self.start_of(q)).collect(); let (mut lo, mut hi) = (0, self.zone_r());
        while hi - lo > M / 4 { let r = (lo + hi) / 2; let d = polar(a, r); if foes.iter().all(|e| { let d0 = dist(o.0, o.1, e.0, e.1); let keep = (d0 * 3 / 10).max(36 * M).min(d0 * 4 / 5); dist(o.0 + d.0, o.1 + d.1, e.0, e.1) - r >= keep }) { lo = r; } else { hi = r; } } lo
    }
    fn zone(&self, p: u8, x: i32, y: i32) -> (i32, i32) { let a = self.start_of(p); let h = heading(x - a.0, y - a.1); let r = self.zone_edge(p, h); if dist(a.0, a.1, x, y) <= r { (x, y) } else { let q = polar(h, r - M); (a.0 + q.0, a.1 + q.1) } }
    pub fn order(&mut self, ids: &[u32], k: Ok_, x: i32, y: i32, id: u32, queue: bool, form: u8, face: Option<u16>) {
        // Fumigènes : deux hommes par escouade, écrans côte à côte.
        let keep: Vec<u32>; let ids = if k == Ok_::Smoke { let mut c = std::collections::BTreeMap::new(); keep = ids.iter().copied().filter(|&i| { let u = self.get(i).unwrap(); u.smk > 0 && { let n = c.entry(u.squad).or_insert(0); *n += 1; *n < 3 } }).take(8).collect(); &keep[..] } else { ids };
        if ids.is_empty() { return; } let (x, y) = if k == Ok_::Retreat { self.haven(self.get(ids[0]).unwrap().owner) } else { (x, y) };
        let n = ids.len() as i32; let (mut mx, mut my) = (0i64, 0i64); for &u in ids { let u = self.get(u).unwrap(); mx += u.x as i64; my += u.y as i64; } let (mx, my) = ((mx / n as i64) as i32, (my / n as i64) as i32);
        let dir = face.unwrap_or_else(|| if d2(mx, my, x, y) < (M as i64).pow(2) { self.get(ids[0]).unwrap().dir } else { heading(x - mx, y - my) }); let r = dir.wrapping_add(16384); let posn = matches!(k, Ok_::Move | Ok_::AMove | Ok_::Patrol | Ok_::Hold | Ok_::Mine | Ok_::Dig | Ok_::Retreat); let bound = self.begun == 0;
        // Emplacements triés par profondeur puis largeur pour limiter les croisements.
        let mut v: Vec<(i32, i32, u32)> = ids.iter().map(|&i| { let u = self.get(i).unwrap(); let (dx, dy) = ((u.x - mx) as i64, (u.y - my) as i64); let rank = match (unit(u.kind).class, unit(u.kind).crew) { (Class::Track, _) => 0, (Class::Foot, 0) => 1, (Class::Horse, _) => 2, (Class::Wheel, _) => 3, (Class::Foot, _) => 4, _ => 5 }; (((dx * sin(r) as i64 + dy * cos(r) as i64) >> 14) as i32, rank, i) }).collect();
        v.sort_by_key(|a| (a.1, a.0, a.2)); let mut slots = vec![]; let (mut i, mut depth) = (0usize, 0i32);
        while i < v.len() { let rk = v[i].1; let sp = match rk { 0 | 3 => 520, 2 => 260, 4 => 320, 5 => 480, _ if k == Ok_::Mine => 350, _ if k == Ok_::Dig => 200, _ => 170 }; let cnt = v[i..].iter().take_while(|a| a.1 == rk).count() as i32;
            let cols = match form { 1 => cnt.min(40), 2 => if cnt <= 6 { 1 } else { 2 }, 3 => cnt.min(40), _ => (isqrt(cnt as i64) as i32).max(1) };
            let sp_x = if form == 1 { sp * 5 / 4 } else { sp };
            let mut left = cnt;
            while left > 0 { let c = left.min(cols); let s = i + (cnt - left) as usize; let mut row: Vec<_> = v[s..s + c as usize].to_vec(); row.sort_by_key(|a| (a.0, a.2));
                for (j, a) in row.iter().enumerate() {
                    let lat = j as i32 * sp_x - (c - 1) * sp_x / 2;
                    let back = if form == 3 { depth + (lat.abs() * 3 / 4) } else { depth };
                    slots.push((a.2, cm(lat), cm(-back)));
                }
                left -= c; depth += if form == 2 { sp * 6 / 5 } else { sp }; }
            i += cnt as usize; }
        let off = cm(depth / 2 - 75); if k == Ok_::Smoke { for (j, s) in slots.iter_mut().enumerate() { s.1 = (j as i32 * 2 - n + 1) * PUFF * 2 / 3; s.2 = -off; } }
        for (uid, a, b) in slots {
            let ud = unit(self.get(uid).unwrap().kind); let cl = ci(ud.class);
            let (sx, sy) = if (posn || k == Ok_::Smoke) && n > 1 { let (p, q) = (polar(r, a), polar(dir, b + off)); (x + p.0 + q.0, y + p.1 + q.1) } else { (x, y) };
            let (sx, sy) = if bound && posn && !ud.class.boat() { self.zone(self.get(uid).unwrap().owner, sx, sy) } else { (sx, sy) };
            let (sx, sy) = if posn && !ud.class.air() { self.nav.snap(cl, sx, sy) } else { (sx.clamp(2 * M, (self.w - 2) * M), sy.clamp(2 * M, (self.h - 2) * M)) };
            let g = if ud.class.air() { (x.clamp(2 * M, (self.w - 2) * M), y.clamp(2 * M, (self.h - 2) * M)) } else { self.nav.snap(cl, x, y) };
            let was = self.get(uid).unwrap().in_b; if was != 0 && !(k == Ok_::Garrison && id == was) && !matches!(k, Ok_::Attack | Ok_::AttackB | Ok_::Ground | Ok_::Idle) { self.leave(uid); }
            let u = self.get_mut(uid).unwrap(); let old = (u.x, u.y); if !queue { u.q.clear(); u.tgt = 0; u.work = 0; } u.wt = 0; u.stuck = 0; let od = Order { k, x: sx, y: sy, gx: g.0, gy: g.1, id: if k == Ok_::Dig { dir as u32 } else { id } }; if k == Ok_::Idle { continue; } if u.q.len() < 16 { u.q.push(od); if k == Ok_::Patrol { let s = if ud.class.air() { old } else { self.nav.snap(cl, old.0, old.1) }; let idx=self.unit_index(uid); self.units[idx].q.push(Order { k, x: s.0, y: s.1, gx: s.0, gy: s.1, id: 0 }); } }
        }
    }
    /// Point de repli d'un joueur : son quartier général, sinon son départ.
    pub fn haven(&self, p: u8) -> (i32, i32) { self.buildings.iter().find(|b| b.owner == p && b.def == 0 && !b.down).map_or_else(|| self.start_of(p), |b| (b.x, b.y)) }
    pub fn leave(&mut self, id: u32) { let Some(b) = self.get(id).map(|u| u.in_b) else { return }; if b == 0 { return; } let bl = &mut self.buildings[b as usize - 1]; bl.inside.retain(|&u| u != id); if bl.inside.is_empty() && bl.def == 255 { bl.owner = 255; } let (dx, dy) = bl.exit(140); let j = self.rng.range(-M, M); let p = self.nav.snap(0, dx + j, dy + j / 2); let u = self.get_mut(id).unwrap(); u.in_b = 0; u.post = 0; u.x = p.0; u.y = p.1; u.px = p.0; u.py = p.1; }
    fn unload(&mut self, id: u32) {
        let Some(u) = self.get(id) else { return }; let (l, x, y, d, boat) = (u.cargo.clone(), u.x, u.y, u.dir, unit(u.kind).class.boat()); self.get_mut(id).unwrap().cargo.clear();
        for (i, c) in l.iter().enumerate() {
            let p = if boat {
                let mut shore = self.nav.snap(0, x, y);
                for ang in [0u16, 16384, 49152, 32768] { let (dx, dy) = polar(d.wrapping_add(ang), 4 * M + (i as i32 / 3) * M); let q = self.nav.snap(0, x + dx, y + dy); if d2(x, y, q.0, q.1) < d2(x, y, shore.0, shore.1) { shore = q; } }
                shore
            } else {
                let (a, b) = (polar(d.wrapping_add(32768), 3 * M + (i as i32 / 3) * M), polar(d.wrapping_add(16384), (i as i32 % 3 - 1) * M)); self.nav.snap(0, x + a.0 + b.0, y + a.1 + b.1)
            };
            if let Some(u) = self.get_mut(*c) { u.in_u = 0; u.x = p.0; u.y = p.1; u.px = p.0; u.py = p.1; u.q.clear(); }
        }
    }
    // ---------------------------------------------------------------- boucle
    pub fn step(&mut self, cmds: &[(u8, Cmd)]) { self.step_observed(cmds, |_| {}); }
    /// Le banc mesure les phases depuis l’extérieur. Aucune horloge dans les règles.
    pub fn step_observed(&mut self, cmds: &[(u8, Cmd)], mut done: impl FnMut(usize)) {
        self.ev.clear(); self.tick += 1;
        for (p, c) in std::mem::take(&mut self.ai_cmds) { self.apply(p, c); }
        for (p, c) in cmds { self.apply(*p, c.clone()); }
        for u in &mut self.units { u.px = u.x; u.py = u.y; u.pdir = u.dir; u.ptdir = u.tdir; }
        self.index();
        if self.setup.mode==MASS && self.tick%20==1 { mass::pursue(self); }
        done(0);
        for i in 0..self.units.len() { if self.units[i].alive { self.tick_unit(i); } }
        done(1);
        self.tick_shells(); self.tick_strikes(); self.tick_mines(); self.tick_charges(); self.tick_falls(); if self.tick % 20 == 7 { self.tick_fires(); } self.apply_hits();
        if self.tick % 2 == 0 { self.tick_buildings(); }
        done(2);
        if self.tick % 10 == 0 { self.tick_zones(); self.tick_modes(); self.vision(); }
        done(3);
        if self.tick % 20 == 0 { self.check_end(); }
        if self.begun == 0 { let l: Vec<bool> = self.players.iter().filter(|p| p.alive && p.ai == 0).map(|p| p.ready).collect(); if l.iter().all(|r| *r) || self.limit > 0 && self.tick >= self.limit { self.open(); } }
        else if self.winner == NONE { for p in 0..self.players.len() as u8 { if self.players[p as usize].ai > 0 && self.players[p as usize].alive { crate::ai::think(self, p); } } }
    }
    fn index(&mut self) {
        let (gw, gh) = (self.w / 4 + 1, self.h / 4 + 1); let n = (gw * gh) as usize; let mut c = vec![0u32; n + 1]; let key = |u: &Unit| ((u.y / G).clamp(0, gh - 1) * gw + (u.x / G).clamp(0, gw - 1)) as usize;
        for u in &self.units { if u.alive && u.in_u == 0 { c[key(u) + 1] += 1; } } for i in 0..n { c[i + 1] += c[i]; } self.gi.clear(); self.gi.resize(c[n] as usize, 0); let mut f = c.clone();
        for (i, u) in self.units.iter().enumerate() { if u.alive && u.in_u == 0 { let k = key(u); self.gi[f[k] as usize] = i as u32; f[k] += 1; } } self.gs = c;
        let bw = gw / B + 1; self.gt.clear(); self.gt.resize((bw * (gh / B + 1)) as usize, 0); for u in &self.units { if u.alive && u.in_u == 0 { let c = (((u.y / G).clamp(0, gh - 1) / B) * bw + (u.x / G).clamp(0, gw - 1) / B) as usize; self.gt[c] |= 1 << (self.team(u.owner) & 7); } }
    }
    pub fn near(&self, x: i32, y: i32, r: i32, mut f: impl FnMut(usize, &Unit, i64)) {
        let (gw, gh) = (self.w / 4 + 1, self.h / 4 + 1); if self.gs.len() < (gw * gh) as usize { return; } let r2 = (r as i64).pow(2);
        for cy in ((y - r) / G).max(0)..=((y + r) / G).min(gh - 1) { for cx in ((x - r) / G).max(0)..=((x + r) / G).min(gw - 1) { let k = (cy * gw + cx) as usize; for j in self.gs[k]..self.gs[k + 1] { let i = self.gi[j as usize] as usize; let u = &self.units[i]; if u.alive { let d = d2(x, y, u.x, u.y); if d <= r2 { f(i, u, d); } } } } }
    }
    pub fn team(&self, p: u8) -> u8 { self.players.get(p as usize).map_or(NONE, |p| p.team) }
    pub fn foe(&self, a: u8, b: u8) -> bool { a != b && a != NONE && b != NONE && self.team(a) != self.team(b) }
    pub fn seen(&self, team: u8, x: i32, y: i32) -> bool { !self.setup.fog || self.vis[team as usize & 7][((y / G).clamp(0, self.h / 4) * (self.w / 4 + 1) + (x / G).clamp(0, self.w / 4)) as usize] == 2 }
    /// L'unité `u` est-elle repérée par le camp `team` ?
    pub fn spots(&self, team: u8, u: &Unit) -> bool { self.team(u.owner) == team || u.stealth <= self.tick && (!self.setup.fog || u.spot >> (team & 7) & 1 > 0) }
    fn vision(&mut self) {
        let t = self.tick; self.smokes.retain(|s| s.end > t); if !self.setup.fog { return; } let gw = self.w / 4 + 1; let gh = self.h / 4 + 1; for v in &mut self.vis { for c in v.iter_mut() { *c = (*c).min(1); } }
        let mut fume = vec![false; if self.smokes.is_empty() { 0 } else { (gw * gh) as usize }]; for s in &self.smokes { let q = PUFF / G + 1; for y in (s.y / G - q).max(0)..=(s.y / G + q).min(gh - 1) { for x in (s.x / G - q).max(0)..=(s.x / G + q).min(gw - 1) { if d2(x * G + G / 2, y * G + G / 2, s.x, s.y) < (PUFF as i64).pow(2) { fume[(y * gw + x) as usize] = true; } } } }
        // Observateurs regroupés par maille de 8 m : le plus élevé, par maille, par camp et par bâtiment.
        let mut src: Vec<(u8, i32, i32, u32, i32, i32)> = self.units.iter().filter(|u| u.alive && u.in_u == 0).map(|u| (self.team(u.owner), u.x / G / 2, u.y / G / 2, u.in_b, -(unit(u.kind).sight + self.high(u) / 40) / 4, self.eye(u))).collect(); src.extend(self.buildings.iter().filter(|b| b.def != 255 && !b.down).map(|b| (self.team(b.owner), b.x / G / 2, b.y / G / 2, b.id, -11, self.bz(b) + b.height_cm()))); /* sans troupe, celui qui recrute voit sa zone */ if self.begun == 0 { src.extend((0..self.players.len() as u8).filter(|&p| self.recruits(p)).map(|p| { let (x, y) = self.start_of(p); (self.team(p), x / G / 2, y / G / 2, 0, -14, self.z(x, y) + 300) })); } src.sort_unstable(); src.dedup_by(|a, b| { let q = (a.0, a.1, a.2, a.3) == (b.0, b.1, b.2, b.3); if q { b.5 = b.5.max(a.5); } q });
        for (t, cx, cy, own, r, eye) in src { let (cx, cy, r) = ((cx * 2 + 1).min(gw - 1), (cy * 2 + 1).min(gh - 1), -r); let v = &mut self.vis[t as usize & 7]; for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] { let (x, y) = (cx + dx, cy + dy); if x >= 0 && y >= 0 && x < gw && y < gh { v[(y * gw + x) as usize] = 2; } }
            for q in 0..8 * r { let e = q % (2 * r) - r; let (ex, ey) = match q / (2 * r) { 0 => (e, -r), 1 => (r, e), 2 => (-e, r), _ => (-r, -e) }; let (mut top, mut wood) = (i32::MIN, 0);
                for i in 1..=r { let (ox, oy) = ((ex * i * 2 + r * ex.signum()) / (2 * r), (ey * i * 2 + r * ey.signum()) / (2 * r)); let (x, y) = (cx + ox, cy + oy); if ox * ox + oy * oy > r * r || x < 0 || y < 0 || x >= gw || y >= gh { break; } let c = (y * gw + x) as usize; let (gz, hz, b, n) = self.block[c]; let (gz, hz) = (gz as i32, if b as u32 == own { gz } else { hz } as i32);
                    if (hz.max(gz + 150) - eye) * 64 / i >= top { v[c] = 2; } top = top.max((hz - eye) * 64 / i); if eye < gz + 700 { wood += n as i32; if wood > WOOD || !fume.is_empty() && fume[c] { break; } } } } }
        // Camouflage : à couvert, immobile et silencieux, on n'est repéré que de près.
        for i in 0..self.units.len() { let u = &self.units[i]; if !u.alive || u.in_u != 0 { continue; } let c = ((u.y / G).clamp(0, gh - 1) * gw + (u.x / G).clamp(0, gw - 1)) as usize; let mut m = (0..8).fold(0u8, |m, q| m | ((self.vis[q][c] == 2) as u8) << q);
            if m != 0 && self.hides(u) { let r = if unit(u.kind).class.vehicle() { 28 } else { 14 } * M; let mut n = 0u8; self.near_foe(self.team(u.owner), u.x, u.y, 2 * r, |q, d| if d < (r as i64).pow(2) || matches!(role(q.kind), k::SNIPER | k::OFFICER | k::SIDECAR | k::CAV_RIFLE | k::RECON) { n |= 1 << (self.team(q.owner) & 7); }); m &= n; } self.units[i].spot = m; }
    }
    /// À couvert, immobile depuis 3 s et sans tir depuis 5 s.
    pub fn hides(&self, u: &Unit) -> bool { !unit(u.kind).class.craft() && u.still > 60 && (u.fire == 0 || self.tick > u.fire + 100) && (u.in_b != 0 || self.block[((u.y / G).clamp(0, self.h / 4) * (self.w / 4 + 1) + (u.x / G).clamp(0, self.w / 4)) as usize].3 > 1 || self.cell(u.x, u.y).is_some_and(|c| self.cover[c] >= TRENCH)) }
    /// Avantage de hauteur (cm) : relief et étage.
    fn high(&self, u: &Unit) -> i32 { (self.eye(u) - 150).clamp(0, 2400) }
    /// Ligne de tir : relief, bâtiments hors `skip`, bois et fumée.
    pub fn los(&self, ax: i32, ay: i32, az: i32, bx: i32, by: i32, bz: i32, skip: [u32; 2]) -> bool {
        let n = (dist(ax, ay, bx, by) + M/2-1) / (M/2); if n <= 1 { return true; } let gw = self.w / 4 + 1; let (mut at, mut wood) = (ay / G * gw + ax / G, 0); let last = by / G * gw + bx / G;
        for s in &self.smokes { let l = (bx - ax) as i64 * (bx - ax) as i64 + (by - ay) as i64 * (by - ay) as i64; let t = (((s.x - ax) as i64 * (bx - ax) as i64 + (s.y - ay) as i64 * (by - ay) as i64) * 1024 / l.max(1)).clamp(0, 1024); if n > 12 && d2(ax + ((bx - ax) as i64 * t / 1024) as i32, ay + ((by - ay) as i64 * t / 1024) as i32, s.x, s.y) < (PUFF as i64 * 4 / 5).pow(2) && az + ((bz - az) as i64 * t / 1024) as i32 <= self.z(s.x, s.y) + 700 { return false; } }
        for i in 1..n { let x = ax + ((bx - ax) as i64 * i as i64 / n as i64) as i32; let y = ay + ((by - ay) as i64 * i as i64 / n as i64) as i32; let z = az + (bz - az) * i / n; let Some(c) = self.cell(x, y) else { return false }; let q = y / G * gw + x / G; if q != at { at = q; let k = self.block[q as usize]; if q != last && k.3 > 0 && z < k.0 as i32 + 600 { wood += k.3 as i32; if wood > WOOD { return false; } } } if self.blocked(c,x,y,z,skip) { return false; } }
        true
    }
    /// Un empilement passe-t-il devant ce point, à l'altitude `z` ?
    fn screened(&self, c: usize, x: i32, y: i32, z: i32) -> bool { let p = self.pcell[c]; p > 0 && { let prop = &self.props[p as usize - 1]; let h = prop.screen().max(if prop.k == o::FENCE {0} else {o::tall(prop.k)}); h > 0 && z < self.z(x, y) + h } }
    /// Un homme posté ne tire, et n'est visé, que devant sa façade.
    fn faces(&self, u: &Unit, x: i32, y: i32) -> bool { u.in_b == 0 || u.post > 0 && adiff(self.buildings[u.in_b as usize - 1].post_dir(u.post as usize - 1), heading(x - u.x, y - u.y)) < 13800 }
    pub fn sees(&self, u: &Unit, t: &Unit) -> bool { u.in_b != 0 && u.in_b == t.in_b || self.faces(u, t.x, t.y) && self.faces(t, u.x, u.y) && self.los(u.x, u.y, self.eye(u), t.x, t.y, self.eye(t), [u.in_b, t.in_b]) }
    pub fn cover_of(&self, u: &Unit) -> i32 { self.cover_from(u,u.x,u.y) }
    fn cover_from(&self, u: &Unit, x:i32,y:i32) -> i32 {
        if u.in_b != 0 { return if u.post == 0 { 97 } else {
            let b=&self.buildings[u.in_b as usize-1];
            if b.shape==4 || b.tower_post(u.post as usize-1) {94}
            else if wall_hp(b.skin)<500 {78} else {88}
        }; } let d = unit(u.kind); if !d.class.foot() { return if d.class == Class::Gun { 20 } else { 0 }; } if self.wet(u) { return 0; } let mut c = 0; let (cx, cy) = (u.x.div_euclid(M), u.y.div_euclid(M));
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { if let Some(i) = self.cell((cx + dx) * M, (cy + dy) * M) { if self.pcell[i] > 0 && {
                let p=&self.props[self.pcell[i] as usize-1];
                let (a,b)=((p.x-u.x) as i64,(p.y-u.y) as i64);
                let (vx,vy)=((x-u.x) as i64,(y-u.y) as i64);
                (vx==0 && vy==0) || (a==0 && b==0) || a*vx+b*vy > (a*vy-b*vx).abs()
            } { c = c.max(match self.props[self.pcell[i] as usize - 1].k { o::SANDBAG => 58, o::WALL | o::BOULDER => 52, o::LOGS | o::PLANKS | o::COAL | o::CASTINGS | o::CARGO => 50, o::CRANE | o::LIGHTHOUSE => 48, o::HAY | o::CART | o::BOLLARD => 36, o::STALL => 18, o::FENCE => 12, _ => 0 }); } if dx == 0 && dy == 0 { c = c.max(self.cover[i] as i32); if self.tcell[i] > 0 { c = c.max(32); } if self.map.ground[i] == g::ROCK { c = c.max(26); } } } }
        if u.still > 40 { c += 8; }
        c += match self.stance(u) { 0..=60 => 24, 61..=110 => 12, _ => 0 }; c.min(80)
    }
    pub fn weapon_for(&self, u: &Unit, t: &Unit, d: i32) -> Option<usize> {
        let (df, dt) = (unit(u.kind), unit(t.kind));
        if dt.class.air() && !df.class.air() && df.aa == 0 { return None; }
        let mut b = None; let mut bs = 0;
        for (i, w) in df.w.iter().enumerate() {
            if dt.class.air() && (w.arc || w.splash > 0 || matches!(w.k, Wk::Sabre | Wk::Flame)) { continue; }
            let rng = if dt.class.air() && df.aa > 0 { cm(w.range).max(cm(df.aa_range)) } else { cm(w.range) };
            if d > rng + if w.k == Wk::Sabre { cm(dt.radius) } else { 0 } || d < cm(w.min) { continue; }
            let power = Self::effective(w,t,u.x,u.y);
            if power == 0 { continue; }
            let mut e = (power * 100 * w.acc * 8 / w.reload.max(1) as i32).max(1);
            if w.splash > 0 && !dt.class.vehicle() { e = e * 3 / 2; }
            if (dt.class.vehicle() || dt.class.boat()) && w.splash > 0 { e *= 3; }
            if u.cool[i] > 0 && w.reload > 20 { e = e * 2 / 3; }
            if e > bs { bs = e; b = Some(i); }
        }
        b
    }
    /// Tir courbe : passe au-dessus des obstacles.
    fn lobs(&self, u: &Unit, t: &Unit, d: i32) -> bool { u.in_b == 0 && self.weapon_for(u, t, d).is_some_and(|i| unit(u.kind).w[i].arc) }
    pub fn reach(u: &Unit) -> i32 { let d = unit(u.kind); d.w.iter().map(|w| cm(w.range)).max().unwrap_or(0).max(if d.aa > 0 { cm(d.aa_range) } else { 0 }) }
    /// Voisins ennemis : les mailles grossières sans ennemi sont sautées.
    fn near_foe(&self, team: u8, x: i32, y: i32, r: i32, mut f: impl FnMut(&Unit, i64)) {
        let (gw, gh) = (self.w / 4 + 1, self.h / 4 + 1); let bw = gw / B + 1; let r2 = (r as i64).pow(2); let mask = !(1u8 << (team & 7)); let (x0, x1, y0, y1) = (((x - r) / G).max(0), ((x + r) / G).min(gw - 1), ((y - r) / G).max(0), ((y + r) / G).min(gh - 1));
        for by in y0 / B..=y1 / B { for bx in x0 / B..=x1 / B { if self.gt[(by * bw + bx) as usize] & mask == 0 { continue; } for cy in y0.max(by * B)..=y1.min(by * B + B - 1) { for cx in x0.max(bx * B)..=x1.min(bx * B + B - 1) { let k = (cy * gw + cx) as usize; for j in self.gs[k]..self.gs[k + 1] { let u = &self.units[self.gi[j as usize] as usize]; if u.alive && self.team(u.owner) != team { let d = d2(x, y, u.x, u.y); if d <= r2 { f(u, d); } } } } } } }
    }
    /// Meilleure cible, sinon la meilleure des cibles masquées ; `any` : ignore l'orientation du poste de tir.
    fn acquire(&self, u: &Unit, r: i32, any: bool) -> (u32, u32) {
        let team = self.team(u.owner); let du = unit(u.kind); let mut best: Vec<(i64, u32)> = vec![]; let melee = du.w.first().is_some_and(|w| w.k == Wk::Sabre); let pen = du.w.iter().map(|w| w.pen).max().unwrap_or(0); let reach = Self::reach(u);
        self.near_foe(team, u.x, u.y, r, |t, d| {
            if !self.spots(team, t) { return; } let td = unit(t.kind); let ds = isqrt(d) as i32;
            if td.class.air() && !du.class.air() && du.aa == 0 { return; }
            let mut s = d / 1024;
            if td.armor > pen * 2 { s = s * 6 + (1 << 22); }
            if u.kind == k::ATGUN && !(td.class.vehicle() || td.class.boat()) { if ds > 30 * M { return; } s = s * 4 + (1 << 21); }
            if matches!(role(u.kind), k::FLAK | k::FIGHTER) && td.class.air() { s /= 4; }
            if u.kind == k::SNIPER && (td.crew > 0 || matches!(t.kind, k::OFFICER | k::MEDIC | k::SNIPER | k::FLAMER)) { s /= 3; }
            if melee && (t.in_b != 0 || td.armor > 20 || td.class.craft()) { return; }
            if td.w.is_empty() { s *= 2; }
            if t.in_b != 0 { s = s * 3 / 2; }
            if r <= reach && self.weapon_for(u, t, ds).is_none() { return; }
            if t.id == u.tgt { s = s * 2 / 3; }
            best.push((s, t.id));
        });
        // L’ordre total (score, identifiant) tranche aussi les égalités. Le tri
        // complet n’est utile que si la première cible est masquée.
        let Some(&(_, first)) = best.iter().min() else { return (0, 0) };
        let visible = |id| {
            let t = self.get(id).unwrap();
            melee || any || self.lobs(u, t, dist(u.x, u.y, t.x, t.y)) || self.sees(u, t)
        };
        if visible(first) { return (first, first); }
        best.sort_unstable();
        let step = (best.len().saturating_sub(8) / 12).max(1);
        let mut rest = best.iter().take(8).skip(1).chain(best.iter().skip(8).step_by(step));
        (rest.find(|&&(_, id)| visible(id)).map_or(0, |a| a.1), first)
    }
    /// Altitude du rez-de-chaussée, cm.
    pub fn bz(&self, b: &Building) -> i32 { b.free.as_ref().map_or_else(|| self.z(b.x, b.y), |p| p.z as i32) }
    pub fn eye(&self, u: &Unit) -> i32 {
        if u.in_b != 0 { let b = &self.buildings[u.in_b as usize - 1]; return self.bz(b) + if u.post > 0 { b.elems[u.post as usize - 1].f as i32 * b.fh() } else { 0 } + 150; }
        let d = unit(u.kind);
        if d.class.air() { return self.unit_z(u); }
        if d.class.boat() { return self.map.water_at(u.x, u.y) + 180; }
        self.foot_z(u.x, u.y) + if d.class == Class::Foot { self.stance(u) } else { 220 }
    }
    // ---------------------------------------------------------------- garnisons
    /// Ouverture libre la plus haute et la plus proche, tournée vers `to` si précisé.
    fn free_post(&self, u: &Unit, to: Option<(i32, i32)>, more: u8) -> u16 {
        let b = &self.buildings[u.in_b as usize - 1]; let max = if b.shape > 3 { 2 } else { 1 } + more; let mut n = vec![0u8; b.elems.len()]; for i in &b.inside { if *i != u.id { if let Some(q) = self.get(*i) { if q.post > 0 { n[q.post as usize - 1] += 1; } } } }
        (0..b.elems.len()).filter(|&i| n[i] < max && b.post_ok(i)).filter_map(|i| { let p = b.post_pos(i); let s = match to { Some(t) => { let a = adiff(b.post_dir(i), heading(t.0 - p.0, t.1 - p.1)); if a > 12500 { return None; } a as i32 / 64 } None => 0 }; Some((s + dist(u.x, u.y, p.0, p.1) / 16 - b.elems[i].f as i32 * 90, i)) }).min().map_or(0, |a| a.1 as u16 + 1)
    }
    fn take_post(&self, u: &mut Unit, p: u16) { u.post = p; let b = &self.buildings[u.in_b as usize - 1]; (u.x, u.y) = if p > 0 { u.dir = b.post_dir(p as usize - 1); b.post_pos(p as usize - 1) } else { (b.x, b.y) }; u.px = u.x; u.py = u.y; u.still = 0; u.wt = self.tick + 40; }
    /// Change d'ouverture : la sienne est détruite, ou l'ennemi se présente ailleurs.
    fn man_post(&mut self, u: &mut Unit) {
        let bad = u.post == 0 || !self.buildings[u.in_b as usize - 1].post_ok(u.post as usize - 1); if !bad && (u.tgt != 0 || u.wt > self.tick || matches!(u.q.first(), Some(o) if matches!(o.k, Ok_::Ground | Ok_::AttackB | Ok_::Attack))) { return; } let t = self.acquire(u, Self::reach(u), true).0; let to = self.get(t).map(|t| (t.x, t.y)); if !bad && to.is_none() { return; }
        let mut p = self.free_post(u, to, 0); if p == 0 && bad { p = self.free_post(u, None, 0); } if p > 0 || bad { self.take_post(u, p); }
    }
    /// Effondrements partiels : chute, blessures, décrochage.
    fn fallout(&mut self, b: u32, p: u8) {
        for id in self.buildings[b as usize - 1].inside.clone() { let Some(mut u) = self.get(id).cloned() else { continue }; if u.post == 0 { continue; } let bl = &self.buildings[b as usize - 1]; let i = u.post as usize - 1; if bl.post_ok(i) { continue; }
            let f = bl.elems[i].f as i32; let v = if bl.fell(i) { self.rng.range(110, 210) + f * 70 } else { self.rng.range(20, 110) }; self.hits.push((id, v, 90, p, true)); let n = self.free_post(&u, None, 0); self.take_post(&mut u, n); let idx=self.unit_index(id); self.units[idx] = u; }
    }
    /// Vol continu d'un aéronef vers `(tx, ty)`, ou en orbite circulaire autour si `orbit`.
    fn fly(&mut self, u: &mut Unit, tx: i32, ty: i32, orbit: bool) {
        let d = unit(u.kind);
        let (gx, gy) = if orbit {
            let a = if dist(u.x, u.y, tx, ty) < 2 * M { u.dir } else { heading(u.x - tx, u.y - ty) };
            let (ox, oy) = polar(a.wrapping_add(10000), 22 * M);
            (tx + ox, ty + oy)
        } else { (tx, ty) };
        let want = heading(gx - u.x, gy - u.y);
        u.dir = turn(u.dir, want, 1150);
        let v = cm(d.speed) / TPS as i32 * if self.begun == 0 { 2 } else { 1 } * if orbit { 80 } else { 100 } / 100;
        let (dx, dy) = polar(u.dir, v);
        u.x = (u.x + dx).clamp(2 * M, (self.w - 2) * M);
        u.y = (u.y + dy).clamp(2 * M, (self.h - 2) * M);
        u.moving = true; u.still = 0;
    }
    /// Déplacement ; vrai à l'arrivée.
    fn go(&mut self, u: &mut Unit, x: i32, y: i32, gx: i32, gy: i32, tol: i32) -> bool {
        if unit(u.kind).class.air() {
            let d = dist(u.x, u.y, x, y);
            if d <= tol.max(8 * M) { u.wx = x; u.wy = y; return true; }
            self.fly(u, x, y, false); return false;
        }
        if self.setup.mode == MASS && self.setup.size!=1 {
            let d = dist(u.x,u.y,x,y);
            if d <= tol { return true; }
            let (wx,wy) = mass::waypoint(self,u,x,y);
            self.drive(u,heading(wx-u.x,wy-u.y),d);
            return false;
        }
        let d = dist(u.x, u.y, x, y); if d <= tol || u.stuck > 60 && d < 9 * M { return true; } if u.stuck > 220 { u.stuck = 0; return true; }
        let cl = ci(unit(u.kind).class);
        if u.wt <= self.tick || d2(u.x, u.y, u.wx, u.wy) < (M as i64 * 5 / 4).pow(2) { let (tx, ty) = if d > 15 * M && d2(x, y, gx, gy) < (40 * M as i64).pow(2) { (gx, gy) } else { (x, y) }; match self.nav.way(cl, u.x, u.y, tx, ty, self.tick) { Some(p) => { u.wx = p.0; u.wy = p.1; } None => return true } u.wt = self.tick + 8 + (u.id % 5); }
        let want = heading(u.wx - u.x, u.wy - u.y); self.drive(u, want, d); false
    }
    fn drive(&mut self, u: &mut Unit, want: u16, left: i32) {
        let d = unit(u.kind); let cl = ci(d.class); let c = self.cell(u.x, u.y).unwrap_or(0); let cost = self.raw[cl][c]; let mut v = cm(d.speed) / TPS as i32 * if self.begun == 0 { 3 } else { 1 };
        v = v * match cost { 0..=4 => 115, 5 | 6 => 100, 7..=8 => 85, 9..=12 => 62, BLOCK => 60, _ => 28 } / 100; let flee = u.rout || u.q.first().is_some_and(|o| o.k == Ok_::Retreat); if flee { v = v * 118 / 100; } else if d.class.foot() { v = v * (100 - u.supp.min(110) * 7 / 10) / 100; if u.led > self.tick { v = v * 108 / 100; } }
        let rate = match d.class { Class::Foot => 5000, Class::Horse => 2200, Class::Wheel => 1000, Class::Track => 700, Class::Gun => 600, Class::Boat => 550, Class::Air => 1150 }; u.dir = turn(u.dir, want, rate); let off = adiff(u.dir, want);
        if d.class.rolls() || d.class.boat() {
            if d.class.rolls() { let (ax, ay) = polar(u.dir, 2 * M); let up = (self.foot_z(u.x + ax, u.y + ay) - self.foot_z(u.x, u.y)) / 2; /* pente en % */ v = v * (100 - up.clamp(-12, 40) * 5 / 4) / 100; }
            let m = if off > 12000 { 0 } else if off > 5000 { v / 3 } else { v }; let m = m.min(left / 6 + 14); u.spd += (m - u.spd).clamp(-4, 2); v = u.spd;
        } else if off > 14000 { v /= 3; }
        let (dx, dy) = polar(u.dir, v);
        if self.setup.mode == MASS {
            u.moving = mass::advance(self,u,dx,dy);
            if u.moving { u.still = 0; }
            return;
        }
        self.shift(u, dx, dy); u.moving = v > 3; u.still = 0;
    }
    fn shift(&mut self, u: &mut Unit, dx: i32, dy: i32) {
        if unit(u.kind).class.air() { u.x = (u.x + dx).clamp(2 * M, (self.w - 2) * M); u.y = (u.y + dy).clamp(2 * M, (self.h - 2) * M); return; }
        let cl = ci(unit(u.kind).class); let cur = self.nav.free(cl, u.x, u.y); let lim = |v: i32, m: i32| v.clamp(M, m * M - M - 1); let (nx, ny) = (lim(u.x + dx, self.w), lim(u.y + dy, self.h)); let (ox, oy) = (u.x, u.y);
        if !cur || self.nav.free(cl, nx, ny) { u.x = nx; u.y = ny; } else if self.nav.free(cl, nx, u.y) { u.x = nx; } else if self.nav.free(cl, u.x, ny) { u.y = ny; }
        if d2(ox, oy, u.x, u.y) * 9 < (dx as i64 * dx as i64 + dy as i64 * dy as i64) { u.stuck += 1; }
    }
    fn tick_unit(&mut self, i: usize) {
        let mut u = std::mem::take(&mut self.units[i]); let d = unit(u.kind); let t = self.tick;
        for w in 0..2 { u.cool[w] = u.cool[w].saturating_sub(if u.haste > t { 2 } else { 1 }); }
        u.magic_cd = u.magic_cd.saturating_sub(1);
        u.supp = (u.supp - 1 - ((t + u.id) % 2) as i32 * if u.led > t { 2 } else { 0 }).max(0); u.moving = false; u.still = u.still.saturating_add(1);
        if u.in_u != 0 { if let Some(c) = self.get(u.in_u) { u.x = c.x; u.y = c.y; } else { u.in_u = 0; } self.units[i] = u; return; }
        if self.begun > 0 && !d.magic.is_empty() && u.magic_cd == 0 && !u.rout && !u.mute && (t + u.id) % 10 == 0 {
            let auto_pos = if u.tgt != 0 { self.get(u.tgt).map(|q| (q.x, q.y)) } else if u.hp < d.hp * 85 / 100 || u.supp > 40 { Some((u.x, u.y)) } else { None };
            if let Some((mx, my)) = auto_pos { self.units[i] = u; self.cast_magic(self.units[i].id, mx, my); u = std::mem::take(&mut self.units[i]); }
        }
        if (d.class.rolls() || d.class.boat()) && u.spd > 0 { u.spd -= 1; }
        if (t + u.id) % 10 == 0 { self.nerve(&mut u); }
        let od = u.q.first().copied().unwrap_or_default(); let mut done = false; let staggered = (t + u.id * 7) % 10 == 0; let reach = Self::reach(&u); let mut hid = 0; let melee = d.w.first().is_some_and(|w| w.k == Wk::Sabre);
        if u.tgt != 0 && self.get(u.tgt).is_none_or(|q| q.in_u != 0 || !self.foe(u.owner, q.owner)) { u.tgt = 0; }
        if staggered && u.in_b != 0 { self.man_post(&mut u); } if staggered && (d.aura > 0 || d.heal > 0) && self.begun > 0 { self.assist(&mut u, od.k); }
        let fighting = self.begun > 0 && !u.mute && !matches!(od.k, Ok_::Attack | Ok_::Garrison | Ok_::Board | Ok_::Bridge | Ok_::Charge | Ok_::Retreat | Ok_::Smoke) && !self.wet(&u); if staggered && fighting && !d.w.is_empty() { let t = self.acquire(&u, if melee { cm(if od.k == Ok_::Move { 300 } else if od.k == Ok_::Hold { 400 } else { 2600 }) } else { reach }, false); (u.tgt, hid) = t; } if !fighting && u.mute && !matches!(od.k, Ok_::Attack | Ok_::Ground | Ok_::AttackB) { u.tgt = 0; }
        // Au repos, une cible à portée mais masquée : quelques pas pour dégager la ligne de tir.
        if hid != 0 && u.tgt == 0 && u.q.is_empty() && u.in_b == 0 && !melee && !d.class.air() && u.still > if d.setup > 0 { 300 } else { 60 } && u.kind != k::SNIPER && self.cover_of(&u) < 50 { let q = self.get(hid).unwrap(); let l = dist(u.x, u.y, q.x, q.y); if l < if d.setup > 0 { reach } else { 45 * M } { let (dx, dy) = polar(heading(q.x - u.x, q.y - u.y), 5 * M); let g = self.nav.snap(ci(d.class), u.x + dx, u.y + dy); u.q.push(Order { k: Ok_::AMove, x: g.0, y: g.1, gx: g.0, gy: g.1, id: 0 }); } }
        match od.k {
            Ok_::Idle | Ok_::Hold => {
                if d.class.air() {
                    if self.begun > 0 {
                        let (ox, oy) = if od.k == Ok_::Hold { (od.x, od.y) } else { (u.wx, u.wy) };
                        if u.tgt != 0 { self.engage(&mut u, true); } else { self.fly(&mut u, ox, oy, true); }
                    }
                } else {
                    let mut m = false; if od.k == Ok_::Hold && !(u.in_b != 0) && u.still < 65535 && u.work == 0 { if self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5) { u.work = 1; } else { m = true; } } if !m { if u.tgt != 0 { self.engage(&mut u, melee && od.k == Ok_::Idle); } else { self.yield_(&mut u); } }
                }
            }
            Ok_::Retreat => done = u.in_b != 0 || self.go(&mut u, od.x, od.y, od.gx, od.gy, 3 * M),
            Ok_::Move => { done = u.in_b != 0 || self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5); if u.tgt != 0 && (u.moving || unit(u.kind).turret) { self.fire(&mut u); } /* à l'arrêt, viser contrarierait le demi-tour */ }
            Ok_::AMove | Ok_::Patrol => if u.tgt != 0 { self.engage(&mut u, true); u.wt = 0; } else if self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5) { done = true; if od.k == Ok_::Patrol && u.q.len() < 16 { u.q.push(od); } },
            Ok_::Attack => if od.id < 65536 { done = true; } else if let Some((x, y, vis)) = self.get(od.id).filter(|q| q.in_u == 0 && self.foe(u.owner, q.owner)).map(|q| (q.x, q.y, self.spots(self.team(u.owner), q))) { if vis { (u.q[0].x, u.q[0].y) = (x, y); u.tgt = od.id; self.engage(&mut u, true); if u.in_b != 0 && u.tgt == 0 { let p = self.free_post(&u, Some((x, y)), 2); if p > 0 { self.take_post(&mut u, p); } } } else { u.tgt = 0; let g = if d.class.air() { (od.x, od.y) } else { self.nav.snap(ci(d.class), od.x, od.y) }; done = u.in_b != 0 || self.go(&mut u, g.0, g.1, g.0, g.1, 3 * M); } } else { done = true; u.tgt = 0; },
            Ok_::AttackB => { let b = self.building(od.id).filter(|b| !b.down && (b.owner == NONE || self.foe(u.owner, b.owner))).map(|b| (b.edge(u.x, u.y), if b.free.is_some() { b.edge(u.x, u.y) } else { (b.x, b.y) })); if let Some(((px, py), (bx, by))) = b { let w = d.w.iter().position(|w| w.splash > 0); let r = if melee { cm(260) } else { w.map_or(reach, |w| cm(d.w[w].range)) * 9 / 10 }; let men = if d.w.is_empty() { done = true; 0 } else if staggered && !melee { let mut l: Vec<(i64, u32)> = self.buildings[od.id as usize - 1].inside.iter().filter_map(|&i| self.get(i)).filter(|q| self.foe(u.owner, q.owner) && dist(u.x, u.y, q.x, q.y) < reach && self.sees(&u, q)).map(|q| (d2(u.x, u.y, q.x, q.y), q.id)).collect(); l.sort_unstable(); l.first().map_or(0, |a| a.1) } else { u.tgt }; u.tgt = men; if d.class.air() { let orb = dist(u.x, u.y, bx, by) < 26 * M; self.fly(&mut u, bx, by, orb); } if done {} else if men != 0 && w.is_none() { self.fire(&mut u); } else if u.in_b == 0 && dist(u.x, u.y, px, py) > r { if !d.class.air() { let p = self.nav.snap(ci(d.class), px, py); self.go(&mut u, p.0, p.1, p.0, p.1, M); } } else if u.in_b != 0 && !self.face(&mut u, bx, by, r) { done = true; } else { let wi=w.unwrap_or(0);
                    if dist(u.x,u.y,px,py)<cm(d.w[wi].min) { done=true; }
                    else { self.fire_at(&mut u,wi,bx,by,Some(od.id)); } } } else { done = true; } }
            Ok_::Ground => { let w = d.w.iter().position(|w| w.splash > 0).unwrap_or(0); if d.w.is_empty() || melee { done = true; } else { let far = dist(u.x, u.y, od.x, od.y) > cm(d.w[w].range);
                if dist(u.x,u.y,od.x,od.y)<cm(d.w[w].min) { done=true; }
                else if d.class.air() { self.fly(&mut u, od.x, od.y, !far); }
                if done {} else if u.in_b != 0 { // en garnison : secteur tenu jusqu'à nouvel ordre, l'ennemi proche du point d'abord
                    if !self.face(&mut u, od.x, od.y, cm(d.w[w].range)) { done = true; } else { if staggered { let mut b = (i64::MAX, 0); self.near_foe(self.team(u.owner), od.x, od.y, 12 * M, |q, r| if r < b.0 && self.spots(self.team(u.owner), q) && self.sees(&u, q) { b = (r, q.id); }); u.tgt = b.1; } if self.get(u.tgt).is_some_and(|q| self.weapon_for(&u, q, dist(u.x, u.y, q.x, q.y)).is_some()) { self.fire(&mut u); } else { self.fire_at(&mut u, w, od.x, od.y, None); } } }
                else if far { if !d.class.air() { self.go(&mut u, od.x, od.y, od.gx, od.gy, M); } } else if self.fire_at(&mut u, w, od.x, od.y, None) { u.work += 1; done = u.work >= if d.w[w].splash == 0 { 60 / (d.w[w].reload / 6).max(1) } else if u.kind == k::GRENADIER { 2 } else { 6 }; } } }
            Ok_::Smoke => if u.smk == 0 { done = true; } else if dist(u.x, u.y, od.x, od.y) > cm(d.smoke_range) { done = u.in_b != 0 || self.go(&mut u, od.x, od.y, od.gx, od.gy, M); } else { let h = heading(od.x - u.x, od.y - u.y); if d.turret { u.tdir = turn(u.tdir, h, 900); } else { u.dir = turn(u.dir, h, d.aim()); } u.work += 1; if u.work > 20 && u.still >= d.setup { u.smk -= 1; u.fire = t; u.fk = 0; done = true; let (z, sz) = (self.foot_z(od.x, od.y), self.eye(&u)); self.shell(&u, &Weapon { k: if d.crew > 0 { Wk::Mortar } else { Wk::Grenade }, dmg: 0, splash: 0, arc: true, ..d.w[0].clone() }, od.x, od.y, z, sz, 0); self.shells.last_mut().unwrap().smoke = true; } },
            Ok_::Dig => if !d.class.foot() { done = true; } else if self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5) { let c = self.cell(u.x, u.y).unwrap(); if self.cover[c] >= TRENCH || self.bcell[c] > 0 || self.deck[c] > 0 || matches!(self.map.ground[c], g::FORD | g::ROCK | g::COBBLE | g::ROAD) { done = true; } else { u.work += if self.begun == 0 { 8 } else if role(u.kind) == k::SAPPER { 3 } else { 1 }; if u.work > 400 { self.trench(u.x, u.y, od.id as u16); done = true; } } },
            Ok_::Garrison => { let b = self.building(od.id).filter(|b| !b.down && b.inside.len() < b.cap() && d.enters(u.kind) && b.done >= b.need && (b.owner == NONE || b.owner == u.owner)).map(|b| b.edge(u.x, u.y)); if let Some((px, py)) = b { if dist(u.x, u.y, px, py) < 2 * M { let id = u.id; let bl = &mut self.buildings[od.id as usize - 1]; bl.inside.push(id); if bl.def == 255 { bl.owner = u.owner; } u.in_b = od.id; let p = self.free_post(&u, None, 0); self.take_post(&mut u, p); u.wt = 0; done = true; } else { let p = self.nav.snap(0, px, py); if self.go(&mut u, p.0, p.1, p.0, p.1, M / 3) { done = true; } } } else { done = true; } }
            Ok_::Board => { let c = self.get(od.id).filter(|c| c.owner == u.owner && c.cargo.iter().filter_map(|&i| self.get(i)).map(|q| unit(q.kind).load()).sum::<usize>() + d.load() <= unit(c.kind).cargo as usize).map(|c| (c.x, c.y, unit(c.kind).class.boat())); if let Some((x, y, boat)) = c { let rad = if boat { 8 * M } else { 4 * M }; if dist(u.x, u.y, x, y) < rad { let id = u.id; self.get_mut(od.id).unwrap().cargo.push(id); u.in_u = od.id; done = true; } else { let p = self.nav.snap(ci(d.class), x, y); self.go(&mut u, p.0, p.1, p.0, p.1, M); } } else { done = true; } }
            Ok_::Unload => if self.go(&mut u, od.x, od.y, od.gx, od.gy, if d.class.boat() { 4 * M } else { 2 * M }) { done = true; u.work = 9999; },
            Ok_::Mine => if u.mines == 0 { done = true; } else if self.go(&mut u, od.x, od.y, od.gx, od.gy, M * 3 / 5) { u.work += if self.begun == 0 { 6 } else { 1 }; if u.work > 50 { u.work = 0; u.mines -= 1; done = true; if self.mines.iter().all(|m| d2(m.x, m.y, u.x, u.y) > (M as i64 * 3 / 2).pow(2)) { self.mines.push(Mine { x: u.x, y: u.y, owner: u.owner, armed: t + 60, seen: 1 << self.team(u.owner) }); self.ev.push(Ev::Obj { k: 1 }); } } },
            Ok_::Bridge => done = self.lay(&mut u, od),
            Ok_::Charge => { // sapeur : bâtiment ou tablier de pont
                let b = self.building(od.id).filter(|b| !b.down).map(|b| { let p = b.edge(u.x, u.y); (p, if b.free.is_some() { p } else { (b.x, b.y) }) }); let bridge = self.deck_at(od.x, od.y).is_some(); if u.kind != k::SAPPER || u.mines == 0 || b.is_none() && !bridge || self.charges.iter().any(|c| if b.is_some() { c.b == od.id } else { d2(c.x, c.y, od.x, od.y) < (4 * M as i64).pow(2) }) { done = true; } else {
                    let (px, py) = b.map_or((od.x, od.y), |b| b.0); if dist(u.x, u.y, px, py) > 2 * M { let p = self.nav.snap(0, px, py); if self.go(&mut u, p.0, p.1, p.0, p.1, M / 3) && dist(u.x, u.y, px, py) > 5 * M { done = true; } } else { u.work += 1; if u.work > 90 { let (x, y) = b.map_or((od.x, od.y), |b| b.1); self.charges.push(Charge { b: if b.is_some() { od.id } else { 0 }, x, y, owner: u.owner, at: u32::MAX }); u.mines -= 1; done = true; self.ev.push(Ev::Obj { k: 1 }); } } } }
        }
        if d.class == Class::Track && u.moving { self.crush(&u); }
        if d.turret { let point = matches!(od.k, Ok_::Ground | Ok_::AttackB | Ok_::Smoke) && !u.q.is_empty(); let want = if let Some(q) = self.get(u.tgt).filter(|_| !point || d.w.iter().all(|w| w.splash == 0)) { heading(q.x - u.x, q.y - u.y) } else if point { heading(od.x - u.x, od.y - u.y) } else { u.dir }; u.tdir = turn(u.tdir, want, 650); } else { u.tdir = u.dir; }
        if self.setup.mode != MASS && u.in_b == 0 { // écartement par domaine (sol / eau / air)
            let (mut px, mut py) = (0, 0); let ra = cm(d.radius); self.near(u.x, u.y, ra + cm(230), |_, q, dd| { if q.in_b != 0 { return; } let qd = unit(q.kind); if d.class.air() != qd.class.air() || d.class.boat() != qd.class.boat() { return; } let s = ra + cm(qd.radius); if dd >= (s as i64).pow(2) { return; } if d.class.rolls() && !qd.class.rolls() { return; } let l = isqrt(dd) as i32; let push = ((s - l) / 3).min(if qd.class.rolls() && !d.class.rolls() { 160 } else { 70 }); let (dx, dy) = if l < 8 { polar((u.id.wrapping_mul(40503) >> 3) as u16, push) } else { (((u.x - q.x) as i64 * push as i64 / l as i64) as i32, ((u.y - q.y) as i64 * push as i64 / l as i64) as i32) }; px += dx; py += dy; });
            if px != 0 || py != 0 { let s = u.stuck; self.shift(&mut u, px.clamp(-170, 170), py.clamp(-170, 170)); u.stuck = s; }
        }
        if !u.moving && u.stuck > 0 && u.q.is_empty() { u.stuck = 0; }
        if done && self.setup.mode==MASS && od.id==mass::HUNT { done=false; }
        if done { if !u.q.is_empty() { u.q.remove(0); } let un = od.k == Ok_::Unload && u.work == 9999; u.work = 0; u.stuck = 0; u.wt = 0; u.tgt = 0; let id = u.id; self.units[i] = u; if un { self.unload(id); } return; }
        self.units[i] = u;
    }
    /// Officier : commandement alentour. Infirmier et sapeur : soins, réparations ; ils rejoignent seuls les blessés proches.
    fn assist(&mut self, u: &mut Unit, k: Ok_) {
        let d = unit(u.kind); let team = self.team(u.owner); if d.aura > 0 { let mut l = vec![]; self.near(u.x, u.y, cm(d.aura), |i, q, _| if self.team(q.owner) == team { l.push(i); }); for i in l { self.units[i].led = self.tick + 15; } u.led = self.tick + 15; }
        if d.heal == 0 || u.supp > 60 { return; } let fix = role(u.kind) == k::SAPPER; let mut best = (0, 0u32, 0i64); self.near(u.x, u.y, 25 * M, |_, q, r| { let dq = unit(q.kind); let miss = dq.hp * 9 / 10 - q.hp; if self.team(q.owner) == team && q.in_b == u.in_b && (dq.class.rolls() || dq.class.boat()) == fix && !dq.class.air() && miss > 0 && miss * 1000 / dq.hp > best.0 { best = (miss * 1000 / dq.hp, q.id, r); } });
        let Some(q) = self.get(best.1) else { return }; let (qx, qy, r) = (q.x, q.y, cm(unit(q.kind).radius + 250)); if best.2 < (r as i64).pow(2) { if !u.moving { u.fire = self.tick; u.fk = 9; self.get_mut(best.1).unwrap().hp += d.heal; } } else if k == Ok_::Idle && u.in_b == 0 && u.q.is_empty() { let (gx, gy) = self.nav.snap(0, qx, qy); u.q.push(Order { k: Ok_::Move, x: gx, y: gy, gx, gy, id: 0 }); }
    }
    /// Laisse passer les véhicules amis et sort des obstacles.
    fn yield_(&mut self, u: &mut Unit) { if u.in_b == 0 && !unit(u.kind).class.air() && !self.nav.free(ci(unit(u.kind).class), u.x, u.y) && (self.tick + u.id) % 4 == 0 { let p = self.nav.snap(ci(unit(u.kind).class), u.x, u.y); let (dx, dy) = ((p.0 - u.x).clamp(-120, 120), (p.1 - u.y).clamp(-120, 120)); u.x += dx; u.y += dy; } }
    fn engage(&mut self, u: &mut Unit, chase: bool) {
        let Some(t) = self.get(u.tgt) else { return }; let (tx, ty) = (t.x, t.y); let d = dist(u.x, u.y, tx, ty); let du = unit(u.kind); let melee = du.w.first().is_some_and(|w| w.k == Wk::Sabre);
        if du.class.air() {
            let air_t = unit(t.kind).class.air();
            self.fly(u, tx, ty, d < if air_t { 10 * M } else { 14 * M });
            if self.get(u.tgt).is_some_and(|t| self.weapon_for(u, t, dist(u.x, u.y, tx, ty)).is_some()) { self.fire(u); }
            return;
        }
        if self.weapon_for(u, t, d).is_some() && (melee || self.lobs(u, t, d) || self.sees(u, t)) { self.fire(u); return; } if !chase || u.in_b != 0 { u.tgt = 0; return; }
        // Trop près pour l'arme : recul.
        if let Some(w) = du.w.first().filter(|w| d < cm(w.min) && du.w.len() == 1) { let (dx, dy) = polar(heading(u.x - tx, u.y - ty), cm(w.min) - d + 4 * M); let g = self.nav.snap(ci(du.class), u.x + dx, u.y + dy); self.go(u, g.0, g.1, g.0, g.1, M); return; }
        if d<=Self::reach(u) && self.weapon_for(u,t,d).is_none() {
            u.tgt=0; return;
        }
        let g = if d > 12 * M { (tx / (4 * M) * 4 * M + 2 * M, ty / (4 * M) * 4 * M + 2 * M) } else { (tx, ty) }; let g = self.nav.snap(ci(du.class), g.0, g.1); if self.go(u, g.0, g.1, g.0, g.1, M / 2) && !melee { u.tgt = 0; }
    }
    fn fire(&mut self, u: &mut Unit) {
        let Some(t) = self.get(u.tgt).cloned() else { return }; if self.wet(u) { return; } let d = unit(u.kind); let ds = dist(u.x, u.y, t.x, t.y); let Some(wi) = self.weapon_for(u, &t, ds) else { return }; let h = heading(t.x - u.x, t.y - u.y);
        if !d.turret && !u.moving && !d.class.air() { u.dir = turn(u.dir, h, d.aim()); if adiff(u.dir, h) > if d.setup > 0 { 900 } else { 7000 } { return; } }
        if d.turret && adiff(u.tdir, h) > 2500 { return; }
        let w = &d.w[wi]; if u.cool[wi] > 0 || u.still < d.setup { return; }
        if d.class.air() {
            if !w.arc && !(role(u.kind) == k::BOMBER && wi == 1) && adiff(u.dir, h) > 15500 { return; }
        } else if u.moving && !d.turret && (d.class.foot() && !matches!(w.k, Wk::Sabre | Wk::Smg | Wk::Flame | Wk::Rifle) || w.k != Wk::Sabre && adiff(u.dir, h) > 13000) { return; }
        if !w.arc && w.k != Wk::Sabre && !self.sees(u,&t) { return; }
        let led = u.led > self.tick; u.cool[wi] = w.reload + self.rng.below(w.reload as i32 / 4 + 1) as u16; if led { u.cool[wi] -= u.cool[wi] / 7; } if w.mag > 0 { u.mag[wi] = u.mag[wi].saturating_sub(1); if u.mag[wi] == 0 { u.mag[wi] = w.mag; u.cool[wi] = w.magreload; } }
        u.fire = self.tick; u.fk = wi as u8; let (sx, sy, sz) = (u.x, u.y, self.eye(u)); let tz = self.eye(&t) - 40;
        if w.splash > 0 { let (ex,ey)=self.spread(u,w,ds); let lead = if t.moving { polar(t.dir, cm(unit(t.kind).speed) / 20 * (ds / w.shell_speed())) } else { (0, 0) }; self.shell(u, w, t.x + ex + lead.0, t.y + ey + lead.1, if t.in_b != 0 {tz} else if !w.arc && !unit(t.kind).class.foot() {self.eye(&t)-90} else {self.unit_z(&t)+30}, sz, t.id); return; }
        // Précision en pour mille.
        let td = unit(t.kind); let mut acc = w.acc * 10;
        if td.class.air() && !d.class.air() && d.aa > 0 {
            acc = (d.aa * 16).min(650) * (100 - ds / (cm(d.aa_range) / 35).max(1)).max(40) / 100;
            if led { acc = acc * 115 / 100; }
        } else if !matches!(w.k, Wk::Sabre | Wk::Flame) {
            acc=Self::accuracy(u,w,ds)*(100-self.cover_from(&t,sx,sy))/100;
            if t.moving { acc=acc*82/100; }
            if sz > tz + 260 { acc = acc * 115 / 100; }
            if led { acc = acc * 115 / 100; }

            if td.class.vehicle() || td.class.boat() { acc = acc * 3 / 2; }
            if td.class.air() && d.class.air() { acc = acc * 5 / 2; }
            if td.class.foot() && t.in_b == 0 && adiff(t.dir, h) < 16384 { acc = acc * 125 / 100; }
        }
        let hit = self.rng.below(1000) < acc;
        if hit {
            let mut dm = if td.class.air() && !d.class.air() && d.aa > 0 { w.dmg.max(d.aa * 3) } else { w.dmg };
            if td.class.vehicle() || td.class.boat() { dm=Self::effective(w,&t,sx,sy); } else if w.pen < td.armor { dm = dm * w.pen / td.armor.max(1) / 2; }
            if w.k == Wk::Sabre && d.class == Class::Horse && u.moving { dm = dm * 3 / 2; }
            if t.in_b != 0 && !matches!(w.k, Wk::Flame | Wk::Sabre) {
                dm = dm * if self.cover_of(&t)==94 { 40 } else { 55 } / 100;
            }
            let sup = if td.class.foot() && t.in_b == 0 && adiff(t.dir, h) < 16384 { w.supp * 135 / 100 } else { w.supp };
            self.hits.push((t.id, dm * self.rng.range(80, 120) / 100, sup, u.owner, w.k == Wk::Flame));
        } else if w.supp > 0 && !td.class.air() { self.hits.push((t.id, 0, w.supp / 2 + 1, u.owner, false)); }
        // Tir de saturation et flammes : les voisins de la cible subissent aussi.
        if matches!(w.k, Wk::Lmg | Wk::Hmg | Wk::Flame) && !td.class.air() { let v = if w.k == Wk::Flame { w.dmg / 2 } else { 0 }; let mut l = vec![]; self.near(t.x, t.y, cm(if v > 0 { 190 } else { 330 }), |_, q, _| if q.id != t.id && q.in_b == t.in_b && !unit(q.kind).class.air() && self.team(q.owner) == self.team(t.owner) { if self.los(t.x,t.y,self.eye(&t),q.x,q.y,self.eye(q),[t.in_b,q.in_b]) {
            l.push((q.id, if v>0 { Self::effective(w,q,sx,sy)/2 } else {0}, w.supp / 3, u.owner, v > 0));
        } }); self.hits.extend(l); if v > 0 && t.in_b != 0 && t.post > 0 { if self.rng.pct(6) { self.ignite(t.in_b); } self.damage_elem(t.in_b, t.post as usize - 1, 2, u.owner); self.settle(t.in_b, u.owner); } }
        self.ev.push(Ev::Shot { id: u.id, k: w.k, x: sx, y: sy, z: sz, tx: t.x, ty: t.y, tz, hit });
    }
    fn shell(&mut self, u: &Unit, w: &Weapon, tx: i32, ty: i32, tz: i32, sz: i32, id: u32) { let ds = dist(u.x, u.y, tx, ty); let n = (ds / w.shell_speed()).max(3) as u16; self.shells.push(Shell { x: u.x, y: u.y, z: sz, tx, ty, tz, t: 0, n, dmg: w.dmg, pen: w.pen, splash: cm(w.splash), owner: u.owner, arc: w.arc, id, smoke: false }); self.ev.push(Ev::Shot { id: u.id, k: w.k, x: u.x, y: u.y, z: sz, tx, ty, tz, hit: true }); }
    /// Tir sur un point ou un bâtiment.
    fn fire_at(&mut self, u: &mut Unit, wi: usize, x: i32, y: i32, b: Option<u32>) -> bool {
        let d = unit(u.kind); if d.w.is_empty() || self.wet(u) { return false; }
        let ds=dist(u.x,u.y,x,y);
        if ds < cm(d.w[wi].min) { return false; }
        let h = heading(x - u.x, y - u.y);
        if d.class.air() { if !d.w[wi].arc && adiff(u.dir, h) > 13000 { return false; } }
        else if d.turret { u.tdir = turn(u.tdir, h, 650); if adiff(u.tdir, h) > 1500 { return false; } }
        else { u.dir = turn(u.dir, h, d.aim()); if adiff(u.dir, h) > if d.setup > 0 { 700 } else { 5000 } { return false; } }
        if u.cool[wi] > 0 || u.still < d.setup { return false; }
        let w = &d.w[wi]; u.cool[wi] = w.reload;
        if w.mag>0 {u.mag[wi]=u.mag[wi].saturating_sub(1); if u.mag[wi]==0 {u.mag[wi]=w.mag;u.cool[wi]=w.magreload;}} u.fire = self.tick; u.fk = wi as u8; let sz = self.eye(u);
        if let Some(b) = b { let bl = &self.buildings[b as usize - 1]; let mut c: Vec<(i64, usize)> = (0..bl.elems.len()).filter(|&i| bl.elems[i].st < 2 && !matches!(bl.elems[i].k, Ek::Slab)).map(|i| { let p = bl.elem_pos(i); (d2(u.x, u.y, p.0, p.1) + (p.2 as i64 * M as i64 / 100).pow(2) / 2, i) }).collect(); c.sort_unstable(); if c.is_empty() { return true; } let i = c[self.rng.below(c.len().min(7) as i32) as usize].1; let p = bl.elem_pos(i); let tz = self.bz(bl) + p.2;
            if w.splash > 0 {
                // En tir plongeant, répartir les impacts sur les ouvertures occupées.
                let posts: Vec<_> = if w.arc {
                    bl.inside.iter().filter_map(|&id| self.get(id)).filter(|q|q.post>0 &&
                        self.foe(q.owner,u.owner) && self.spots(self.team(u.owner),q) &&
                        dist(u.x,u.y,q.x,q.y)<=cm(w.range)).map(|q|(q.x,q.y,self.eye(q)-40)).collect()
                } else {vec![]};
                let (p,tz)=if posts.is_empty() {(p,tz)} else {
                    let pos=posts[self.rng.below(posts.len() as i32) as usize];(pos,pos.2)
                };
                let (dx,dy)=self.spread(u,w,dist(u.x,u.y,p.0,p.1));
                self.shell(u,w,p.0+dx,p.1+dy,tz,sz,0);
            } else {
                let wood=matches!(crate::catalog::family(bl.skin),"wood"|"half");
                let hit=self.los(u.x,u.y,sz,p.0,p.1,tz,[u.in_b,b])
                    && self.rng.below(1000)<Self::accuracy(u,w,dist(u.x,u.y,p.0,p.1))*3;
                if hit {
                    let dm=match w.k {
                        Wk::Sabre => 0, Wk::Flame => if wood {6} else {0},
                        Wk::Hmg if w.pen>=25 => if wood {6} else {2},
                        _ if wood => (w.dmg/20).min(4), _ => 0,
                    };
                    if w.k==Wk::Flame && self.rng.pct(12) { self.ignite(b); }
                    if dm>0 { self.damage_elem(b,i,dm,u.owner); self.settle(b,u.owner); }
                }
                self.ev.push(Ev::Shot{id:u.id,k:w.k,x:u.x,y:u.y,z:sz,tx:p.0,ty:p.1,tz,hit});
            }
            return true;
        }
        let (dx,dy)=self.spread(u,w,ds);
        let (tx,ty)=(x+dx,y+dy);
        if w.splash>0 { self.shell(u,w,tx,ty,self.foot_z(tx,ty),sz,0); }
        else { self.saturate(u,w,tx,ty,sz); }
        true
    }
    /// Prend un poste tourné vers le point ; faux si aucun ne convient ou s'il est hors de portée.
    fn face(&mut self, u: &mut Unit, x: i32, y: i32, r: i32) -> bool { if dist(u.x, u.y, x, y) > r { return false; } if self.faces(u, x, y) { return true; } let p = [0, 2].into_iter().map(|m| self.free_post(u, Some((x, y)), m)).find(|p| *p > 0).unwrap_or(0); if p > 0 { self.take_post(u, p); } p > 0 }
    /// Moral : la panique fait fuir, le calme et l'officier rassurent.
    fn nerve(&mut self, u: &mut Unit) {
        let c = unit(u.kind).class; if self.begun == 0 || !(c.foot() || c == Class::Horse) { return; } let led = u.led > self.tick;
        if u.supp > 105 && !led { u.mor -= 1; } else if u.supp < 30 { u.mor = (u.mor + if led { 3 } else { 1 }).min(100); } u.mor = u.mor.max(0);
        if u.rout { if u.mor >= 45 { u.rout = false; u.q.clear(); } } else if u.mor < if u.in_b != 0 { 6 } else { 18 } { let h = self.haven(u.owner); if u.in_b != 0 || dist(u.x, u.y, h.0, h.1) < 25 * M { return; } let g = self.nav.snap(ci(c), h.0 + (u.id as i32 % 9 - 4) * 2 * M, h.1 + (u.id as i32 / 9 % 9 - 4) * 2 * M); u.rout = true; u.tgt = 0; u.work = 0; u.wt = 0; u.q.clear(); u.q.push(Order { k: Ok_::Retreat, x: g.0, y: g.1, gx: g.0, gy: g.1, id: 0 }); self.ev.push(Ev::Rout { id: u.id }); }
    }
    /// Élément de tranchée de 2 m face à `dir` : fossé, parapet, couvert.
    fn trench(&mut self, x: i32, y: i32, dir: u16) {
        let w1 = self.w + 1; for vy in y / M - 2..=y / M + 3 { for vx in x / M - 2..=x / M + 3 { if vx < 1 || vy < 1 || vx >= self.w || vy >= self.h { continue; } let (dx, dy) = ((vx * M - x) as i64, (vy * M - y) as i64); let f = ((dx * sin(dir) as i64 + dy * cos(dir) as i64) >> 14) as i32; let a = ((dx * cos(dir) as i64 - dy * sin(dir) as i64) >> 14) as i32; if a.abs() > M * 5 / 4 { continue; } let i = (vy * w1 + vx) as usize; let o = self.map.height[i] as i32; let h = self.height[i] as i32; self.height[i] = if f.abs() <= M * 3 / 4 { h.min((o - 95).max(WATER + 12).min(o)) } else if f > 0 && f < 2 * M && h >= o - 30 { h.max(o + 28) } else { h } as i16; } }
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { if let Some(c) = self.cell(x + dx * M * 3 / 5, y + dy * M * 3 / 5) { self.cover[c] = TRENCH; } }
        self.renav_at(x, y, 3 * M); self.ev.push(Ev::Crater { x, y, r: 2 * M }); self.ev.push(Ev::Obj { k: 1 });
    }
    fn lay(&mut self, u: &mut Unit, od: Order) -> bool {
        // Sapeur : travées détruites remises une à une. Char : pont roulant relevé s'il est déjà posé.
        if role(u.kind) == k::SAPPER { let side = |b: &Bridge, s: usize| { let a = (s as i32 * 4 + 2) * M - b.spans.len() as i32 * 2 * M; if b.rot == 0 { (b.x + a, b.y) } else { (b.x, b.y + a) } }; let near = self.bridges.iter().enumerate().filter(|b| !b.1.temp).flat_map(|(i, b)| b.spans.iter().enumerate().filter(|s| *s.1 <= 0).map(move |(s, _)| (i, s, side(b, s)))).filter(|a| d2(a.2.0, a.2.1, od.x, od.y) < (30 * M as i64).pow(2)).min_by_key(|a| (d2(a.2.0, a.2.1, u.x, u.y), a.0, a.1)); let Some((i, s, (x, y))) = near else { return true };
            if dist(u.x, u.y, x, y) > 7 * M { let r = self.bridges[i].rot == 0; let e = |a: i32, b: i32| a + (b - a).signum() * 9 * M / 2; let p = if r { self.nav.snap(0, e(x, u.x), y) } else { self.nav.snap(0, x, e(y, u.y)) }; return self.go(u, p.0, p.1, p.0, p.1, 2 * M) && dist(u.x, u.y, x, y) > 12 * M; } u.work += 1; if u.work > 300 { u.work = 0; self.bridges[i].spans[s] = 420; self.renav_at(x, y, 5 * M); self.ev.push(Ev::Span { b: i as u16, s: NONE }); self.ev.push(Ev::Obj { k: 2 }); } return false; }
        if u.mines == 99 { let Some((i, _)) = self.deck_at(od.x, od.y).filter(|b| self.bridges[b.0].temp) else { return true }; let b = self.bridges[i].clone(); let l = b.spans.len() as i32 * 2 * M; let (dx, dy) = if b.rot == 0 { (l + 2 * M, 0) } else { (0, l + 2 * M) }; let (p, q) = (self.nav.snap(3, b.x - dx, b.y - dy), self.nav.snap(3, b.x + dx, b.y + dy)); let e = if d2(u.x, u.y, p.0, p.1) < d2(u.x, u.y, q.0, q.1) { p } else { q };
            if u.work == 0 && dist(u.x, u.y, e.0, e.1) > 2 * M { return self.go(u, e.0, e.1, e.0, e.1, M) && dist(u.x, u.y, e.0, e.1) > 6 * M; } u.work += 1; let mut busy = false; self.near(b.x, b.y, l, |_, q, _| busy |= q.id != u.id && q.in_b == 0 && self.deck_at(q.x, q.y).is_some_and(|d| d.0 == i)); if u.work < 100 || busy { return false; }
            self.bridges[i].spans.clear(); u.mines = 0; self.renav_at(b.x, b.y, l + 3 * M); self.ev.push(Ev::Span { b: i as u16, s: NONE }); self.ev.push(Ev::Obj { k: 2 }); let p = self.nav.snap(3, u.x, u.y); (u.x, u.y) = p; return true; }
        // Cherche l'eau devant le point visé et pose une travée temporaire dans l'axe dominant.
        let near = self.nav.snap(ci(Class::Track), od.x, od.y); if dist(u.x, u.y, near.0, near.1) > 6 * M { return self.go(u, near.0, near.1, near.0, near.1, M) && dist(u.x, u.y, near.0, near.1) > 9 * M; }
        let mut best: Option<(i32, i32, i32, u8, i32)> = None; let wet = |s: &Self, x: i32, y: i32| s.cell(x, y).is_none_or(|c| matches!(s.map.ground[c], g::DEEP | g::FORD) && s.deck_at(x, y).is_none());
        for r in 0..2u8 { let st = |k: i32| if r == 0 { (od.x + k * M, od.y) } else { (od.x, od.y + k * M) }; let mut c = None; for k in 0..9 { for s in [k, -k] { let p = st(s); if wet(self, p.0, p.1) { c = Some(s); break; } } if c.is_some() { break; } } let Some(c) = c else { continue }; let (mut a, mut b) = (c, c); while a > c - 26 && { let p = st(a - 1); wet(self, p.0, p.1) } { a -= 1; } while b < c + 26 && { let p = st(b + 1); wet(self, p.0, p.1) } { b += 1; } let len = b - a + 1; if len <= BRIDGE_MAX && best.is_none_or(|q| len < q.4) { let m = st((a + b) / 2); best = Some((m.0, m.1, len, r, len)); } }
        let Some((x, y, len, r, _)) = best else { self.ev.push(Ev::Msg { p: u.owner, k: 2 }); return true }; u.work += 1; if u.work < 120 { return false; }
        let n = ((len + 6) / 4).max(1); let l = n * 2 * M; let (dx, dy) = if r == 0 { (l, 0) } else { (0, l) }; let z = ((self.z(x - dx, y - dy) + self.z(x + dx, y + dy)) / 2).max(self.map.water_at(x, y) + 70); self.bridges.push(Bridge { x: x / M * M, y: y / M * M, rot: r, z, spans: vec![420; n as usize], temp: true }); let i = self.bridges.len() - 1; self.mark_bridge(i); self.renav_at(x, y, l + 3 * M); u.mines = 99; self.ev.push(Ev::Obj { k: 2 }); true
    }
    fn crush(&mut self, u: &Unit) {
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { let (x, y) = (u.x + dx * M, u.y + dy * M); let Some(c) = self.cell(x, y) else { continue }; if self.tcell[c] > 0 { let i = self.tcell[c] as usize - 1; self.fell(i, u.dir); } if self.pcell[c] > 0 { let pk = self.props[self.pcell[c] as usize - 1].k; if !matches!(pk, o::HEDGEHOG | o::BOULDER | o::WHEEL..=33 | o::QUAY | o::PIER | o::CRANE | o::BOLLARD | o::BARGE | o::BUOY | o::LIGHTHOUSE) && self.props[self.pcell[c] as usize - 1].top() <= CRUSH { let i = self.pcell[c] as usize - 1; self.kill_prop(i); } } }
    }
    fn fell(&mut self, i: usize, dir: u16) { if self.trees[i].hp <= 0 { return; } let t = &mut self.trees[i]; t.hp = 0; t.fall = dir; t.down = self.tick; let (x, y) = (t.x, t.y); if let Some(c) = self.cell(x, y) { self.tcell[c] = 0; } self.renav_at(x, y, 0); self.ev.push(Ev::TreeFall { i: i as u32 }); }
    fn kill_prop(&mut self, i: usize) { if self.props[i].hp <= 0 { return; } let p = &mut self.props[i]; p.hp = 0; for c in &mut p.up { c.1 = 0; } self.mark_prop(i); let (x, y, k) = (self.props[i].x, self.props[i].y, self.props[i].k); self.renav_at(x, y, M); self.ev.push(Ev::Prop { i: i as u32 }); if k == o::FUEL { let z = self.foot_z(x, y) + 50; self.explode(x, y, z, cm(480), 210, 70, NONE, 4); } }
    // ---------------------------------------------------------------- destruction
    fn tick_shells(&mut self) {
        let mut l = std::mem::take(&mut self.shells); let mut boom = vec![];
        l.retain_mut(|s| {
            s.t+=1;
            if !s.arc {
                if let Some((x,y,z))=self.intercept(s) {
                    boom.push((x,y,z,s.clone())); return false;
                }
            }
            if s.t<s.n { return true; }
            boom.push((s.tx,s.ty,s.tz,s.clone())); false
        });
        self.shells = l; for (x, y, z, s) in boom { if s.smoke { self.smokes.push(Smoke { x, y, end: self.tick + 560 }); self.ev.push(Ev::Smoke { x, y }); continue; } self.detonate(x,y,z,s.splash,s.dmg,s.pen,s.owner,if s.arc {0} else {1},Some(&s)); }
    }
    /// Indices + 1 distincts, croissants, d'une grille d'occupation autour d'un point.
    fn around<T: Copy + Into<u32>>(&self, grid: &[T], x: i32, y: i32, r: i32) -> Vec<usize> { let mut v = vec![]; for cy in ((y - r) / M).max(0)..=((y + r) / M).min(self.h - 1) { for cx in ((x - r) / M).max(0)..=((x + r) / M).min(self.w - 1) { let i: u32 = grid[(cy * self.w + cx) as usize].into(); if i > 0 { v.push(i as usize - 1); } } } v.sort_unstable(); v.dedup(); v }
    pub fn explode(&mut self, x: i32, y: i32, z: i32, r: i32, dmg: i32, pen: i32, owner: u8, kind: u8) {
        self.detonate(x,y,z,r,dmg,pen,owner,kind,None);
    }
    fn detonate(&mut self, x:i32,y:i32,z:i32,r:i32,dmg:i32,pen:i32,owner:u8,kind:u8,shell:Option<&Shell>) {
        if r<=0 { return; }
        self.ev.push(Ev::Boom { x, y, z, r, k: kind });
        let mut h=vec![];
        self.near(x,y,r+4*M,|_,u,d| {
            if let Some((v,sup))=self.blast_hit(u,d,x,y,z,r,dmg,pen,kind,shell) {
                h.push((u.id,v,sup,owner,true));
            }
        });
        self.hits.extend(h);
        let rm = r + M;
        for i in self.around(&self.tcell, x, y, rm) { let t = &mut self.trees[i]; let l = dist(t.x, t.y, x, y); if t.hp > 0 && l < r { t.hp -= (dmg * (r - l) / r) as i16; if t.hp <= 0 { t.hp = 1; let d = heading(t.x - x, t.y - y); self.fell(i, d); } } }
        for i in self.around(&self.pcell, x, y, rm) { let p = &self.props[i]; let l = dist(p.x, p.y, x, y); if p.hp <= 0 || l >= r { continue; } let dv = |l: i32| if l < r { (dmg * (r - l * 2 / 3) / r) as i16 } else { 0 };
            // empilement : chaque assise selon son éloignement ; ce qui se trouve au-dessus d'une assise détruite tombe avec elle
            let (n, mut h) = (p.rows().count(), self.z(p.x, p.y)); let mut far = |k: u8| { let t = o::tall(k); h += t; isqrt((l as i64).pow(2) + (cm(h - t / 2 - z) as i64).pow(2)) as i32 }; let v = dv(if n > 0 { far(p.k) } else { l }); if p.hp <= v { self.kill_prop(i); continue; }
            let p = &mut self.props[i]; p.hp -= v; let mut cut = false;
            for c in &mut p.up[..n] { c.1 -= dv(far(c.0)); cut |= c.1 <= 0; if cut { c.1 = 0; } }
            if cut { let (x, y) = (p.x, p.y); self.renav_at(x, y, M); self.ev.push(Ev::Prop { i: i as u32 }); } }
        for b in self.around(&self.bcell, x, y, r + 2 * M) { let bl = &self.buildings[b]; let bz = self.bz(bl); let l: Vec<(usize, i32)> = (0..bl.elems.len()).filter(|&i| bl.elems[i].st < 2).filter_map(|i| { let p = bl.elem_pos(i); let dz = (p.2 + bz - z) as i64 * M as i64 / 100; let d = isqrt(d2(p.0, p.1, x, y) + dz * dz) as i32; let rr = r + cm(80); (d < rr).then(|| (i, dmg * (rr - d) / rr * pen.min(100) / 60)) }).collect(); let id = b as u32 + 1; if !l.is_empty() { let heat = match kind { 2 => 20, 4 => 40, 5 => 0, _ => 3 } * if crate::catalog::family(bl.skin) == "wood" { 3 } else { 1 }; for (i, v) in l { self.damage_elem(id, i, v, owner); } if self.rng.pct(heat) { self.ignite(id); } self.settle(id, owner); } }
        for b in 0..self.bridges.len() { let br = self.bridges[b].clone(); for s in 0..br.spans.len() { if br.spans[s] <= 0 { continue; } let a = (s as i32 * 4 + 2) * M - br.spans.len() as i32 * 2 * M; let (sx, sy) = if br.rot == 0 { (br.x + a, br.y) } else { (br.x, br.y + a) }; let l = isqrt(d2(sx,sy,x,y)+(cm(z-br.z) as i64).pow(2)) as i32; if l < r + 2 * M { self.bridges[b].spans[s] -= (dmg * (r + 2 * M - l) / (r + 2 * M) * pen.min(100) / 100) as i16; if self.bridges[b].spans[s] <= 0 { self.ev.push(Ev::Span { b: b as u16, s: s as u8 }); self.renav_at(sx, sy, 5 * M); let mut dead = vec![]; self.near(sx, sy, 3 * M, |_, u, _| if u.in_b == 0 && !unit(u.kind).class.craft() && self.cell(u.x, u.y).is_some_and(|c| self.map.ground[c] == g::DEEP) && self.deck_at(u.x, u.y).is_none() { dead.push((u.id, 9999, 0, owner, true)); }); self.hits.extend(dead); } } } }
        if r >= cm(250) && self.deck_at(x, y).is_none() && self.cell(x, y).is_some_and(|c| self.bcell[c] == 0 && !matches!(self.map.ground[c], g::DEEP | g::FORD | g::ROCK)) && z - self.z(x, y) < 120 { self.crater(x, y, r * 2 / 3, true); self.renav_at(x, y, r); }
    }
    fn ignite(&mut self, b: u32) { let s = 45 + self.rng.below(50) as u16; let b = &mut self.buildings[b as usize - 1]; if !b.down && (0..b.elems.len()).any(|e| b.fuel(e)) { b.burn = b.burn.max(s); } }
    /// Incendies : toits, planchers et maisons de bois se consument, une fois par seconde.
    fn tick_fires(&mut self) {
        for i in 0..self.buildings.len() {
            let b = &self.buildings[i]; if b.burn == 0 { continue; } let id = b.id; let l: Vec<usize> = if b.down { vec![] } else { (0..b.elems.len()).filter(|&e| b.fuel(e)).collect() };
            if l.is_empty() { self.buildings[i].burn = b.burn.saturating_sub(3); continue; }
            for _ in 0..2 { let e = (0..3).map(|_| l[self.rng.below(l.len() as i32) as usize]).min_by_key(|&e| (self.buildings[i].elems[e].hp, e)).unwrap(); self.damage_elem(id, e, 14, NONE); }
            let out = self.rng.pct(60) as u16; let b = &mut self.buildings[i]; b.burn -= out; b.soot = b.soot.saturating_add(1);
            for u in self.buildings[i].inside.clone() { let Some(q) = self.get(u) else { continue }; if q.hp * 2 < unit(q.kind).hp { self.leave(u); } else { self.hits.push((u, 3, 10, NONE, false)); } } self.settle(id, NONE);
        }
    }
    /// Une tour, une cheminée ou un immeuble étroit écrase ce qui se trouve sur sa ligne de chute.
    fn tick_falls(&mut self) {
        let t = self.tick; let (now, l): (Vec<Fall>, Vec<Fall>) = std::mem::take(&mut self.falls).into_iter().partition(|f| f.at <= t); self.falls = l;
        for f in now { let b = &self.buildings[f.b as usize - 1]; let (bx, by, dir, len) = (b.x, b.y, b.lean, cm(b.height_cm())); let mut r = b.len.min(b.dep) as i32 * M + M;
            while r < len { let (dx, dy) = polar(dir, r); r += 2 * M; let (x, y) = (bx + dx, by + dy); if self.cell(x, y).is_none() { break; } let z = self.foot_z(x, y) + 40; let mut l = vec![]; self.near(x, y, 3 * M / 2, |_, u, _| if u.in_b == 0 && !unit(u.kind).class.air() { l.push((u.id, if unit(u.kind).class.vehicle() { 220 } else { 600 }, 100, f.owner, true)); }); self.hits.extend(l); self.explode(x, y, z, cm(230), 260, 55, f.owner, 5); } self.ev.push(Ev::Elem { b: f.b, e: 0, dead: false }); }
    }
    fn crater(&mut self, x: i32, y: i32, r: i32, impact: bool) {
        // Réduire uniquement le relief des impacts, sans toucher au rayon du souffle.
        let reduced = impact && !self.legacy_craters;
        let scale = |v: i32| if reduced { v * 4 / 5 } else { v };
        let r = if reduced { r * 85 / 100 } else { r };
        let q = r * 3 / 2;
        for vy in ((y - q) / M).max(0)..=((y + q) / M + 1).min(self.h) {
            for vx in ((x - q) / M).max(0)..=((x + q) / M + 1).min(self.w) {
                let l = dist(vx * M, vy * M, x, y);
                let i = (vy * (self.w + 1) + vx) as usize;
                let dz = if l < r {
                    -(((r - l) as i64 * 60 / M as i64) as i32) - scale(8)
                } else if l < q {
                    scale(14) * (q - l) / (q - r)
                } else { 0 };
                let original = self.map.height[i] as i32;
                let h = self.height[i] as i32;
                let depth = scale((original - WATER - 12).clamp(0, 170));
                // Un plafond plus bas ne doit pas combler une tranchée déjà creusée.
                let floor = original - depth;
                let ceiling = original + scale(40);
                self.height[i] = if reduced {
                    (h + dz).clamp(floor.min(h), ceiling.max(h))
                } else {
                    (h + dz).clamp(floor, ceiling)
                } as i16;
                if l < r {
                    if let Some(c) = self.cell(vx * M, vy * M) {
                        self.cover[c] = self.cover[c].max(38);
                    }
                }
            }
        }
        self.ev.push(Ev::Crater { x, y, r });
    }
    fn damage_elem(&mut self, b: u32, i: usize, v: i32, _p: u8) { let e = &mut self.buildings[b as usize - 1].elems[i]; if e.st == 2 || v <= 0 { return; } e.hp = (e.hp as i32 - v).max(0) as i16; let st = if e.hp == 0 { 2 } else if e.hp * 3 < e.max * 2 { 1 } else { 0 }; if st != e.st { e.st = st; self.ev.push(Ev::Elem { b, e: i as u16, dead: st == 2 }); } }
    fn settle(&mut self, b: u32, p: u8) {
        let i = b as usize - 1; let was = self.buildings[i].down; let f = self.buildings[i].settle(); for e in &f { self.ev.push(Ev::Elem { b, e: *e as u16, dead: true }); }
        if self.buildings[i].down && !was { let ins = std::mem::take(&mut self.buildings[i].inside); for u in ins { let v = self.rng.range(110, 520); self.buildings[i].inside.push(u); self.leave_force(u, i); self.hits.push((u, v, 100, p, true)); } self.buildings[i].queue.clear(); self.mark_building(i); let (x, y, (hx, hy)) = (self.buildings[i].x, self.buildings[i].y, self.buildings[i].half()); self.renav_at(x, y, hx.max(hy)); if let Some(q) = self.players.get_mut(p as usize) { q.razed += 1; }
            // gravats projetés sur les abords
            let q = &self.buildings[i]; if q.wreck == ruin::TOPPLE { self.falls.push(Fall { b, at: self.tick + q.topple(), owner: p }); } let side = (q.wreck == ruin::SPREAD).then_some(q.lean); let edge = q.area().grow(5 * M / 2); let mut l = vec![]; self.near(x, y, hx.max(hy) * 3 / 2 + 3 * M, |_, u, _| { let (dx, dy) = (u.x - x, u.y - y); if u.in_b == 0 && !unit(u.kind).class.air() && edge.has(u.x, u.y) { l.push((u.id, side.is_some_and(|s| adiff(s, heading(dx, dy)) < 9000))); } }); for (u, hard) in l { let v = self.rng.range(30, 130) * if hard { 2 } else { 1 }; self.hits.push((u, v, 70, p, true)); }
            self.ev.push(Ev::Collapse { b }); } else if !was { self.fallout(b, p); }
    }
    fn leave_force(&mut self, id: u32, b: usize) { let q = &self.buildings[b]; let at = q.free.is_some().then(|| { let i = self.rng.below(q.elems.len() as i32) as usize; q.elem_pos(i) }); self.buildings[b].inside.retain(|&u| u != id); let q = self.buildings[b].area(); let (a, c) = (self.rng.range(-q.hx, q.hx), self.rng.range(-q.hy, q.hy)); let (x, y) = at.map_or_else(|| self.buildings[b].to_world(a, c), |p| (p.0, p.1)); if let Some(u) = self.get_mut(id) { u.in_b = 0; u.post = 0; u.x = x; u.y = y; u.px = u.x; u.py = u.y; } }
    /// Position d'un avion : il passe sur l'objectif au tic `at`.
    pub fn plane(&self, s: &Strike) -> (i32, i32) { let t = self.tick as i32 - s.at as i32; let (dx, dy) = polar(s.dir, FLY * t - 20 * M); (s.x + dx, s.y + dy) }
    fn tick_strikes(&mut self) {
        let mut l = std::mem::take(&mut self.strikes); let t = self.tick; let mut b = vec![]; let mut crash = vec![];
        l.retain_mut(|s| { if s.hp <= 0 { if t >= s.at { crash.push((s.x, s.y)); } return t < s.at; } let (px, py) = self.plane(s); let mut shots = vec![]; self.near_foe(self.team(s.owner), px, py, 110 * M, |u, r| { let d = unit(u.kind); if d.aa > 0 && (t + u.id) % 8 == 0 && !u.mute && !u.rout && u.in_u == 0 && u.still >= d.setup && r < (cm(d.aa_range) as i64).pow(2) { shots.push((u.id, d.aa)); } });
            for (id, v) in shots { self.ev.push(Ev::Flak { id, x: px, y: py, down: false }); if self.rng.pct(45) { s.hp -= v; } } if s.hp <= 0 { self.ev.push(Ev::Flak { id: 0, x: px, y: py, down: true }); let (dx, dy) = polar(s.dir, FLY * FALL as i32); (s.x, s.y, s.at) = (px + dx, py + dy, t + FALL); return true; }
            if t < s.at { return true; } if (t - s.at) % 3 == 0 { let (dx, dy) = polar(s.dir, (s.n as i32 * 5 - 20) * M); /* avion touché : une bombe sur deux */ if s.hp >= 100 || s.n % 2 == 0 { b.push((s.x + dx, s.y + dy, s.owner)); } s.n += 1; } s.n < 9 }); l.append(&mut self.strikes); self.strikes = l;
        for (x, y) in crash { if self.cell(x, y).is_some() { let z = self.foot_z(x, y); self.explode(x, y, z, cm(400), 160, 60, NONE, 4); } }
        for (x, y, o) in b { let (ex, ey) = polar(self.rng.next() as u16, self.rng.below(5 * M / 2)); let (x, y) = ((x + ex).clamp(M, self.w * M - M), (y + ey).clamp(M, self.h * M - M)); let mut z = self.foot_z(x, y); if let Some(c) = self.cell(x, y) { if self.bcell[c] > 0 && !self.buildings[self.bcell[c] as usize - 1].down { let b = &self.buildings[self.bcell[c] as usize - 1]; z += b.floors as i32 * b.fh() * 2 / 3; } } self.explode(x, y, z, cm(520), 330, 110, o, 2); }
    }
    fn tick_mines(&mut self) {
        let mut boom = vec![]; for i in 0..self.mines.len() { let m = self.mines[i].clone(); if self.tick < m.armed || (self.tick + i as u32) % 3 != 0 { continue; } let mut hit = false; let mut seen = 0u8; let mut def = false; self.near_foe(self.team(m.owner), m.x, m.y, 9 * M, |u, d| if u.in_b == 0 && !unit(u.kind).class.craft() { if role(u.kind) == k::SAPPER { seen |= 1 << self.team(u.owner); if d < (2 * M as i64).pow(2) { def = true; } } else if d < (cm(unit(u.kind).radius + 60) as i64).pow(2) { hit = true; } }); self.mines[i].seen |= seen; if hit { boom.push((i, true)); } else if def { boom.push((i, false)); } }
        for (i, e) in boom.into_iter().rev() { let m = self.mines.remove(i); if e { let z = self.foot_z(m.x, m.y); self.explode(m.x, m.y, z, cm(300), 260, 90, m.owner, 3); } }
    }
    /// Charges de démolition : ennemi à l'intérieur ou sur le tablier, sinon mise à feu commandée.
    fn tick_charges(&mut self) {
        let mut boom = vec![]; for i in 0..self.charges.len() { let c = self.charges[i].clone(); if c.at <= self.tick || c.b > 0 && self.buildings[c.b as usize - 1].down { boom.push(i); continue; } if (self.tick + i as u32) % 10 != 0 || c.at != u32::MAX { continue; }
            let trap = if c.b > 0 { let b = &self.buildings[c.b as usize - 1]; b.inside.len() > 1 && self.foe(b.owner, c.owner) } else { let mut n = 0; self.near_foe(self.team(c.owner), c.x, c.y, 3 * M, |u, _| if !unit(u.kind).class.craft() { n += 1; }); n > 0 }; if trap { self.charges[i].at = self.tick + 30; } }
        for i in boom.into_iter().rev() { let c = self.charges.remove(i); if c.b > 0 { let b = &self.buildings[c.b as usize - 1]; if b.down { continue; } let (r, z, f) = (b.half().0.max(b.half().1).min(9 * M), self.bz(b), (b.floors as i32).min(6)); let fh = b.fh(); for s in 0..f { self.explode(c.x, c.y, z + 60 + s * fh, r + 3 * M, 900 - s * 120, 100, c.owner, 2); } } else { let z = self.foot_z(c.x, c.y); self.explode(c.x, c.y, z, cm(450), 1500, 100, c.owner, 2); } }
    }
    /// Exécute de manière déterministe le pouvoir magique d'une unité personnalisée (54 pouvoirs, 14 effets).
    pub fn cast_magic(&mut self, uid: u32, tx: i32, ty: i32) -> bool {
        use crate::magic::{effect_from_str, magic_by_id, Effect};
        let Some((kind, ow, ux, uy, cd)) = self.get(uid).map(|u| (u.kind, u.owner, u.x, u.y, u.magic_cd)) else { return false };
        if cd > 0 { return false; }
        let ud = unit(kind);
        let (eff, power, cool, m_range, m_radius) = if let Some(m) = magic_by_id(&ud.magic) {
            (
                m.effect,
                if ud.magic_power > 0 { ud.magic_power } else { m.power },
                if ud.magic_cd > 0 { ud.magic_cd } else { m.cooldown },
                if ud.magic_range > 0 { ud.magic_range } else { m.range },
                if ud.magic_radius > 0 { ud.magic_radius } else { m.radius },
            )
        } else if let Some(e) = effect_from_str(&ud.magic_effect) {
            (
                e,
                if ud.magic_power > 0 { ud.magic_power } else { 180 },
                if ud.magic_cd > 0 { ud.magic_cd } else { 240 },
                if ud.magic_range > 0 { ud.magic_range } else { 5000 },
                if ud.magic_radius > 0 { ud.magic_radius } else { 450 },
            )
        } else {
            return false;
        };
        let range = cm(m_range.max(1000));
        let (gx, gy) = if dist(ux, uy, tx, ty) <= range { (tx, ty) } else { let (dx, dy) = polar(heading(tx - ux, ty - uy), range); ((ux + dx).clamp(M, self.w * M - M), (uy + dy).clamp(M, self.h * M - M)) };
        let rad = cm(m_radius.max(200));
        let team = self.team(ow);
        let t = self.tick;
        if let Some(u) = self.get_mut(uid) { u.magic_cd = cool; u.fire = t; }
        let gz = self.foot_z(gx, gy);
        match eff {
            Effect::Blast => { self.explode(gx, gy, gz, rad, power, 85, ow, 0); }
            Effect::Quake => { self.explode(gx, gy, gz, rad, power, 120, ow, 2); self.crater(gx, gy, rad / 2, true); }
            Effect::Chain => {
                let mut targets = vec![];
                self.near_foe(team, gx, gy, rad, |q, d| if q.in_u == 0 { targets.push((d, q.id, q.x, q.y, self.eye(q))); });
                targets.sort_unstable_by_key(|a| a.0);
                let (mut px, mut py, mut pz) = (ux, uy, self.foot_z(ux, uy) + 140);
                for &(_, tid, x, y, z) in targets.iter().take(5) {
                    self.hits.push((tid, power, 30, ow, false));
                    self.ev.push(Ev::Shot { id: uid, k: Wk::Sniper, x: px, y: py, z: pz, tx: x, ty: y, tz: z, hit: true });
                    (px, py, pz) = (x, y, z);
                }
            }
            Effect::Frost => {
                let mut hit = vec![];
                self.near_foe(team, gx, gy, rad, |q, _| if q.in_u == 0 { hit.push(q.id); });
                for tid in hit { self.hits.push((tid, power / 2, 95, ow, false)); }
                self.ev.push(Ev::Boom { x: gx, y: gy, z: gz, r: rad, k: 0 });
            }
            Effect::Heal => {
                let mut allies = vec![];
                self.near(ux, uy, rad, |idx, q, _| if self.team(q.owner) == team && q.in_u == 0 { allies.push(idx); });
                for idx in allies { let q = &mut self.units[idx]; let mh = unit(q.kind).hp; q.hp = (q.hp + power).min(mh); q.supp = (q.supp - 50).max(0); q.mor = (q.mor + 35).min(100); q.rout = false; }
                self.ev.push(Ev::Boom { x: ux, y: uy, z: self.foot_z(ux, uy), r: rad / 2, k: 0 });
            }
            Effect::Shield => {
                let mut allies = vec![];
                self.near(ux, uy, rad, |idx, q, _| if self.team(q.owner) == team && q.in_u == 0 { allies.push(idx); });
                for idx in allies { let q = &mut self.units[idx]; q.shield = q.shield.max(power); }
                self.ev.push(Ev::Boom { x: ux, y: uy, z: self.foot_z(ux, uy), r: rad / 2, k: 0 });
            }
            Effect::Haste => {
                let mut allies = vec![];
                self.near(ux, uy, rad, |idx, q, _| if self.team(q.owner) == team && q.in_u == 0 { allies.push(idx); });
                let until = t + (power.max(100) as u32);
                for idx in allies { let q = &mut self.units[idx]; q.haste = q.haste.max(until); q.led = q.led.max(until); q.mor = (q.mor + 20).min(100); }
                self.ev.push(Ev::Boom { x: ux, y: uy, z: self.foot_z(ux, uy), r: rad / 2, k: 0 });
            }
            Effect::Stealth => {
                let mut allies = vec![];
                self.near(ux, uy, rad, |idx, q, _| if self.team(q.owner) == team && q.in_u == 0 { allies.push(idx); });
                let until = t + (power.max(120) as u32);
                for idx in allies { self.units[idx].stealth = self.units[idx].stealth.max(until); }
                self.ev.push(Ev::Smoke { x: ux, y: uy });
            }
            Effect::Blink => {
                let cl = ci(ud.class);
                let (nx, ny) = if ud.class.air() { (gx, gy) } else { self.nav.snap(cl, gx, gy) };
                if let Some(u) = self.get_mut(uid) { u.x = nx; u.y = ny; u.px = nx; u.py = ny; u.wx = nx; u.wy = ny; }
                self.ev.push(Ev::Smoke { x: ux, y: uy });
                self.ev.push(Ev::Boom { x: nx, y: ny, z: self.foot_z(nx, ny), r: rad, k: 0 });
            }
            Effect::Fear => {
                let mut foes = vec![];
                self.near_foe(team, gx, gy, rad, |q, _| if q.in_u == 0 { foes.push(q.id); });
                for tid in foes { if let Some(q) = self.get_mut(tid) { q.mor = (q.mor - power).max(0); q.supp = (q.supp + 55).min(130); } }
                self.ev.push(Ev::Boom { x: gx, y: gy, z: gz, r: rad, k: 0 });
            }
            Effect::Drain => {
                let mut foes = vec![];
                self.near_foe(team, gx, gy, rad, |q, _| if q.in_u == 0 { foes.push(q.id); });
                let mut total_h = 0;
                for tid in foes.into_iter().take(4) { self.hits.push((tid, power, 25, ow, false)); total_h += power / 2; }
                if let Some(u) = self.get_mut(uid) { u.hp = (u.hp + total_h).min(ud.hp); }
                self.ev.push(Ev::Boom { x: gx, y: gy, z: gz, r: rad / 2, k: 0 });
            }
            Effect::Smoke => {
                self.smokes.push(Smoke { x: gx, y: gy, end: t + 480 });
                self.ev.push(Ev::Smoke { x: gx, y: gy });
                if power > 100 { self.explode(gx, gy, gz, rad / 2, power / 2, 30, ow, 0); }
            }
            Effect::Transmute => {
                if let Some(p) = self.players.get_mut(ow as usize) { p.res[0] += power * 10; p.res[1] += (power / 3) * 10; }
                self.ev.push(Ev::Boom { x: ux, y: uy, z: self.foot_z(ux, uy), r: cm(220), k: 0 });
            }
            Effect::Barricade => {
                let h = self.get(uid).map_or(0, |u| u.dir);
                self.trench(ux, uy, h);
                if let Some(u) = self.get_mut(uid) { u.shield = u.shield.max(power); }
            }
        }
        true
    }
    fn apply_hits(&mut self) {
        for (id, mut v, sup, o, blast) in std::mem::take(&mut self.hits) { let Some((dug, uz)) = self.get(id).map(|u| (u.in_b == 0 && self.cell(u.x, u.y).is_some_and(|c| self.cover[c] >= TRENCH), self.unit_z(u))) else { continue }; let u = self.get_mut(id).unwrap(); if u.shield > 0 && v > 0 { let abs = u.shield.min(v); u.shield -= abs; v -= abs; } u.hp -= v; u.supp = (u.supp + if sup > 1 && dug { sup / 2 } else { sup }).min(130); if u.hp > 0 { continue; } let (squad, kind, ow, x, y, dir, b, cargo) = (u.squad, u.kind, u.owner, u.x, u.y, u.dir, u.in_b, std::mem::take(&mut u.cargo)); u.alive = false; u.in_b = 0; u.post = 0; if self.setup.mode!=MASS { self.free.push(id & 0xffff); }; if b != 0 { let bl = &mut self.buildings[b as usize - 1]; bl.inside.retain(|&q| q != id); if bl.inside.is_empty() && bl.def == 255 { bl.owner = NONE; } }
            let mut l = vec![]; let t = self.team(ow); self.near(x, y, 14 * M, |i, q, _| if self.team(q.owner) == t { l.push((i, if q.squad == squad { 13 } else if kind == k::OFFICER { 12 } else { 3 })); }); for (i, v) in l { let q = &mut self.units[i]; q.mor -= if q.led > self.tick { v / 2 } else { v }; }
            let p = &mut self.players[ow as usize]; p.pop -= 1; p.lost += 1; if self.foe(o, ow) { self.players[o as usize].kills += 1; }
            if self.setup.mode == MODE_ASSAULT && self.team(ow) != 0 { self.assault_tickets = (self.assault_tickets - 1).max(0); }
            self.ev.push(Ev::Death { id, kind, owner: ow, x, y, dir, blast });
            let boat = unit(kind).class.boat();
            for (i, c) in cargo.iter().enumerate() {
                if boat {
                    let shore = self.nav.snap(0, x, y);
                    if dist(x, y, shore.0, shore.1) <= 9 * M { if let Some(u) = self.get_mut(*c) { u.in_u = 0; u.x = shore.0; u.y = shore.1; u.px = u.x; u.py = u.y; u.hp = (u.hp - 80).max(1); } }
                    else { if let Some(u) = self.get_mut(*c) { u.in_u = 0; u.x = x; u.y = y; } self.hits.push((*c, 9999, 0, o, true)); }
                } else if let Some(u) = self.get_mut(*c) { u.in_u = 0; u.x = x + (i as i32 % 4 - 2) * 500; u.y = y + (i as i32 / 4 - 1) * 900; u.px = u.x; u.py = u.y; u.hp = (u.hp - 45).max(1); }
            }
            if unit(kind).class.vehicle() || unit(kind).class.craft() { self.ev.push(Ev::Boom { x, y, z: uz + 80, r: cm(260), k: 4 }); } }
    }
    // ---------------------------------------------------------------- bases, zones, fin
    fn tick_buildings(&mut self) {
        let mut cap = vec![0; self.players.len()];
        for i in 0..self.buildings.len() { let b = &mut self.buildings[i]; if b.def == 255 || b.down || b.owner == NONE { continue; } let id = b.id; if b.done < b.need { b.done += 2; if b.done >= b.need { self.ev.push(Ev::Built { b: id }); } continue; } cap[b.owner as usize] += rules().buildings[b.def as usize].pop; if let Some(&k) = b.queue.first() { b.prog += 2; if b.prog >= unit(k).time { b.prog = 0; b.queue.remove(0); let (o, r) = (b.owner, b.rally); let (x, y) = b.exit(350); let (cx, cy) = (b.x, b.y); let ud = unit(k); let p = if ud.class.boat() { self.water_spot(o, x, y).unwrap_or((x, y)) } else if ud.class.air() { (x, y) } else { self.nav.snap(ci(ud.class), x, y) }; let l = self.squad(k, o, p.0, p.1, heading(x - cx, y - cy)); let (rx, ry) = r.unwrap_or_else(|| { let d = polar(heading(x - cx, y - cy), if ud.class.air() { 24 * M } else { 6 * M }); (p.0 + d.0, p.1 + d.1) }); self.order(&l, Ok_::AMove, rx, ry, 0, false, 0, None); self.ev.push(Ev::Msg { p: o, k: 4 }); } } }
        let econ = self.has_econ();
        for (p, c) in self.players.iter_mut().zip(cap) { p.popmax = if !econ { 9999 } else { c.min(self.setup.size as i32) }; }
    }
    fn tick_zones(&mut self) {
        if self.begun == 0 { return; }
        let active_assault = (self.setup.mode == MODE_ASSAULT).then(|| self.assault_order.get(self.assault_stage as usize).copied()).flatten();
        for i in 0..self.zones.len() {
            if let Some(act) = active_assault { if i != act as usize { continue; } }
            let z = self.zones[i].clone(); let mut n = [0i32; 8]; let mut who = [NONE; 8]; self.near(z.x, z.y, 12 * M, |_, u, _| { if u.in_b != 0 || unit(u.kind).class.air() { return; } let t = self.team(u.owner) as usize & 7; n[t] += 1; if who[t] == NONE || u.owner < who[t] { who[t] = u.owner; } }); let present: Vec<usize> = (0..8).filter(|&t| n[t] > 0).collect(); let zz = &mut self.zones[i]; if present.len() == 1 { let t = present[0] as u8; let v = 4 + n[t as usize].min(12) / 2; if zz.team == t { zz.prog = (zz.prog + v).min(100); } else if zz.by == t || zz.prog == 0 { zz.by = t; if zz.team != NONE { zz.prog -= v; if zz.prog <= 0 { zz.team = NONE; zz.owner = NONE; zz.prog = 0; } } else { zz.prog += v; if zz.prog >= 100 { zz.prog = 100; zz.team = t; zz.owner = who[t as usize]; self.ev.push(Ev::Capture { z: i as u8, team: t }); } } } else { zz.prog -= v; if zz.prog <= 0 { zz.prog = 0; zz.by = t; if zz.team != NONE { zz.team = NONE; zz.owner = NONE; } } } }
        }
        if self.has_econ() && self.tick % 20 == 0 { for p in 0..self.players.len() { if !self.players[p].alive || self.setup.mode == MODE_WAVES && self.players[p].team != 0 { continue; } let hq = self.buildings.iter().any(|b| b.def == 0 && b.owner == p as u8 && !b.down); let t = self.players[p].team; let mates = self.players.iter().filter(|q| q.alive && q.team == t).count().max(1) as i32; let mut r = if hq { [50, 12] } else { [10, 0] }; for z in &self.zones { if z.team == t { match z.k { 1 => r[0] += 36 / mates, 2 => r[1] += 22 / mates, _ => { r[0] += 14 / mates; r[1] += 4 / mates; } } } } self.players[p].res[0] += r[0]; self.players[p].res[1] += r[1]; } }
    }
    /// Règles propres aux modes CTF, Assaut et Vagues.
    fn tick_modes(&mut self) {
        if self.begun == 0 || self.winner != NONE { return; }
        match self.setup.mode {
            MODE_CTF => {
                // Mise à jour des drapeaux (porteur, ramassage, retour, point)
                let home_ok: Vec<(u8, bool, i32, i32)> = self.ctf_flags.iter().map(|f| (f.team, f.carrier == 0 && f.x == f.home_x && f.y == f.home_y, f.home_x, f.home_y)).collect();
                for fi in 0..self.ctf_flags.len() {
                    let mut f = self.ctf_flags[fi].clone();
                    if f.carrier != 0 {
                        if let Some(u) = self.get(f.carrier).filter(|u| u.in_b == 0 && u.in_u == 0 && !u.rout) {
                            f.x = u.x; f.y = u.y;
                            let ct = self.team(u.owner);
                            if let Some(&(_, true, hx, hy)) = home_ok.iter().find(|h| h.0 == ct) {
                                if dist(f.x, f.y, hx, hy) <= 5 * M {
                                    self.ctf_score[ct as usize & 7] += 1;
                                    f.carrier = 0; f.x = f.home_x; f.y = f.home_y; f.drop_tick = 0;
                                    self.ev.push(Ev::Capture { z: 250, team: ct });
                                    if self.ctf_score[ct as usize & 7] >= CTF_GOAL { self.winner = ct; }
                                }
                            }
                        } else { f.carrier = 0; f.drop_tick = self.tick; }
                    } else {
                        let at_home = f.x == f.home_x && f.y == f.home_y;
                        if !at_home && self.tick >= f.drop_tick + 600 { f.x = f.home_x; f.y = f.home_y; f.drop_tick = 0; }
                        else {
                            let mut ret = false; let mut pick = 0u32; let mut best = i64::MAX;
                            self.near(f.x, f.y, 4 * M, |_, u, d| {
                                if u.in_b != 0 || u.in_u != 0 || u.rout || unit(u.kind).class.air() { return; }
                                if self.team(u.owner) == f.team { if !at_home { ret = true; } }
                                else if d < best { best = d; pick = u.id; }
                            });
                            if ret { f.x = f.home_x; f.y = f.home_y; f.drop_tick = 0; }
                            else if pick != 0 { f.carrier = pick; f.drop_tick = 0; self.ev.push(Ev::Obj { k: 3 }); }
                        }
                    }
                    self.ctf_flags[fi] = f;
                }
                // Renforts légers toutes les 45 s si sous 70 % de l'effectif
                if self.tick > self.begun && (self.tick - self.begun) % 900 == 0 {
                    let cap = (self.setup.size as i32 * 7 / 10).max(20);
                    let kinds = [k::RIFLE, k::SMG, k::CAV_RIFLE];
                    let k = kinds[((self.tick - self.begun) / 900) as usize % kinds.len()];
                    for p in 0..self.players.len() as u8 {
                        if self.players[p as usize].alive && self.players[p as usize].pop < cap {
                            let st = self.start_of(p); let dir = heading(self.w * M / 2 - st.0, self.h * M / 2 - st.1);
                            self.squad(k, p, st.0, st.1, dir);
                        }
                    }
                }
            }
            MODE_ASSAULT => {
                if let Some(&zi) = self.assault_order.get(self.assault_stage as usize) {
                    let z = &self.zones[zi as usize];
                    if z.team != 0 && z.team != NONE && z.prog >= 100 {
                        let win_t = z.team;
                        self.assault_stage += 1;
                        if self.assault_stage as usize >= self.assault_order.len() { self.winner = win_t; return; }
                        self.mode_end = self.mode_end.max(self.tick) + 3600; // +3 min par secteur pris
                        self.ev.push(Ev::Capture { z: zi, team: win_t });
                        // Renforts d'assaut sur le secteur conquis
                        for p in 0..self.players.len() as u8 {
                            if self.players[p as usize].alive && self.players[p as usize].team != 0 && self.assault_tickets > 0 {
                                let st = self.start_of(p); let dir = heading(self.w * M / 2 - st.0, self.h * M / 2 - st.1);
                                for &rk in &[k::RIFLE, k::SMG, k::GRENADIER] { self.squad(rk, p, st.0, st.1, dir); }
                            }
                        }
                    }
                }
                // Renforts continus de l'attaquant tant qu'il a des tickets
                if self.assault_tickets > 0 && self.tick > self.begun && (self.tick - self.begun) % 600 == 0 {
                    let cap = (self.setup.size as i32 * 6 / 10).max(24);
                    for p in 0..self.players.len() as u8 {
                        if self.players[p as usize].alive && self.players[p as usize].team != 0 && self.players[p as usize].pop < cap {
                            let st = self.start_of(p); let dir = heading(self.w * M / 2 - st.0, self.h * M / 2 - st.1);
                            let rk = if (self.tick / 600) % 3 == 0 { k::LTANK } else { k::RIFLE };
                            self.squad(rk, p, st.0, st.1, dir);
                        }
                    }
                }
            }
            MODE_WAVES => {
                let left = self.units.iter().filter(|u| u.alive && self.team(u.owner) != 0).count() as u32;
                self.wave_left = left;
                if left == 0 {
                    if self.wave >= WAVE_MAX { self.winner = 0; return; }
                    if self.wave_at == 0 {
                        // Vague repoussée : prime de ressources et pause de 16 s
                        let sup = (180 + self.wave as i32 * 45) * 10; let fuel = (50 + self.wave as i32 * 22) * 10;
                        for p in &mut self.players { if p.alive && p.team == 0 { p.res[0] += sup; p.res[1] += fuel; } }
                        self.wave_at = self.tick + 320;
                        self.ev.push(Ev::Capture { z: 251, team: 0 });
                    } else if self.tick >= self.wave_at {
                        self.wave += 1; self.wave_at = 0;
                        self.spawn_wave(self.wave);
                    }
                }
            }
            _ => {}
        }
    }
    /// Fait apparaître la vague `num` (1..=10) du mode Vagues et la lance vers la base des défenseurs.
    fn spawn_wave(&mut self, num: u8) {
        let foe_ps: Vec<u8> = (0..self.players.len() as u8).filter(|&p| self.players[p as usize].alive && self.players[p as usize].team != 0).collect();
        if foe_ps.is_empty() { return; }
        let target = self.buildings.iter().find(|b| !b.down && b.owner != NONE && self.team(b.owner) == 0).map(|b| (b.x, b.y)).unwrap_or_else(|| self.start_of(0));
        let water = self.has_water();
        let mut comp: Vec<u8> = match num {
            1 => vec![k::RIFLE, k::RIFLE, k::SABRE],
            2 => vec![k::RIFLE, k::RIFLE, k::SMG, k::GRENADIER],
            3 => vec![k::CAV_SABRE, k::CAV_RIFLE, k::SIDECAR, k::RIFLE],
            4 => vec![k::RIFLE, k::SMG, k::LMG, k::HMG, k::MORTAR],
            5 => vec![k::RIFLE, k::SMG, k::ACAR, k::LTANK, k::RECON],
            6 => vec![k::RIFLE, k::GRENADIER, k::FLAMER, k::TANK, k::LTANK, k::FIGHTER],
            7 => vec![k::RIFLE, k::SMG, k::TANK, k::TANK, k::MORTAR, k::FIGHTER, k::BOMBER],
            8 => vec![k::RIFLE, k::GRENADIER, k::HTANK, k::TANK, k::GUN, k::FLAK, k::FIGHTER],
            9 => vec![k::RIFLE, k::SMG, k::GRENADIER, k::HTANK, k::TANK, k::TANK, k::GUN, k::FIGHTER, k::BOMBER],
            _ => vec![k::RIFLE, k::SMG, k::GRENADIER, k::FLAMER, k::HTANK, k::HTANK, k::TANK, k::GUN, k::MORTAR, k::FIGHTER, k::FIGHTER, k::BOMBER],
        };
        if water && num >= 6 { comp.push(if num >= 9 { k::MONITOR } else { k::GUNBOAT }); }
        let scale = ((self.setup.size as usize).max(60) + 40) / 100;
        let mut spawned = vec![];
        for (idx, &p) in foe_ps.iter().enumerate() {
            let st = self.start_of(p); let dir = heading(target.0 - st.0, target.1 - st.1);
            for rep in 0..scale.max(1) {
                for (j, &kd) in comp.iter().enumerate() {
                    if idx > 0 && (j + rep) % foe_ps.len() != idx { continue; }
                    let off = polar(dir.wrapping_add(16384), ((j as i32 % 5) - 2) * 5 * M);
                    let ids = self.squad(kd, p, st.0 + off.0, st.1 + off.1, dir);
                    spawned.extend(ids);
                }
            }
        }
        self.wave_left = self.units.iter().filter(|u| u.alive && self.team(u.owner) != 0).count() as u32;
        if !spawned.is_empty() { self.order(&spawned, Ok_::AMove, target.0, target.1, 0, false, 0, None); }
    }
    fn defeat(&mut self, p: u8) { if !self.players[p as usize].alive { return; } self.players[p as usize].alive = false; self.ev.push(Ev::Defeat { p }); for i in 0..self.units.len() { if self.units[i].alive && self.units[i].owner == p { let id = self.units[i].id; self.hits.push((id, 9999, 0, NONE, false)); } } for b in &mut self.buildings { if b.owner == p && b.def != 255 { b.queue.clear(); b.owner = NONE; } } }
    fn check_end(&mut self) {
        if self.winner != NONE || matches!(self.setup.mode, DRILL | MASS) || self.begun == 0 || self.tick < 40 { return; }
        let mode = self.setup.mode;
        for p in 0..self.players.len() as u8 {
            if !self.players[p as usize].alive { continue; }
            if mode == MODE_WAVES && self.players[p as usize].team != 0 { continue; } // l'IA des vagues ne peut perdre que vague 10 achevée
            // Les survivants comptent aussi en transport, en garnison ou sans arme.
            let has_units = self.units.iter().any(|u| u.alive && u.owner == p);
            let has_prod = self.buildings.iter().any(|b| b.owner == p && !b.down && rules().buildings.get(b.def as usize).is_some_and(|d| d.pop > 0));
            let has_hq = self.buildings.iter().any(|b| b.owner == p && !b.down && b.def == 0);
            let ok = match mode {
                MODE_FIXED | MODE_CTF => has_units,
                MODE_SIEGE => if self.players[p as usize].team == 0 { has_hq } else { has_units },
                MODE_ASSAULT => if self.players[p as usize].team == 0 { has_units } else { has_units || self.assault_tickets > 0 },
                _ => has_prod || has_units,
            };
            if !ok { self.defeat(p); }
        }
        let mut t: Vec<u8> = self.players.iter().filter(|p| p.alive).map(|p| p.team).collect(); t.sort_unstable(); t.dedup(); let teams = { let mut a: Vec<u8> = self.players.iter().map(|p| p.team).collect(); a.sort_unstable(); a.dedup(); a.len() };
        if t.len() == 1 && teams > 1 { self.winner = t[0]; return; } if t.is_empty() { self.winner = 254; return; }
        match mode {
            MODE_SIEGE | MODE_ASSAULT => {
                if self.mode_end > 0 && self.tick >= self.mode_end { self.winner = 0; return; } // défenseurs tiennent jusqu'à la fin du chrono
            }
            MODE_CTF => {
                if self.setup.minutes > 0 && self.tick >= self.begun + self.setup.minutes as u32 * 60 * TPS {
                    let best = t.iter().copied().max_by_key(|&q| (self.ctf_score[q as usize & 7] as i64, self.score(q), 255 - q)).unwrap();
                    self.winner = best; return;
                }
            }
            MODE_WAVES => {}
            _ => {
                let top = t.iter().copied().max_by_key(|&q| (self.zones.iter().filter(|z| z.team == q).count(), 255 - q)).unwrap(); let n = self.zones.iter().filter(|z| z.team == top).count(); /* trois quarts des zones pendant 3 min */ if teams > 1 && n > 0 && n * 4 >= self.zones.len() * 3 { let q = top; if self.hold.0 == q { self.hold.1 += 20; if self.hold.1 >= 3600 { self.winner = q; } } else { self.hold = (q, 0); } } else { self.hold = (NONE, 0); }
                if self.setup.minutes > 0 && self.tick >= self.begun + self.setup.minutes as u32 * 60 * TPS { let mut b: Vec<(i64, u8)> = t.iter().map(|&q| (self.score(q), q)).collect(); b.sort_unstable(); self.winner = b.last().unwrap().1; }
            }
        }
    }
    /// Diagnostic : (unités à l'arrêt sans tirer depuis 10 s, unités à l'arrêt) parmi celles qui ont un ennemi visible à portée.
    pub fn mute(&self) -> (u32, u32) {
        let mut r = (0, 0); for u in &self.units { if !u.alive || u.in_u != 0 || u.moving || unit(u.kind).w.is_empty() { continue; } let mut any = false; self.near_foe(self.team(u.owner), u.x, u.y, Self::reach(u), |t, d| any |= t.in_b == 0 && self.spots(self.team(u.owner), t) && self.weapon_for(u, t, isqrt(d) as i32).is_some()); if any { r.1 += 1; r.0 += (u.still > 200 && self.tick > u.fire + 200 + unit(u.kind).w[0].reload as u32 * 5 / 4) as u32; } } r
    }
    pub fn score(&self, team: u8) -> i64 { let mut s = 0i64; for u in &self.units { if u.alive && self.team(u.owner) == team { let d = unit(u.kind); s += ((d.cost[0] + d.cost[1] * 2) / d.squad) as i64; } } for z in &self.zones { if z.team == team { s += 300; } } for b in &self.buildings { if b.def != 255 && !b.down && self.team(b.owner) == team { s += 300; } } s }
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64; let mut a = |v: u64| { h = (h ^ v).wrapping_mul(0x100000001b3); };
        a(self.rng.0);
        for u in &self.units { if u.alive { a(u.id as u64); a((u.x as u64) << 32 | u.y as u32 as u64); a((u.hp as u64) << 16 | u.dir as u64); } }
        for p in &self.players { a(p.res[0] as u64 ^ (p.res[1] as u64) << 32); }
        for b in &self.buildings { a(b.integrity() as u64); }
        for f in &self.ctf_flags { a((f.x as u64) << 32 | f.y as u32 as u64); a(f.carrier as u64); }
        a(u64::from_le_bytes(self.ctf_score)); a((self.assault_stage as u64) << 32 | self.wave as u64);
        h
    }
    pub fn save(&self) -> Vec<u8> { postcard::to_stdvec(self).unwrap() }
    pub fn restore(b: &[u8]) -> Option<Self> { postcard::from_bytes::<Self>(b).ok().filter(|w| w.sane()).map(|w| w.load()) }
    /// Cohérence d'un état reçu ou relu : tailles et indices.
    fn sane(&self) -> bool {
        let (w, h, np) = (self.w, self.h, self.players.len()); let c = (w.max(0) * h.max(0)) as usize; let own = |o: u8| o == NONE || (o as usize) < np; let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < w * M && y < h * M;
        self.map.w == w && self.map.h == h && MapData::from_bytes(&self.map.to_bytes()).is_some() && self.height.len() == self.map.height.len() && self.cover.len() == c && self.vis.len() == 8 && self.vis.iter().all(|v| v.len() == ((w / 4 + 1) * (h / 4 + 1)) as usize) && np <= 8 && self.setup.players.len() == np
            && (self.units.len() < 65536 || self.setup.mode==MASS && self.units.iter().enumerate().all(|(i,u)| u.id as usize==i+65536)) && self.units.iter().all(|u| !u.alive || (u.kind as usize) < rules().units.len() && (u.owner as usize) < np && at(u.x, u.y) && u.in_b as usize <= self.buildings.len() && (u.in_b == 0 || u.post as usize <= self.buildings[u.in_b as usize - 1].elems.len())) && self.free.iter().all(|f| (*f as usize) < self.units.len())
            && self.buildings.len() < 65535 && self.buildings.iter().enumerate().all(|(i, b)| b.id as usize == i + 1 && own(b.owner) && (b.free.as_ref().map_or(b.shape != 12 && b.len <= LEN && b.dep <= 10 && b.floors <= FLOORS, |p| b.shape == 12 && p.sane() && b.held.len() == b.elems.len() && (b.face.is_empty() || b.face.len() <= b.elems.len()) && b.elems.iter().all(|e| (e.side as usize) < b.dirs.len().max(2)))) && (b.coat.is_empty() || b.coat.len() == b.elems.len()) && b.signs.iter().all(|s| signed(s.2)) && b.plan as usize <= catalog().len() && b.elems.iter().all(|e| e.f <= 40) && (b.def == 255 || (b.def as usize) < rules().buildings.len()) && b.queue.iter().all(|k| (*k as usize) < rules().units.len())) && self.trees.len() <= OBJS && self.props.len() <= OBJS && self.props.iter().all(|p| p.up.len() < o::ROWS) && self.bridges.len() < 65535 && self.zones.iter().all(|z| own(z.owner)) && self.charges.iter().all(|c| c.b as usize <= self.buildings.len() && own(c.owner)) && self.mines.iter().all(|m| own(m.owner)) && self.falls.iter().all(|f| f.b > 0 && f.b as usize <= self.buildings.len() && own(f.owner))
            && self.ctf_flags.len() <= 8 && self.assault_order.iter().all(|&z| (z as usize) < self.zones.len())
    }
}
