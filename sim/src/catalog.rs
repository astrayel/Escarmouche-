//! Catalogue des bâtiments civils (`batiments.json`). Les cartes y renvoient par rang : ajouter à la fin, ne jamais réordonner.
use crate::{build::Ek, fx::Rng};
use serde::Deserialize;
use std::sync::OnceLock;
/// Façades vues de l'extérieur, de gauche à droite, une chaîne par niveau (la dernière se répète), une lettre par panneau de 2 m :
/// s plein, w fenêtre, f fenêtre à balcon, a haute fenêtre, b verrière, v vitrine, o poteaux, d porte, D porte de magasin, g portail.
#[derive(Deserialize)]
pub struct Model {
    pub id: String, pub cat: String, pub fr: String, pub en: String, #[serde(default)] pub skin: Vec<u8>, #[serde(default)] pub roof: Vec<u8>, #[serde(default = "one")] pub floors: u8, #[serde(default = "three")] pub dep: u8, /* volume sans planchers */ #[serde(default)] pub hall: bool,
    #[serde(default)] pub front: Vec<String>, #[serde(default)] pub side: Vec<String>, #[serde(default)] pub deco: Vec<String>, #[serde(default)] pub sign: String, /* ouvrage d'un seul tenant : `shape` de Building */ #[serde(default)] pub block: u8,
}
fn one() -> u8 { 1 }
fn three() -> u8 { 3 }
impl Model {
    pub fn len(&self) -> u8 { self.front.first().map_or(1, |f| f.len() as u8) }
    /// Lettre du panneau `i` de l'étage `f` ; l'arrière reprend la façade sans ses commerces, les pignons n'ont par défaut qu'une ouverture centrale.
    pub fn panel(&self, side: u8, f: u8, i: usize) -> u8 {
        let at = |l: &[String], i: usize| l[(f as usize).min(l.len() - 1)].as_bytes()[i];
        match side { 0 => at(&self.front, i), 2 => match at(&self.front, self.len() as usize - 1 - i) { b'v' | b'f' | b'g' => b'w', b'D' => b'd', c => c }, _ if self.side.is_empty() => if i == self.dep as usize / 2 && !self.hall { b'w' } else { b's' }, _ => at(&self.side, i) }
    }
    pub fn has(&self, d: &str) -> bool { self.deco.iter().any(|q| q == d) }
}
/// Rôle dans la simulation et résistance en % de celle du mur.
pub fn role(c: u8) -> (Ek, i32) { match c { b's' => (Ek::Solid, 100), b'd' => (Ek::Door, 100), b'D' => (Ek::Door, 70), b'g' => (Ek::Door, 80), b'v' => (Ek::Window, 60), b'o' => (Ek::Window, 45), b'b' => (Ek::Window, 80), _ => (Ek::Window, 100) } }
pub fn catalog() -> &'static [Model] { static C: OnceLock<Vec<Model>> = OnceLock::new(); C.get_or_init(|| serde_json::from_str(include_str!("../batiments.json")).expect("batiments.json")) }
pub fn find(id: &str) -> usize { catalog().iter().position(|m| m.id == id).unwrap_or_else(|| panic!("bâtiment inconnu : {id}")) }
/// Modèle de ces catégories, de longueur et de profondeur imposées, au nombre d'étages le plus proche ; toujours le même pour un même `seed`.
pub fn like(cats: &[&str], len: u8, dep: u8, floors: u8, seed: u64) -> Option<u8> {
    let l: Vec<(u8, usize)> = catalog().iter().enumerate().filter(|(_, m)| m.block == 0 && m.len() == len && m.dep == dep && cats.contains(&m.cat.as_str())).map(|(i, m)| (m.floors.abs_diff(floors), i)).collect();
    let d = l.iter().map(|q| q.0).min().filter(|d| *d < 2)?; let l: Vec<usize> = l.into_iter().filter(|q| q.0 == d).map(|q| q.1).collect(); Some(l[Rng(seed ^ 0xB47).below(l.len() as i32) as usize] as u8)
}
#[cfg(test)]
mod t {
    use super::*; use crate::{build::*, look::PLAIN};
    #[test] fn catalogue_coherent() {
        let c = catalog(); assert!((100..255).contains(&c.len()), "{}", c.len()); let mut seen = std::collections::BTreeSet::new();
        for (i, m) in c.iter().enumerate() {
            assert!(seen.insert(&m.id), "{} en double", m.id); let mut b = Building::civil(1, i as u8, 0, 0, 0, 0, &PLAIN); assert!(b.settle().is_empty(), "{} instable", m.id); if m.block > 0 { assert!(m.block > 7); continue; }
            assert!((2..=10).contains(&m.len()) && (2..=6).contains(&m.dep) && (1..=6).contains(&m.floors) && !m.skin.is_empty() && m.skin.iter().all(|s| *s < 8) && m.roof.iter().all(|r| *r < 6), "{}", m.id);
            assert!(m.front.iter().all(|f| f.len() == m.len() as usize) && m.side.iter().all(|f| f.len() == m.dep as usize) && m.front.iter().chain(&m.side).all(|f| f.bytes().all(|c| b"swfabvodDg".contains(&c))), "façades de {}", m.id);
            assert!(m.front[0].bytes().any(|c| b"dDgo".contains(&c)), "{} sans porte", m.id); assert!(m.deco.iter().all(|d| ["lucarne", "fronton", "clocheton", "store", "vent", "tuyau", "scie"].contains(&d.as_str())), "{}", m.id);
            for (n, e) in b.elems.iter().enumerate() { if matches!(e.k, Ek::Solid | Ek::Window | Ek::Door) { assert_eq!(role(b.letter(n).unwrap()).0, e.k, "{}", m.id); } }
        }
    }
    #[test] fn effondrement() { let n = find("grand_magasin") as u8; let mut b = Building::civil(1, n, 0, 0, 0, 0, &PLAIN); for e in &mut b.elems { if e.f == 0 && e.side != 2 { e.st = 2; } } b.settle(); assert!(b.down); }
}
