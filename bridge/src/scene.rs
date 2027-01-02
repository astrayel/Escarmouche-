//! Du monde simulé vers des lots d'instances : tri par visibilité, niveaux de détail, animations.
use crate::{body::*, eglise::Church};
use godot::{classes::{MultiMesh, MultiMeshInstance3D, RenderingServer}, prelude::*};
use sim::{build::*, catalog::{family, material, shade, works, HEADS}, fx::*, plan::{self, Plan}, look::{BARE, KEEP}, map::{g, o, Obj}, nav::BLOCK, rules::*, world::*};
use std::{collections::HashMap, sync::Arc};
pub const F: f32 = 1.0 / M as f32;
pub const ANG: f32 = std::f32::consts::TAU / 65536.0;
const STRIDE: usize = 20;
pub fn rgb(i: u8) -> [f32; 3] { [[0.16, 0.34, 0.78], [0.72, 0.13, 0.09], [0.16, 0.52, 0.17], [0.86, 0.58, 0.06], [0.46, 0.18, 0.62], [0.05, 0.52, 0.55], [0.82, 0.34, 0.08], [0.42, 0.44, 0.46]][i as usize % 8] }
/// Teinte de tissu ou de peinture : couleur du joueur désaturée.
fn cloth(i: u8) -> [f32; 3] { let c = rgb(i); let g = (c[0] + c[1] + c[2]) / 3.0 * 1.15; c.map(|v| v + (g - v) * 0.38) }
pub struct Lod { /* le modèle, puis son jumeau simplifié qui ne sert qu'aux ombres */ mms: Vec<(Gd<MultiMeshInstance3D>, Gd<MultiMesh>)>, dist: f32, data: Vec<f32>, key: Vec<u32>, stamp: Vec<u32>, used: usize, free: usize, cap: usize, loose: bool, shown: bool }
impl Lod {
    /// Rang stable d'une image à l'autre pour une même clé : les vecteurs de mouvement restent justes.
    fn slot(&mut self, key: u32, at: &mut u32, now: u32) -> &mut [f32] {
        let mut i = *at as usize; if i >= self.key.len() || self.key[i] != key || self.stamp[i] == now { while self.free < self.key.len() && now - self.stamp[self.free] < 2 { self.free += 1; } i = self.free; if i == self.key.len() { self.key.push(key); self.stamp.push(0); self.data.resize((i + 1) * STRIDE, 0.0); } self.key[i] = key; *at = i as u32; }
        self.stamp[i] = now; self.used += 1; &mut self.data[i * STRIDE..][..STRIDE]
    }
    /// Ordre d'arrivée conservé (particules triées, surimpressions).
    fn next(&mut self) -> &mut [f32] { self.loose = true; let i = self.used; self.used += 1; if self.data.len() < self.used * STRIDE { self.data.resize(self.used * STRIDE, 0.0); } &mut self.data[i * STRIDE..][..STRIDE] }
    fn flush(&mut self, rs: &mut RenderingServer, now: u32) {
        if self.used == 0 && !self.shown { self.key.clear(); self.stamp.clear(); self.data.clear(); self.free = 0; return; }
        let mut n = self.used; if !self.loose {
            let mut l = self.key.len(); let thin = l > self.used * 2 + 32; let mut i = 0; while i < l { if self.stamp[i] == now { i += 1; continue; } while l > i && self.stamp[l - 1] != now { l -= 1; } if i >= l { break; } if thin { l -= 1; self.key[i] = self.key[l]; self.stamp[i] = now; self.data.copy_within(l * STRIDE..(l + 1) * STRIDE, i * STRIDE); } else { self.data[i * STRIDE..][..STRIDE].fill(0.0); } i += 1; }
            self.key.truncate(l); self.stamp.truncate(l); n = l; }
        if n > self.cap { self.cap = (n * 3 / 2).max(16); } self.data.resize(self.cap * STRIDE, 0.0); let buf = (n > 0).then(|| PackedFloat32Array::from(self.data.as_slice())); self.data.truncate(n * STRIDE); self.used = 0; self.free = 0;
        let show = n > 0; let turn = show != self.shown; self.shown = show; // un lot vide coûte ses appels de dessin s'il reste visible
        for (node, mm) in &mut self.mms { if turn { node.set_visible(show); } if let Some(b) = &buf { if mm.get_instance_count() != self.cap as i32 { mm.set_instance_count(self.cap as i32); } rs.multimesh_set_buffer(mm.get_rid(), b); } mm.set_visible_instance_count(n as i32); }
    }
}
pub struct Batch { lods: Vec<Lod>, pub radius: f32 }
impl Batch { fn put(&mut self, v: &View, key: u32, at: &mut u32, m: &[f32; 12], col: &[f32; 4], cus: [f32; 4]) { let d2 = (m[3] - v.cam.x).powi(2) + (m[7] - v.cam.y).powi(2) + (m[11] - v.cam.z).powi(2); if let Some(l) = self.lods.iter_mut().find(|l| d2 < l.dist * l.dist) { fill(l.slot(key, at, v.now), m, col, &cus); } } }
fn fill(d: &mut [f32], m: &[f32; 12], col: &[f32; 4], cus: &[f32; 4]) { d[..12].copy_from_slice(m); d[12..16].copy_from_slice(col); d[16..].copy_from_slice(cus); }
/// Point de vue de l'image courante.
pub struct View<'a> { pub cam: Vector3, pub planes: &'a [Plane], pub now: u32 }
impl View<'_> { pub fn sees(&self, x: f32, y: f32, z: f32, r: f32) -> bool { self.planes.iter().all(|p| p.normal.x * x + p.normal.y * y + p.normal.z * z - p.d <= r) } }
#[derive(Clone, Copy)]
pub struct Inst { pub b: u16, pub m: [f32; 12], pub col: [f32; 4], /* décor : abscisse et hauteur dans la façade, graine, ton (voir model.gdshader) */ pub cus: [f32; 4], /* tours par seconde autour de l'axe z */ pub spin: f32, pub key: u32, pub at: u32, /* pièce de bâtiment, 0 : inamovible. Une pièce absente au rafraîchissement suivant tombe */ pub src: u32 }
/// Repère : colonnes x, y, z puis origine -> lignes 3x4 attendues par MultiMesh.
pub fn xf(p: [f32; 3], yaw: f32, s: [f32; 3]) -> [f32; 12] { let (sn, cs) = yaw.sin_cos(); [cs * s[0], 0.0, sn * s[2], p[0], 0.0, s[1], 0.0, p[1], -sn * s[0], 0.0, cs * s[2], p[2]] }
pub fn mul(a: [f32; 12], b: [f32; 12]) -> [f32; 12] { let mut r = [0.0; 12]; for i in 0..3 { for j in 0..4 { r[i * 4 + j] = (0..3).map(|k| a[i * 4 + k] * b[k * 4 + j]).sum::<f32>() + if j == 3 { a[i * 4 + 3] } else { 0.0 }; } } r }
pub fn tilt(axis: f32, a: f32) -> [f32; 12] { let (x, z) = (axis.cos(), -axis.sin()); let (s, c) = a.sin_cos(); let t = 1.0 - c; [t * x * x + c, -s * z, t * x * z, 0.0, s * z, c, -s * x, 0.0, t * x * z, s * x, t * z * z + c, 0.0] }
pub fn hash(i: u32) -> f32 { ((i.wrapping_mul(2654435761) >> 12) & 1023) as f32 / 1023.0 }
#[derive(Clone, Copy, Default)]
pub struct Us { pub supported: bool, pub id: u32, pub kind: u8, pub owner: u8, pub x: f32, pub y: f32, pub z: f32, pub dir: u16, pub tdir: u16, pub hp: f32, pub show: bool, pub inside: bool, pub moving: bool, pub still: u16, pub fire: u32, pub fk: u8, pub ord: Ok_, pub mines: u8, pub tgt: bool, pub rout: bool, pub slope: [f32; 2], /* tireur visible à sa fenêtre */ pub post: bool, /* suppression 0..100 */ pub supp: f32, /* avancement rechargement 0..1, <0 hors rechargement */ pub reload: f32, pub magic_cd: u16 }
#[derive(Clone, Copy, Default)]
struct An { pose_age: f32, pose: (f32,f32,f32), at: [u32; 4], id: u32, b: u16, clip: Set, alt: u8, /* tirages d'attente */ turn: u32, /* écart de cap au repos */ off: f32, t: f32, phase: f32, row: f32, blend: f32, old: f32, wheel: f32, trail: f32, y: f32, slope: [f32; 2], tur: f32, /* suspension : tangage et roulis, leurs vitesses, allure et cap précédents */ sus: [f32; 2], sv: [f32; 2], sp: f32, yaw: f32, /* réactions et transitions en cours */ hit: u8, hit_tick: u32, cast_tick: u32, trans: u8, trans_t: f32, was_crawl: bool, was_mv: bool }
/// Corps (`clip`) ou épave.
struct Corpse { b: u16, m: [f32; 12], col: [f32; 4], t: f32, clip: Option<Clip>, tdir: f32, key: u32, at: u32, arc: Arc_, down: bool }
/// Animal du décor, sans effet sur la partie. `h` > 0 : oiseau.
struct Beast { b: u16, p: [f32; 3], yaw: f32, v: f32, t: f32, phase: f32, clip: Set, s: f32, home: [f32; 2], h: f32, at: u32 }
/// Première image, nombre d'images, images bouclées en fin de clip, puis images par seconde ou mètres par cycle.
#[derive(serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Clip(f32, f32, f32, f32);
impl Clip {
    /// Images à mélanger et part de la seconde, pour une position en images. La fin tourne en boucle ou reste figée.
    fn row(&self, f: f32) -> (f32, f32, f32) { let Clip(s, n, l, _) = *self; let once = n - l; let f = if f < once { f } else if l > 0.0 { once + (f - once) % l } else { n - 1.0 }; let i = f.floor(); (s + i, s + if i + 1.0 < n { i + 1.0 } else if l > 0.0 { once } else { i }, f - i) }
    /// Clip lancé il y a `t` secondes ; la respiration qui le termine dure `BREATH`.
    fn since(&self, t: f32) -> (f32, f32, f32) { let once = self.1 - self.2; let f = t.max(0.0) * self.3; self.row(if f < once || once == 0.0 { f } else { once + (f - once) / self.3 * self.2 / BREATH }) }
    fn cycle(&self, phase: f32) -> (f32, f32, f32) { self.row(phase * self.1) }
    fn dur(&self) -> f32 { if self.3 > 0.0 { self.1 / self.3 } else { 0.5 } }
}
const BREATH: f32 = 3.2;
const DEFAULT_CLIP: [(Clip, f32); 1] = [(Clip(0.0, 1.0, 0.0, 1.0), 1.0)];
#[derive(serde::Deserialize, Clone)]
pub struct Table { clips: HashMap<String, Clip>, #[serde(default)] sets: HashMap<String, Vec<String>>, #[serde(default)] poids: HashMap<String, f32> }
/// Jeu de clips compilé pour une table (commune ou propre à un modèle), partagé entre lots de même table.
#[derive(Clone, Default)]
pub struct ClipSet { sets: Vec<Vec<(Clip, f32)>> }
impl ClipSet {
    fn from_table(t: &Table) -> Self {
        let sets = SETS.iter().map(|n| t.sets.get(*n).map_or_else(Vec::new, |l| l.iter().filter_map(|c| t.clips.get(c).map(|&k| (k, t.poids.get(c).copied().unwrap_or(1.0).max(0.001)))).take(255).collect())).collect();
        Self { sets }
    }
    fn merged(tabs: &HashMap<String, Table>) -> Self {
        let sets = SETS.iter().map(|n| tabs.values().filter_map(|t| Some((t, t.sets.get(*n)?))).flat_map(|(t, l)| l.iter().filter_map(|c| t.clips.get(c).map(|&k| (k, t.poids.get(c).copied().unwrap_or(1.0).max(0.001))))).take(255).collect()).collect();
        Self { sets }
    }
    fn has(&self, s: Set) -> bool { self.sets.get(s as usize).is_some_and(|l| !l.is_empty()) }
    fn get(&self, s: Set) -> &[(Clip, f32)] { self.sets.get(s as usize).filter(|l| !l.is_empty()).map_or(&DEFAULT_CLIP, Vec::as_slice) }
}
/// Écriteau libre saisi par le joueur : matrice 3×4, texte, couleur de fond.
#[derive(Clone)]
pub struct SignText { pub m: [f32; 12], pub text: String, pub col: [f32; 3] }
#[derive(Default)]
pub struct Scene { pub hidden_bases: std::collections::HashSet<u32>, pub batches: Vec<Batch>, pub names: HashMap<String, u16>, /* nombre de variantes d'un modèle : nom, nom-1, nom-2… */ alts: HashMap<String, u32>, pub tabs: HashMap<String, Table>, tab_clips: HashMap<String, Arc<ClipSet>>, own_clips: HashMap<String, Arc<ClipSet>>, batch_clips: Vec<Arc<ClipSet>>, default_clips: Arc<ClipSet>, /* TREES, PROPS, BUILDS, SPANS, RAILS */ pub fixed: [Vec<Vec<Inst>>; 5], /* écriteaux libres par bâtiment */ pub sign_texts: Vec<Vec<SignText>>, /* porteurs de drapeaux CTF : (couleur, id unité) */ pub ctf_carriers: Vec<(u8, u32)>, /* mailles de CELL m */ grid: Vec<Vec<(u8, u32)>>, gw: usize, nk: u32, frame: u32, beasts: Vec<Beast>, rng: Option<Rng>, pub extra: Vec<Inst>, falling: Vec<(usize, f32)>, bodies: Vec<Body>, /* solides en chute admis à la fois */ pub debris: usize, pub thuds: Vec<Thud>, /* souffles et tirs (cible, cap, arme) du tic */ pub blasts: Vec<Blast>, pub shots: Vec<(f32, f32, f32, Wk)>, pending_hits: HashMap<u32, (Set, u32)>, pending_casts: HashMap<u32, u32>, pub trails: Vec<f32>, corpses: Vec<Corpse>, an: Vec<An>, pub drawn: usize, pub time: f32 }
/// Jeux de variantes, dans l'ordre de `SETS` (35 anciens puis 29 nouveaux).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[repr(u8)]
pub enum Set { #[default] Idle, IdleShort, IdleLead, Run, RunFight, Walk, Flee, Haul, Aim, AimBolt, Kneel, KneelBolt, Prone, ProneBolt, Throw, Dig, Mend, Gunner, Loader, Spotter, DeathB, DeathF, SIdle, SRun, SStrike, CIdleS, CGallopS, CStrike, CGStrike, CIdleR, CGallopR, CAim, CGAim, CDeath, Graze, Crawl, WalkHurt, Cower, HitBullet, HitBlade, HitBlast, FireHurt, Window, Reload, ReloadKneel, ReloadProne, ProneIn, ProneOut, Mine, Plant, Build, Cast, DeathBlast, DeathBurn, DeathProne, DeathRun, Setup, MgGunner, MgLoader, MortarGunner, MortarLoader, CWalk, CFlee, CDeathRun }
#[cfg(test)] const OLD_SETS: usize = 35;
pub const SETS: [&str; 64] = ["idle", "idle_short", "idle_lead", "run", "run_fight", "walk", "flee", "haul", "aim", "aimb", "kneel", "kneelb", "prone", "proneb", "throw", "dig", "mend", "gunner", "loader", "spotter", "deathb", "deathf", "sidle", "srun", "sstrike", "cidle_s", "cgallop_s", "cstrike", "cgstrike", "cidle_r", "cgallop_r", "caim", "cgaim", "cdeath", "graze", "crawl", "walk_hurt", "cower", "hit_bullet", "hit_blade", "hit_blast", "fire_hurt", "window", "reload", "reload_kneel", "reload_prone", "prone_in", "prone_out", "mine", "plant", "build", "cast", "death_blast", "death_burn", "death_prone", "death_run", "setup", "mg_gunner", "mg_loader", "mortar_gunner", "mortar_loader", "cwalk", "cflee", "cdeath_run"];
/// Seuils d'animation (vitesse de marche, PV blessé, suppression pour ramper).
const AMBLE: f32 = 1.9;
const CWALK_IN: f32 = 2.0;
const CWALK_OUT: f32 = 2.5;
const HURT_HP: f32 = 0.35;
const CRAWL_IN: f32 = 70.0;
const CRAWL_OUT: f32 = 55.0;
impl Set {
    fn from_u8(v: u8) -> Option<Self> { (v < SETS.len() as u8).then(|| unsafe { std::mem::transmute(v) }) }
    /// Attente : une variante nouvelle à la fin de chaque geste.
    fn rests(self) -> bool { use Set::*; matches!(self, Idle | IdleShort | IdleLead | SIdle | CIdleS | CIdleR) }
    /// Coup unique : variante tirée à chaque coup ou réaction.
    fn blow(self) -> bool { use Set::*; matches!(self, Throw | SStrike | CStrike | CGStrike | Cast | HitBullet | HitBlade | HitBlast) }
    /// Travaux et cycles sans déviation de cap.
    fn works(self) -> bool { use Set::*; matches!(self, Dig | Mend | Mine | Plant | Build | Setup | Cower) }
    /// Rechargement à durée imposée.
    fn reloads(self) -> bool { use Set::*; matches!(self, Reload | ReloadKneel | ReloadProne) }
    fn prone(self) -> bool { use Set::*; matches!(self, Prone | ProneBolt | ReloadProne | Crawl | ProneIn) }
    fn standing(self) -> bool { use Set::*; !matches!(self, Prone | ProneBolt | ReloadProne | Crawl | Kneel | KneelBolt | ReloadKneel | ProneIn) }
}
/// Faits d'une unité à pied ou à cheval pour la cascade pure de choix d'état.
#[derive(Clone, Copy, Default)]
pub struct UnitAnim { pub supported: bool, pub kind: u8, pub horse: bool, pub sab: bool, pub bolt: bool, pub short: bool, pub gren: bool, pub mv: bool, pub sp: f32, pub rout: bool, pub engaged: bool, pub firing: bool, pub since: f32, pub fire: u32, pub fk: u8, pub ord: Ok_, pub post: bool, pub still: u16, pub id_hash: f32, pub hp: f32, pub supp: f32, pub reload: f32, pub prev: Set, pub was_crawl: bool, pub hit: Option<Set>, pub casting: bool, pub trans: Option<Set> }
/// Cascade pure de choix d'état (testable sans Godot).
pub fn choose_set(u: &UnitAnim, has: &impl Fn(Set) -> bool) -> Set {
    use Set::*;
    let arm = |auto: Set, b: Set| if u.bolt { b } else { auto };
    if u.horse {
        return if u.mv {
            if u.rout && has(CFlee) { CFlee }
            else if u.sab && u.firing { CGStrike }
            else if !u.sab && u.engaged && u.since < 0.6 { CGAim }
            else if u.sp < if u.prev == CWalk { CWALK_OUT } else { CWALK_IN } && has(CWalk) { CWalk }
            else if u.sab { CGallopS } else { CGallopR }
        } else if u.sab { if u.firing { CStrike } else { CIdleS } }
        else if u.engaged { CAim } else { CIdleR };
    }
    if u.mv {
        return if u.rout && !u.sab { Flee }
        else if !u.rout && u.supp > if u.prev == Crawl { CRAWL_OUT } else { CRAWL_IN } && has(Crawl) { Crawl }
        else if !u.rout && u.hp < HURT_HP && u.sp < if u.prev == WalkHurt { AMBLE + 0.3 } else { AMBLE } && has(WalkHurt) { WalkHurt }
        else if u.sab { SRun }
        else if u.engaged { RunFight }
        else if u.sp < if u.prev == Walk { AMBLE + 0.3 } else { AMBLE } { Walk }
        else if u.short { RunFight } else { Run };
    }
    // Immobile à pied : posture de visée (window > couché > fire_hurt > genou > debout).
    let lmg_sniper = matches!(u.kind, k::LMG | k::SNIPER);
    let stay_prone = !u.post && !u.supported && sim::world::low_stance(u.kind, u.still, u.supp as i32, u.engaged || u.firing || u.reload >= 0., u.was_crawl);
    let aim_posture = || -> Set {
        if u.post { if has(Window) { Window } else { arm(Aim, AimBolt) } }
        else if u.supported { arm(Kneel,KneelBolt) }
        else if stay_prone { arm(Prone, ProneBolt) }
        else if u.hp < HURT_HP && has(FireHurt) { FireHurt }
        else if u.still > 30 && u.kind != k::FLAMER && u.id_hash > 0.35 { arm(Kneel, KneelBolt) }
        else { arm(Aim, AimBolt) }
    };
    if u.casting && has(Cast) { return Cast; }
    if u.firing && u.fk != 9 {
        return if u.sab { SStrike } else if u.gren && u.fk == 0 { Throw } else { aim_posture() };
    }
    if let Some(hs) = u.hit { if u.prev.standing() && has(hs) { return hs; } }
    if u.sab { return if u.rout && has(Cower) { Cower } else { SIdle }; }
    match u.ord {
        Ok_::Mine => return if has(Mine) { Mine } else { Dig },
        Ok_::Charge => return if has(Plant) { Plant } else { Dig },
        Ok_::Bridge if u.kind == k::SAPPER && has(Build) => return Build,
        Ok_::Dig => return Dig,
        _ => {}
    }
    if u.fk == 9 && u.fire > 0 && u.since < 1.2 { return Mend; }
    if u.gren && u.fk == 0 && u.fire > 0 && u.since < 0.95 { return Throw; }
    if u.reload >= 0.0 {
        if stay_prone && has(ReloadProne) { return ReloadProne; }
        if !u.post && !stay_prone && u.still > 30 && u.kind != k::FLAMER && u.id_hash > 0.35 && has(ReloadKneel) { return ReloadKneel; }
        if !stay_prone && has(Reload) { return Reload; }
        return aim_posture();
    }
    if let Some(tr) = u.trans { if has(tr) { return tr; } }
    let want = if u.engaged && u.fk != 9 { aim_posture() }
        else if stay_prone && !u.rout { arm(Prone, ProneBolt) }
        else if !u.post && u.still > 200 && lmg_sniper && u.supported { arm(Kneel,KneelBolt) }
        else if u.rout && has(Cower) { Cower }
        else { match u.kind { k::OFFICER => IdleLead, _ if u.short => IdleShort, _ => Idle } };
    if want.prone() && !u.prev.prone() && has(ProneIn) { return ProneIn; }
    if !want.prone() && u.prev.prone() && has(ProneOut) { return ProneOut; }
    want
}
/// Choix d'état de mort : souffle, flammes, couché, en mouvement, dos/face.
pub fn choose_death(horse: bool, from_floor: bool, push: bool, burn: bool, was_prone: bool, was_mv: bool, back: bool, has: &impl Fn(Set) -> bool) -> Set {
    use Set::*;
    if horse { return if was_mv && has(CDeathRun) { CDeathRun } else { CDeath }; }
    if from_floor { return if back { DeathB } else { DeathF }; }
    if push && has(DeathBlast) { DeathBlast }
    else if burn && has(DeathBurn) { DeathBurn }
    else if was_prone && has(DeathProne) { DeathProne }
    else if was_mv && has(DeathRun) { DeathRun }
    else if back { DeathB } else { DeathF }
}
/// Choix d'état d'un servant de pièce (`j` = 0 tireur, 1 chargeur, 2 observateur).
pub fn choose_crew(kind: u8, class: Class, moving: bool, sp: f32, dig: bool, j: usize, has: &impl Fn(Set) -> bool) -> Set {
    use Set::*;
    if moving { return if class == Class::Gun { Haul } else if sp < AMBLE { Walk } else { Run }; }
    if dig { return if has(Setup) { Setup } else { Dig }; }
    match (kind, j) {
        (k::HMG, 0) if has(MgGunner) => MgGunner,
        (k::HMG, 1) if has(MgLoader) => MgLoader,
        (k::MORTAR, 0) if has(MortarGunner) => MortarGunner,
        (k::MORTAR, 1) if has(MortarLoader) => MortarLoader,
        _ => [Gunner, Loader, Spotter][j],
    }
}
/// États effectivement joués par un modèle d'origine, déduits directement de la cascade.
pub fn played_sets(model: &str) -> Vec<&'static str> {
    let base = model.strip_suffix("_b").or_else(|| model.strip_suffix("_r")).unwrap_or(model);
    let mut seen = [false; 64];
    let all = |_: Set| true;
    if base == "crew" {
        for &(wk, cls) in &[(k::GUN, Class::Gun), (k::ATGUN, Class::Gun), (k::FLAK, Class::Gun), (k::HMG, Class::Foot), (k::MORTAR, Class::Foot)] {
            let n = posts(wk).len();
            for mv in [false, true] {
                for sp in [1.0, 2.5] {
                    for dig in [false, true] {
                        for j in 0..n { seen[choose_crew(wk, cls, mv, sp, dig, j, &all) as usize] = true; }
                    }
                }
            }
        }
        for push in [false, true] { for back in [false, true] { seen[choose_death(false, false, push, false, false, false, back, &all) as usize] = true; } }
        return SETS.iter().enumerate().filter(|(i, _)| seen[*i]).map(|(_, &s)| s).collect();
    }
    let Some(ki) = rules().units.iter().position(|u| u.id == base && !u.custom) else { return vec![]; };
    let kind = ki as u8; let d = unit(kind);
    if !matches!(d.class, Class::Foot | Class::Horse) || d.crew > 0 { return vec![]; }
    let horse = d.class == Class::Horse;
    let sab = kind == k::SABRE || kind == k::CAV_SABRE;
    let bolt = matches!(kind, k::RIFLE | k::SNIPER | k::GRENADIER | k::SAPPER);
    let short = matches!(kind, k::SMG | k::FLAMER | k::MEDIC | k::GRENADIER | k::OFFICER);
    let gren = kind == k::GRENADIER;
    let has_mag = d.w.iter().any(|w| w.mag > 0);
    let has_heal = d.heal > 0;
    let ords: &[Ok_] = if horse || sab { &[Ok_::Idle] } else if kind == k::SAPPER { &[Ok_::Idle, Ok_::Dig, Ok_::Mine, Ok_::Charge, Ok_::Bridge] } else { &[Ok_::Idle, Ok_::Dig] };
    let fks: &[u8] = if has_heal { &[0, 9] } else { &[0] };
    let reloads: &[f32] = if has_mag { &[-1.0, 0.5] } else { &[-1.0] };
    let hits: &[Option<Set>] = if horse { &[None] } else { &[None, Some(Set::HitBullet), Some(Set::HitBlade), Some(Set::HitBlast)] };
    let prevs: &[Set] = if horse { &[Set::CIdleR] } else { &[Set::Idle, Set::Crawl, Set::Prone, Set::ProneBolt] };
    for &mv in &[false, true] {
        for &sp in if mv { &[1.0_f32, 2.5, 6.0][..] } else { &[0.0_f32][..] } {
            for &rout in &[false, true] {
                for &engaged in &[false, true] {
                    for &(firing, fire, since) in &[(false, 0u32, 99.0_f32), (false, 1, 2.0), (false, 1, 0.8), (true, 1, 0.2)] {
                        for &ord in ords {
                            for &fk in fks {
                                for &post in if horse { &[false][..] } else { &[false, true][..] } {
                                    for &still in if mv { &[0u16][..] } else { &[0u16, 20, 40, 220][..] } {
                                        for &id_hash in &[0.1_f32, 0.8] {
                                            for &hp in &[0.2_f32, 1.0] {
                                                for &supp in &[0.0_f32, 60.0, 80.0] {
                                                    for &reload in reloads {
                                                        for &prev in prevs {
                                                            for &was_crawl in &[false, true] {
                                                                for &hit in hits {
                                                                    let u = UnitAnim { supported: false, kind, horse, sab, bolt, short, gren, mv, sp, rout, engaged, firing, since, fire, fk, ord, post, still, id_hash, hp, supp, reload, prev, was_crawl, hit, casting: false, trans: None };
                                                                    seen[choose_set(&u, &all) as usize] = true;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for push in [false, true] {
        for burn in [false, true] {
            for was_prone in [false, true] {
                for was_mv in [false, true] {
                    for back in [false, true] {
                        seen[choose_death(horse, false, push, burn, was_prone, was_mv, back, &all) as usize] = true;
                    }
                }
            }
        }
    }
    SETS.iter().enumerate().filter(|(i, _)| seen[*i]).map(|(_, &s)| s).collect()
}
fn pick(l: &[(Clip, f32)], h: f32) -> usize {
    if l.len() <= 1 { return 0; }
    let tot: f32 = l.iter().map(|c| c.1).sum();
    if tot <= 0.0 { return ((h * l.len() as f32) as usize).min(l.len() - 1); }
    let mut t = h.clamp(0.0, 0.999999) * tot;
    for (i, &(_, w)) in l.iter().enumerate() { t -= w; if t < 0.0 { return i; } }
    l.len() - 1
}
fn pick_alt(l: &[(Clip, f32)], id: u32, s: Set, event_tick: u32) -> usize {
    pick(l, if s.blow() { hash(id ^ event_tick.wrapping_mul(97)) } else { hash(id ^ 0x5A17) })
}
fn variant_dur(cs: &ClipSet, id: u32, s: Set, event_tick: u32) -> f32 {
    let l = cs.get(s);
    if l.is_empty() { return 0.0; }
    l[pick_alt(l, id, s, event_tick)].0.dur()
}
pub const TREES: usize = 0; pub const PROPS: usize = 1; pub const BUILDS: usize = 2; pub const SPANS: usize = 3; const RAILS: usize = 4; const CHIMNEY: u32 = 1 << 20; pub const TRIM: u32 = 1 << 21; /* à la suite de TRIM */ const SIGN: usize = 1 << 21; const CORNER: u32 = 1 << 23; const CELL: f32 = 32.0;
/// Places des servants autour de leur pièce : (x, z) en mètres.
fn posts(kind: u8) -> &'static [(f32, f32)] { match kind { k::GUN => &[(-0.95, -0.7), (0.95, -0.9), (0.55, -2.3)], k::ATGUN => &[(-0.75, -0.6), (0.8, -0.8), (0.1, -2.0)], k::MORTAR => &[(-0.75, -0.25), (0.75, -0.2), (0.2, -1.1)], k::HMG => &[(0.0, -0.85), (0.72, -0.55)], k::FLAK => &[(-0.36, -0.85), (0.75, -0.3), (0.3, -1.4)], _ => &[] } }
pub const BURN: f32 = 1.0;
/// Teinte d'instance d'un matériau : le gris des modules teintables (`crepi`, `briq`… d'assetgen/world.py), une fois éclairé, rend sa couleur.
pub fn hue(code: u8) -> [f32; 3] { let m = material(code); let c = tone(u32::from_str_radix(&m.rgb, 16).unwrap_or(0xffffff)); /* joints et patine grisent un mur nu, l'enduit garde sa couleur */ let k = if m.fam == "plaster" { 0.08 } else { 0.4 }; let l = 0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2]; c.map(|v| v + (l - v) * k) }
fn tone(v: u32) -> [f32; 3] { [16, 8, 0].map(|k| ((v >> k & 255) as f32 / 255.0).powf(2.2) / 1.42) }
/// Motif d'appareil tracé par model.gdshader sur les ouvrages d'un seul tenant et les cheminées.
fn course(fam: &str) -> f32 { ["", "brick", "stone", "wood", "iron"].iter().position(|f| *f == fam).unwrap_or(0) as f32 }
fn corner(skin: u8) -> &'static str { match family(skin) { "wood" | "half" | "iron" => "corner_beam", "conc" => "corner_conc", _ => "corner_stone" } }
/// Gravats d'une famille de mur.
fn rubble(fam: &str) -> &'static str { match fam { "stone" | "conc" => "stone", "wood" => "wood", _ => "brick" } }
/// Menuiseries des magasins et des portails.
const SHOP: [[f32; 3]; 8] = [[0.13, 0.25, 0.18], [0.36, 0.09, 0.08], [0.12, 0.18, 0.30], [0.26, 0.16, 0.09], [0.10, 0.26, 0.28], [0.44, 0.29, 0.10], [0.17, 0.17, 0.16], [0.34, 0.33, 0.26]];
/// Hauteur du centre d'une tourelle capable de sauter (voir RIG dans assets.gd).
fn turret(kind: u8) -> Option<f32> { match kind { k::TANK => Some(1.52), k::LTANK => Some(1.27), k::HTANK => Some(1.95), k::ACAR => Some(1.7), k::GUNBOAT => Some(1.35), k::MONITOR => Some(1.75), _ => None } }
const LIE: f32 = std::f32::consts::FRAC_PI_2;
impl Scene {
    pub fn reset(&mut self) { self.hidden_bases.clear(); self.fixed.iter_mut().for_each(|f| f.clear()); self.sign_texts.clear(); self.ctf_carriers.clear(); self.grid.clear(); self.beasts.clear(); self.extra.clear(); self.falling.clear(); self.bodies.clear(); self.thuds.clear(); self.corpses.clear(); self.an.clear(); self.pending_hits.clear(); self.pending_casts.clear(); }
    /// Détecte les coups reçus (sans mort) et les lancements de pouvoirs sur un tic consommé.
    pub fn note_tick(&mut self, prev: &[Us], cur: &[Us], ev: &[Ev], tick: u32) {
        let near_hit = |tx: f32, ty: f32, p: &Us, c: &Us| (tx - c.x).hypot(ty - c.z) < 0.6 || (tx - p.x).hypot(ty - p.z) < 0.6;
        for (p, c) in prev.iter().zip(cur.iter()) {
            if c.id == 0 || p.id != c.id { continue; }
            if c.magic_cd > p.magic_cd { self.pending_casts.insert(c.id, tick); }
            if c.hp > 0.0 && c.hp < p.hp && !c.inside {
                let mut kind = None;
                for e in ev {
                    if let Ev::Boom { x, y, r, k, .. } = e {
                        if *k != 5 {
                            let (bx, bz, br) = (*x as f32 * F, *y as f32 * F, *r as f32 * F);
                            if (bx - c.x).hypot(bz - c.z) <= br || (bx - p.x).hypot(bz - p.z) <= br { kind = Some(Set::HitBlast); break; }
                        }
                    }
                }
                if kind.is_none() {
                    for e in ev {
                        if let Ev::Shot { k: Wk::Sabre, tx, ty, hit: true, .. } = e {
                            if near_hit(*tx as f32 * F, *ty as f32 * F, p, c) { kind = Some(Set::HitBlade); break; }
                        }
                    }
                }
                if kind.is_none() {
                    for e in ev {
                        if let Ev::Shot { k, tx, ty, hit: true, .. } = e {
                            if matches!(k, Wk::Rifle | Wk::Smg | Wk::Lmg | Wk::Sniper | Wk::Hmg) && near_hit(*tx as f32 * F, *ty as f32 * F, p, c) { kind = Some(Set::HitBullet); break; }
                        }
                    }
                }
                if let Some(hs) = kind { self.pending_hits.insert(c.id, (hs, tick)); }
            }
        }
    }
    pub fn drop_batches(&mut self) { self.batches.clear(); self.names.clear(); self.alts.clear(); self.own_clips.clear(); self.batch_clips.clear(); }
    fn default_table_for(name: &str) -> &'static str { if name.starts_with("cav_") || matches!(name, "cow" | "sheep" | "deer") { "horse" } else { "foot" } }
    fn clip_set_for(&self, name: &str) -> Arc<ClipSet> { self.own_clips.get(name).or_else(|| self.tab_clips.get(Self::default_table_for(name))).cloned().unwrap_or_else(|| self.default_clips.clone()) }
    pub fn set_tables(&mut self, tabs: HashMap<String, Table>) {
        self.tab_clips = tabs.iter().map(|(k, t)| (k.clone(), Arc::new(ClipSet::from_table(t)))).collect();
        self.default_clips = Arc::new(ClipSet::merged(&tabs));
        self.tabs = tabs;
        if !self.batches.is_empty() {
            let mut bc = vec![self.default_clips.clone(); self.batches.len()];
            for (n, &b) in &self.names { if let Some(slot) = bc.get_mut(b as usize) { *slot = self.clip_set_for(n); } }
            self.batch_clips = bc;
        }
    }
    /// Déclare la table d'animation d'un modèle : JSON brut d'une table propre ou nom d'une table commune partagée.
    pub fn set_model_table(&mut self, name: &str, spec: &str) -> Result<(), String> {
        let cs = if spec.trim_start().starts_with('{') {
            let t: Table = serde_json::from_str(spec).map_err(|e| e.to_string())?;
            Arc::new(ClipSet::from_table(&t))
        } else {
            self.tab_clips.get(spec).cloned().ok_or_else(|| format!("table inconnue : {spec}"))?
        };
        self.own_clips.insert(name.into(), cs.clone());
        if let Some(&b) = self.names.get(name) { if let Some(slot) = self.batch_clips.get_mut(b as usize) { *slot = cs; } }
        Ok(())
    }
    fn cs_of(&self, b: Option<u16>) -> &ClipSet { b.and_then(|i| self.batch_clips.get(i as usize)).unwrap_or(&self.default_clips) }
    fn clips_of(&self, b: Option<u16>, s: Set) -> &[(Clip, f32)] { self.cs_of(b).get(s) }
    pub fn add_batch(&mut self, name: String, lods: impl Iterator<Item = (Vec<Gd<MultiMeshInstance3D>>, f32)>, radius: f32) { if let Some((n, k)) = name.rsplit_once('-').and_then(|(n, k)| Some((n, k.parse::<u32>().ok()?))) { let a = self.alts.entry(n.into()).or_default(); *a = (*a).max(k); } let cs = self.clip_set_for(&name); self.names.insert(name, self.batches.len() as u16); self.batches.push(Batch { lods: lods.map(|(l, dist)| Lod { mms: l.into_iter().filter_map(|mut i| { i.set_visible(false); let m = i.get_multimesh()?; Some((i, m)) }).collect(), dist, data: vec![], key: vec![], stamp: vec![], used: 0, free: 0, cap: 0, loose: false, shown: false }).collect(), radius }); self.batch_clips.push(cs); }
    fn inst(&self, n: &str, m: [f32; 12], col: [f32; 4]) -> Option<Inst> { self.names.get(n).map(|&b| Inst { b, m, col, cus: [0.0, 0.0, 0.0, 0.5], spin: 0.0, key: 0, at: 0, src: 0 }) }
    /// Variante tirée par `seed`, stable d'une reconstruction à l'autre.
    pub fn vary(&self, n: &str, seed: u32, m: [f32; 12], col: [f32; 4]) -> Option<Inst> { let k = (hash(seed ^ 0x5bd1) * 1023.0) as u32 % (self.alts.get(n).copied().unwrap_or(0) + 1); let q = if k > 0 { self.inst(&format!("{n}-{k}"), m, col) } else { self.inst(n, m, col) }; q.map(|q| Inst { cus: [0.0, 0.0, (seed % 251) as f32, hash(seed ^ 0x2f)], ..q }) }
    /// Modèles de tout le décor d'une carte et leurs repères, relatifs à `at`.
    pub fn model_parts(&self, w: &World, at: [f32; 3]) -> std::collections::BTreeMap<String, Vec<f32>> {
        let mut s = Scene { names: self.names.clone(), alts: self.alts.clone(), tabs: self.tabs.clone(), ..Default::default() }; s.build_all(w); let names: HashMap<u16, &String> = self.names.iter().map(|(n, b)| (*b, n)).collect(); let mut out = std::collections::BTreeMap::<String, Vec<f32>>::new();
        for q in s.fixed.iter().flatten().flatten().chain(&s.extra) { let mut m = q.m; for i in 0..3 { m[i * 4 + 3] -= at[i]; } out.entry(names[&q.b].clone()).or_default().extend(m); } out
    }
    fn key(&mut self) -> u32 { self.nk += 1; self.nk }
    /// Remplace un objet fixe ; le premier passage le range dans sa maille.
    pub fn set(&mut self, k: usize, i: usize, x: f32, z: f32, mut v: Vec<Inst>) { for q in &mut v { q.key = self.key(); } if self.fixed[k].len() <= i { self.fixed[k].resize(i + 1, vec![]); let c = (z / CELL).max(0.0) as usize * self.gw + ((x / CELL).max(0.0) as usize).min(self.gw - 1); if let Some(c) = self.grid.get_mut(c) { c.push((k as u8, i as u32)); } } self.fixed[k][i] = v; }
    pub fn build_all(&mut self, w: &World) { self.build_for(w, NONE); }
    pub fn build_for(&mut self, w: &World, team: u8) { self.reset(); self.gw = (w.w as f32 / CELL) as usize + 1; self.grid = vec![vec![]; self.gw * ((w.h as f32 / CELL) as usize + 1)]; for i in 0..w.trees.len() { self.tree(w, i, 9.0); } for i in 0..w.props.len() { self.prop(w, i); } for i in 0..w.buildings.len() { self.building(w, i, team); } for i in 0..w.bridges.len() { self.bridge(w, i); } for (i, q) in w.map.objs.iter().filter(|q| q.k == o::RAIL).enumerate() { self.rail(w, i, q); } self.extras(w); self.stock(w); }
    pub fn tree(&mut self, w: &World, i: usize, t: f32) {
        let q = &w.trees[i]; let (x, z) = (q.x as f32 * F, q.y as f32 * F); let y = w.z(q.x, q.y) as f32 / 100.0; let h = hash(i as u32); let s = 0.82 + 0.4 * h; let base = xf([x, y, z], h * 6.28, [s; 3]); let mut v = vec![];
        let m = if q.hp > 0 { base } else { let k = (t / 1.5).min(1.0); let a = (k * k * 1.2).min(1.0) * 1.42 + if k >= 1.0 { 0.0 } else { (k * 9.0).sin() * 0.02 }; let mut r = tilt(q.fall as f32 * ANG, a); r[3] = x; r[7] = y + 0.12 * k; r[11] = z; mul(r, xf([0.0; 3], h * 6.28, [s; 3])) };
        // Palettes des 10 essences : chêne, érable, peuplier, sapin, mort, bouleau, pin, saule, cyprès, buisson.
        let pal = [[0.27, 0.36, 0.10], [0.50, 0.36, 0.09], [0.33, 0.39, 0.13], [0.15, 0.20, 0.07], [0.25, 0.25, 0.20], [0.42, 0.48, 0.14], [0.17, 0.26, 0.09], [0.34, 0.44, 0.19], [0.11, 0.19, 0.08], [0.22, 0.34, 0.10]];
        let k = q.k.min(9); let c = pal[k as usize]; let j = 0.85 + 0.3 * hash(i as u32 * 7 + 3); let dead = if q.hp > 0 { 0.0 } else { 0.35 };
        v.extend(self.inst(&format!("tree{k}"), m, [1.0, 1.0, 1.0, dead])); if k != 4 { v.extend(self.inst(&format!("tree{k}_f"), m, [c[0] * j, c[1] * j * (0.95 + 0.1 * h), c[2] * j, dead])); } if q.hp <= 0 { v.extend(self.inst("stump", xf([x, y, z], h * 6.28, [s * 0.9; 3]), [1.0, 1.0, 1.0, 0.2])); }
        self.set(TREES, i, x, z, v);
    }
    /// Tronçon de voie de 2 m, incliné selon le sol.
    fn rail(&mut self, w: &World, i: usize, q: &Obj) {
        let (s, c) = (q.rot as f32 * ANG).sin_cos(); let (x, z) = (q.x as f32 / 100.0, q.y as f32 / 100.0); let y = |t: f32| w.z(((x + s * t) / F) as i32, ((z + c * t) / F) as i32) as f32 / 100.0; let (a, b) = (y(-1.0), y(1.0)); let k = (b - a) / 2.0; let l = (1.0 + k * k).sqrt();
        let v = self.vary("rail", i as u32, [s, 0.0, -c, x, k / l, 1.0, 0.0, (a + b) / 2.0, c, 0.0, s, z], [1.0, 1.0, 1.0, 0.0]).into_iter().collect(); self.set(RAILS, i, x, z, v);
    }
    pub fn fell(&mut self, i: usize) { self.falling.push((i, 0.0)); }
    pub fn prop(&mut self, w: &World, i: usize) {
        let q = &w.props[i]; let h = hash(i as u32); let yaw = q.rot as f32 * ANG; let live = q.hp > 0;
        let gy = if o::water_prop(q.k) { w.map.water_at(q.x, q.y) as f32 / 100.0 } else if o::PORTS.contains(&q.k) { w.foot_z(q.x, q.y) as f32 / 100.0 } else { w.z(q.x, q.y) as f32 / 100.0 - 0.03 };
        let p = [q.x as f32 * F, gy, q.y as f32 * F];
        if o::WHEELS.contains(&q.k) { return self.wheel(i, (q.k - o::WHEEL) as usize, p, yaw, live, h); }
        let (n, s, burnt) = match (q.k, live) { (o::WIRE, true) => ("wire", [1.0; 3], 0.0), (o::WIRE, _) => ("wire", [1.25, 0.16, 1.0], 0.3), (o::SANDBAG, true) => ("sandbag", [1.0; 3], 0.0), (o::SANDBAG, _) => ("sandbag_x", [1.0; 3], 0.25), (o::WALL, true) => ("wall", [1.0; 3], 0.0), (o::WALL, _) => ("wall_x", [1.0; 3], 0.2), (o::FENCE, true) => ("fence", [1.0; 3], 0.0), (o::FENCE, _) => ("fence_x", [1.0; 3], 0.2),
            (o::LOGS | o::PLANKS | o::COAL | o::CASTINGS | o::STALL, _) => (["logs", "planks", "coal", "castings", "stall"][(q.k - o::LOGS) as usize], if live { [1.0; 3] } else { [1.2, 0.25, 1.1] }, if live { 0.0 } else { 0.4 }), (o::HAY, true) => ("hay", [1.0; 3], 0.0), (o::HAY, _) => ("hay", [1.25, 0.22, 1.2], 0.6),
            (o::BOULDER, _) => (if h > 0.5 { "boulder0" } else { "boulder1" }, [if live { 0.75 + 0.55 * h } else { 0.45 }; 3], 0.0), (o::LAMP, _) => ("lamp", [1.0; 3], if live { 0.0 } else { 0.3 }), (o::CART, true) => ("cart", [1.0; 3], 0.0), (o::CART, _) => ("cart", [1.05, 0.4, 1.0], 0.55), (o::FUEL, true) => ("fuel", [1.0; 3], 0.0), (o::FUEL, _) => ("fuel", [1.2, 0.25, 1.2], 1.0),
            (o::QUAY, _) => ("quay", if live { [1.0; 3] } else { [1.0, 0.65, 1.0] }, if live { 0.0 } else { 0.45 }), (o::PIER, _) => ("pier", if live { [1.0; 3] } else { [1.05, 0.5, 1.0] }, if live { 0.0 } else { 0.45 }),
            (o::CRANE, _) => ("crane", [1.0; 3], if live { 0.0 } else { 0.45 }), (o::BOLLARD, _) => ("bollard", [1.0; 3], if live { 0.0 } else { 0.35 }),
            (o::CARGO, true) => ("cargo", [1.0; 3], 0.0), (o::CARGO, _) => ("cargo", [1.2, 0.25, 1.15], 0.5),
            (o::BARGE, _) => ("barge", [1.0; 3], if live { 0.0 } else { 0.5 }), (o::BUOY, _) => ("buoy", [1.0; 3], if live { 0.0 } else { 0.4 }), (o::LIGHTHOUSE, _) => ("lighthouse", [1.0; 3], if live { 0.0 } else { 0.45 }),
            (_, true) => ("hedgehog", [1.0; 3], 0.0), _ => ("", [1.0; 3], 0.0) };
        let turn = if h > 0.5 && matches!(q.k, o::WIRE | o::SANDBAG | o::WALL | o::FENCE) { std::f32::consts::PI } else { 0.0 }; let mut m = xf(p, yaw + turn, s);
        if !live && matches!(q.k, o::LAMP | o::CRANE | o::LIGHTHOUSE) { m = mul(m, tilt(h * 6.28, 1.45)); m[7] += 0.15; }
        if !live && matches!(q.k, o::BARGE | o::BUOY) { m = mul(m, tilt(h * 6.28, 0.35)); m[7] -= 0.45; }
        let put = |n: &str, i: u32, m, burnt| self.vary(n, i, m, [1.0, 1.0, 1.0, burnt]).map(|q| Inst { cus: [0.0, 0.0, 0.0, 0.5], ..q }); let mut v: Vec<Inst> = put(n, i as u32, m, burnt).into_iter().collect();
        // assises posées dessus ; les gravats de celles qui sont tombées s'étalent de part et d'autre
        let (mut y, up) = (p[1] + o::tall(q.k) as f32 / 100.0, q.rows().count()); for (j, c) in q.up.iter().enumerate() {
            let id = i as u32 + (j as u32 + 1) * 7919; let r = hash(id); let n = match c.0 { o::WALL => "wall", o::FENCE => "fence", _ => "sandbag" }; let flip = if r > 0.5 { std::f32::consts::PI } else { 0.0 };
            if j < up { v.extend(put(n, id, xf([p[0], y, p[2]], yaw + flip, [1.0; 3]), 0.0)); y += o::tall(c.0) as f32 / 100.0; }
            else if j < up + 3 { let k = (0.5 + 0.7 * r) * if j % 2 == 0 { 1.0 } else { -1.0 }; v.extend(put(&format!("{n}_x"), id, xf([p[0] + yaw.cos() * k, p[1], p[2] - yaw.sin() * k], yaw + flip + r - 0.5, [1.0; 3]), 0.2)); } }
        self.set(PROPS, i, p[0], p[2], v);
    }
    /// Roue à eau et son bâti, posés au niveau de l'eau ; brisée, elle s'arrête de travers.
    fn wheel(&mut self, i: usize, k: usize, p: [f32; 3], yaw: f32, live: bool, h: f32) {
        let m = xf(p, yaw, [1.0; 3]); let hub = mul(m, xf([0.0, [1.45, 1.3, 1.0][k], 0.0], 0.0, [1.0; 3])); let c = [1.0, 1.0, 1.0, if live { 0.0 } else { 0.35 }];
        let v = self.inst(&format!("wheel_bed{k}"), m, c).into_iter().chain(self.inst(&format!("wheel{k}"), if live { hub } else { let mut m = mul(hub, tilt(h * 6.28, 0.35)); m[7] -= 0.45; m }, c).map(|q| Inst { spin: if live { 0.1 + 0.05 * h } else { 0.0 }, ..q })).collect(); self.set(PROPS, i, p[0], p[2], v);
    }
    /// Emprise réelle : repère de chaque élément, dans l'ordre où `Plan::raise` les pose.
    fn fit(b: &Building, p: &Plan, root: &[f32; 12]) -> Vec<[f32; 12]> {
        let fh = b.fh() as f32 / 100.0; let top = b.floors as f32 * fh; let mid = |a: plan::V, b: plan::V| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0); let walls: Vec<_> = p.edges().collect(); let (bays, ends) = p.roofs(); let flat: Vec<_> = bays.iter().filter(|q| !q.over).collect();
        // colonnes x, y, z et origine ; x est retourné au besoin pour que l'intérieur du modèle reste à l'intérieur
        let mat = |x: [f32; 3], y: f32, z: plan::V, o: [f32; 3]| { let k = if x[0] * z.1 - x[2] * z.0 < 0.0 { -1.0 } else { 1.0 }; mul(*root, [x[0] * k, 0.0, z.0, o[0], x[1] * k, y, 0.0, o[1], x[2] * k, 0.0, z.1, o[2]]) }; let (mut slab, mut roof, mut gable) = (0, 0, 0);
        b.elems.iter().map(|e| { let y = e.f as f32 * fh; match e.k {
            Ek::Slab => { let q = flat[slab % flat.len().max(1)]; slab += 1; let (a, c, m) = (mid(q.e[0][0], q.e[0][1]), mid(q.e[1][0], q.e[1][1]), mid(q.r[0], q.r[1])); mat([(q.r[1].0 - q.r[0].0) / 2.0, 0.0, (q.r[1].1 - q.r[0].1) / 2.0], 1.0, ((a.0 - c.0) * 0.158, (a.1 - c.1) * 0.158), [m.0, y, m.1]) }
            Ek::Roof => { let q = &bays[(roof / 2) % bays.len().max(1)]; let g = q.e[roof % 2]; roof += 1; let (r, c) = (mid(q.r[0], q.r[1]), mid(g[0], g[1])); let h = (q.h[0] + q.h[1]) / 2.0; let k = 0.255; // léger recouvrement entre travées
                mat([(q.r[1].0 - q.r[0].0 + g[1].0 - g[0].0) * k, (q.h[1] - q.h[0]) * k, (q.r[1].1 - q.r[0].1 + g[1].1 - g[0].1) * k], if b.roof == 3 { 1.0 } else { (h / 2.2).max(0.12) }, ((c.0 - r.0) / 3.0, (c.1 - r.1) / 3.0), [r.0, top, r.1]) }
            Ek::Gable => { let q = &ends[gable % ends.len().max(1)]; gable += 1; let d = (q.b.0 - q.a.0, q.b.1 - q.a.1); let l = plan::len(d); let m = mid(q.a, q.b); mat([d.0 / 6.0, 0.0, d.1 / 6.0], if b.roof == 3 { 1.0 } else { (q.h / 2.2).max(0.05) }, (-d.1 / l, d.0 / l), [m.0, top, m.1]) }
            Ek::Spire => { let (a, c) = walls[0]; let l = plan::len((c.0 - a.0, c.1 - a.1)); let k = l / 4.0; let d = ((c.0 - a.0) / l, (c.1 - a.1) / l); mat([d.0 * k, 0.0, d.1 * k], k, (-d.1 * k, d.0 * k), [0.0, y, 0.0]) }
            _ => { let (a, c) = walls[e.side as usize]; let d = (c.0 - a.0, c.1 - a.1); let l = plan::len(d).max(0.01); let k = 0.5 / plan::panels(a, c) as f32; mat([d.0 * k, 0.0, d.1 * k], fh / 2.6, (-d.1 / l, d.0 / l), [e.lx as f32 / 100.0, y, e.lz as f32 / 100.0]) } } }).collect()
    }
    /// Basilique : une pièce sculptée par élément.
    fn monument(&self, b: &Building, p: &Plan, root: [f32; 12]) -> Vec<Inst> {
        let turn = mul(root, xf([0.0; 3], p.yaw as f32 * ANG, [1.0; 3])); let mut v = vec![]; for (n, (e, q)) in b.elems.iter().zip(plan::parts(p.kind)).enumerate() {
            if e.st < 2 { v.extend(self.inst(q.name, mul(turn, xf(q.p, (q.deg as f32).to_radians(), [q.s[0], q.s[1], 1.0])), [1.0, 1.0, 1.0, e.st as f32 * 0.35]).map(|i| Inst { src: n as u32 + 1, ..i })); continue; }
            let (id, wide) = (n as u32 * 7 + b.id, if q.name.starts_with("bas_tour") { 1.6 } else { 1.0 }); for k in 0..if wide > 1.0 { 4 } else { 2 } { let [r, t] = [0, 1].map(|j| hash(id * 5 + k * 2 + j)); v.extend(self.vary("ruin_stone", id + k, mul(root, xf([e.lx as f32 / 100.0 + (r - 0.5) * 6.0 * wide, -0.1, e.lz as f32 / 100.0 + (t - 0.5) * 6.0 * wide], r * 6.28, [1.3 * wide, (1.2 + t) * wide, 1.3 * wide])), [1.0, 1.0, 1.0, 0.15])); } } v
    }
    pub fn building(&mut self, w: &World, i: usize, team: u8) {
        let base = &w.buildings[i];
        if base.def != 255 && crate::hidden_deployment(w, team, base.owner) {
            // Réserver son emplacement dans la grille pour le début du combat.
            self.hidden_bases.insert(base.id);
            self.set(BUILDS, i, base.x as f32 * F, base.y as f32 * F, vec![]);
            return;
        }
        let b = &w.buildings[i]; let yaw = b.rot as f32 * ANG; let (bx, bz) = (b.x as f32 * F, b.y as f32 * F); let by = w.bz(b) as f32 / 100.0; let root = xf([bx, by, bz], yaw, [1.0; 3]); let mut v = vec![]; let fh = b.fh() as f32 / 100.0;
        if let Some(p) = b.free.as_ref().filter(|p| p.monument()) { v = self.monument(b, p, root); self.shed(b, i, &v); self.set(BUILDS, i, bx, bz, v); return; } let church = Church::of(b); let real = b.free.is_some(); let fit = b.free.as_ref().map(|p| Self::fit(b, p, &root)).or_else(|| (b.shape == 1).then(|| Church::chevet(b, &root))); let ang = |e: &Elem| if real { b.dirs[e.side as usize] as f32 * ANG } else { e.side as f32 * std::f32::consts::FRAC_PI_2 };
        let flue = Self::flue(b); let mat = match b.roof { 1 => "slate", 2 => "iron", 3 => "flat", 4 => "shed", 5 => "mans", _ => "tile" }; let hv = hash(b.id * 31); let coated = |code: u8| { let c = hue(code).map(|v| v * (0.92 + 0.16 * hv)); [c[0], c[1], c[2], (b.soot as f32 / 90.0).min(1.0) * 0.45] }; let col = coated(b.skin); let tone = |i: usize| coated(b.coat(i)); let own = if b.owner != 255 && b.def != 255 { let c = rgb(w.setup.players[b.owner as usize].color); [c[0], c[1], c[2], 0.0] } else { [1.0, 1.0, 1.0, 0.0] };
        let shown = if b.done >= b.need { usize::MAX } else { b.elems.len() * b.done.max(0) as usize / b.need.max(1) as usize }; let (l, d) = (b.len as f32, b.dep as f32); if b.shape > 3 && !real { let v = self.block(w, b, root, 1.0 - b.integrity() as f32 / 100.0); self.shed(b, i, &v); self.set(BUILDS, i, bx, bz, v); return; } let mut rub = [0u8; 64]; let pile = rubble(family(b.skin));
        let at = |x: f32, y: f32, z: f32, a: f32, s: [f32; 3]| mul(root, xf([x, y, z], a, s)); let mut first = true; let paint = { let c = SHOP[(hash(b.id * 91 + 5) * 1023.0) as usize % SHOP.len()]; [c[0], c[1], c[2], 0.0] }; let full = b.elems.iter().all(|e| e.st == 0) && b.done >= b.need;
        // élément de façade ou de toit : l'abscisse se poursuit d'un module au suivant, la graine et le ton sont ceux du pan et du bâtiment
        let part = |n: &str, i: usize, e: &Elem, m: [f32; 12]| { let m = fit.as_ref().map_or(m, |f| f[i]); let (s, c) = ang(e).sin_cos(); let (x, z) = (e.lx as f32 / 100.0, e.lz as f32 / 100.0); self.vary(n, b.id * 131 + i as u32, m, tone(i)).map(|q| Inst { cus: [x * c - z * s, if e.k == Ek::Roof { 0.0 } else { e.f as f32 * fh }, (b.id % 61 * 4 + e.side as u32) as f32, hash(b.id * 7 + (e.k == Ek::Roof) as u32)], src: i as u32 + 1, ..q }) }; let fixed = |q: Option<Inst>| q.map(|q| Inst { src: 0, ..q });
        for (n, e) in b.elems.iter().enumerate() {
            let (x, z) = (e.lx as f32 / 100.0, e.lz as f32 / 100.0); let y = e.f as f32 * fh; let a = ang(e); let let_ = b.letter(n); let skin = family(b.coat(n)); let kind = match e.k { Ek::Solid => "solid", Ek::Window => if let_ == Some(b'a') && !matches!(skin, "wood" | "half") { "tall" } else { "window" }, Ek::Door => "door", _ => "" }; let own_ = match let_ { Some(b'v') => "shop", Some(b'D') => "shopdoor", Some(b'g') => "gate", Some(b'o') => "open", Some(b'b') => if skin == "conc" { "cbay" } else { "bay" }, None if b.shape == 3 && e.k == Ek::Window => "bay", _ => "" };
            if n >= shown { if kind != "" && e.f == 0 { v.extend(fixed(part("plinth", n, e, at(x, 0.05, z, a, [1.0; 3])))); } continue; }
            if kind != "" { if e.f == 0 && !(b.shape == 1 && e.side == 1 && z != 0.0) { v.extend(fixed(part("plinth", n, e, at(x, 0.0, z, a, [1.0; 3])))); } if e.st < 2 { v.extend(part(&if own_ != "" { format!("{own_}{}", e.st) } else if let Some(n) = church.as_ref().and_then(|c| c.panel(b, e, skin)) { n } else { format!("{kind}_{skin}{}", e.st) }, n, e, at(x, y, z, a, [1.0; 3])).map(|q| if matches!(let_, Some(b'v' | b'D' | b'g')) { Inst { col: paint, ..q } } else { q })); } else if e.f == 0 { v.extend(fixed(part(&format!("solid_{skin}2"), n, e, at(x, 0.0, z, a, [1.0; 3])))); } }
            else { match e.k {
                Ek::Slab if e.st < 2 && !full => v.extend(part(&format!("slab{}", e.st), n, e, at(x, y, 0.0, 0.0, [1.0, 1.0, d / 3.0 * 0.95]))),
                Ek::Roof if e.st < 2 && church.is_some() => { let hip = b.shape == 1 && x > l - 1.5; v.extend(part(&format!("{}_{}{}", if hip { "croupe" } else { "toiture" }, Church::roof(b), e.st), n, e, root).map(|mut q| { if !hip { for k in [1, 5, 9] { q.m[k] *= Church::steep(); } } q })); }
                Ek::Roof if e.st < 2 => { v.extend(part(&format!("roof_{mat}{}", e.st), n, e, if b.roof == 4 && e.side == 2 { at(x, y, -d, 0.0, [1.0, 1.0, d / 3.0]) } else { at(x, y, 0.0, a, [1.0, 1.0, d / 3.0]) })); if first && b.roof < 2 && hv > 0.2 { v.extend(self.inst(flue.0, if let Some(f) = &fit { let m = f[n]; let k = 0.85 + 0.5 * hv; let p = [m[3] + m[2] * 0.6, m[7] + m[5] * 2.2 - 0.25 * k, m[11] + m[10] * 0.6]; xf(p, m[2].atan2(m[10]), [0.9; 3]) } else { at(x, y + 1.9, (0.3 * d).min(0.9), 0.0, [0.9; 3]) }, [flue.1[0], flue.1[1], flue.1[2], col[3]]).map(|q| Inst { src: CHIMNEY, cus: flue.2, ..q })); } first = false; }
                Ek::Roof => first = false,
                Ek::Gable if e.st < 2 && church.is_some() && matches!(skin, "plaster" | "stone" | "brick") => v.extend(part(&format!("pignon_{skin}{}", e.st), n, e, root).map(|mut q| { q.m[5] *= Church::steep(); q })),
                Ek::Gable if e.st < 2 => v.extend(part(&match if church.is_some() { 0 } else { b.roof } { 3 => format!("gable_flat{}", e.st), 4 => format!("gable_shed_{}{}{}", if skin == "conc" { "conc" } else { "brick" }, if e.side == 3 { "w" } else { "" }, e.st), 5 => format!("gable_mans_{}{}", if matches!(skin, "stone" | "brick") { skin } else { "plaster" }, e.st), _ => format!("gable_{skin}{}", e.st) }, n, e, at(x, y, 0.0, a, [d / 3.0, 1.0, 1.0]))), Ek::Spire if e.st < 2 => v.extend(part(&format!("spire_{}{}", Church::cap(b), e.st), n, e, at(0.0, y, 0.0, 0.0, [1.0; 3]))), _ => {} } }
            if e.st == 2 { let s = (e.side as usize * 8 + ((x + z).abs() as usize / 2) % 8) & 31; rub[s] += 1; if rub[s] <= 2 && matches!(e.k, Ek::Solid | Ek::Window | Ek::Door | Ek::Gable) { let (sa, ca) = a.sin_cos(); let id = n as u32 * 13 + b.id * 101; let [r, t, u, g] = [0, 1, 2, 3].map(|k| hash(id * 4 + k)); let o = if rub[s] == 1 { 0.55 + 0.5 * t } else { -0.7 - 0.5 * t }; let j = (u - 0.5) * 1.3; v.extend(self.vary(&format!("pile_{pile}"), id, at(x + sa * o + ca * j, -0.04, z + ca * o - sa * j, a + r * 0.9 - 0.45 + if g > 0.5 { std::f32::consts::PI } else { 0.0 }, [0.8 + 0.5 * u, 0.6 + 0.6 * r + if b.down { 0.35 } else { 0.0 }, 0.85 + 0.4 * t]), [1.0, 1.0, 1.0, 0.25])); } }
        }
        if let Some(p) = &b.free { self.quoins(b, p, root, col, &mut v); } else if !b.down || b.shape == 2 || matches!(b.wreck, ruin::FRONT..=ruin::SHELL) { for c in 0..4 { let (sx, sz) = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)][c]; for f in if b.shape == 1 && c < 2 { 0..0 /* chevet à pans */ } else { 0..b.floors } { let live = b.elems.iter().enumerate().position(|(n, e)| n < shown && e.f == f && e.st < 2 && !matches!(e.k, Ek::Slab | Ek::Roof | Ek::Gable | Ek::Spire) && { let (ex, ez) = (e.lx as f32 / 100.0, e.lz as f32 / 100.0); (ex - sx * l).abs() < 1.1 && (ez - sz * d).abs() < 1.1 }); if let Some(n) = live { v.extend(self.inst(corner(b.coat(n)), at(sx * l, f as f32 * fh, sz * d, [0.0, 1.5708, 3.1416, -1.5708][c], [1.0; 3]), tone(n)).map(|q| Inst { cus: [0.0, f as f32 * fh, (b.id % 61 * 4) as f32, hash(b.id * 7)], src: CORNER + c as u32 * 32 + f as u32, ..q })); } } } }
        let mut stx = vec![];
        if !b.down && b.done >= b.need { self.trim(b, root, col, paint, &ang, &mut v, &mut stx); }
        if self.sign_texts.len() <= i { self.sign_texts.resize(i + 1, vec![]); }
        self.sign_texts[i] = stx;
        if let Some(c) = church.filter(|_| !b.down && b.done >= b.need) { c.trim(self, b, root, &tone, &mut v); }
        if b.down {
            // tas central : bas sous les murs restés debout, déporté du côté de l'affaissement
            let (lx, lz) = (b.lean as f32 * ANG - yaw).sin_cos(); let (k, o) = match b.wreck { ruin::HEAP => (1.0, 0.0), ruin::SPREAD => (0.75, 1.9), ruin::TOPPLE => (0.55, 0.6), _ => (0.62, 0.5) }; let n = (l / 2.4).ceil().max(1.0) as i32; let heap = b.free.as_ref().map(|p| { let c = p.cells(); let n = (c.len() / 14).clamp(1, 24); (0..n).map(|i| { let q = c[(i * 2 + 1) * c.len() / (2 * n)]; [q.0 as f32 + 0.5 - bx, q.1 as f32 + 0.5 - bz] }).collect::<Vec<_>>() }); let n = heap.as_ref().map_or(n, |h| h.len() as i32);
            for i in 0..n { let id = i as u32 + b.id * 17; let [r, t, u] = [0, 1, 2].map(|k| hash(id * 3 + k)); v.extend(self.vary(&format!("ruin_{pile}"), id, { let c = heap.as_ref().map_or([(i as f32 + 0.5) * 2.0 * l / n as f32 - l, 0.0], |h| h[i as usize]); at(c[0] + t - 0.5 + lx * o, -0.1, c[1] + (u - 0.5) * 0.9 + lz * o, r * 6.28, [0.88 + 0.25 * t, (0.8 + 0.25 * b.floors as f32) * (0.8 + 0.35 * u) * k, 0.88 + 0.25 * r]) }, [1.0, 1.0, 1.0, 0.2])); }
            self.spill(w, b, pile, &mut v); }
        else if b.def != 255 { v.extend(self.inst("pole", at(l + 1.2, 0.0, d + 1.0, 0.0, [1.0; 3]), own)); v.extend(self.inst("flag", at(l + 1.2, 0.0, d + 1.0, 0.0, [1.0; 3]), own)); match b.def { 3 => v.extend(self.inst("barrels", at(-l - 1.6, 0.0, d - 1.0, 0.3, [1.0; 3]), own)), 1 | 0 => v.extend(self.inst("crates", at(-l - 1.7, 0.0, d - 0.8, 0.2, [1.0; 3]), own)), _ => {} } }
        self.shed(b, i, &v); self.set(BUILDS, i, bx, bz, v);
    }
    /// Chaînes d'angle aux saillies franches, hors murs mitoyens.
    fn quoins(&self, b: &Building, p: &Plan, root: [f32; 12], col: [f32; 4], v: &mut Vec<Inst>) {
        let walls: Vec<_> = p.edges().collect(); let n: Vec<usize> = walls.iter().map(|(a, b)| plan::panels(*a, *b)).collect(); let from: Vec<usize> = (0..n.len()).map(|i| n[..i].iter().sum()).collect(); let w: usize = n.iter().sum(); let mut k = 0; let fh = b.fh() as f32 / 100.0;
        for r in &p.rings { for i in 0..r.len() { let (c, a) = (k + i, k + (i + r.len() - 1) % r.len()); if p.sides[c] == plan::wall::PARTY || p.sides[a] == plan::wall::PARTY { continue; } let (da, dc) = (b.dirs[a], b.dirs[c]); let t = dc.wrapping_sub(da) as i16; /* angle saillant de 60 à 120 degrés */ if !(10900..=21800).contains(&t) { continue; } let q = walls[c].0; let yaw = da.wrapping_add((t / 2) as u16).wrapping_sub(8192) as f32 * ANG;
            for f in 0..b.floors { let live = [from[c], from[a] + n[a] - 1].map(|j| f as usize * w + j).into_iter().find(|j| b.elems[*j].st < 2); if let Some(j) = live { v.extend(self.inst(corner(b.coat(j)), mul(root, xf([q.0, f as f32 * fh, q.1], yaw, [1.0, fh / 2.6, 1.0])), col).map(|q| Inst { cus: [0.0, f as f32 * fh, (b.id % 61 * 4) as f32, hash(b.id * 7)], src: CORNER + c as u32 * 32 + f as u32, ..q })); } } } k += r.len(); }
    }
    /// Gravats alignés d'un bâtiment basculé, une fois qu'il s'est abattu.
    fn spill(&self, w: &World, b: &Building, pile: &str, v: &mut Vec<Inst>) {
        if b.wreck != ruin::TOPPLE || w.falls.iter().any(|f| f.b == b.id) { return; } let (s, c) = (b.lean as f32 * ANG).sin_cos(); let wide = b.len.min(b.dep) as f32; let end = b.height_cm() as f32 / 100.0; let (mut r, mut i) = (wide + 0.8, 0);
        while r < end { let id = b.id * 23 + i; let [t, u, q] = [0, 1, 2].map(|k| hash(id * 3 + k)); let o = (t - 0.5) * wide * 0.8; let (x, z) = (b.x as f32 * F + s * r + c * o, b.y as f32 * F + c * r - s * o); let big = wide > 1.5 && i % 2 == 0; let k = if big { 0.45 + 0.3 * u } else { 0.8 + 0.5 * u };
            v.extend(self.vary(&format!("{}_{pile}", if big { "ruin" } else { "pile" }), id, xf([x, w.z((x / F) as i32, (z / F) as i32) as f32 / 100.0 - 0.06, z], q * 6.28, [0.8 + 0.4 * t, k, 0.8 + 0.4 * u]), [1.0, 1.0, 1.0, 0.2])); r += if big { 1.7 } else { 1.2 }; i += 1; }
    }
    /// Fait tomber les pièces présentes à l'image précédente et absentes de `now`.
    fn shed(&mut self, b: &Building, i: usize, now: &[Inst]) {
        let Some(old) = self.fixed[BUILDS].get(i) else { return }; let live: std::collections::HashSet<u32> = now.iter().map(|q| q.src).collect(); /* un plancher masqué par la réparation n'est pas perdu */ let gone: Vec<Inst> = old.iter().filter(|q| q.src > 0 && !live.contains(&q.src) && !b.elems.get(q.src as usize - 1).is_some_and(|e| e.k == Ek::Slab && e.st < 2 && !b.down)).copied().collect(); let lean = b.lean as f32 * ANG;
        for q in gone {
            let [r, t, u] = [0, 1, 2].map(|k| hash(q.src as u32 * 11 + b.id * 37 + k)); let m = q.m; let key = self.key(); if self.bodies.len() >= self.debris { self.thuds.push(([m[3], m[7], m[11]], b.skin, 0.4)); continue; }
            if b.down && b.wreck == ruin::TOPPLE { let half = b.len.min(b.dep) as f32; let p = [b.x as f32 * F + lean.sin() * half, self.fixed[BUILDS][i][0].m[7], b.y as f32 * F + lean.cos() * half]; self.bodies.push(Body::hinge(q.b, m, q.col, q.cus, key, b.skin, lean, if b.shape > 3 { b.height_cm() as f32 / 100.0 } else { 0.0 }, p, b.topple() as f32 / TPS as f32)); continue; }
            // centre de la pièce dans le repère de son modèle
            let e = b.elems.get(q.src as usize - 1).filter(|_| b.shape < 4 || b.free.is_some()); let (c, f) = match e.map(|e| e.k) { None if q.src >= CORNER => ([0.0, 1.3, 0.0], ((q.src - CORNER) % 32) as u16), Some(Ek::Slab) => ([0.0, 0.2, 0.0], 0), Some(Ek::Roof) => ([0.0, 1.1, 1.7], b.floors as u16), Some(Ek::Spire) => ([0.0, 2.0, 0.0], b.floors as u16), Some(Ek::Gable) => ([0.0, 0.8, 0.0], b.floors as u16), Some(_) => ([0.0, 1.3, 0.0], e.map_or(0, |e| e.f as u16)), None => ([0.0, 0.5, 0.0], b.floors as u16) };
            let mid = [m[3], m[7] + c[1], m[11]]; let push = Blast::at(&self.blasts, mid); if push.is_some_and(|a| a.1 > 0.55) { continue; } // pulvérisé : les particules suffisent
            let slab = c[1] < 0.3; let out = if slab { r * 6.28 } else { m[2].atan2(m[10]) }; let k = 0.3 + 1.5 * r; let mut v = [out.sin() * k, 0.4 * t, out.cos() * k]; if b.down { let k = if b.wreck == ruin::SPREAD { 2.8 } else { 0.7 }; v[0] += lean.sin() * k; v[2] += lean.cos() * k; } if let Some((d, k)) = push { v[0] += d.sin() * k * 5.0; v[1] += k * 2.0; v[2] += d.cos() * k * 5.0; }
            // la plupart versent vers l'extérieur ; les étages lâchent du bas vers le haut
            let spin = (0.4 + 1.6 * t) * if slab { 0.4 } else if u < 0.25 { -1.0 } else { 1.0 }; self.bodies.push(Body::drop(q.b, m, q.col, q.cus, key, b.skin, out, c, v, spin, f as f32 * 0.07 + 0.12 * u, [r, u, t]));
        }
    }
    /// Fait avancer les solides ; à appeler une fois par image.
    pub fn step(&mut self, dt: f32, ground: &impl Fn(f32, f32) -> f32) {
        let l = &mut self.thuds; self.bodies.retain_mut(|b| b.step(dt, ground, l));
        for c in &mut self.corpses { c.t += dt; if !c.down && c.t >= c.arc.end { c.down = true; c.m = c.arc.at(&c.m, c.arc.end, ground); if c.arc.end > 0.3 { l.push(([c.m[3], ground(c.m[3], c.m[11]), c.m[11]], 255, if c.clip.is_some() { 0.3 } else { 1.0 })); } } }
    }
    /// Ornements du catalogue, balcons et écriteaux, chacun lié à la pièce qui le porte : il disparaît avec elle.
    /// Les décors suivent le repère du bâtiment et les dégâts de leurs appuis.
    fn fortifications(&self, b: &Building, root: [f32; 12], col: [f32; 4], parts: &mut Vec<Inst>) {
        let Some(model) = b.model().filter(|m| m.cat == "fort") else { return };
        let (l, d) = (b.len as f32, b.dep as f32);
        let top = b.floors as f32 * b.fh() as f32 / 100.;
        let mut serial = TRIM + 65536;
        let mut place = |mesh: &str, position, angle, size| {
            let transform = mul(root, xf(position, angle, size));
            parts.extend(self.vary(mesh, b.id, transform, col).map(|p| Inst { src: serial, ..p }));
            serial += 1;
        };
        let id = model.id.as_str();
        let manor = matches!(id, "chateau" | "castel");
        // Muret continu et merlons, un module par panneau du dernier étage.
        if !manor && b.roof == 3 {
            for e in b.elems.iter().filter(|e| e.wall() && e.f + 1 == b.floors && e.st == 0) {
                let yaw = (e.side as f32 + 1.) * std::f32::consts::FRAC_PI_2;
                let x = e.lx as f32 / 100.;
                let z = e.lz as f32 / 100.;
                place("wall", [x, top - 0.06, z], yaw, [1.32, 0.72, 0.77]);
                place("wall", [x, top + 0.60, z], yaw, [1.22, 0.85, 0.40]);
            }
        }
        let Some((r, h, rear)) = b.fort() else { return };
        let (radius,rise) = (r as f32/100., h as f32/100.);
        for sx in [-1.0_f32, 1.] {
            for sz in [1.0_f32, -1.] {
                if sz < 0. && !rear { continue; }
                let x = sx * (l - (r*66/100) as f32/100.);
                let z = sz * (d - (r*55/100) as f32/100.);
                let side = if sz > 0. { 0 } else { 2 };
                let support = b.tower_support((x*100.).round() as i32, side).map(|i| &b.elems[i]);
                if !support.is_some_and(|e| e.st < 2) { continue; }
                let shoulder = top + rise;
                let scale = radius / 1.95;
                // Tour de pierre à baies étroites. Sa porte est tournée vers le corps central.
                let angle = if sz > 0. { std::f32::consts::PI } else { 0. };
                place("wt_stone", [x, 0., z], angle, [scale, shoulder / 7.4, scale]);
                let crown = if manor { "wt_head2" } else { "wt_head4" };
                let height = if manor { scale * 1.12 } else { scale * 0.84 };
                place(crown, [x, shoulder - 0.07, z], angle, [scale, height, scale]);
            }
        }
    }

    fn trim(&self, b: &Building, root: [f32; 12], col: [f32; 4], paint: [f32; 4], ang: &impl Fn(&Elem) -> f32, v: &mut Vec<Inst>, stx: &mut Vec<SignText>) {
        self.fortifications(b, root, col, v);
        let model = b.model(); let has = |d: &str| model.is_some_and(|m| m.has(d)); let fh = b.fh() as f32 / 100.0; let d = b.dep as f32; let top = b.floors as f32 * fh; let r = |k: u32| hash(b.id * 389 + k); let at = |x: f32, y: f32, z: f32, a: f32, s: f32| mul(root, xf([x, y, z], a, [s; 3])); let mut put = |n: &str, src: usize, p: [f32; 12], c: [f32; 4]| v.extend(self.vary(n, b.id, p, c).map(|q| Inst { src: TRIM + src as u32, ..q }));
        let flue = Self::flue(b); let awn = has("store") && r(1) > 0.25; let mut shop = [f32::MAX, f32::MIN]; let whole = |x: f32, f: u8| b.elems.iter().any(|e| e.side == 0 && e.f == f && e.st < 2 && !matches!(e.k, Ek::Roof | Ek::Slab) && (e.lx as f32 / 100.0 - x).abs() <= 1.01);
        // pente et faîte du toit à deux versants
        let slope = |z: f32| top + 2.2 * (1.0 - z / d);
        for (n, e) in b.elems.iter().enumerate() { if e.st == 2 { continue; } let (x, z, y) = (e.lx as f32 / 100.0, e.lz as f32 / 100.0, e.f as f32 * fh); let a = ang(e); let i = b.rank(n);
            match (e.k, b.letter(n)) {
                (Ek::Roof, _) if model.is_none() => {}
                (_, Some(c @ (b'v' | b'D'))) => { if e.side == 0 { shop = [shop[0].min(x), shop[1].max(x)]; } if awn && e.st == 0 && c == b'v' { put("awning", n * 8 + 0, at(x, y + 2.02, z, a, 1.0), paint); } }
                (_, Some(b'f')) if e.st == 0 => put("balcony", n * 8 + 0, at(x, y + 0.78, z, a, 1.0), col),
                (Ek::Roof, _) if e.st == 0 && b.roof < 3 => {
                    let k = ((e.lx / 100 + b.len as i16 - 1) / 2) as usize;
                    if b.roof < 2 && has("lucarne") && k % 2 == b.len as usize % 2 && k + 1 < b.len as usize && k > 0 { let z = if e.side == 0 { d * 0.72 } else { -d * 0.72 }; put("dormer", n * 8 + 1, at(x, slope(d * 0.72) - 0.12, z, a, 0.92), col); }
                    if e.side == 0 && has("vent") && k > 0 && k + 1 < b.len as usize { put("vent", n * 8 + 2, at(x, top + 2.2, 0.0, 0.0, 1.0), col); }
                    if e.side == 0 && b.roof < 2 && k > 0 && k % 3 == 2 { let cz = (0.4 * d).min(1.2); put(flue.0, n * 8 + 3, at(x + 0.6, slope(cz) + 0.35, if r(k as u32) > 0.5 { cz } else { -cz }, 0.0, 0.85), [flue.1[0], flue.1[1], flue.1[2], col[3]]); } }
                (Ek::Roof, _) if e.st == 0 && e.side == 2 && has("tuyau") && (i == 1 || i == b.len as usize - 2 && b.len > 5) => put("flue", n * 8 + 4, at(x, top + if b.roof < 3 { 1.4 } else { 0.3 }, -d * 0.45, 0.0, 1.0), col), _ => {} } }
        let roofed = |s: u8| b.elems.iter().any(|e| e.k == Ek::Roof && e.side == s && e.st == 0 && e.lx.abs() <= 100);
        if has("fronton") && whole(0.0, b.floors - 1) { put("pediment", 5, at(0.0, top + if b.roof == 3 { 0.65 } else { 0.05 }, d + 0.12, 0.0, 1.0), col); } if has("clocheton") && roofed(0) && roofed(2) { put("cupola", 6, at(0.0, top + 2.2, 0.0, 0.0, 1.0), col); } if has("scie") { put("sawbench", 7, at(0.0, 0.05, 0.0, 0.0, 1.0), col); }
        let sign_xf = |side: u8, floor: u8| -> Option<[f32; 12]> {
            let l = b.row((side, floor)); let (Some(&i), Some(&j), Some(&c)) = (l.first(), l.last(), l.get(l.len() / 2)) else { return None }; if b.elems[c].st == 2 { return None; }
            let p = |i: usize| (b.elems[i].lx as f32 / 100.0, b.elems[i].lz as f32 / 100.0); let (s, t) = (p(i), p(j)); let wide = (t.0 - s.0).hypot(t.1 - s.1) * l.len() as f32 / (l.len() as f32 - 1.0).max(1.0) + if l.len() == 1 { 2.0 } else { 0.0 };
            let shop = l.iter().any(|i| matches!(b.shown(*i), b'v' | b'D')); let a = ang(&b.elems[c]); let o = if shop { 0.16 } else { 0.14 }; let y = floor as f32 * fh + if shop { 2.31 } else if floor + 1 < b.floors { fh + 0.05 } else { 2.12 };
            Some(at((s.0 + t.0) / 2.0 + a.sin() * o, y, (s.1 + t.1) / 2.0 + a.cos() * o, a, (wide / 3.9).min(1.15)))
        };
        for (n, q) in b.signs.iter().enumerate().filter(|q| q.1.2 != BARE) {
            if b.texts.iter().any(|t| (t.0, t.1) == (q.0, q.1)) { continue; }
            let Some(m) = sim::catalog::catalog().get(q.2 as usize - 1) else { continue };
            if let Some(p) = sign_xf(q.0, q.1) { put(&format!("sign_{}", m.id), SIGN + n, p, paint); }
        }
        for (side, floor, text) in &b.texts {
            if let Some(p) = sign_xf(*side, *floor) { stx.push(SignText { m: p, text: text.clone(), col: [paint[0], paint[1], paint[2]] }); }
        }
        if let Some(m) = model.filter(|m| !m.sign.is_empty() && !b.signs.iter().any(|s| (s.0, s.1) == (0, 0)) && !b.texts.iter().any(|t| (t.0, t.1) == (0, 0))) { let (x, y, z, s) = if shop[0] < f32::MAX { ((shop[0] + shop[1]) / 2.0, 2.31, d + 0.16, ((shop[1] - shop[0]) / 2.0 + 1.0).min(2.2) * 0.5) } else { (0.0, if b.floors > 1 { fh + 0.05 } else { 2.12 }, d + 0.14, if b.len > 4 { 1.15 } else { 0.95 }) }; if whole(x, 0) { put(&format!("sign_{}", m.id), 13, at(x, y, z, 0.0, s), paint); } }
    }
    /// Ouvrages d'un seul tenant : casemate, cheminée, château d'eau, moulin, haut fourneau, silo, gazomètre, fontaine.
    fn block(&self, w: &World, b: &Building, root: [f32; 12], worn: f32) -> Vec<Inst> {
        let l = works(b.shape); let pick = |l: &[&'static str], code: u8| if l.contains(&family(code)) { code } else { shade(&l[..1], b.id as u64) }; let code = pick(l, b.skin); let fam = family(code); let at = |y: f32, z: f32| mul(root, xf([0.0, y, z], 0.0, [1.0; 3])); let r = hash(b.id) * 6.28; let mut v = vec![]; let n = rubble(fam);
        if b.down { let s = match b.shape { 4 => [1.1, 0.8, 1.1], 5 => [0.8, 1.3, 0.8], 6 => [1.0, 0.9, 1.0], 8 => [1.3, 1.6, 1.3], 9 => [0.9, 1.5, 0.9], 10 => [1.5, 0.9, 1.5], 11 => [0.7, 0.4, 0.7], _ => [1.1, 1.4, 1.1] }; v.extend(self.vary(&format!("ruin_{n}"), b.id, mul(root, xf([0.0, -0.1, 0.0], r, s)), [1.0, 1.0, 1.0, (worn * 0.6).min(0.4)])); self.spill(w, b, n, &mut v); return v; }
        // chaque partie : modèle, repère, teinte, motif
        let mut put = |n: &str, m: [f32; 12], t: [f32; 3], fam: &str, spin: f32| { let src = if spin == 0.0 { v.len() as u32 + 1 } else { 0 }; let k = 0.94 + 0.12 * hash(b.id * 31); v.extend(self.inst(n, m, [t[0] * k, t[1] * k, t[2] * k, (worn * 0.6).min(0.4)]).map(|q| Inst { cus: [course(fam), 0.0, (b.id % 251) as f32, hash(b.id * 7)], src, spin, ..q })); };
        let name = match b.shape { 4 => if worn > 0.4 { "bunker1" } else { "bunker0" }, 5 => "stack", 6 => "wt", 8 => "furnace", 9 => "silo", 10 => "gasometer", 11 => "fountain", _ => "mill" }; put(&format!("{name}_{fam}"), root, hue(code), fam, 0.0);
        match b.shape {
            6 => { let k = (b.roof as usize).min(HEADS.len() - 1); let c = pick(HEADS[k], b.skin); put(&format!("wt_head{k}"), at(7.4, 0.0), hue(c), family(c), 0.0); }
            7 => { put(if b.roof == 2 { "mill_cap_iron" } else { "mill_cap" }, at(8.7, 0.0), if b.roof == 1 { tone(0x565c69) } else if b.roof == 2 { tone(0x8d9496) } else { tone(0xa9492b) }, "", 0.0); if worn < 0.6 { put("sails", at(9.12, 2.45), [1.0; 3], "", 0.45 + 0.3 * hash(b.id * 5)); } }
            _ => {} } v
    }
    /// Cheminées d'un bâtiment : modèle, teinte et motif ; sans choix, assorties aux murs.
    fn flue(b: &Building) -> (&'static str, [f32; 3], [f32; 4]) {
        let s = b.id as u64; let c = if b.flue != KEEP { b.flue } else { match family(b.skin) { "stone" | "brick" | "conc" => b.skin, "plaster" if hash(b.id * 19) > 0.5 => b.skin, "iron" => shade(&["iron"], s), _ => shade(&["brick"], s) } }; let fam = family(c);
        (match fam { "stone" => "chimney_stone", "plaster" | "conc" => "chimney_plaster", "iron" => "chimney_iron", _ => "chimney_brick" }, hue(c), [course(fam), 0.0, (b.id % 251) as f32, hash(b.id * 7)])
    }
    pub fn bridge(&mut self, w: &World, i: usize) {
        let b = &w.bridges[i]; let n = b.spans.len() as f32; let yaw = if b.rot == 0 { 0.0 } else { -std::f32::consts::FRAC_PI_2 }; let y = b.z as f32 / 100.0; let mut v = vec![];
        for (s, &hp) in b.spans.iter().enumerate() { let a = (s as f32 + 0.5) * 4.0 - n * 2.0; let p = if b.rot == 0 { [b.x as f32 * F + a, y, b.y as f32 * F] } else { [b.x as f32 * F, y, b.y as f32 * F + a] }; if b.temp { if hp > 0 { v.extend(self.inst("span_t", xf(p, yaw, [1.0; 3]), [1.0, 1.0, 1.0, 0.0])); } } else { v.extend(self.inst(if hp <= 0 { "span2" } else if hp < 400 { "span1" } else { "span0" }, xf(p, yaw, [1.0; 3]), [1.0, 1.0, 1.0, 0.0])); } }
        self.set(SPANS, i, b.x as f32 * F, b.y as f32 * F, v);
    }
    /// Drapeaux de zone, drapeaux CTF, dépôts ; recalculé à chaque capture.
    pub fn extras(&mut self, w: &World) {
        let mut v = vec![];
        for z in &w.zones { let p = [z.x as f32 * F, w.z(z.x, z.y) as f32 / 100.0, z.y as f32 * F]; let c = if z.owner == NONE { [0.62, 0.60, 0.55, 0.0] } else { let c = rgb(w.setup.players[z.owner as usize].color); [c[0], c[1], c[2], 0.0] }; v.extend(self.inst("pole", xf(p, 0.0, [1.0; 3]), c)); v.extend(self.inst("flag", xf(p, 0.0, [1.0; 3]), c)); if z.k > 0 { v.extend(self.inst(if z.k == 1 { "crates" } else { "barrels" }, xf([p[0] + 1.7, p[1], p[2] + 0.8], 0.4, [1.0; 3]), c)); } }
        self.ctf_carriers.clear();
        for f in &w.ctf_flags {
            let col = w.setup.players.iter().find(|p| p.team == f.team).map_or(f.team, |p| p.color);
            if f.carrier != 0 { self.ctf_carriers.push((col, f.carrier)); continue; }
            let c = rgb(col); let c = [c[0], c[1], c[2], 0.0];
            let p = [f.x as f32 * F, w.z(f.x, f.y) as f32 / 100.0, f.y as f32 * F];
            v.extend(self.inst("pole", xf(p, 0.0, [1.25, 1.35, 1.25]), c));
            v.extend(self.inst("flag", xf(p, 0.0, [1.25, 1.35, 1.25]), c));
        }
        for q in &mut v { q.key = self.key(); } self.extra = v;
    }
    pub fn mines(&mut self, w: &World, team: u8) { let l = w.mines.iter().filter(|m| team == NONE || m.seen >> team & 1 == 1).map(|m| (m.x, m.y, 1.3)).chain(w.charges.iter().filter(|c| team == NONE || w.team(c.owner) == team).map(|c| (c.x, c.y, 2.4))); let mut v: Vec<Inst> = l.filter_map(|(x, y, s)| self.inst("mine", xf([x as f32 * F, w.z(x, y) as f32 / 100.0 - 0.03, y as f32 * F], 0.0, [s; 3]), [1.0, 1.0, 1.0, 0.0])).collect(); for q in &mut v { q.key = self.key(); } let k = self.names.get("mine").copied(); self.extra.retain(|i| Some(i.b) != k); self.extra.extend(v); }
    pub fn model(kind: u8, color: u8) -> String {
        let d = unit(kind);
        if d.custom && (!d.custom_mesh.is_empty() || !d.custom_texture.is_empty() || !d.custom_surface.is_empty()) { return format!("custom_{}", d.id); }
        if matches!(d.costume.as_str(), "truck" | "acar") { return d.costume.clone(); }
        if !d.costume.is_empty() { return format!("{}_{}", d.costume, if d.helmet == 1 { "r" } else { "b" }); }
        match kind { k::TRUCK => "truck".into(), k::ACAR => "acar".into(), _ => format!("{}_{}", d.id, if color % 2 == 0 { "b" } else { "r" }) }
    }
    /// Teintes d'un camp : modèle neutre ou à ses couleurs.
    fn named(&self, n: &str, col: u8) -> Option<u16> { self.names.get(&format!("{n}_{}", if col % 2 == 0 { "b" } else { "r" })).copied() }
    fn lay(&mut self, b: Option<u16>, m: [f32; 12], col: [f32; 4], clip: Option<Clip>, tdir: f32, arc: Arc_) { let Some(b) = b else { return }; let same = |c: &Corpse| c.clip.is_none() == clip.is_none(); if self.corpses.iter().filter(|c| same(c)).count() > if clip.is_none() { 90 } else { 600 } { if let Some(i) = self.corpses.iter().position(same) { self.corpses.remove(i); } } let key = self.key(); self.corpses.push(Corpse { b, m, col, t: 0.0, clip, tdir, key, at: 0, arc, down: false }); }
    /// Mort d'une unité : le souffle projette, la balle fait tomber dans son sens, l'homme posté bascule par la fenêtre. `from` : hauteur de départ s'il était à l'étage.
    #[allow(clippy::too_many_arguments)]
    pub fn corpse(&mut self, w: &World, kind: u8, col: u8, x: i32, y: i32, dir: u16, slot: usize, from: Option<f32>) {
        let d = unit(kind); if d.class.air() { return; } let (yaw, h, t) = (dir as f32 * ANG, hash(x as u32 ^ y as u32), cloth(col)); let g = if d.class.boat() { w.map.water_at(x, y) as f32 / 100.0 } else { w.foot_z(x, y) as f32 / 100.0 }; let p = [x as f32 * F, from.unwrap_or(g).max(g), y as f32 * F]; let body = [t[0], t[1], t[2], 0.12]; let b = self.names.get(&Self::model(kind, col)).copied(); let push = Blast::at(&self.blasts, [p[0], p[1] + 0.8, p[2]]); let hit_shot = self.shots.iter().find(|s| (s.0 - p[0]).hypot(s.1 - p[2]) < 0.6); let shot = hit_shot.map(|s| s.2); let burn = hit_shot.is_some_and(|s| s.3 == Wk::Flame);
        let still = Arc_::new(yaw, 0.0, 0.0, 0.0);
        // mort selon cause (souffle, flammes, couché, en mouvement, dos/face)
        let cb = self.named("crew", col);
        let an_prev = self.an.get(slot).copied();
        let was_prone = an_prev.is_some_and(|a| a.clip.prone());
        let was_mv = an_prev.is_some_and(|a| a.was_mv);
        let die = |mb: Option<u16>, s: Set, h: f32| { let l = self.clips_of(mb, s); Some(l[pick(l, (h * 7.0).fract())].0) };
        let back_dir = |h: f32| shot.map_or(h > 0.5, |s| (s - yaw).cos() < 0.0);
        let end_set = choose_death(d.class == Class::Horse, from.is_some(), push.is_some(), burn, was_prone, was_mv, back_dir(h), &|s| self.cs_of(b).has(s));
        let end = die(b, end_set, h);
        let hurl = |h: f32| match push { Some((a, k)) => { let mut q = Arc_::new(a + h - 0.5, k * (3.0 + 5.0 * h), k * (3.5 + 4.0 * h), p[1] - g); q.turns = if k > 0.5 && h > 0.45 { 1.0 } else { 0.0 }; q } None if from.is_some() => { let mut q = Arc_::new(yaw, 1.1 + 0.8 * h, 0.6, p[1] - g); q.turns = if p[1] - g > 4.0 { 1.0 } else { 0.0 }; q } None => still };
        let men: Vec<_> = posts(kind).iter().enumerate().map(|(i, o)| { let r = hash(i as u32 * 97 + x as u32); let ms = choose_death(false, from.is_some(), push.is_some(), false, false, false, back_dir(r), &|s| self.cs_of(cb).has(s)); (o, r, die(cb, ms, r)) }).collect();
        for (o, r, c) in men { let m = mul(xf(p, yaw, [1.0; 3]), xf([o.0 * 1.3, 0.0, o.1 * 1.2], r * 3.0 - 1.5, [1.0; 3])); self.lay(cb, m, body, c, 0.0, hurl(r)); }
        if d.class.rolls() || d.class.boat() || d.crew > 0 {
            let mut m = mul(xf(p, yaw, [1.0; 3]), tilt(p[0], if d.class.boat() { 0.28 } else if d.crew > 0 { 0.22 } else { 0.06 })); m[7] -= if d.class.boat() { 0.38 } else { 0.08 }; let paint = [t[0], t[1], t[2], BURN]; let mut td = self.an.get(slot).map_or(0.0, |a| a.tur); let [r, u, q] = [1, 2, 3].map(|k| hash(x as u32 * 5 + y as u32 * 3 + k)); let mut arc = still;
            // les plus légers sautent et finissent parfois sur le flanc, les autres tressautent
            if d.class.vehicle() { let light = d.class == Class::Wheel; let side = yaw + if u > 0.5 { LIE } else { -LIE }; arc = Arc_::new(side, if light { 1.5 * r } else { 0.0 }, if light { 2.2 + 1.8 * r } else { 1.0 }, 0.0); if light && q < 0.45 { arc.lean = LIE; arc.mid = 0.9; arc.base = 0.0; } }
            // soute touchée : la tourelle saute et retombe à côté
            if let Some(mid) = turret(kind).filter(|_| r < 0.5) { let mut a = Arc_::new(u * 6.28, 1.6 + 2.6 * q, 6.5 + 3.5 * r, 0.0); a.turns = 1.0 + (q > 0.5) as u8 as f32; a.lean = if u > 0.6 { 2.8 } else { 0.3 }; a.mid = mid; a.base = 0.35 - mid; self.lay(b, m, paint, None, td - 100.0, a); td = 100.0; }
            self.lay(b, m, paint, None, td, arc);
        } else { self.lay(b, xf(p, yaw + h - 0.5, [1.0; 3]), body, end, 0.0, hurl(h)); }
    }
    // ------------------------------------------------------------ animaux
    fn stock(&mut self, w: &World) {
        let mut r = Rng(w.setup.seed ^ 0xBEA57); let (tw, th) = (w.w * M, w.h * M); let herds = (w.w * w.h / 9000).clamp(3, 46); let mut left = herds * 6;
        for _ in 0..herds * 3 { if left <= 0 { break; } let (hx, hy) = (r.range(12 * M, tw - 12 * M), r.range(12 * M, th - 12 * M)); let Some(c) = w.cell(hx, hy) else { continue }; if !matches!(w.map.ground[c], g::GRASS | g::FIELD | g::DRY | g::MARSH) || w.map.starts.iter().any(|s| dist(cm(s.0), cm(s.1), hx, hy) < 38 * M) { continue; }
            let (n, name, s) = match r.below(10) { 0..=3 => (r.range(3, 6), "cow", 1.0), 4..=6 => (r.range(5, 9), "sheep", 0.62), 7 | 8 => (r.range(2, 4), "deer", 0.85), _ => (r.range(5, 9), "bird", 1.0) }; let Some(&b) = self.names.get(name) else { continue }; left -= n; let h = if name == "bird" { r.range(110, 170) as f32 / 10.0 } else { 0.0 };
            for _ in 0..n { let (x, y) = (hx + r.range(-7 * M, 7 * M), hy + r.range(-7 * M, 7 * M)); if h == 0.0 && w.cell(x, y).is_none_or(|c| w.nav.cost[0][c] == BLOCK) { continue; } let p = r.below(1000) as f32 / 1000.0; self.beasts.push(Beast { b, p: [x as f32 * F, w.z(x, y) as f32 / 100.0, y as f32 * F], yaw: p * 6.28, v: 0.0, t: p * 8.0, phase: p, clip: Set::Graze, s: s * (0.9 + 0.2 * p), home: [hx as f32 * F, hy as f32 * F], h, at: 0 }); } }
        self.rng = Some(r);
    }
    fn graze(&mut self, w: &World, dt: f32) {
        let bcs = &self.batch_clips; let dcs = &self.default_clips;
        let r = self.rng.get_or_insert(Rng(1)); let mut f = |a: f32, b: f32| a + (b - a) * (r.next() as f32 / u32::MAX as f32);
        for q in &mut self.beasts {
            if q.h > 0.0 { q.phase += dt * (1.0 + q.v); q.v = (q.v - dt * 0.4).max(0.0); q.yaw += dt * (0.32 + 0.1 * (q.phase * 0.7).sin()) * if q.s > 1.0 { 1.0 } else { -1.0 }; let sp = 5.5 + q.v * 3.0; q.p[0] += q.yaw.sin() * sp * dt; q.p[2] += q.yaw.cos() * sp * dt; let g = w.z((q.p[0] / F) as i32, (q.p[2] / F) as i32) as f32 / 100.0; q.p[1] += (g + q.h + (q.phase * 0.5).sin() * 1.5 - q.p[1]) * dt.min(1.0); continue; }
            q.t -= dt; if q.t < 0.0 { let far = (q.p[0] - q.home[0]).hypot(q.p[2] - q.home[1]) > 16.0; let k = f(0.0, 1.0); q.v = 0.0; if far || k < 0.35 { q.v = 1.1; q.yaw = if far { (q.home[0] - q.p[0]).atan2(q.home[1] - q.p[2]) } else { q.yaw + f(-1.4, 1.4) }; q.t = f(2.0, 5.0); } else { q.clip = if k < 0.85 { Set::Graze } else { Set::CIdleR }; q.t = f(4.0, 12.0); } }
            if q.v > 0.0 { let (x, z) = (q.p[0] + q.yaw.sin() * q.v * dt, q.p[2] + q.yaw.cos() * q.v * dt); let (cx, cy) = ((x / F) as i32, (z / F) as i32); if w.cell(cx, cy).is_none_or(|c| w.nav.cost[0][c] == BLOCK) { q.yaw += 2.0; q.t = q.t.min(2.0); } else { q.p = [x, w.z(cx, cy) as f32 / 100.0, z]; } q.phase = (q.phase + q.v * dt / (4.2 * q.s)).fract(); let has_cw = bcs.get(q.b as usize).unwrap_or(dcs).has(Set::CWalk); q.clip = if q.v < CWALK_IN && has_cw { Set::CWalk } else { Set::CGallopR }; } else { q.phase = (q.phase + dt / 4.0).fract(); }
        }
    }
    /// Bruit ou explosion : les bêtes proches meurent (`kill`) ou s'enfuient (`far`).
    pub fn scare(&mut self, x: f32, z: f32, kill: f32, far: f32) {
        let mut dead = vec![]; self.beasts.retain_mut(|q| { let (dx, dz) = (q.p[0] - x, q.p[2] - z); let d = dx.hypot(dz); if q.h > 0.0 { if d < far { q.v = 2.0; } return true; } if d < kill { dead.push((q.b, q.p, q.yaw, q.s)); return false; } if d < far { q.yaw = dx.atan2(dz) + (q.phase - 0.5) * 0.8; q.v = 6.0 + q.phase; q.t = 5.0; q.home = [q.p[0] + dx / d.max(0.1) * 30.0, q.p[2] + dz / d.max(0.1) * 30.0]; } true });
        for (b, p, yaw, s) in dead { let l = self.clips_of(Some(b), Set::CDeath); let c = l[pick(l, (yaw * 3.0).fract().abs())].0; self.lay(Some(b), xf(p, yaw, [s; 3]), [1.0, 1.0, 1.0, 0.1], Some(c), 0.0, Arc_::new(yaw, 0.0, 0.0, 0.0)); }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, w_colors: &[u8], prev: &[Us], cur: &[Us], alpha: f32, dt: f32, tick: u32, cam: Vector3, planes: &[Plane], ground: &impl Fn(f32, f32) -> f32, out: &mut Vec<(u32, f32, f32, f32, f32)>, mass: bool, eyes: Option<usize>) {
        self.time += dt; self.frame += 1; let v = View { cam, planes, now: self.frame + 2 }; let mut drawn = 0; if self.an.len() < cur.len() { self.an.resize(cur.len(), An::default()); } let time = self.time; let bs = &mut self.batches; let bcs = &self.batch_clips; let dcs = &self.default_clips;
        let cs_of = |b: Option<u16>| -> &ClipSet { b.and_then(|i| bcs.get(i as usize)).unwrap_or(dcs) };
        let c_of = |b: Option<u16>, s: Set| cs_of(b).get(s);
        let spun = |i: &Inst| if i.spin == 0.0 { i.m } else { let (s, c) = (time * i.spin).sin_cos(); mul(i.m, [c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]) };
        for (n, cell) in self.grid.iter().enumerate() { if !v.sees(((n % self.gw) as f32 + 0.5) * CELL, 10.0, ((n / self.gw) as f32 + 0.5) * CELL, 46.0) { continue; } for &(k, i) in cell { let l = &mut self.fixed[k as usize][i as usize]; let Some(f) = l.first() else { continue }; if l.len() < 6 && !v.sees(f.m[3], f.m[7], f.m[11], 14.0) { continue; } for i in l { let b = &mut bs[i.b as usize]; /* une grande pièce ne masque pas la vue quand la caméra passe dedans */ if b.radius > 10.0 && (i.m[3] - v.cam.x).hypot(i.m[11] - v.cam.z) < 11.0 && v.cam.y < i.m[7] + b.radius { continue; } if v.sees(i.m[3], i.m[7], i.m[11], b.radius + 9.0) { let m = spun(i); b.put(&v, i.key, &mut i.at, &m, &i.col, i.cus); drawn += 1; } } } }
        for i in &mut self.extra { if v.sees(i.m[3], i.m[7], i.m[11], 9.0) { bs[i.b as usize].put(&v, i.key, &mut i.at, &i.m, &i.col, [time, 0.0, 0.0, 0.0]); } }
        self.corpses.retain(|c| c.clip.is_none() || c.t < 100.0);
        for c in &mut self.corpses { if !v.sees(c.m[3], c.m[7], c.m[11], 4.0) { continue; } let mut m = if c.down { c.m } else { c.arc.at(&c.m, c.t, ground) }; let r = c.clip.map_or((0.0, 0.0, 0.0), |k| { m[7] -= ((c.t - 85.0) / 15.0).max(0.0) * 0.5; k.since(c.t) }); bs[c.b as usize].put(&v, c.key, &mut c.at, &m, &c.col, [r.0, r.1, r.2, c.tdir]); }
        for q in &mut self.bodies { let m = q.matrix(); let f = &mut bs[q.b as usize]; if v.sees(m[3], m[7], m[11], f.radius) { f.put(&v, q.key, &mut q.at, &m, &q.col, q.cus); drawn += 1; } }
        for (i, q) in self.beasts.iter_mut().enumerate() { if !v.sees(q.p[0], q.p[1], q.p[2], 4.0) { continue; } let m; let mut cus = [0.0; 4]; if q.h > 0.0 { let glide = (q.phase * 0.6).sin() > 0.35 && q.v <= 0.0; m = mul(xf(q.p, q.yaw, [1.0, if glide { 0.5 } else { (q.phase * 13.0).sin() * 1.3 }, 1.0]), tilt(std::f32::consts::FRAC_PI_2, 0.18)); } else { m = xf(q.p, q.yaw, [q.s; 3]); let r = c_of(Some(q.b), q.clip)[0].0.cycle(q.phase); cus = [r.0, r.1, r.2, 0.0]; } bs[q.b as usize].put(&v, i as u32 | 1 << 30, &mut q.at, &m, &[1.0, 1.0, 1.0, 0.0], cus); }
        let crew = [self.names.get("crew_b").copied(), self.names.get("crew_r").copied()]; let models: Vec<Option<u16>> = (0..rules().units.len() * 2).map(|i| self.names.get(&Self::model((i / 2) as u8, (i % 2) as u8)).copied()).collect();
        for i in 0..cur.len() {
            let c = &cur[i]; if eyes==Some(i) || c.id == 0 || !c.show || c.inside { continue; } let p = prev.get(i).filter(|p| p.id == c.id && !p.inside && p.post == c.post && (p.x - c.x).abs() < 3.0 && (p.z - c.z).abs() < 3.0).unwrap_or(c); let l = |a: f32, b: f32| a + (b - a) * alpha; let (x, y, z) = (l(p.x, c.x), l(p.y, c.y), l(p.z, c.z)); let d = unit(c.kind); let aa = |a: u16, b: u16| (a as f32 + (b.wrapping_sub(a) as i16) as f32 * alpha) * ANG; let yaw = aa(p.dir, c.dir); let oc = w_colors[c.owner as usize];
            // Le rendu seul dépend de la caméra. Conserver les positions de sélection.
            let simple = mass && d.class.foot() && d.crew==0 && !c.post;
            if simple && !v.sees(x,y,z,6.0) {
                out.push((c.id,x,y,z,c.hp));
                continue;
            }
            let ub = models[c.kind as usize * 2 + oc as usize % 2]; let cb = crew[oc as usize % 2]; let ub_id = ub.unwrap_or(u16::MAX);
            let sp = ((c.x - p.x).powi(2) + (c.z - p.z).powi(2)).sqrt() * TPS as f32; let mut a = self.an[i]; if a.id != c.id { a = An { id: c.id, b: ub_id, phase: hash(c.id), y, slope: c.slope, sp, yaw, ..Default::default() }; } else if a.b != ub_id { a.b = ub_id; a.old = 0.0; a.row = 0.0; a.blend = 1.0; } let since = (tick.wrapping_sub(c.fire) as f32 + alpha - 1.0) / TPS as f32; let firing = c.fire > 0 && since < 0.45; let mut row; a.t += dt; let team = d.crew > 0;
            // Au loin, limiter les poses des fantassins à environ 20 Hz.
            // La position et le cap restent interpolés à chaque image.
            let distant = simple && (cam.x-x).powi(2)+(cam.y-y).powi(2)+(cam.z-z).powi(2)>240.*240.;
            if distant && a.pose_age+dt<0.05 && a.t>dt {
                a.pose_age+=dt;
                row=a.pose;
            } else if d.class.air() {
                a.wheel = (a.wheel + dt * 6.5).fract(); let f = a.wheel * 16.0;
                row = (f.floor() % 16.0, (f.floor() + 1.0) % 16.0, f.fract());
            } else if d.class.boat() {
                row = (0.0, 0.0, 0.0);
            } else if d.class.rolls() || team { let r = match role(c.kind) { k::SIDECAR => 0.33, k::GUN => 0.62, k::ATGUN => 0.42, k::FLAK => 0.36, _ if d.class == Class::Track => 0.27, _ => 0.5 }; a.wheel = (a.wheel + sp * dt / r / 6.2832 * if d.class == Class::Track { 0.5 } else { 1.0 }).fract(); let f = a.wheel * 16.0; row = if d.class.rolls() { (f.floor() % 16.0, (f.floor() + 1.0) % 16.0, f.fract()) } else { (0.0, 0.0, 0.0) }; if team { a.phase = (a.phase + sp * dt / c_of(cb, if sp < AMBLE { Set::Walk } else { Set::Run })[0].0.3).fract(); } }
            else {
                let dt=dt+a.pose_age;
                a.pose_age=0.;
                let cs = cs_of(ub);
                let horse = d.class == Class::Horse; let sab = c.kind == k::SABRE || c.kind == k::CAV_SABRE || (d.custom && d.w.first().is_some_and(|w| w.k == Wk::Sabre)); let mv = c.moving && sp > 0.3; let engaged = c.tgt || c.fire > 0 && since < 3.0;
                let bolt = matches!(c.kind, k::RIFLE | k::SNIPER | k::GRENADIER | k::SAPPER) || (d.custom && d.w.first().is_some_and(|w| matches!(w.k, Wk::Rifle | Wk::Sniper)));
                let short = matches!(c.kind, k::SMG | k::FLAMER | k::MEDIC | k::GRENADIER | k::OFFICER) || (d.custom && d.w.first().is_some_and(|w| matches!(w.k, Wk::Smg | Wk::Flame | Wk::Grenade)));
                let gren = c.kind == k::GRENADIER || (d.custom && d.w.first().is_some_and(|w| w.k == Wk::Grenade));
                // Réceptions d'événements ponctuels (coup reçu, pouvoir, transitions couché).
                if let Some(ct) = self.pending_casts.remove(&c.id) { a.cast_tick = ct; }
                if let Some((hs, ht)) = self.pending_hits.remove(&c.id) { if a.hit == 0 { a.hit = hs as u8; a.hit_tick = ht; } }
                let cast_el = if a.cast_tick > 0 { (tick.wrapping_sub(a.cast_tick) as f32 + alpha - 1.0).max(0.0) / TPS as f32 } else { 1e9 };
                if a.cast_tick > 0 && (mv || !cs.has(Set::Cast) || cast_el >= variant_dur(cs, c.id, Set::Cast, a.cast_tick)) { a.cast_tick = 0; }
                let hit_set = Set::from_u8(a.hit).filter(|_| a.hit != 0);
                let hit_el = if a.hit != 0 { (tick.wrapping_sub(a.hit_tick) as f32 + alpha - 1.0).max(0.0) / TPS as f32 } else { 1e9 };
                if let Some(hs) = hit_set { if mv || !cs.has(hs) || hit_el >= variant_dur(cs, c.id, hs, a.hit_tick) { a.hit = 0; } }
                let trans_set = Set::from_u8(a.trans).filter(|_| a.trans != 0);
                if let Some(tr) = trans_set { a.trans_t += dt; if mv || !cs.has(tr) || a.trans_t >= variant_dur(cs, c.id, tr, 0) { a.trans = 0; a.trans_t = 0.0; } }
                let inp = UnitAnim { supported: c.supported, kind: c.kind, horse, sab, bolt, short, gren, mv, sp, rout: c.rout, engaged, firing, since, fire: c.fire, fk: c.fk, ord: c.ord, post: c.post, still: c.still, id_hash: hash(c.id), hp: c.hp, supp: c.supp, reload: c.reload, prev: a.clip, was_crawl: a.was_crawl, hit: Set::from_u8(a.hit).filter(|_| a.hit != 0), casting: a.cast_tick > 0, trans: Set::from_u8(a.trans).filter(|_| a.trans != 0) };
                let clip = choose_set(&inp, &|s| cs.has(s));
                if matches!(clip, Set::ProneIn | Set::ProneOut) && a.trans != clip as u8 { a.trans = clip as u8; a.trans_t = 0.0; }
                if clip == Set::Crawl { a.was_crawl = true; } else if mv || c.supp <= CRAWL_OUT { a.was_crawl = false; }
                a.was_mv = mv;
                // chaque homme garde son allure et sa tenue au tir ; les coups et les gestes d'attente sont tirés à mesure
                let l = cs.get(clip); let own = hash(c.id ^ 0x5A17); let pace = 0.85 + 0.3 * own; let fresh = clip != a.clip;
                let seed_blow = match clip { Set::Cast => a.cast_tick, Set::HitBullet | Set::HitBlade | Set::HitBlast => a.hit_tick, _ => c.fire };
                let mut alt = if clip.rests() { if fresh { 0 } else { (a.alt as usize).min(l.len() - 1) } } else { pick_alt(l, c.id, clip, seed_blow) };
                if mv { a.phase = (a.phase + sp * dt / l[alt].0.3).fract(); } else if clip.rests() || clip.works() { a.phase += dt * pace * l[alt].0.3 / l[alt].0.1; if a.phase >= 1.0 || a.turn == 0 { a.phase = a.phase.fract(); if clip.rests() { a.turn += 1; let h = hash(c.id.wrapping_mul(31).wrapping_add(a.turn)); alt = if c.post { 0 } else { pick(l, h) }; } } }
                let off = if clip.rests() && !c.post { (hash(c.id ^ 0x3C5) - 0.5) * if horse { 0.6 } else { 1.0 } } else { 0.0 }; a.off += (off - a.off) * (dt * if off == 0.0 { 12.0 } else { 3.0 }).min(1.0);
                if !clip.rests() { a.turn = a.turn.max(1); }
                if fresh || alt != a.alt as usize { a.old = a.row; a.blend = 0.0; a.clip = clip; a.alt = alt as u8; }
                // un homme qui vise sans avoir tiré respire à son propre rythme
                row = if clip.reloads() { l[alt].0.row(c.reload.clamp(0.0, 1.0) * (l[alt].0.1 - 1.0).max(0.0)) }
                    else if clip == Set::Cast { l[alt].0.since(cast_el) }
                    else if matches!(clip, Set::HitBullet | Set::HitBlade | Set::HitBlast) { l[alt].0.since(hit_el) }
                    else if matches!(clip, Set::ProneIn | Set::ProneOut) { l[alt].0.since(a.trans_t) }
                    else if mv || clip.rests() || clip.works() { l[alt].0.cycle(a.phase) }
                    else if c.fire == 0 { l[alt].0.since(100.0 + time + own * BREATH) }
                    else { l[alt].0.since(since) };
                a.row = if row.2 < 0.5 { row.0 } else { row.1 }; a.blend += dt / if clip.rests() { 0.35 } else { 0.16 }; if a.blend < 1.0 { row = (a.old, a.row, a.blend * a.blend * (3.0 - 2.0 * a.blend)); }
            }
            if c.moving && !d.class.craft() { a.trail += sp * dt; if a.trail > 0.42 { a.trail = 0.0; self.trails.extend([match d.class { Class::Horse => 1.0, Class::Wheel => 2.0, Class::Track => 3.0, Class::Gun => 4.0, _ => 0.0 }, x, y, z, yaw]); } }
            let sm = (dt * 9.0).min(1.0); a.y += (y - a.y) * sm; for k in 0..2 { a.slope[k] += (c.slope[k] - a.slope[k]) * sm; }
            // caisse suspendue : elle pique au freinage, se cabre au démarrage et penche en virage
            if d.class.air() && dt > 0.0 {
                let turn = yaw - a.yaw; let turn = turn.sin().atan2(turn.cos()) / dt;
                a.sus[0] += (0.0 - a.sus[0]) * (dt * 4.0).min(1.0);
                a.sus[1] += ((-turn * 0.45).clamp(-0.55, 0.55) - a.sus[1]) * (dt * 5.0).min(1.0);
                a.yaw = yaw;
            } else if d.class.boat() {
                let ph = hash(c.id) * 6.28;
                a.sus[0] = (time * 1.7 + ph).sin() * 0.022;
                a.sus[1] = (time * 1.2 + ph).cos() * 0.028;
                a.yaw = yaw;
            } else if d.class.vehicle() && dt > 0.0 { let h = dt.min(0.033); let turn = yaw - a.yaw; let turn = turn.sin().atan2(turn.cos()) / dt; a.sv[0] += (a.sp - sp).clamp(-3.0, 3.0) * 0.09; a.sv[1] += (turn * sp).clamp(-14.0, 14.0) * 0.16 * h; for k in 0..2 { a.sv[k] -= (a.sus[k] * 85.0 + a.sv[k] * 7.0) * h; a.sus[k] = (a.sus[k] + a.sv[k] * h).clamp(-0.13, 0.13); } a.sp = sp; a.yaw = yaw; } let gy = if d.class.foot() || c.post { y } else { a.y }; if !c.post { out.push((c.id, x, gy, z, c.hp)); } if !simple && !v.sees(x, gy, z, 6.0) { self.an[i] = a; continue; }
            let mut k = cloth(oc);
            if d.tint.len() >= 6 {
                let hex = d.tint.trim_start_matches('#');
                let ts = if d.tint_strength > 0.01 { d.tint_strength.clamp(0.05, 1.0) } else { 0.65 };
                if hex.len() == 6 { if let (Ok(rr), Ok(gg), Ok(bb)) = (u8::from_str_radix(&hex[0..2], 16), u8::from_str_radix(&hex[2..4], 16), u8::from_str_radix(&hex[4..6], 16)) {
                    k = [k[0] * (1.0 - ts) + (rr as f32 / 255.0).powf(2.2) * ts, k[1] * (1.0 - ts) + (gg as f32 / 255.0).powf(2.2) * ts, k[2] * (1.0 - ts) + (bb as f32 / 255.0).powf(2.2) * ts];
                } }
            }
            let sc = if d.scale > 0.1 { d.scale } else { 1.0 };
            let sxyz = [
                sc * if d.scale_xyz[0] > 0.1 { d.scale_xyz[0].clamp(0.7, 1.5) } else { 1.0 },
                sc * if d.scale_xyz[1] > 0.1 { d.scale_xyz[1].clamp(0.7, 1.5) } else { 1.0 },
                sc * if d.scale_xyz[2] > 0.1 { d.scale_xyz[2].clamp(0.7, 1.5) } else { 1.0 },
            ];
            let col = [k[0], k[1], k[2], d.wear.clamp(0.0, 0.65)]; let mut m = xf([x, gy, z], yaw + a.off, sxyz); let Some(b) = ub else { continue }; if !d.class.foot() { m = mul(m, mul(tilt(0.0, a.sus[0] - a.slope[0]), tilt(LIE, a.sus[1] - a.slope[1]))); }
            if let Some(cb) = cb.filter(|_| team && !c.post) { let men = (c.hp * d.crew as f32).ceil() as usize; let dig = c.still < d.setup && d.setup > 0; let ccs = cs_of(Some(cb));
                for (j, o) in posts(role(c.kind)).iter().enumerate().take(men) { let q = mul(m, xf([o.0, 0.0, o.1], if c.moving { 0.0 } else { -o.0 * 0.5 }, [1.0; 3])); let h = hash(c.id * 5 + j as u32); let set = choose_crew(role(c.kind), d.class, c.moving, sp, dig, j, &|s| ccs.has(s));
                    let l = ccs.get(set); let k = l[if matches!(set, Set::Run | Set::Walk) { 0 } else { pick(l, h) }].0; let r = if c.moving { k.cycle((a.phase + j as f32 * 0.31).fract()) } else if j == 1 && !dig { k.since(if c.fire > 0 { since } else { 100.0 + time + h * BREATH }) } else { k.cycle((time * k.3 / k.1 * (0.85 + 0.3 * h) + h).fract()) };
                    bs[cb as usize].put(&v, c.id ^ (j as u32 + 1) << 28, &mut a.at[j + 1], &q, &col, [r.0, r.1, r.2, 0.0]); } if c.moving && d.class.foot() { m = mul(m, xf([0.0, 0.62, 0.0], 0.0, [1.0; 3])); } }
            let tur = if role(c.kind) == k::BRIDGER { if c.mines == 99 { 100.0 } else { 0.0 } } else if role(c.kind) == k::FLAK { let t = c.tdir as f32 * ANG - yaw - a.tur; a.tur + t.sin().atan2(t.cos()) * (dt * 5.0).min(1.0) } else if d.turret { let t = aa(p.tdir, c.tdir) - yaw; t.sin().atan2(t.cos()) } else { 0.0 }; if firing && c.fk == 0 { let q = (1.0 - since / 0.45).max(0.0).powi(2); if d.class == Class::Track { m = mul(m, tilt(0.0, -q * 0.035)); } else if d.class == Class::Gun { m = mul(m, xf([0.0, 0.0, -q * 0.3], 0.0, [1.0; 3])); } }
            if simple {a.pose=row;}
            drawn += 1; a.tur = tur; bs[b as usize].put(&v, c.id, &mut a.at[0], &m, &col, [row.0, row.1, row.2, tur]); self.an[i] = a;
        }
        self.drawn = drawn;
    }
    pub fn push(&mut self, b: u16, m: &[f32; 12], col: [f32; 4], cus: [f32; 4]) { fill(self.batches[b as usize].lods[0].next(), m, &col, &cus); }
    pub fn raw(&mut self, b: u16, i: &[f32; 20]) { self.batches[b as usize].lods[0].next().copy_from_slice(i); }
    /// Envoie les lots au serveur de rendu.
    pub fn flush(&mut self) { let mut rs = RenderingServer::singleton(); let now = self.frame + 2; for l in self.batches.iter_mut().flat_map(|b| &mut b.lods) { l.flush(&mut rs, now); } }
    pub fn animate(&mut self, w: &World, dt: f32) { let mut f = std::mem::take(&mut self.falling); f.retain_mut(|(i, t)| { *t += dt; self.tree(w, *i, *t); *t < 1.6 }); self.falling = f; self.graze(w, dt); }
}
#[test]
fn clips() {
    let t: HashMap<String, Table> = serde_json::from_str(include_str!("../../game/assets/models/anims.json")).unwrap(); let sizes = [("foot", 54), ("horse", 102)].map(|(n, w)| (&t[n], std::fs::metadata(format!("{}/../game/assets/models/{n}.bones", env!("CARGO_MANIFEST_DIR"))).unwrap().len() as f32 / (w * 16) as f32));
    for (t, rows) in &sizes { for (n, c) in &t.clips { assert!(c.0 + c.1 <= *rows && c.2 <= c.1 && c.3 > 0.0, "{n}"); for f in 0..200 { for r in [c.since(f as f32 * 0.07), c.cycle(f as f32 / 200.0)] { assert!(r.0 >= c.0 && r.0 < c.0 + c.1 && r.1 >= c.0 && r.1 < c.0 + c.1 && (0.0..=1.0).contains(&r.2), "{n} {r:?}"); } } } }
    for n in &SETS[..OLD_SETS] { let l = sizes.iter().find_map(|(t, _)| t.sets.get(*n).map(|l| (t, l))); let (t, l) = l.expect(n); assert!(!l.is_empty() && l.iter().all(|c| t.clips.contains_key(c)), "{n}"); }
    assert_eq!(SETS.len(), 64); assert_eq!(SETS.len(), Set::CDeathRun as usize + 1); assert_eq!(SETS[Set::SIdle as usize], "sidle"); assert_eq!(SETS[Set::CDeath as usize], "cdeath");
}
#[test]
fn clips_par_modele() {
    let t: HashMap<String, Table> = serde_json::from_str(include_str!("../../game/assets/models/anims.json")).unwrap();
    let mut s = Scene::default();
    s.set_tables(t.clone());
    // Sans table propre, chaque état de chaque modèle donne les mêmes clips que la table commune et partage son Arc.
    let foot_cs = s.clip_set_for("rifle_b");
    let foot_cs2 = s.clip_set_for("rifle_r");
    assert!(Arc::ptr_eq(&foot_cs, &foot_cs2));
    let horse_cs = s.clip_set_for("cav_rifle_b");
    assert!(!Arc::ptr_eq(&foot_cs, &horse_cs));
    for model in ["rifle", "sabre", "smg", "lmg", "sniper", "grenadier", "sapper", "flamer", "officer", "medic", "crew", "cav_sabre", "cav_rifle"] {
        let expected = if model.starts_with("cav_") { &horse_cs } else { &foot_cs };
        for camp in ["b", "r"] {
            let name = format!("{model}_{camp}");
            s.add_batch(name.clone(), std::iter::empty(), 1.0);
            assert!(Arc::ptr_eq(&s.batch_clips[s.names[&name] as usize], expected), "{name}");
        }
    }
    for (i, &n) in SETS[..OLD_SETS].iter().enumerate() {
        let set = Set::from_u8(i as u8).unwrap();
        if let Some(names) = t["foot"].sets.get(n) {
            let expected: Vec<Clip> = names.iter().map(|c| t["foot"].clips[c]).collect();
            let got: Vec<Clip> = foot_cs.get(set).iter().map(|x| x.0).collect();
            assert_eq!(got, expected, "foot {n}");
        }
        if let Some(names) = t["horse"].sets.get(n) {
            let expected: Vec<Clip> = names.iter().map(|c| t["horse"].clips[c]).collect();
            let got: Vec<Clip> = horse_cs.get(set).iter().map(|x| x.0).collect();
            assert_eq!(got, expected, "horse {n}");
        }
    }
    // Une table propre avec 7 variantes de `run` de durées différentes et poids ne touche que son modèle.
    let propre = r#"{
        "clips": {
            "run.a": [0, 12, 12, 1.8], "run.b": [12, 20, 20, 1.9], "run.c": [32, 24, 24, 2.0],
            "run.d": [56, 16, 16, 2.1], "run.e": [72, 30, 30, 1.7], "run.f": [102, 18, 18, 2.2],
            "run.g": [120, 28, 28, 1.95]
        },
        "sets": { "run": ["run.a", "run.b", "run.c", "run.d", "run.e", "run.f", "run.g"] },
        "poids": { "run.a": 5.0, "run.b": 1.0 }
    }"#;
    s.set_model_table("rifle_b", propre).unwrap();
    s.reset();
    let rb = s.clip_set_for("rifle_b");
    assert!(Arc::ptr_eq(&s.batch_clips[s.names["rifle_b"] as usize], &rb));
    assert!(Arc::ptr_eq(&s.batch_clips[s.names["rifle_r"] as usize], &foot_cs));
    let rr = s.clip_set_for("rifle_r");
    assert_eq!(rb.get(Set::Run).len(), 7);
    assert_eq!(rb.get(Set::Run)[4].0, Clip(72.0, 30.0, 30.0, 1.7));
    assert_eq!(rr.get(Set::Run).len(), t["foot"].sets["run"].len());
    // `pick` tient compte des poids (poids 5 pour run.a sur total 11 -> h=0.4 reste sur 0).
    assert_eq!(pick(rb.get(Set::Run), 0.4), 0);
    assert_eq!(pick(rb.get(Set::Run), 0.99), 6);
    assert_eq!(pick(rb.get(Set::Run), 1.0), 6);
}
#[test]
fn etats_29_cascade() {
    use Set::*;
    let all = |_: Set| true;
    let none = |_: Set| false;
    let base = UnitAnim { kind: k::RIFLE, bolt: true, hp: 1.0, reload: -1.0, ..Default::default() };
    // Crawl & walk_hurt + priorité blessé rampant + repli sans états nouveaux
    let crawl_hurt = UnitAnim { mv: true, sp: 1.2, hp: 0.2, supp: 75.0, ..base };
    assert_eq!(choose_set(&crawl_hurt, &all), Crawl);
    assert_eq!(choose_set(&crawl_hurt, &|s| s == WalkHurt), WalkHurt);
    assert_eq!(choose_set(&crawl_hurt, &none), Walk);
    // Hystérésis crawl (reste entre 55 et 70) et arrêt post-crawl -> proneb
    assert_eq!(choose_set(&UnitAnim { mv: true, sp: 1.5, supp: 60.0, prev: Crawl, ..base }, &all), Crawl);
    assert_eq!(choose_set(&UnitAnim { mv: false, supp: 60.0, was_crawl: true, prev: Crawl, ..base }, &all), ProneBolt);
    // Walk_hurt uniquement sous AMBLE (1.9 m/s)
    assert_eq!(choose_set(&UnitAnim { mv: true, sp: 2.5, hp: 0.2, ..base }, &all), Run);
    assert_eq!(choose_set(&UnitAnim { mv: true, sp: 1.5, hp: 0.2, engaged: true, ..base }, &all), WalkHurt);
    // Cower en déroute à l'arrêt
    assert_eq!(choose_set(&UnitAnim { rout: true, ..base }, &all), Cower);
    assert_eq!(choose_set(&UnitAnim { rout: true, ..base }, &none), Idle);
    // Touché pendant un tir : le tir (< 0.45 s) l'emporte ; hors tir et debout -> hit_* ; couché -> ignoré
    assert_eq!(choose_set(&UnitAnim { firing: true, engaged: true, hit: Some(HitBullet), ..base }, &all), AimBolt);
    assert_eq!(choose_set(&UnitAnim { hit: Some(HitBullet), prev: Idle, ..base }, &all), HitBullet);
    assert_eq!(choose_set(&UnitAnim { hit: Some(HitBlade), prev: Idle, ..base }, &all), HitBlade);
    assert_eq!(choose_set(&UnitAnim { hit: Some(HitBlast), prev: Idle, ..base }, &all), HitBlast);
    assert_eq!(choose_set(&UnitAnim { kind: k::SNIPER, hit: Some(HitBullet), prev: ProneBolt, still: 20, engaged: true, ..base }, &all), ProneBolt);
    // Cast avant tir
    assert_eq!(choose_set(&UnitAnim { casting: true, firing: true, ..base }, &all), Cast);
    assert_eq!(choose_set(&UnitAnim { casting: true, firing: true, ..base }, &none), AimBolt);
    // Window > Prone > FireHurt > Kneel > Aim
    assert_eq!(choose_set(&UnitAnim { engaged: true, post: true, hp: 0.2, ..base }, &all), Window);
    assert_eq!(choose_set(&UnitAnim { engaged: true, post: true, hp: 0.2, ..base }, &none), AimBolt);
    assert_eq!(choose_set(&UnitAnim { engaged: true, hp: 0.2, still: 50, id_hash: 0.8, ..base }, &all), FireHurt);
    assert_eq!(choose_set(&UnitAnim { engaged: true, hp: 0.2, still: 50, id_hash: 0.8, ..base }, &none), KneelBolt);
    // Rechargement debout / genou / couché + repli sur visée
    let lmg = UnitAnim { kind: k::LMG, bolt: false, hp: 1.0, reload: 0.4, ..Default::default() };
    assert_eq!(choose_set(&UnitAnim { still: 20, ..lmg }, &all), ReloadProne);
    assert_eq!(choose_set(&UnitAnim { still: 20, ..lmg }, &none), Prone);
    let smg = UnitAnim { kind: k::SMG, short: true, hp: 1.0, reload: 0.4, ..Default::default() };
    assert_eq!(choose_set(&UnitAnim { still: 40, id_hash: 0.8, ..smg }, &all), ReloadKneel);
    assert_eq!(choose_set(&UnitAnim { still: 5, ..smg }, &all), Reload);
    assert_eq!(choose_set(&UnitAnim { still: 5, ..smg }, &none), Aim);
    // Transitions prone_in / prone_out
    assert_eq!(choose_set(&UnitAnim { kind: k::SNIPER, bolt: true, engaged: true, still: 20, prev: Idle, hp: 1.0, reload: -1.0, ..Default::default() }, &all), ProneIn);
    assert_eq!(choose_set(&UnitAnim { kind: k::SNIPER, bolt: true, engaged: false, still: 5, prev: ProneBolt, hp: 1.0, reload: -1.0, ..Default::default() }, &all), ProneOut);
    // Travaux : mine, plant, build + replis
    assert_eq!(choose_set(&UnitAnim { kind: k::SAPPER, ord: Ok_::Mine, ..base }, &all), Mine);
    assert_eq!(choose_set(&UnitAnim { kind: k::SAPPER, ord: Ok_::Mine, ..base }, &none), Dig);
    assert_eq!(choose_set(&UnitAnim { kind: k::SAPPER, ord: Ok_::Charge, ..base }, &all), Plant);
    assert_eq!(choose_set(&UnitAnim { kind: k::SAPPER, ord: Ok_::Charge, ..base }, &none), Dig);
    assert_eq!(choose_set(&UnitAnim { kind: k::SAPPER, ord: Ok_::Bridge, ..base }, &all), Build);
    assert_eq!(choose_set(&UnitAnim { kind: k::SAPPER, ord: Ok_::Bridge, ..base }, &none), Idle);
    // Morts : priorité blast > burn > prone > run > back/front ; étage garde chute
    assert_eq!(choose_death(false, false, true, true, true, true, true, &all), DeathBlast);
    assert_eq!(choose_death(false, false, false, true, true, true, true, &all), DeathBurn);
    assert_eq!(choose_death(false, false, false, false, true, true, true, &all), DeathProne);
    assert_eq!(choose_death(false, false, false, false, false, true, true, &all), DeathRun);
    assert_eq!(choose_death(false, true, true, true, true, true, true, &all), DeathB);
    assert_eq!(choose_death(false, false, true, true, true, true, false, &none), DeathF);
    // Servants : setup, mg_*, mortar_*
    assert_eq!(choose_crew(k::HMG, Class::Foot, false, 0.0, true, 0, &all), Setup);
    assert_eq!(choose_crew(k::HMG, Class::Foot, false, 0.0, true, 0, &none), Dig);
    assert_eq!(choose_crew(k::HMG, Class::Foot, false, 0.0, false, 0, &all), MgGunner);
    assert_eq!(choose_crew(k::HMG, Class::Foot, false, 0.0, false, 1, &all), MgLoader);
    assert_eq!(choose_crew(k::MORTAR, Class::Foot, false, 0.0, false, 0, &all), MortarGunner);
    assert_eq!(choose_crew(k::MORTAR, Class::Foot, false, 0.0, false, 1, &all), MortarLoader);
    assert_eq!(choose_crew(k::MORTAR, Class::Foot, false, 0.0, false, 0, &none), Gunner);
    // Cavalerie : cflee, cwalk, cdeath_run
    let cav = UnitAnim { kind: k::CAV_RIFLE, horse: true, hp: 1.0, reload: -1.0, ..Default::default() };
    assert_eq!(choose_set(&UnitAnim { mv: true, sp: 6.0, rout: true, ..cav }, &all), CFlee);
    assert_eq!(choose_set(&UnitAnim { mv: true, sp: 6.0, rout: true, ..cav }, &none), CGallopR);
    assert_eq!(choose_set(&UnitAnim { mv: true, sp: 1.5, ..cav }, &all), CWalk);
    // Un modèle qui fournit seulement la marche ne masque pas un tir au galop.
    assert_eq!(choose_set(&UnitAnim { mv: true, sp: 1.5, engaged: true, since: 0.1, ..cav }, &|s| s == CWalk), CGAim);
    assert_eq!(choose_set(&UnitAnim { mv: true, sp: 1.5, ..cav }, &none), CGallopR);
    assert_eq!(choose_death(true, false, false, false, false, true, true, &all), CDeathRun);
    assert_eq!(choose_death(true, false, false, false, false, true, true, &none), CDeath);
}
#[test]
fn prone_in_sequence() {
    use Set::*;
    let all = |_: Set| true;
    let mut prev = Idle;
    let mut trans: Option<Set> = None;
    let mut trans_t = 0.0f32;
    let dur = 0.5f32;
    let mut seq = Vec::new();
    for _ in 0..4 {
        if trans.is_some() { trans_t += 0.3; if trans_t >= dur { trans = None; trans_t = 0.0; } }
        let inp = UnitAnim { kind: k::SNIPER, bolt: true, engaged: true, still: 20, prev, trans, hp: 1.0, reload: -1.0, ..Default::default() };
        let clip = choose_set(&inp, &all);
        if matches!(clip, ProneIn | ProneOut) && trans != Some(clip) { trans = Some(clip); trans_t = 0.0; }
        prev = clip;
        seq.push(clip);
    }
    assert_eq!(seq, vec![ProneIn, ProneIn, ProneBolt, ProneBolt]);
    // Puis se relève sans boucler sur ProneOut
    let mut up = Vec::new();
    for _ in 0..4 {
        if trans.is_some() { trans_t += 0.3; if trans_t >= dur { trans = None; trans_t = 0.0; } }
        let inp = UnitAnim { kind: k::SNIPER, bolt: true, engaged: false, still: 5, prev, trans, hp: 1.0, reload: -1.0, ..Default::default() };
        let clip = choose_set(&inp, &all);
        if matches!(clip, ProneIn | ProneOut) && trans != Some(clip) { trans = Some(clip); trans_t = 0.0; }
        prev = clip;
        up.push(clip);
    }
    assert_eq!(up, vec![ProneOut, ProneOut, Idle, Idle]);
}
#[test]
fn variant_dur_uses_played_variant() {
    let mut cs = ClipSet { sets: vec![Vec::new(); SETS.len()] };
    let short = Clip(0.0, 4.0, 0.0, 20.0);  // 4 / 20 = 0.2 s
    let long = Clip(4.0, 40.0, 0.0, 20.0);  // 40 / 20 = 2.0 s
    for s in [Set::Cast, Set::HitBullet, Set::ProneIn] {
        cs.sets[s as usize] = vec![(short, 1.0), (long, 1.0)];
        let l = cs.get(s);
        let id0 = (1u32..500).find(|&id| pick_alt(l, id, s, 42) == 0).expect("variante 0");
        let id1 = (1u32..500).find(|&id| pick_alt(l, id, s, 42) == 1).expect("variante 1");
        assert!((variant_dur(&cs, id0, s, 42) - 0.2).abs() < 1e-4);
        assert!((variant_dur(&cs, id1, s, 42) - 2.0).abs() < 1e-4);
    }
}
#[test]
fn played_sets_grenadier() {
    let s = played_sets("grenadier_b");
    for expected in ["throw", "aimb", "kneelb", "fire_hurt", "window", "idle_short", "cower"] {
        assert!(s.contains(&expected), "grenadier_b devrait jouer {expected}, obtenu: {s:?}");
    }
}
