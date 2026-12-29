//! Réglages propres à un bâtiment : hauteur, matériaux, et chaque façade étage par étage. La carte les range par position ; sans fiche, un bâtiment suit son objet et son modèle.
use crate::{build::*, catalog::{catalog, family, role, shade}, map::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
/// Matériau inchangé.
pub const KEEP: u8 = 255;
/// Façade sans écriteau, même si le modèle en porte un.
pub const BARE: u8 = 255;
/// Panneaux possibles, voir `catalog::Model`.
pub const LETTERS: &[u8] = b"swfabvodDg";
pub const FLOORS: u8 = 20;
pub const LEN: u8 = 20;
/// Une façade d'étage ; `row` : une lettre par panneau vu de l'extérieur, 0 ou absente = inchangée ; `sign` : modèle du catalogue dont on reprend l'écriteau + 1, 0 = inchangé ; `text` : écriteau libre saisi par l'utilisateur (prioritaire si non vide).
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Face { pub skin: u8, pub row: Vec<u8>, pub sign: u8, pub text: String }
/// `floors` 0, `dep` 0, `skin` et `roof` `KEEP` : ceux de l'objet. `faces` : par mur et par étage, le pignon étant l'étage au-dessus du dernier.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Look { pub floors: u8, pub dep: u8, pub skin: u8, pub roof: u8, /* cheminées, `KEEP` : assorties aux murs */ pub flue: u8, pub faces: BTreeMap<(u8, u8), Face> }
pub static PLAIN: Look = Look { floors: 0, dep: 0, skin: KEEP, roof: KEEP, flue: KEEP, faces: BTreeMap::new() };
impl Default for Face { fn default() -> Self { Self { skin: KEEP, row: vec![], sign: 0, text: String::new() } } }
impl Look {
    pub fn sane(&self) -> bool { self.floors <= FLOORS && self.dep <= 4 && self.faces.len() <= 4000 && self.faces.values().all(|f| f.row.len() <= 200 && f.row.iter().all(|c| *c == 0 || LETTERS.contains(c)) && signed(f.sign) && f.text.chars().count() <= 40 && !f.text.chars().any(|c| c.is_control())) }
    pub fn or(own: u8, base: u8) -> u8 { if own == KEEP { base } else { own } }
}
pub fn signed(s: u8) -> bool { s == 0 || s == BARE || catalog().get(s as usize - 1).is_some_and(|m| !m.sign.is_empty()) }
/// Panneau visé : mur, étage, rang.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At { pub side: u8, pub f: u8, pub i: u8 }
/// Portée d'un réglage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Span { Panel, Storey, Wall, Ring, All }
impl Span {
    pub const LIST: [Span; 5] = [Span::Panel, Span::Storey, Span::Wall, Span::Ring, Span::All];
    pub fn takes(self, at: At, (side, f): (u8, u8)) -> bool { match self { Span::Panel | Span::Storey => (side, f) == (at.side, at.f), Span::Wall => side == at.side, Span::Ring => f == at.f, Span::All => true } }
}
/// Réglage : matériau (`KEEP` = d'origine), lettre de panneau (0 = d'origine), écriteau catalogue (0 = d'origine), texte libre, ou tout remettre d'origine.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit { Skin(u8), Panel(u8), Sign(u8), Text(String), Reset }
impl Building {
    /// Façades réglables une à une ; les ouvrages d'un seul tenant et les monuments n'en ont pas.
    pub fn fronts(&self) -> bool { self.free.as_ref().map_or(self.shape < 4, |p| !p.monument()) }
    /// Mur et étage auxquels appartient un élément ; un pignon suit le mur qui le porte.
    pub fn band(&self, i: usize) -> Option<(u8, u8)> { let e = &self.elems[i]; match e.k { Ek::Gable if self.free.is_some() => self.elems.get(self.held[i][0] as usize).map(|w| (w.side, self.floors)), Ek::Gable => Some((e.side, e.f)), k if k.wall() => Some((e.side, e.f)), _ => None } }
    /// Panneaux d'une façade d'étage, de gauche à droite.
    pub fn row(&self, band: (u8, u8)) -> Vec<usize> { let mut l: Vec<usize> = (0..self.elems.len()).filter(|&i| self.elems[i].wall() && self.band(i) == Some(band)).collect(); l.sort_by_key(|&i| self.rank(i)); l }
    /// Matériau d'un élément.
    pub fn coat(&self, i: usize) -> u8 { self.coat.get(i).copied().unwrap_or(self.skin) }
    /// Applique les réglages de façade.
    pub fn dress(mut self, l: &Look) -> Self {
        if l.faces.is_empty() || !self.fronts() { return self; } let n = self.elems.len(); self.coat = vec![self.skin; n]; self.face.resize(n, 0);
        for i in 0..n { let Some((band, f)) = self.band(i).and_then(|b| Some((b, l.faces.get(&b)?))) else { continue }; let wall = self.elems[i].wall(); let old = if wall { role(self.shown(i)).1 } else { 100 };
            if let Some(c) = f.row.get(self.rank(i)).filter(|c| wall && **c > 0) { self.face[i] = *c; self.elems[i].k = role(*c).0; } self.coat[i] = Look::or(f.skin, self.skin);
            let pct = if wall { role(self.shown(i)).1 } else { 100 }; let e = &mut self.elems[i]; if (pct, self.coat[i]) != (old, self.skin) { e.max = (wall_hp(self.coat[i]) as i32 * pct / 100) as i16; e.hp = e.max; }
            if !f.text.is_empty() && !self.texts.iter().any(|s| (s.0, s.1) == band) { self.texts.push((band.0, band.1, f.text.clone())); }
            else if f.text.is_empty() && f.sign > 0 && !self.signs.iter().any(|s| (s.0, s.1) == band) { self.signs.push((band.0, band.1, f.sign)); } }
        self
    }
    /// Lettre d'un panneau, déduite de son rôle si rien ne la fixe.
    pub fn shown(&self, i: usize) -> u8 { self.letter(i).unwrap_or(match self.elems[i].k { Ek::Door => b'd', Ek::Window if self.shape == 3 => b'b', Ek::Window => b'w', _ => b's' }) }
}
impl MapData {
    pub fn look(&self, b: &Obj) -> &Look { self.looks.get(&(b.x, b.y)).unwrap_or(&PLAIN) }
    /// Bâtiment simulé d'un objet de la carte.
    pub fn raise(&self, id: u32, b: &Obj) -> Building {
        let l = self.look(b); if b.k != o::PLAN { return Building::of(id, b, l).dress(l); } let mut p = self.plans[b.rot as usize].clone();
        if !p.monument() { if l.floors > 0 { p.floors = l.floors; } p.skin = Look::or(l.skin, shade(&[family(p.skin)], (b.y as u64) << 20 ^ b.x as u64)); p.roof = Look::or(l.roof, p.roof); } Building { flue: l.flue, ..p.raise(id) }.dress(l)
    }
    /// Oublie les réglages des bâtiments disparus.
    pub fn prune(&mut self) { let l: std::collections::HashSet<_> = self.objs.iter().filter(|b| o::built(b.k)).map(|b| (b.x, b.y)).collect(); self.looks.retain(|p, _| l.contains(p)); }
    /// Règle les façades du bâtiment `b` ; un écriteau ne concerne que la façade d'étage visée.
    pub fn restyle(&mut self, b: &Obj, at: At, span: Span, edit: Edit) -> bool {
        let q = self.raise(0, b); if !q.fronts() || !signed(if let Edit::Sign(s) = edit { s } else { 0 }) { return false; } let mut l = self.look(b).clone(); let mut bands: Vec<(u8, u8)> = (0..q.elems.len()).filter_map(|i| q.band(i)).collect(); bands.sort_unstable(); bands.dedup();
        for band in bands { if !(if matches!(edit, Edit::Sign(_) | Edit::Text(_)) { Span::Storey } else { span }).takes(at, band) { continue; } let n = q.row(band).len(); let f = l.faces.entry(band).or_default();
            match &edit { Edit::Skin(s) => f.skin = *s, Edit::Sign(s) => if n > 0 { f.sign = *s; f.text.clear(); }, Edit::Text(t) => if n > 0 { let s: String = t.trim().chars().filter(|c| !c.is_control()).take(40).collect(); f.text = s; if !f.text.is_empty() { f.sign = 0; } }, Edit::Reset if span != Span::Panel => *f = Face::default(),
                Edit::Panel(_) | Edit::Reset => { let c = if let Edit::Panel(c) = edit { c } else { 0 }; f.row.resize(n, 0); if span != Span::Panel { f.row.fill(c); } else if let Some(p) = f.row.get_mut(at.i as usize) { *p = c; } if f.row.iter().all(|c| *c == 0) { f.row.clear(); } } } }
        l.faces.retain(|_, f| *f != Face::default()); if !l.sane() { return false; } if l == PLAIN { self.looks.remove(&(b.x, b.y)); } else { self.looks.insert((b.x, b.y), l); } true
    }
}
#[cfg(test)]
mod t {
    use super::*; use crate::{catalog::find, fx::M, plan::{kind, Plan}, world::*};
    fn map(k: u8, v: u8, w: u8) -> (MapData, Obj) { let mut m = MapData::blank("f", 128, 128); let b = Obj { k, x: 6400, y: 6400, rot: 0, v, w }; m.objs.push(b.clone()); (m, b) }
    const AT: At = At { side: 1, f: 1, i: 0 };
    #[test] fn facades() {
        let (mut m, b) = map(o::HOUSE, 5 | 3 << 4, 0); let raw = m.raise(1, &b); assert!(raw.coat.is_empty() && raw.face.is_empty());
        assert!(m.restyle(&b, AT, Span::Storey, Edit::Skin(4)) && m.restyle(&b, AT, Span::Panel, Edit::Panel(b'v'))); let q = m.raise(1, &b);
        for i in 0..q.elems.len() { let hit = q.band(i) == Some((1, 1)); assert_eq!(q.coat(i), if hit { 4 } else { 0 }); assert_eq!(q.elems[i].max != raw.elems[i].max, hit); } let r = q.row((1, 1)); assert_eq!(r.iter().map(|i| q.shown(*i)).collect::<Vec<_>>(), b"vws"); assert!(q.elems[r[0]].k == Ek::Window && q.clone().settle().is_empty());
        // façade entière, pignon compris ; puis étage entier, sans le pignon
        assert!(m.restyle(&b, AT, Span::Wall, Edit::Skin(3))); let q = m.raise(1, &b); assert!((0..q.elems.len()).all(|i| (q.coat(i) == 3) == q.band(i).is_some_and(|b| b.0 == 1)) && q.elems.iter().enumerate().any(|(i, e)| e.k == Ek::Gable && q.coat(i) == 3));
        assert!(m.restyle(&b, AT, Span::Ring, Edit::Panel(b'a'))); let q = m.raise(1, &b); assert!((0..q.elems.len()).filter(|i| q.elems[*i].wall()).all(|i| (q.shown(i) == b'a') == (q.elems[i].f == 1)));
        // écriteaux : seulement ceux du catalogue
        let s = catalog().iter().position(|m| !m.sign.is_empty()).unwrap() as u8 + 1; assert!(m.restyle(&b, AT, Span::All, Edit::Sign(s)) && !m.restyle(&b, AT, Span::Storey, Edit::Sign(find("longere") as u8 + 1))); assert_eq!(m.raise(1, &b).signs, [(1, 1, s)]);
        let n = MapData::from_bytes(&m.to_bytes()).unwrap(); assert_eq!(n.looks, m.looks); let w = World::new(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, n); assert_eq!(w.buildings[0].coat, m.raise(1, &b).coat); assert!(World::restore(&w.save()).is_some());
        assert!(m.restyle(&b, AT, Span::All, Edit::Reset) && m.looks.is_empty()); assert!(m.restyle(&b, AT, Span::All, Edit::Skin(5))); m.objs.clear(); m.prune(); assert!(m.looks.is_empty());
    }
    #[test] fn modele_et_emprise() {
        let (mut m, b) = map(o::CIVIL, find("grand_magasin") as u8, 0); assert!(m.restyle(&b, At { side: 0, f: 0, i: 1 }, Span::Panel, Edit::Panel(b'g'))); let q = m.raise(1, &b); let r = q.row((0, 0)); assert_eq!(q.shown(r[1]), b'g'); assert_eq!(q.shown(r[0]), catalog()[b.v as usize].panel(0, 0, 0));
        let (mut m, b) = map(o::STACK, 1, 4); assert!(!m.restyle(&b, AT, Span::All, Edit::Skin(3)));
        let mut m = MapData::blank("p", 128, 128); m.add_plan(Plan { x: 6400, y: 6400, z: 0, rings: vec![vec![(-600, 400), (600, 400), (600, -400), (-600, -400)]], sides: vec![0; 4], kind: kind::HOUSE, floors: 2, fh: 290, slope: 60, skin: 0, roof: 0, yaw: 0 }); let b = m.objs[0].clone();
        assert!(m.restyle(&b, AT, Span::Wall, Edit::Skin(4)) && m.restyle(&b, AT, Span::Storey, Edit::Panel(b's'))); let q = m.raise(1, &b); assert!(q.row((1, 1)).iter().all(|i| q.shown(*i) == b's' && q.coat(*i) == 4)); assert!(q.elems.iter().enumerate().any(|(i, e)| e.k == Ek::Gable && q.coat(i) == 4) && q.clone().settle().is_empty());
    }
    /// Vingt panneaux et vingt étages : stable, s'écroule, se relit, et sa chute se calcule vite.
    #[test] fn grand_format() {
        for (k, len) in [(o::HOUSE, 20), (o::NAVE, 20), (o::FACTORY, 20), (o::TOWER, 2)] {
            let (mut m, b) = map(k, 20 & 15 | 7 << 4 | 128, 0); m.looks.insert((b.x, b.y), Look { floors: 20, ..PLAIN.clone() }); let q = m.raise(1, &b); assert_eq!((q.len, q.floors), (len, if k == o::NAVE { 3 } else { 20 })); assert_eq!(foot(&b)[2] - foot(&b)[0], len as i32 * 2); assert_eq!(q.half().0, len as i32 * M); assert!(q.clone().settle().is_empty());
            let mut q = q; for e in &mut q.elems { if e.f == 0 && e.side != 1 { e.st = 2; e.hp = 0; } } let t = std::time::Instant::now(); q.settle(); assert!(q.down && t.elapsed().as_millis() < 100, "{:?}", t.elapsed());
            let w = World::new(Setup { mode: 0, players: vec![], size: 0, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, m); assert!(World::restore(&w.save()).is_some());
        }
    }
    /// Une carte d'une version antérieure garde ses gabarits.
    #[test] fn anciens_gabarits() { let (m, _) = map(o::HOUSE, 10 | 7 << 4, 0); let raw = postcard::to_stdvec(&m).unwrap(); let n = MapData::from_bytes(&[&b"RTSMAP3\0"[..], &raw[..raw.len() - 2]].concat()).unwrap(); let q = n.raise(1, &n.objs[0]); assert_eq!((q.len, q.floors), (7, 6)); }
}
