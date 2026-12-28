//! Leçons jouables, une par type d'unité (`lecons.json`) : décor, troupes, consignes, conditions de réussite et solution.
//! Coordonnées en mètres. Un groupe en minuscules est au joueur, en majuscules à l'ennemi. Le vocabulaire est décrit dans le README.
use crate::{edit::Put, fx::*, map::*, rules::*, world::*};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet}, sync::OnceLock};
type Text = [String; 2]; // français, anglais
#[derive(Deserialize, Serialize)]
pub struct Step { pub text: Text, /* réussie quand toutes ces conditions, séparées par « & », sont vraies */ pub ok: String, /* ordres de la solution, séparés par « ; » */ #[serde(default)] pub go: String, /* troupes qui arrivent avec la consigne */ #[serde(default)] pub add: Vec<String>, /* point à signaler, à défaut celui d'une condition « at » */ #[serde(default)] pub mark: Vec<i32> }
#[derive(Deserialize, Serialize)]
pub struct Part { pub title: Text, #[serde(default)] pub map: Vec<String>, pub units: Vec<String>, pub steps: Vec<Step> }
#[derive(Deserialize, Serialize)]
pub struct Lesson { pub unit: String, pub parts: Vec<Part>, pub plus: Vec<Text>, pub minus: Vec<Text> }
pub const SIDE: i32 = 128;
pub fn lessons() -> &'static Vec<Lesson> { static L: OnceLock<Vec<Lesson>> = OnceLock::new(); L.get_or_init(|| { let mut l: Vec<Lesson> = serde_json::from_str(include_str!("../lecons.json")).expect("lecons.json"); for q in &mut l { let u = q.unit.clone(); for t in q.parts.iter_mut().flat_map(|p| std::iter::once(&mut p.title).chain(p.steps.iter_mut().map(|s| &mut s.text))).chain(&mut q.plus).chain(&mut q.minus) { for (i, s) in t.iter_mut().enumerate() { *s = figures(s, &u, i == 0); } } } l }) }
/// Remplace « {char.valeur} » ou « {valeur} » par le chiffre des règles ; les autres accolades restent, pour l'interface.
fn figures(s: &str, own: &str, fr: bool) -> String {
    let mut out = String::new(); let mut rest = s;
    while let Some((a, b)) = rest.split_once('{') { let (k, c) = b.split_once('}').expect("accolade ouverte"); out += a; let (u, f) = k.split_once('.').unwrap_or((own, k)); match figure(unit(kind(u)), f) { Some(v) => { let t = format!("{}", (v * 10.0).round() / 10.0); out += &if fr { t.replace('.', ",") } else { t }; } None => { out += "{"; out += k; out += "}"; } } rest = c; } out + rest
}
fn figure(d: &UnitDef, f: &str) -> Option<f64> {
    let (f, w) = f.strip_suffix('2').map_or((f, 0), |f| (f, 1)); let w = d.w.get(w); let sec = |t: u16| t as f64 / TPS as f64; let m = |c: i32| c as f64 / 100.0;
    Some(match f { "hp" => d.hp as f64, "armor" => d.armor as f64, "speed" => m(d.speed), "sight" => d.sight as f64, "squad" => d.squad as f64, "setup" => sec(d.setup), "mines" => d.mines as f64, "cargo" => d.cargo as f64, "aura" => m(d.aura), "smoke" => d.smoke as f64, "smoke_range" => m(d.smoke_range), "aa_range" => m(d.aa_range),
        "range" => m(w?.range), "min" => m(w?.min), "dmg" => w?.dmg as f64, "pen" => w?.pen as f64, "reload" => sec(w?.reload), "mag" => w?.mag as f64, "splash" => m(w?.splash), _ => return None })
}
fn int(s: &str) -> i32 { s.parse().unwrap_or_else(|_| panic!("nombre attendu : {s}")) }
fn deg(a: i32) -> u16 { (a.rem_euclid(360) * 65536 / 360) as u16 }
fn terrain(p: &Part) -> MapData {
    let mut m = MapData::blank("Exercice", SIDE, SIDE); m.starts = vec![(2000, 6400), (12400, 6400)]; let mut rng = Rng(7);
    let soil = |m: &mut MapData, x: i32, y: i32, g: u8| if x >= 0 && y >= 0 && x < SIDE && y < SIDE { m.ground[(y * SIDE + x) as usize] = g; if g == g::DEEP { for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { m.height[((y + b) * (SIDE + 1) + x + a) as usize] = WATER as i16 - 170; } } };
    let grove = |m: &mut MapData, rng: &mut Rng, x: i32, y: i32, r: i32, gap: usize| for j in (-r..=r).step_by(gap) { for i in (-r..=r).step_by(gap) { if i * i + j * j <= r * r { Put { k: rng.below(3), x: (x + i) * 100 + rng.range(-90, 90), y: (y + j) * 100 + rng.range(-90, 90), rot: rng.next() as u16, v: 0, w: 0 }.add(m); } } };
    for q in &p.map {
        let v: Vec<&str> = q.split_whitespace().collect(); let n: Vec<i32> = v[1..].iter().map(|s| int(s)).collect(); let at = |i: usize, d: i32| n.get(i).copied().unwrap_or(d);
        match v[0] {
            k @ ("wood" | "thicket") => grove(&mut m, &mut rng, n[0], n[1], n[2], if k == "wood" { 3 } else { 2 }), // un fourré camoufle
            "river" => for y in 0..SIDE { for x in n[0]..n[0] + n[1] { soil(&mut m, x, y, g::DEEP); } },
            "road" => { let l = dist(n[0], n[1], n[2], n[3]).max(1); for i in 0..=l * 2 { let (x, y) = (n[0] + (n[2] - n[0]) * i / l / 2, n[1] + (n[3] - n[1]) * i / l / 2); for a in -2..3 { for b in -2..3 { soil(&mut m, x + a, y + b, g::ROAD); } } } }
            "zone" => m.zones.push(ZoneDef { k: 0, x: n[0] * 100, y: n[1] * 100 }),
            // maison : x, z, quarts de tour, longueur, étages
            "house" => assert!(Put { k: o::HOUSE as i32, x: n[0] * 100, y: n[1] * 100, rot: (at(2, 0) * 16384) as u16, v: (at(3, 4) | at(4, 2) << 4) as u32, w: (m.objs.len() % 5) as u32 }.add(&mut m), "pose impossible : {q}"),
            k => { let k = match k { "wire" => o::WIRE, "sandbag" => o::SANDBAG, "wall" => o::WALL, "hedgehog" => o::HEDGEHOG, _ => panic!("décor inconnu : {q}") }; let (dx, dy) = (n[2] - n[0], n[3] - n[1]); let l = (dist(dx * 100, dy * 100, 0, 0) / 200).max(1); for i in 0..=l { Put { k: k as i32, x: n[0] * 100 + dx * 100 * i / l, y: n[1] * 100 + dy * 100 * i / l, rot: heading(dx, dy).wrapping_sub(16384), v: 0, w: 0 }.add(&mut m); } }
        }
    }
    for i in 0..9 { for y in [5, 123] { grove(&mut m, &mut rng, 6 + i * 14, y, 2 + i % 3, 3); } } m
}
/// Leçon en cours : exercice `part`, consigne `step`.
pub struct Drill { pub lesson: usize, pub part: usize, pub step: usize, pub fail: bool, groups: BTreeMap<String, Vec<u32>>, seen: BTreeSet<(String, u8)>, since: u32 }
fn mine(g: &str) -> bool { g.starts_with(|c: char| c.is_lowercase()) }
fn order(s: &str) -> Option<Ok_> { Some(match s { "move" => Ok_::Move, "amove" => Ok_::AMove, "attack" => Ok_::Attack, "attackb" => Ok_::AttackB, "ground" => Ok_::Ground, "hold" => Ok_::Hold, "patrol" => Ok_::Patrol, "garrison" => Ok_::Garrison, "board" => Ok_::Board, "unload" => Ok_::Unload, "mine" => Ok_::Mine, "bridge" => Ok_::Bridge, "charge" => Ok_::Charge, "retreat" => Ok_::Retreat, "smoke" => Ok_::Smoke, "dig" => Ok_::Dig, _ => return None }) }
impl Drill {
    pub fn open(kind: u8, part: usize, seed: u64) -> Option<(World, Self)> {
        let lesson = lessons().iter().position(|l| l.unit == unit(kind).id)?; let p = lessons()[lesson].parts.get(part)?; let who = |i: u8, color| PSetup { name: String::new(), team: i, ai: 0, color, army: 0, start: i };
        let mut w = World::new(Setup { mode: DRILL, players: vec![who(0, 0), who(1, 1)], size: 100, fog: true, res: [0, 0], seed, minutes: 0, deploy: false, share: 0 }, terrain(p)); let mut d = Self { lesson, part, step: 0, fail: false, groups: BTreeMap::new(), seen: BTreeSet::new(), since: 0 }; d.enlist(&mut w, &p.units); d.enlist(&mut w, &p.steps[0].add); for _ in 0..10 { w.step(&[]); } /* garnisons en place */ d.since = w.tick; Some((w, d))
    }
    pub fn part(&self) -> &'static Part { &lessons()[self.lesson].parts[self.part] }
    pub fn step(&self) -> Option<&'static Step> { self.part().steps.get(self.step) }
    /// Centre et étendue des troupes et du point signalé, en mètres.
    pub fn view(&self, w: &World) -> [i32; 3] { let m = self.mark().map(|m| (m[0] * M, m[1] * M)); let l: Vec<_> = w.units.iter().filter(|u| u.alive).map(|u| (u.x, u.y)).chain(m).collect(); let span = |f: fn(&(i32, i32)) -> i32| (l.iter().map(f).min().unwrap_or(0), l.iter().map(f).max().unwrap_or(0)); let (x, y) = (span(|p| p.0), span(|p| p.1)); [(x.0 + x.1) / 2 / M, (y.0 + y.1) / 2 / M, (x.1 - x.0).max(y.1 - y.0) / M] }
    /// Point à signaler au joueur : x, z, rayon.
    pub fn mark(&self) -> Option<[i32; 3]> { let s = self.step()?; if let [x, z] = s.mark[..] { return Some([x, z, 4]); } s.ok.split('&').find_map(|c| { let v: Vec<&str> = c.split_whitespace().collect(); (v[0] == "at" && mine(v[1])).then(|| [int(v[2]), int(v[3]), int(v[4])]) }) }
    /// Troupes : « groupe type x z options », options dir, n (effectif), hp, mor (en %), mute, in (en garnison) et un ordre « nom=x,z ». Types à part : mine, plane.
    fn enlist(&mut self, w: &mut World, l: &[String]) {
        for q in l {
            let v: Vec<&str> = q.split_whitespace().collect(); let p = !mine(v[0]) as u8; let (x, y) = (int(v[2]) * M, int(v[3]) * M); let opt = |k: &str| v[4..].iter().find_map(|o| o.split_once('=').filter(|o| o.0 == k).map(|o| o.1)); let dir = deg(opt("dir").map_or(if p == 0 { 90 } else { 270 }, int));
            match v[1] { "mine" => { w.mines.push(Mine { x, y, owner: p, armed: 0, seen: 1 << p }); continue; } "plane" => { w.strike(p, x, y, dir); continue; } _ => {} }
            let mut ids = w.squad(kind(v[1]), p, x, y, dir); for id in ids.split_off(opt("n").map_or(ids.len(), |n| int(n) as usize)) { w.remove(id); } let hp = opt("hp").map_or(100, int); for id in &ids { let u = &mut w.units[(id & 0xffff) as usize]; u.still = 600; u.hp = u.hp * hp / 100; u.mor = opt("mor").map_or(100, int); u.mute = v[4..].contains(&"mute"); }
            if v[4..].contains(&"in") { let b = near(w, x, y); w.order(&ids, Ok_::Garrison, x, y, b, false, 0, None); let e = w.buildings[b as usize - 1].edge(x, y); for id in &ids { let u = &mut w.units[(id & 0xffff) as usize]; (u.x, u.y) = e; } }
            for (k, a) in v[4..].iter().filter_map(|o| o.split_once('=')).filter_map(|o| order(o.0).map(|k| (k, o.1))) { let (a, b) = a.split_once(',').expect("x,z"); let (a, b) = (int(a) * M, int(b) * M); w.order(&ids, k, a, b, 0, true, 0, None); }
            self.groups.entry(v[0].into()).or_default().extend(ids);
        }
    }
    fn men<'a>(&'a self, w: &'a World, g: &str) -> impl Iterator<Item = &'a Unit> { self.groups.get(g).unwrap_or_else(|| panic!("groupe inconnu : {g}")).iter().filter_map(|i| w.get(*i)) }
    fn holds(&self, w: &World, c: &str) -> bool {
        let v: Vec<&str> = c.split_whitespace().collect(); let g = v.get(1).copied().unwrap_or(""); let n = |i: usize| int(v[i]); let men = || self.men(w, g); let k = men_count(v[0]).then(|| men().count() as i32).unwrap_or(0); let mean = |f: &dyn Fn(&Unit) -> i32| k > 0 && men().map(f).sum::<i32>() / k >= n(2);
        match v[0] {
            "gone" => men().all(|u| u.rout), "at" => k > 0 && men().map(|u| dist(u.x, u.y, n(2) * M, n(3) * M)).sum::<i32>() / k < n(4) * M, "did" => self.seen.contains(&(g.into(), order(v[2]).unwrap() as u8)), "in" => k > 0 && men().all(|u| u.in_b != 0), "out" => k > 0 && men().all(|u| u.in_u == 0),
            "hp" => mean(&|u| u.hp * 100 / unit(u.kind).hp), "mor" => mean(&|u| u.mor), "hurt" => men().all(|u| u.hp * 100 / unit(u.kind).hp <= n(2)), "mute" => k > 0 && men().all(|u| u.mute), "ready" => k > 0 && men().all(|u| u.still >= unit(u.kind).setup.max(20)), "aboard" => k > 0 && men().all(|u| u.in_u != 0),
            "seen" => men().any(|u| w.spots(!mine(g) as u8 ^ 1, u)), "hid" => k > 0 && men().all(|u| !w.spots(mine(g) as u8, u)), "dug" => k > 0 && men().filter(|u| w.cell(u.x, u.y).is_some_and(|c| w.cover[c] >= TRENCH)).count() as i32 * 2 >= k,
            "zone" => w.zones.iter().all(|z| z.team == 0), "down" => w.buildings[near(w, n(1) * M, n(2) * M) as usize - 1].down, "empty" => w.buildings[near(w, n(1) * M, n(2) * M) as usize - 1].inside.is_empty(), "charges" => w.charges.len() as i32 >= n(1), "mines" => w.mines.iter().filter(|m| m.owner == 0).count() as i32 >= n(1), "swept" => w.mines.iter().all(|m| m.owner == 0), "bridge" => w.bridges.iter().filter(|b| !b.spans.is_empty()).count() as i32 == n(1), "shot" => w.strikes.iter().any(|s| s.hp <= 0), "smoke" => w.smokes.len() as i32 >= n(1), "wait" => w.tick >= self.since + n(1) as u32 * TPS, _ => panic!("condition inconnue : {c}"),
        }
    }
    /// À appeler plusieurs fois par seconde. Vrai si la consigne change ; au-delà de la dernière, l'exercice est réussi.
    pub fn poll(&mut self, w: &mut World) -> bool {
        let Some(s) = self.step() else { return false }; for (g, l) in &self.groups { for u in l.iter().filter_map(|i| w.get(*i)) { if let Some(o) = u.q.first() { self.seen.insert((g.clone(), o.k as u8)); } } }
        if !self.fail && s.ok.split('&').all(|c| self.holds(w, c)) { self.step += 1; self.seen.clear(); self.since = w.tick; if let Some(s) = self.step() { self.enlist(w, &s.add); } return true; }
        // Avions manqués : nouveau passage.
        if w.strikes.is_empty() { let l: Vec<String> = s.add.iter().filter(|q| q.contains(" plane ")).cloned().collect(); self.enlist(w, &l); }
        let lost = self.groups.keys().filter(|g| mine(g)).any(|g| self.men(w, g).next().is_none()); let chg = lost && !self.fail; self.fail |= lost; chg
    }
    /// Ordres de la solution : « nom groupe x z [cap] », « attack groupe cible », « board groupe camion », « mute groupe », « detonate » ; un + devant le nom ajoute à la file.
    pub fn solve(&self, w: &World) -> Vec<Cmd> {
        let Some(s) = self.step() else { return vec![] }; s.go.split(';').map(str::trim).filter(|q| !q.is_empty()).map(|q| {
            let v: Vec<&str> = q.split_whitespace().collect(); let (name, queue) = v[0].strip_prefix('+').map_or((v[0], false), |n| (n, true)); if name == "detonate" { return Cmd::Detonate; } let units: Vec<u32> = self.men(w, v[1]).map(|u| u.id).collect(); if name == "mute" { return Cmd::Mute { units, on: true }; }
            let k = order(name).unwrap_or_else(|| panic!("ordre inconnu : {q}")); let (x, y, id) = if matches!(k, Ok_::Attack | Ok_::Board) { self.men(w, v[2]).next().map_or((0, 0, 0), |u| (u.x, u.y, u.id)) } else if v.len() < 4 { units.first().and_then(|u| w.get(*u)).map_or((0, 0, 0), |u| (u.x, u.y, 0)) } else { let (x, y) = (int(v[2]) * M, int(v[3]) * M); (x, y, if matches!(k, Ok_::Garrison | Ok_::AttackB | Ok_::Charge) { near(w, x, y) } else { 0 }) };
            Cmd::Order { units, k, x, y, id, queue, form: v.get(4).is_some() as u8, face: v.get(4).map(|a| deg(int(a))) }
        }).collect()
    }
}
/// Conditions qui portent sur un groupe.
fn men_count(c: &str) -> bool { !matches!(c, "zone" | "down" | "empty" | "charges" | "mines" | "swept" | "bridge" | "shot" | "smoke" | "wait") }
fn near(w: &World, x: i32, y: i32) -> u32 { w.buildings.iter().min_by_key(|b| d2(b.x, b.y, x, y)).expect("aucun bâtiment").id }
