//! Lockstep en étoile : l'hôte horodate les ordres, diffuse un lot par tick, compare les empreintes d'état.
//! Rien de ce que dit un client n'est cru sur parole : l'indice de joueur est imposé par l'hôte, tailles et cartes sont validées.
mod starts;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sim::{map::MapData, rules::LEVEL, world::*};
use std::{collections::{HashMap, VecDeque}, io::{ErrorKind, Read, Write}, net::*, time::{Duration, Instant}};
pub const VERSION: u32 = 18;
pub const REPLAY_VERSION: u32 = 20;
// Les deux pairs doivent partager le format des bassins et les règles de combat.
const LAN_VERSION: u32 = 22;
pub const PORT: u16 = 47800;
/// Trame reçue : l'hôte n'attend que des ordres, le client peut recevoir une partie entière.
const MAX_FRAME: [usize; 2] = [1 << 20, 160 << 20];
pub const SLOTS: usize = 8;
const MAX_LAG: u32 = 60;
/// Lots gardés pour un joueur qui rattrape la partie.
const LOG: usize = 1200;
/// Attente des autres joueurs après la perte de l'hôte, puis par hôte de remplacement.
const REGROUP: Duration = Duration::from_secs(12); const SEEK: Duration = Duration::from_secs(8);
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub enum Kind { Closed, Open, Ai, Human }
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Slot { pub kind: Kind, pub name: String, pub team: u8, pub color: u8, pub army: u8, pub level: u8, pub ready: bool }
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Lobby { pub title: String, pub slots: Vec<Slot>, pub map: String, pub mode: u8, pub size: u16, pub fog: bool, pub res: [i32; 2], pub minutes: u16, pub deploy: bool, pub share: u8, /* partie sauvegardée : réglages figés */ #[serde(default)] pub saved: bool }
#[derive(Clone, Serialize, Deserialize, Debug)]
enum Msg { Hello { ver: u32, name: String, token: u64 }, Welcome { slot: u8, token: u64 }, Refuse(u8), Lobby(Lobby), Mine { team: u8, color: u8, army: u8, ready: bool }, Chat { from: String, text: String }, Map(Vec<u8>), Start(Setup), Loaded, Do(Cmd), Turn(Vec<(u8, Cmd)>), State { tick: u32, hash: u64 }, Pause(bool), Kick, Ping, /* état complet et numéro du dernier lot appliqué */ World { made: u32, data: Vec<u8> }, /* relève de l'hôte : place, adresse, empreinte du jeton */ Peers(Vec<(u8, String, u64)>) }
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Info { pub ver: u32, pub title: String, pub map: String, pub players: u8, pub max: u8, pub port: u16, /* partie commencée : retour seulement */ pub live: bool, #[serde(skip)] pub addr: String }
#[derive(Clone, Debug, PartialEq)]
pub enum Ev { Lobby, Map, Start, Go, Chat(String, String), Left(String), Pause(bool), Desync(u32), Lost, Refused(u8), Kicked, /* hôte perdu, relève en cours */ Seek, Back(String) }
struct Link { s: TcpStream, rx: Vec<u8>, tx: VecDeque<u8>, seen: Instant, sent: Instant, dead: bool, max: usize }
impl Link {
    fn new(s: TcpStream, max: usize) -> std::io::Result<Self> { s.set_nonblocking(true)?; s.set_nodelay(true)?; let t = Instant::now(); Ok(Self { s, rx: vec![], tx: VecDeque::new(), seen: t, sent: t, dead: false, max }) }
    fn send(&mut self, m: &Msg) { self.raw(&frame(m)); }
    fn raw(&mut self, b: &[u8]) { self.tx.extend(b); self.sent = Instant::now(); if self.tx.len() > 2 * MAX_FRAME[1] { self.dead = true; } self.flush(); }
    fn flush(&mut self) { while !self.tx.is_empty() && !self.dead { let (a, _) = self.tx.as_slices(); match self.s.write(a) { Ok(0) => self.dead = true, Ok(n) => { self.tx.drain(..n); } Err(e) if e.kind() == ErrorKind::WouldBlock => return, Err(e) if e.kind() == ErrorKind::Interrupted => {} Err(_) => self.dead = true } } }
    fn poll(&mut self, timeout: Duration) -> Vec<Msg> {
        self.flush(); let mut b = [0u8; 65536]; let mut out = vec![];
        for _ in 0..64 { match self.s.read(&mut b) { Ok(0) => { self.dead = true; break; } Ok(n) => { self.rx.extend(&b[..n]); self.seen = Instant::now(); if self.rx.len() > self.max + 65536 { break; } } Err(e) if e.kind() == ErrorKind::WouldBlock => break, Err(e) if e.kind() == ErrorKind::Interrupted => {} Err(_) => { self.dead = true; break; } } }
        let mut at = 0; while self.rx.len() >= at + 4 { let n = u32::from_le_bytes(self.rx[at..at + 4].try_into().unwrap()) as usize; if n > self.max { self.dead = true; break; } if self.rx.len() < at + 4 + n { break; } match dec(&self.rx[at + 4..at + 4 + n]) { Some(m) => out.push(m), None => { self.dead = true; break; } } at += 4 + n; } self.rx.drain(..at);
        if self.sent.elapsed() > Duration::from_secs(1) { self.send(&Msg::Ping); } if self.seen.elapsed() > timeout { self.dead = true; } out
    }
}
fn frame(m: &Msg) -> Vec<u8> { let b = postcard::to_stdvec(m).unwrap(); let mut v = (b.len() as u32).to_le_bytes().to_vec(); v.extend(b); v }
fn dec<T: DeserializeOwned>(b: &[u8]) -> Option<T> { postcard::from_bytes(b).ok() }
fn clean(s: &str, n: usize) -> String { s.chars().filter(|c| !c.is_control()).take(n).collect() }
/// `synced` : reçoit les lots ; `live` : a rattrapé la partie, son retard retient les autres.
struct Peer { link: Link, slot: Option<u8>, loaded: bool, tick: u32, synced: bool, live: bool, late: bool }
/// Recherche d'un hôte : l'ancien d'abord, puis les joueurs par numéro de place.
struct Quest { l: VecDeque<(u8, String)>, since: Instant, next: Instant }
/// Jeton imprévisible (graines du système) et son empreinte publique.
fn token() -> u64 { use std::hash::{BuildHasher, Hasher}; let mut h = std::collections::hash_map::RandomState::new().build_hasher(); h.write_u8(1); h.finish() | 1 }
fn mark(t: u64) -> u64 { use std::hash::Hasher; let mut h = std::collections::hash_map::DefaultHasher::new(); h.write_u64(t); h.write_u64(t.rotate_left(29) ^ 0x9E3779B97F4A7C15); h.finish() }
fn relay(base: u16, slot: u8) -> u16 { base.wrapping_add(10 + slot as u16) }
enum Role { Host { l: Option<TcpListener>, udp: Option<UdpSocket>, peers: Vec<Peer>, port: u16 }, Client { link: Link } }
pub struct Session { role: Role, pub lobby: Lobby, pub me: u8, pub map: Option<MapData>, map_raw: Vec<u8>, pub setup: Option<Setup>, pub turns: VecDeque<Vec<(u8, Cmd)>>, pub ev: Vec<Ev>, pend: Vec<(u8, Cmd)>, made: u32, my_tick: u32, hashes: HashMap<u32, u64>, pub paused: bool, pub playing: bool, ready: bool, desync: bool, slot_of: Vec<u8>, /* partie reçue ou chargée, à prendre au lancement */ pub world: Option<World>, pub token: u64, name: String, addr: String, marks: Vec<(u8, String, u64)>, log: VecDeque<Vec<(u8, Cmd)>>, quest: Option<Quest>, regroup: Option<Instant>, base: u16 }
fn slot(kind: Kind, i: u8) -> Slot { Slot { kind, name: String::new(), team: i, color: i, army: 0, level: LEVEL, ready: false } }
impl Session {
    fn make(role: Role, name: &str, title: &str) -> Self { let mut slots: Vec<Slot> = (0..SLOTS as u8).map(|i| slot(if i < 2 { Kind::Open } else { Kind::Closed }, i)).collect(); slots[0] = Slot { kind: Kind::Human, name: clean(name, 20), ready: true, ..slot(Kind::Human, 0) }; Self { role, lobby: Lobby { title: clean(title, 40), slots, map: String::new(), mode: 0, size: 200, fog: true, res: [600, 150], minutes: 0, deploy: true, share: 1, saved: false }, me: 0, map: None, map_raw: vec![], setup: None, turns: VecDeque::new(), ev: vec![], pend: vec![], made: 0, my_tick: 0, hashes: HashMap::new(), paused: false, playing: false, ready: false, desync: false, slot_of: vec![], world: None, token: token(), name: clean(name, 20), addr: String::new(), marks: vec![], log: VecDeque::new(), quest: None, regroup: None, base: 0 } }
    pub fn solo(name: &str) -> Self { Self::make(Role::Host { l: None, udp: None, peers: vec![], port: 0 }, name, "") }
    pub fn host(name: &str, title: &str, port: u16) -> std::io::Result<Self> { let l = TcpListener::bind(("0.0.0.0", port))?; l.set_nonblocking(true)?; let port = l.local_addr()?.port(); let udp = UdpSocket::bind(("0.0.0.0", PORT + 1)).ok(); if let Some(u) = &udp { u.set_nonblocking(true)?; } let mut s = Self::make(Role::Host { l: Some(l), udp, peers: vec![], port }, name, title); s.base = port; Ok(s) }
    /// Hôte : ouvre le salon d'une partie sauvegardée ; `p` est le joueur qu'il incarne.
    pub fn restore(&mut self, w: World, p: u8) { let ps = &w.setup.players; self.me = ps.get(p as usize).map_or(254, |p| p.start); self.lobby.slots = (0..SLOTS as u8).map(|i| { let mut s = slot(Kind::Closed, i); if let Some((j, q)) = ps.iter().enumerate().find(|q| q.1.start == i) { s = Slot { kind: if i == self.me { Kind::Human } else if q.ai == 0 && w.players[j].alive { Kind::Open } else { Kind::Ai }, name: if q.ai == 0 { q.name.clone() } else { String::new() }, team: q.team, color: q.color, army: q.army, level: if q.ai == 0 { LEVEL } else { q.ai }, ready: true }; } s }).collect(); let l = &mut self.lobby; let st = &w.setup; (l.map, l.mode, l.size, l.fog, l.res, l.minutes, l.deploy, l.share, l.saved) = (w.map.name.clone(), st.mode, st.size, st.fog, st.res, st.minutes, st.deploy, st.share, true); self.map_raw = w.map.to_bytes(); self.map = Some(w.map.clone()); self.world = Some(w); self.push_lobby(); }
    /// `token` : celui de la partie quittée pour y revenir, 0 sinon.
    pub fn join(addr: &str, name: &str, token: u64) -> std::io::Result<Self> { let addr = if addr.contains(':') { addr.to_string() } else { format!("{addr}:{PORT}") }; let link = dial(&addr, name, token, 3000)?; let base = link.s.peer_addr()?.port(); let mut s = Self::make(Role::Client { link }, name, ""); s.me = 255; s.token = token; s.addr = addr; s.base = base; Ok(s) }
    pub fn is_host(&self) -> bool { matches!(self.role, Role::Host { .. }) }
    pub fn port(&self) -> u16 { if let Role::Host { port, .. } = &self.role { *port } else { 0 } }
    fn cast(&mut self, m: &Msg) { if let Role::Host { peers, .. } = &mut self.role { if peers.is_empty() { return; } let f = frame(m); let all = !matches!(m, Msg::Turn(_)); for p in peers.iter_mut().filter(|p| p.slot.is_some() && (all || p.synced)) { p.link.raw(&f); } } }
    fn push_lobby(&mut self) { let l = self.lobby.clone(); self.cast(&Msg::Lobby(l)); self.ev.push(Ev::Lobby); }
    /// Hôte : modifie le salon puis le diffuse.
    pub fn edit(&mut self, f: impl FnOnce(&mut Lobby)) { if !self.is_host() || self.setup.is_some() { return; } let was = self.lobby.clone(); f(&mut self.lobby); if was.saved { let kinds: Vec<Kind> = self.lobby.slots.iter().map(|s| s.kind).collect(); self.lobby = was; for (i, k) in kinds.into_iter().enumerate() { let s = &mut self.lobby.slots[i]; if matches!(k, Kind::Open | Kind::Ai) && matches!(s.kind, Kind::Open | Kind::Ai) { s.kind = k; } } self.push_lobby(); return; } let max = self.map.as_ref().map_or(SLOTS, |m| m.starts.len()); let mut kick = vec![]; let host_rec = self.lobby.slots[0].army % (RECRUIT + 1) == RECRUIT; for (i, s) in self.lobby.slots.iter_mut().enumerate() { if i >= max { if s.kind == Kind::Human { kick.push(i as u8); } s.kind = Kind::Closed; } s.team %= 8; s.color %= 8; s.army %= RECRUIT + 1; if host_rec { s.army = RECRUIT; } else if s.army == RECRUIT { s.army = 0; } s.level = s.level.clamp(1, 10); if i > 0 && s.kind == Kind::Ai { s.name = String::new(); s.ready = true; } } if host_rec { self.lobby.deploy = true; } self.lobby.size = self.lobby.size.clamp(20, 500); self.lobby.share &= 3; for k in kick { self.kick(k); } self.push_lobby(); }
    pub fn kick(&mut self, i: u8) { if let Role::Host { peers, .. } = &mut self.role { for p in peers.iter_mut().filter(|p| p.slot == Some(i)) { p.link.send(&Msg::Kick); p.link.dead = true; } } }
    pub fn mine(&mut self, team: u8, color: u8, army: u8, ready: bool) { if let Role::Client { link } = &mut self.role { link.send(&Msg::Mine { team, color, army, ready }); } else { let me = self.me as usize; self.edit(|l| { let s = &mut l.slots[me]; s.team = team; s.color = color; s.army = army; }); } }
    pub fn set_map(&mut self, m: MapData) { if !self.is_host() || self.lobby.saved { return; } self.map_raw = m.to_bytes(); self.lobby.map = m.name.clone(); self.map = Some(m); let r = self.map_raw.clone(); self.cast(&Msg::Map(r)); let n = self.map.as_ref().unwrap().starts.len(); self.edit(|l| for i in 0..2.min(n) { if l.slots[i].kind == Kind::Closed { l.slots[i].kind = Kind::Open; } }); self.ev.push(Ev::Map); }
    pub fn chat(&mut self, text: &str) { let text = clean(text, 200); if text.is_empty() { return; } let from = self.lobby.slots.get(self.me as usize).map(|s| s.name.clone()).unwrap_or_default(); let m = Msg::Chat { from: from.clone(), text: text.clone() }; if let Role::Client { link } = &mut self.role { link.send(&m); } else { self.cast(&m); self.ev.push(Ev::Chat(from, text)); } }
    /// 0 : lancé ; 1 : carte absente ; 2 : adversaire absent ; 3 : joueurs non prêts.
    pub fn start(&mut self, seed: u64) -> u8 {
        if self.map.is_none() { return 1; } let act: Vec<usize> = (0..self.lobby.slots.len()).filter(|&i| matches!(self.lobby.slots[i].kind, Kind::Ai | Kind::Human)).collect(); if act.len() < 2 || act.iter().all(|&i| self.lobby.slots[i].team == self.lobby.slots[act[0]].team) { return 2; } if act.iter().any(|&i| !self.lobby.slots[i].ready && i as u8 != self.me) { return 3; }
        if let Some(w) = &self.world { let (st, made, data) = (w.setup.clone(), w.tick, w.save()); for (p, s) in st.players.iter().enumerate() { let k = self.lobby.slots[s.start as usize].kind; if k == Kind::Human { self.pend.push((p as u8, Cmd::Back)); } else if w.players[p].ai == 0 { self.pend.push((p as u8, Cmd::ToAi)); } } self.cast(&Msg::World { made, data }); self.resume(made); self.begin(st); return 0; }
        let l = &self.lobby; let host_rec = l.slots[0].army == RECRUIT; let players = act.iter().map(|&i| { let s = &l.slots[i]; let army = if host_rec { RECRUIT } else if s.army == RECRUIT { 0 } else { s.army }; PSetup { name: if s.kind == Kind::Ai { format!("IA {}", i + 1) } else { s.name.clone() }, team: s.team, ai: if s.kind == Kind::Ai { s.level } else { 0 }, color: s.color, army, start: i as u8 } }).collect();
        let st = Setup { mode: l.mode, players, size: l.size, fog: l.fog, res: l.res, seed, minutes: l.minutes, deploy: l.deploy || host_rec, share: l.share }; self.cast(&Msg::Start(st.clone())); self.begin_new(st); 0
    }
    /// Reprend la numérotation des lots au tic d'une partie déjà avancée.
    fn resume(&mut self, made: u32) { self.made = made; self.my_tick = made; self.turns.clear(); self.log.clear(); self.hashes.clear(); }
    /// Un joueur attend l'état de la partie.
    pub fn wanted(&self) -> bool { matches!(&self.role, Role::Host { peers, .. } if self.playing && peers.iter().any(|p| p.late && !p.synced)) }
    /// Hôte : envoie l'état au tic `made`, puis les lots produits depuis.
    pub fn give(&mut self, made: u32, data: Vec<u8>) { let n = (self.made - made) as usize; if n > self.log.len() { return; } let tail: Vec<Vec<u8>> = self.log.iter().skip(self.log.len() - n).map(|t| frame(&Msg::Turn(t.clone()))).collect(); let f = frame(&Msg::World { made, data }); if let Role::Host { peers, .. } = &mut self.role { for p in peers.iter_mut().filter(|p| p.late && !p.synced) { p.link.raw(&f); for t in &tail { p.link.raw(t); } p.synced = true; } } }
    /// Hôte : annonce à chacun qui pourra reprendre la partie.
    fn roll(&mut self) { let host = (self.me, String::new(), mark(self.token)); if let Role::Host { peers, .. } = &self.role { for p in peers { if let (Some(s), Ok(a)) = (p.slot, p.link.s.peer_addr()) { if let Some(m) = self.marks.iter_mut().find(|m| m.0 == s) { m.1 = a.ip().to_string(); } } } } let mut l = self.marks.clone(); l.retain(|m| m.0 != self.me && !m.1.is_empty()); l.push(host); l.sort(); self.cast(&Msg::Peers(l)); }
    // Même permutation chez l’hôte et les clients. Les reprises et replays ont déjà leur carte.
    fn begin_new(&mut self, st: Setup) {
        if let Some(map) = &mut self.map {
            starts::distribute(&mut map.starts, &st.players);
        }
        self.begin(st);
    }
    /// Démarre directement avec une configuration connue (sauvegarde, démonstration).
    pub fn begin(&mut self, st: Setup) { self.roll(); self.slot_of = st.players.iter().map(|p| p.start).collect(); self.setup = Some(st); self.ev.push(Ev::Start); }
    /// Indice de joueur dans la partie (255 : spectateur).
    pub fn player(&self) -> u8 { self.slot_of.iter().position(|&s| s == self.me).map_or(255, |p| p as u8) }
    pub fn loaded(&mut self) { self.ready = true; if let Role::Client { link } = &mut self.role { link.send(&Msg::Loaded); } }
    pub fn send(&mut self, c: Cmd) { let me = self.player(); match &mut self.role { Role::Client { link } => link.send(&Msg::Do(c)), _ => if me != 255 && self.pend.len() < 4096 { self.pend.push((me, c)); } } }
    pub fn pause(&mut self, p: bool) { if self.is_host() { self.paused = p; self.cast(&Msg::Pause(p)); self.ev.push(Ev::Pause(p)); } }
    /// Hôte : fabrique le lot du prochain tick, sauf si un client est trop en retard.
    pub fn tick(&mut self) -> bool { if !self.is_host() || !self.playing || self.paused { return false; } if let Role::Host { peers, .. } = &self.role { let made = self.made; if self.regroup.is_some() || peers.iter().any(|p| p.slot.is_some() && p.live && p.tick + MAX_LAG < made) || self.my_tick + MAX_LAG < made { return false; } } self.made += 1; let t = std::mem::take(&mut self.pend); self.cast(&Msg::Turn(t.clone())); self.push(t); true }
    fn push(&mut self, t: Vec<(u8, Cmd)>) { self.made += self.is_client() as u32; if self.log.len() >= LOG { self.log.pop_front(); } self.log.push_back(t.clone()); self.turns.push_back(t); }
    fn is_client(&self) -> bool { !self.is_host() }
    /// À appeler après chaque pas simulé ; l'empreinte n'est échangée que toutes les 20 itérations.
    pub fn done(&mut self, tick: u32, hash: impl FnOnce() -> u64) { self.my_tick += 1; if tick % 20 != 0 { return; } match &mut self.role { Role::Client { link } => link.send(&Msg::State { tick, hash: hash() }), Role::Host { peers, .. } => if !peers.is_empty() { let h = hash(); self.hashes.insert(tick, h); self.hashes.retain(|k, _| k + 400 > tick); } } }
    pub fn lag(&self) -> usize { self.turns.len() }
    pub fn poll(&mut self) -> Vec<Ev> {
        if self.is_host() { self.poll_host() } else { self.poll_client() } std::mem::take(&mut self.ev)
    }
    fn poll_host(&mut self) {
        let mut inbox = vec![]; let open = self.setup.is_none(); let mut gone = vec![]; let info = Info { live: !open, ver: LAN_VERSION, title: self.lobby.title.clone(), map: self.lobby.map.clone(), players: self.lobby.slots.iter().filter(|s| s.kind == Kind::Human).count() as u8, max: self.lobby.slots.iter().filter(|s| matches!(s.kind, Kind::Human | Kind::Open)).count() as u8, port: self.port(), addr: String::new() };
        if let Role::Host { l, udp, peers, .. } = &mut self.role {
            if let Some(l) = l { while let Ok((s, _)) = l.accept() { if peers.len() < 16 { if let Ok(link) = Link::new(s, MAX_FRAME[0]) { peers.push(Peer { link, slot: None, loaded: false, tick: 0, synced: false, live: false, late: false }); } } } }
            if let Some(u) = udp { let mut b = [0u8; 64]; while let Ok((n, a)) = u.recv_from(&mut b) { if &b[..n] == b"RTS3D?" { let _ = u.send_to(&postcard::to_stdvec(&info).unwrap(), a); } } }
            let limit = Duration::from_secs(if open { 10 } else { 20 }); for (i, p) in peers.iter_mut().enumerate() { let t = if p.slot.is_none() { Duration::from_secs(4) } else { limit }; for m in p.link.poll(t) { inbox.push((i, m)); } }
        }
        for (i, m) in inbox { self.host_msg(i, m); }
        if let Role::Host { peers, .. } = &mut self.role { peers.retain_mut(|p| { if p.link.dead { p.link.flush(); if let Some(s) = p.slot { gone.push(s); } false } else { true } }); }
        for s in gone { let n = self.lobby.slots[s as usize].name.clone(); self.ev.push(Ev::Left(n)); if self.setup.is_some() { self.ai(s); } else { self.marks.retain(|m| m.0 != s); let o = &self.lobby.slots[s as usize]; self.lobby.slots[s as usize] = if self.lobby.saved { Slot { kind: Kind::Open, ..o.clone() } } else { Slot { team: o.team, ..slot(Kind::Open, s) } }; self.push_lobby(); } }
        // Relève : on attend les autres joueurs, puis l'IA remplace les absents.
        if let (Some(t), Role::Host { peers, .. }) = (self.regroup, &self.role) { let here = |s: u8| peers.iter().any(|p| p.slot == Some(s) && p.loaded); let miss: Vec<u8> = self.marks.iter().map(|m| m.0).filter(|s| *s != self.me && !here(*s)).collect(); if t.elapsed() > REGROUP || miss.is_empty() || miss.len() == 1 && self.quest.as_ref().is_some_and(|q| q.l.front().is_some_and(|o| o.0 == miss[0])) { self.regroup = None; self.quest = None; for s in miss { self.ai(s); } } }
        if self.setup.is_some() && !self.playing && self.ready { let ok = if let Role::Host { peers, .. } = &self.role { peers.iter().all(|p| p.slot.is_none() || p.loaded) } else { false }; if ok { if let Role::Host { peers, .. } = &mut self.role { for p in peers.iter_mut().filter(|p| p.slot.is_some()) { p.synced = true; p.live = true; p.tick = self.made; } } self.playing = true; self.ev.push(Ev::Go); } }
    }
    fn ai(&mut self, s: u8) { if let Some(p) = self.slot_of.iter().position(|&q| q == s) { self.pend.push((p as u8, Cmd::ToAi)); } }
    fn host_msg(&mut self, i: usize, m: Msg) {
        let Role::Host { peers, .. } = &mut self.role else { return }; let Some(p) = peers.get_mut(i) else { return };
        let Some(sl) = p.slot else {
            let Msg::Hello { ver, name, token: t } = m else { if !matches!(m, Msg::Ping) { p.link.dead = true; } return; }; let name = clean(&name, 20); let back = self.marks.iter().find(|q| q.2 == mark(t) && q.0 != self.me).map(|q| q.0);
            let free = if self.lobby.saved { self.lobby.slots.iter().position(|s| s.kind == Kind::Open && s.name == name) } else { None }.or_else(|| self.lobby.slots.iter().position(|s| s.kind == Kind::Open)); let live = self.setup.is_some();
            let why = if ver != LAN_VERSION { 1 } else if live && back.is_none() { 2 } else if !live && free.is_none() { 3 } else { 0 }; if why > 0 { p.link.send(&Msg::Refuse(why)); p.link.dead = true; return; }
            if live { let f = back.unwrap(); p.slot = Some(f); p.late = true; p.link.send(&Msg::Welcome { slot: f, token: t }); p.link.send(&Msg::Lobby(self.lobby.clone())); for (j, q) in peers.iter_mut().enumerate() { if j != i && q.slot == Some(f) { q.slot = None; q.link.dead = true; } } self.ev.push(Ev::Back(self.lobby.slots[f as usize].name.clone())); self.roll(); return; }
            let f = free.unwrap(); let t = token(); p.slot = Some(f as u8); p.link.send(&Msg::Welcome { slot: f as u8, token: t }); self.marks.push((f as u8, String::new(), mark(t))); if !self.map_raw.is_empty() { p.link.send(&Msg::Map(self.map_raw.clone())); } let host_rec = self.lobby.slots[0].army == RECRUIT; let s = &mut self.lobby.slots[f]; s.kind = Kind::Human; s.name = name; s.ready = false; if host_rec { s.army = RECRUIT; } self.push_lobby(); return; };
        match m {
            Msg::Mine { team, color, army, ready } if self.setup.is_none() => { let host_rec = self.lobby.slots[0].army == RECRUIT; let s = &mut self.lobby.slots[sl as usize]; if self.lobby.saved { s.ready = ready; self.push_lobby(); return; } s.team = team % 8; s.color = color % 8; s.army = if host_rec { RECRUIT } else if army % (RECRUIT + 1) == RECRUIT { 0 } else { army % RECRUIT }; s.ready = ready; self.push_lobby(); }
            Msg::Chat { text, .. } => { let (from, text) = (self.lobby.slots[sl as usize].name.clone(), clean(&text, 200)); self.cast(&Msg::Chat { from: from.clone(), text: text.clone() }); self.ev.push(Ev::Chat(from, text)); }
            Msg::Loaded => { p.loaded = true; if p.late { if let Some(q) = self.slot_of.iter().position(|&q| q == sl) { self.pend.push((q as u8, Cmd::Back)); } } }
            Msg::Do(c) => if let Some(q) = self.slot_of.iter().position(|&q| q == sl) { if self.pend.len() < 4096 && !matches!(c, Cmd::ToAi | Cmd::Back) { self.pend.push((q as u8, c)); } },
            Msg::State { tick, hash } => { p.tick = p.tick.max(tick.min(self.made)); p.live |= p.late && p.tick + MAX_LAG / 2 >= self.made; if self.hashes.get(&tick).is_some_and(|h| *h != hash) && !self.desync { self.desync = true; self.ev.push(Ev::Desync(tick)); } }
            _ => {}
        }
    }
    fn poll_client(&mut self) {
        if self.quest.is_some() { self.seek(); } let Role::Client { link } = &mut self.role else { return }; if link.dead { return; } let l = link.poll(Duration::from_secs(20)); let dead = link.dead; let mut quiet = false;
        for m in l { match m {
            Msg::Welcome { slot, token } => { self.me = slot; self.token = token; } Msg::Refuse(w) => { if self.quest.is_none() { self.ev.push(Ev::Refused(w)); quiet = true; } } Msg::Kick => { self.ev.push(Ev::Kicked); quiet = true; }
            Msg::Lobby(l) if l.slots.len() == SLOTS => { self.lobby = l; self.ev.push(Ev::Lobby); } Msg::Map(b) => if let Some(m) = MapData::from_bytes(&b) { self.map = Some(m); self.ev.push(Ev::Map); },
            Msg::World { made, data } => if let Some(w) = World::restore(&data) { self.quest = None; self.resume(made); self.map = Some(w.map.clone()); let st = w.setup.clone(); self.world = Some(w); self.paused = false; self.playing = true; self.begin(st); },
            Msg::Peers(l) if l.len() <= SLOTS => self.marks = l,
            Msg::Start(s) => if s.players.len() <= SLOTS && s.players.len() > 1 { self.begin_new(s); self.playing = true; }, Msg::Chat { from, text } => self.ev.push(Ev::Chat(from, text)), Msg::Turn(t) => { if self.made == self.my_tick && self.turns.is_empty() && self.log.is_empty() { self.ev.push(Ev::Go); } self.push(t); } Msg::Pause(p) => { self.paused = p; self.ev.push(Ev::Pause(p)); } _ => {} } }
        if quiet { link_dead(&mut self.role); } else if dead && self.quest.is_none() { if self.playing && self.setup.is_some() { let old = self.marks.iter().find(|m| m.1.is_empty()).map_or(255, |m| m.0); let mut l: VecDeque<_> = self.marks.iter().filter(|m| m.0 != old).map(|m| (m.0, m.1.clone())).collect(); l.push_front((old, String::new())); let t = Instant::now(); self.quest = Some(Quest { l, since: t, next: t }); self.ev.push(Ev::Seek); } else { self.ev.push(Ev::Lost); } }
    }
    /// Hôte perdu : retour chez lui s'il répond encore, sinon chez le premier joueur restant, qui devient hôte.
    fn seek(&mut self) {
        let alive = matches!(&self.role, Role::Client { link } if !link.dead); let (me, base) = (self.me, self.base); let Some(q) = &mut self.quest else { return }; if alive && q.since.elapsed() < SEEK * 2 || q.next > Instant::now() { return; }
        let Some((s, ip)) = q.l.front().cloned() else { self.quest = None; self.ev.push(Ev::Lost); return; }; let old = ip.is_empty();
        if s == me { let port = relay(base, me); let Ok(l) = TcpListener::bind(("0.0.0.0", port)) else { q.l.pop_front(); return }; let _ = l.set_nonblocking(true); let udp = UdpSocket::bind(("0.0.0.0", PORT + 1)).ok().filter(|u| u.set_nonblocking(true).is_ok()); self.role = Role::Host { l: Some(l), udp, peers: vec![], port }; self.ready = true; self.paused = false; self.regroup = Some(Instant::now()); let gone = self.marks.iter().find(|m| m.1.is_empty()).map_or(255, |m| m.0); self.quest = Some(Quest { l: [(gone, String::new())].into(), since: Instant::now(), next: Instant::now() }); self.ev.push(Ev::Back(self.name.clone())); return; }
        q.next = Instant::now() + Duration::from_millis(400); let addr = if old { self.addr.clone() } else { format!("{ip}:{}", relay(base, s)) };
        match dial(&addr, &self.name, self.token, 250) { Ok(link) => { q.since = Instant::now(); self.role = Role::Client { link }; } Err(e) => if q.since.elapsed() > SEEK || old && e.kind() == ErrorKind::ConnectionRefused { q.l.pop_front(); q.since = Instant::now(); } }
    }
}
fn dial(addr: &str, name: &str, token: u64, ms: u64) -> std::io::Result<Link> { let a = addr.to_socket_addrs()?.next().ok_or(ErrorKind::NotFound)?; let mut l = Link::new(TcpStream::connect_timeout(&a, Duration::from_millis(ms))?, MAX_FRAME[1])?; l.send(&Msg::Hello { ver: LAN_VERSION, name: clean(name, 20), token }); Ok(l) }
fn link_dead(r: &mut Role) { if let Role::Client { link } = r { link.dead = true; } }
/// Recherche des parties sur le réseau local, sans bloquer.
pub struct Finder { u: UdpSocket, pub found: Vec<(Info, Instant)>, last: Option<Instant> }
impl Finder {
    pub fn new() -> std::io::Result<Self> { let u = UdpSocket::bind("0.0.0.0:0")?; u.set_broadcast(true)?; u.set_nonblocking(true)?; Ok(Self { u, found: vec![], last: None }) }
    pub fn poll(&mut self) -> Vec<Info> {
        if self.last.is_none_or(|l| l.elapsed() > Duration::from_secs(1)) { self.last = Some(Instant::now()); for a in ["255.255.255.255", "127.0.0.1"] { let _ = self.u.send_to(b"RTS3D?", (a, PORT + 1)); } }
        let mut b = [0u8; 1024]; while let Ok((n, a)) = self.u.recv_from(&mut b) { if let Some(mut i) = dec::<Info>(&b[..n]) { if i.ver != LAN_VERSION { continue; } i.title = clean(&i.title, 40); i.map = clean(&i.map, 40); i.addr = format!("{}:{}", a.ip(), i.port); let dup = |o: &Info| o.addr == i.addr || o.port == i.port && o.title == i.title && a.ip().is_loopback(); if let Some(k) = self.found.iter().position(|f| dup(&f.0)) { if !a.ip().is_loopback() { self.found[k].0 = i; } self.found[k].1 = Instant::now(); } else if self.found.len() < 64 { self.found.push((i, Instant::now())); } } }
        self.found.retain(|f| f.1.elapsed() < Duration::from_secs(4)); self.found.iter().map(|f| f.0.clone()).collect()
    }
}
/// Rejeu : configuration, carte et lots d'ordres non vides.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Replay { pub ver: u32, pub setup: Option<Setup>, pub map: MapData, pub turns: Vec<(u32, Vec<(u8, Cmd)>)>, pub len: u32 }
impl Replay {
    pub fn to_bytes(&self) -> Vec<u8> { postcard::to_stdvec(self).unwrap() }
    pub fn from_bytes(b: &[u8]) -> Option<Self> { dec::<Self>(b).filter(|r| matches!(r.ver, 18 | 19 | REPLAY_VERSION) && r.setup.is_some() && MapData::from_bytes(&r.map.to_bytes()).is_some()) }
}
#[cfg(test)]
mod t {
    use super::*; use sim::{fx::M, mapgen::*};
    fn pump(v: &mut [&mut Session], mut f: impl FnMut(usize, Ev), ms: u64) { let t = Instant::now(); while t.elapsed() < Duration::from_millis(ms) { for (i, s) in v.iter_mut().enumerate() { for e in s.poll() { f(i, e); } } std::thread::sleep(Duration::from_millis(1)); } }
    #[test] fn partie_a_trois() {
        let mut h = Session::host("Hôte", "Test", 0).unwrap(); let m = generate(&official()[3]); h.set_map(m); h.edit(|l| { l.slots[2].kind = Kind::Open; l.slots[3].kind = Kind::Ai; l.size = 60; l.deploy = false; }); let a = format!("127.0.0.1:{}", h.port());
        let mut b = Session::join(&a, "B", 0).unwrap(); let mut c = Session::join(&a, "C\n", 0).unwrap(); pump(&mut [&mut h, &mut b, &mut c], |_, _| (), 250); assert_eq!(b.lobby, h.lobby); assert_eq!(c.lobby.slots[c.me as usize].name, "C"); assert_eq!(h.start(5), 3);
        let mut d = Session::join(&a, "D", 0).unwrap(); let mut refused = false; pump(&mut [&mut h, &mut d], |i, e| refused |= i == 1 && e == Ev::Refused(3), 100); assert!(refused);
        b.mine(1, 1, 0, true); c.mine(0, 2, 3, true); b.chat("bonjour"); let mut heard = 0; pump(&mut [&mut h, &mut b, &mut c], |_, e| heard += matches!(e, Ev::Chat(..)) as i32, 150); assert_eq!(heard, 3); assert_eq!(h.start(5), 0); pump(&mut [&mut h, &mut b, &mut c], |_, _| (), 100);
        assert_eq!(h.map.as_ref().unwrap().starts, b.map.as_ref().unwrap().starts);
        assert_eq!(h.map.as_ref().unwrap().starts, c.map.as_ref().unwrap().starts);
        assert_eq!((h.player(), b.player(), c.player()), (0, 1, 2));
        let mut w: Vec<World> = [&h, &b, &c].iter().map(|s| World::new(s.setup.clone().unwrap(), s.map.clone().unwrap())).collect(); let mut left = false; for s in [&mut h, &mut b, &mut c] { s.loaded(); }
        let mut gone = false; let t0 = Instant::now(); while w[0].tick < 600 && t0.elapsed() < Duration::from_secs(20) {
            if w[0].tick == 300 && !gone { gone = true; c = Session::solo("x"); }
            for (i, s) in [&mut h, &mut b, &mut c].into_iter().enumerate() { if gone && i == 2 { continue; } for e in s.poll() { assert!(!matches!(e, Ev::Desync(_))); left |= matches!(e, Ev::Left(_)); } if i == 0 { s.tick(); }
                while let Some(t) = s.turns.pop_front() { w[i].step(&t); let q = &w[i]; s.done(q.tick, || q.hash()); if q.tick % 50 == 10 + i as u32 { let p = s.player(); let u: Vec<u32> = q.units.iter().filter(|u| u.alive && u.owner == p).map(|u| u.id).collect(); s.send(Cmd::Order { units: u, k: Ok_::AMove, x: 100 * M, y: (50 + i as i32 * 9) * M, id: 0, queue: false, form: 0, face: None }); } } }
            std::thread::sleep(Duration::from_micros(300)); }
        assert_eq!(w[0].tick, 600); pump(&mut [&mut h, &mut b], |_, _| (), 50); while let Some(t) = b.turns.pop_front() { w[1].step(&t); } assert_eq!(w[0].hash(), w[1].hash()); assert!(left); assert_eq!(w[0].players[2].ai, LEVEL);
    }
    /// Poste complet : session et monde, comme le fait le pont.
    struct Node { s: Session, w: Option<World>, seek: bool, lost: bool }
    impl Node {
        fn new(s: Session) -> Self { Self { s, w: None, seek: false, lost: false } }
        fn run(&mut self) {
            for e in self.s.poll() { match e { Ev::Start => { self.w = Some(self.s.world.take().unwrap_or_else(|| World::new(self.s.setup.clone().unwrap(), self.s.map.clone().unwrap()))); self.s.loaded(); } Ev::Desync(t) => panic!("désynchronisation au tic {t}"), Ev::Seek => self.seek = true, Ev::Lost => self.lost = true, _ => {} } }
            let Some(w) = &mut self.w else { return }; if self.s.wanted() { self.s.give(w.tick, w.save()); } if self.s.lag() < 3 { self.s.tick(); } while let Some(t) = self.s.turns.pop_front() { w.step(&t); let q = &*w; self.s.done(q.tick, || q.hash()); }
        }
        fn tick(&self) -> u32 { self.w.as_ref().map_or(0, |w| w.tick) }
        fn ai(&self) -> Vec<u8> { self.w.as_ref().unwrap().players.iter().map(|p| p.ai).collect() }
    }
    fn until(v: &mut [&mut Node], s: u64, f: impl Fn(&[&mut Node]) -> bool) -> bool { let t = Instant::now(); while t.elapsed() < Duration::from_secs(s) { for n in v.iter_mut() { n.run(); } if f(v) { return true; } std::thread::sleep(Duration::from_micros(400)); } false }
    fn trio(saved: Option<World>) -> (Node, Node, Node, String) {
        let mut h = Session::host("Hôte", "Trio", 0).unwrap(); if let Some(w) = saved { h.restore(w, 0); } else { h.set_map(generate(&official()[3])); h.edit(|l| { l.slots[2].kind = Kind::Open; l.size = 40; l.deploy = false; }); } let a = format!("127.0.0.1:{}", h.port());
        let (mut h, mut b) = (Node::new(h), Node::new(Session::join(&a, "B", 0).unwrap())); assert!(until(&mut [&mut h, &mut b], 3, |v| v[1].s.me == 1)); let mut c = Node::new(Session::join(&a, "C", 0).unwrap()); assert!(until(&mut [&mut h, &mut b, &mut c], 3, |v| v[2].s.me == 2)); b.s.mine(1, 1, 0, true); c.s.mine(2, 2, 0, true);
        assert!(until(&mut [&mut h, &mut b, &mut c], 3, |v| v[0].s.lobby.slots[1].ready && v[0].s.lobby.slots[2].ready)); assert_eq!(h.s.start(5), 0); (h, b, c, a)
    }
    #[test] fn retour_et_releve_de_l_hote() {
        let (mut h, mut b, mut c, a) = trio(None); assert!(until(&mut [&mut h, &mut b, &mut c], 8, |v| v.iter().all(|n| n.tick() > 100)));
        // C tombe, l'IA le remplace, il revient avec son jeton ; un inconnu est refusé.
        let t = c.s.token; drop(c); assert!(until(&mut [&mut h, &mut b], 8, |v| v[1].ai()[2] == LEVEL)); let mut x = Node::new(Session::join(&a, "C", 12345).unwrap()); until(&mut [&mut h, &mut b, &mut x], 1, |_| false); assert!(x.w.is_none(), "jeton inconnu");
        let mut c = Node::new(Session::join(&a, "C", t).unwrap()); assert!(until(&mut [&mut h, &mut b, &mut c], 10, |v| v[2].tick() > 300 && v[2].ai()[2] == 0 && v[0].ai()[2] == 0)); assert_eq!(c.s.player(), 2);
        // L'hôte tombe : B prend la relève, C le rejoint, la partie continue sans écart.
        drop(h); let k = b.tick() + 200; assert!(until(&mut [&mut b, &mut c], 20, |v| v[0].s.is_host() && v[0].tick() > k && v[1].tick() > k)); assert!(b.seek && c.seek && !b.lost && !c.lost && !c.s.is_host()); assert_eq!(b.ai(), [LEVEL, 0, 0]); assert!(until(&mut [&mut b, &mut c], 5, |v| v[0].tick() == v[1].tick() && v[0].tick() % 20 == 0 && v[0].w.as_ref().unwrap().hash() == v[1].w.as_ref().unwrap().hash()));
        // B tombe à son tour : C continue seul.
        drop(b); let k = c.tick() + 200; assert!(until(&mut [&mut c], 20, |v| v[0].s.is_host() && v[0].tick() > k)); assert_eq!(c.ai()[1], LEVEL);
    }
    #[test] fn sauvegarde_rechargee_a_plusieurs() {
        let (mut h, mut b, mut c, _) = trio(None); assert!(until(&mut [&mut h, &mut b, &mut c], 8, |v| v.iter().all(|n| n.tick() > 60))); let w = World::restore(&h.w.unwrap().save()).unwrap(); let t = w.tick; h.w = None; drop((h.s, b, c));
        let (mut h, mut b, mut c, _) = trio(Some(w)); assert!(until(&mut [&mut h, &mut b, &mut c], 8, |v| v.iter().all(|n| n.tick() > t + 200))); assert_eq!((h.ai(), b.s.player(), c.s.player()), (vec![0, 0, 0, 0][..h.ai().len()].to_vec(), 1, 2));
    }
    #[test] fn flux_hostile() { let mut h = Session::host("H", "Test", 0).unwrap(); let a = ("127.0.0.1", h.port()); for b in [vec![0xffu8; 64], vec![4, 0, 0, 0, 9, 9, 9, 9], frame(&Msg::Start(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 0, minutes: 0, deploy: false, share: 0 }))] { let mut s = TcpStream::connect(a).unwrap(); s.write_all(&b).unwrap(); pump(&mut [&mut h], |_, _| (), 40); assert!(matches!(&h.role, Role::Host { peers, .. } if peers.is_empty())); } assert!(MapData::from_bytes(&[1, 2, 3]).is_none()); }
    #[test] fn decouverte() { let t = Instant::now(); /* le port de découverte est unique : un essai voisin peut l'occuper */ let mut h = loop { let h = Session::host("H", "Ma partie", 0).unwrap(); if matches!(&h.role, Role::Host { udp: Some(_), .. }) || t.elapsed() > Duration::from_secs(20) { break h; } drop(h); std::thread::sleep(Duration::from_millis(20)); }; let mut f = Finder::new().unwrap(); let t = Instant::now(); let mut ok = false; while t.elapsed() < Duration::from_secs(2) && !ok { h.poll(); ok = f.poll().iter().any(|i| i.title == "Ma partie"); std::thread::sleep(Duration::from_millis(5)); } assert!(ok); }
}
