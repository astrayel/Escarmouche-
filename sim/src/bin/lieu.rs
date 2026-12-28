//! `lieu <relevé.json> <relief.bin> <carte.rtsmap>` : carte d'un relevé au format d'Overpass, enrichi de `name`, `lat`, `lon`, `size` et `players`. Fichiers écrits par `assetgen/stalingrad.py`.
use sim::{ign::Ign, osm::*}; use std::fs;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let json = fs::read_to_string(&a[1]).unwrap(); let v: serde_json::Value = serde_json::from_str(&json).unwrap(); let f = |k: &str| v[k].as_f64().unwrap();
    let b = fs::read(&a[2]).unwrap(); let n = |i: usize| i64::from_le_bytes(b[i * 8..i * 8 + 8].try_into().unwrap()); let dem = Dem { x: n(0), y: n(1), w: n(2) as usize, rgb: &b[24..] };
    let m = build(v["name"].as_str().unwrap(), f("lat"), f("lon"), f("size") as i32, f("players") as usize, &json, Some(&dem), &Ign::default(), None).unwrap(); fs::write(&a[3], m.to_bytes()).unwrap(); println!("{} : {} bâtiments, {} objets, départs {:?}", m.name, m.plans.len(), m.objs.len(), m.starts);
}
