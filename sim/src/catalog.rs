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
/// Matériau de mur : une famille de modules et sa teinte. Le code d'un matériau (`skin`) est son rang dans `materiaux.json` : ajouter à la fin.
#[derive(Deserialize, serde::Serialize)]
pub struct Material { pub id: String, pub fam: String, pub fr: String, pub en: String, /* sRGB hexadécimal */ pub rgb: String, /* poids dans les tirages automatiques */ #[serde(default)] pub auto: u8 }
pub fn materials() -> &'static [Material] { static C: OnceLock<Vec<Material>> = OnceLock::new(); C.get_or_init(|| serde_json::from_str(include_str!("../materiaux.json")).expect("materiaux.json")) }
/// Matériau d'un code ; un code inconnu vaut le premier.
pub fn material(code: u8) -> &'static Material { let l = materials(); l.get(code as usize).unwrap_or(&l[0]) }
/// Famille : plaster, stone, brick, wood, half, conc ou iron.
pub fn family(code: u8) -> &'static str { &material(code).fam }
/// Matériau tiré parmi ceux de ces familles, toujours le même pour un même `seed`.
pub fn shade(fams: &[&str], seed: u64) -> u8 {
    let l: Vec<(usize, i32)> = materials().iter().enumerate().filter(|(_, m)| m.auto > 0 && fams.contains(&m.fam.as_str())).map(|(i, m)| (i, m.auto as i32)).collect();
    let mut r = Rng(seed ^ 0x3A7).below(l.iter().map(|q| q.1).sum::<i32>().max(1)); for (i, k) in l { r -= k; if r < 0 { return i as u8; } } 0
}
/// Familles offertes par un ouvrage d'un seul tenant (`shape` de Building), la plus courante d'abord ; vide pour les autres bâtiments.
pub fn works(shape: u8) -> &'static [&'static str] { match shape { 4 => &["conc", "stone", "brick", "wood"], 5 => &["brick", "stone", "conc", "iron"], 6 => &["brick", "stone", "plaster", "conc", "iron", "wood"], 7 => &["stone", "plaster", "brick", "wood"], 8 | 10 => &["brick", "stone", "conc"], 9 => &["conc", "brick", "iron", "wood"], 11 => &["stone", "brick", "conc"], _ => &[] } }
/// Têtes de château d'eau (`roof`) et familles de fût qui leur vont : cuve de bois, cuve d'acier, Wasserturm, coupole de béton, tour crénelée, gare russe.
pub const HEADS: [&[&str]; 6] = [&["iron", "wood"], &["brick"], &["brick", "plaster"], &["conc"], &["stone", "brick"], &["brick"]];
/// Matériau et toit d'un ouvrage dont la carte ne dit rien ; les châteaux d'eau tirent un style européen.
pub fn outfit(shape: u8, seed: u64) -> (u8, u8) { let mut r = Rng(seed ^ 0x51F); match shape { 6 => { let k = 1 + r.below(5) as usize; (shade(HEADS[k], seed), k as u8) } 7 => (shade(&works(7)[..2], seed), [1, 1, 0, 2][r.below(4) as usize]), _ => (shade(&works(shape)[..1], seed), 0) } }
#[cfg(test)]
mod t {
    use super::*; use crate::{build::*, look::PLAIN};
    #[test] fn catalogue_coherent() {
        let c = catalog(); assert!((100..255).contains(&c.len()), "{}", c.len()); let mut seen = std::collections::BTreeSet::new();
        for (i, m) in c.iter().enumerate() {
            assert!(seen.insert(&m.id), "{} en double", m.id); let mut b = Building::civil(1, i as u8, 0, 0, 0, 0, &PLAIN); assert!(b.settle().is_empty(), "{} instable", m.id); if m.block > 0 { assert!(m.block > 7); continue; }
            assert!((2..=10).contains(&m.len()) && (2..=6).contains(&m.dep) && (1..=6).contains(&m.floors) && !m.skin.is_empty() && m.skin.iter().all(|s| (*s as usize) < materials().len()) && m.roof.iter().all(|r| *r < 6), "{}", m.id);
            assert!(m.front.iter().all(|f| f.len() == m.len() as usize) && m.side.iter().all(|f| f.len() == m.dep as usize) && m.front.iter().chain(&m.side).all(|f| f.bytes().all(|c| b"swfabvodDg".contains(&c))), "façades de {}", m.id);
            assert!(m.front[0].bytes().any(|c| b"dDgo".contains(&c)), "{} sans porte", m.id); assert!(m.deco.iter().all(|d| ["lucarne", "fronton", "clocheton", "store", "vent", "tuyau", "scie"].contains(&d.as_str())), "{}", m.id);
            for (n, e) in b.elems.iter().enumerate() { if matches!(e.k, Ek::Solid | Ek::Window | Ek::Door) { assert_eq!(role(b.letter(n).unwrap()).0, e.k, "{}", m.id); } }
        }
    }
    #[test] fn materiaux() {
        let l = materials(); assert!(l.len() < 255); let ids: std::collections::BTreeSet<_> = l.iter().map(|m| &m.id).collect(); assert_eq!(ids.len(), l.len());
        for m in l { assert!(["plaster", "stone", "brick", "wood", "half", "conc", "iron"].contains(&m.fam.as_str()) && m.rgb.len() == 6 && u32::from_str_radix(&m.rgb, 16).is_ok(), "{}", m.id); }
        // les cartes et rules.json désignent ces rangs
        for (i, f) in ["plaster", "plaster", "plaster", "stone", "brick", "wood", "half", "conc"].iter().enumerate() { assert_eq!(family(i as u8), *f); }
        let seen: std::collections::BTreeSet<u8> = (0..400).map(|i| shade(&["plaster"], i)).collect(); assert!(seen.len() > 9 && seen.iter().all(|c| family(*c) == "plaster"), "{seen:?}");
    }
    #[test] fn ouvrages() {
        for s in 4..12 { for i in 0..60 { let (k, r) = outfit(s, i); assert!(works(s).contains(&family(k)) && (r as usize) < HEADS.len()); } } assert!(works(0).is_empty());
        let l: std::collections::BTreeSet<u8> = (0..60).map(|i| outfit(6, i).1).collect(); assert_eq!(l.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4, 5], "châteaux d'eau tous européens");
    }
    #[test] fn effondrement() { let n = find("grand_magasin") as u8; let mut b = Building::civil(1, n, 0, 0, 0, 0, &PLAIN); for e in &mut b.elems { if e.f == 0 && e.side != 2 { e.st = 2; } } b.settle(); assert!(b.down); }
}
