use sim::{fx::*, map::*, osm::*, world::*};
/// Lieu fictif au format d'Overpass : fleuve à île en multipolygone, pont, rues, îlots, église, usine, bois.
const LIEU: &str = include_str!("lieu.json");
fn make(size: i32, n: usize) -> Result<MapData, &'static str> { build("Lieu", 49.44, 1.09, size, n, LIEU, None) }
fn world(m: &MapData) -> World { World::new(Setup { mode: 0, players: vec![], size: 100, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, m.clone()) }
fn count(m: &MapData, a: u8, b: u8) -> usize { m.objs.iter().filter(|o| (a..=b).contains(&o.k)).count() }
fn playable(m: &MapData) {
    assert!(MapData::from_bytes(&m.to_bytes()).is_some()); assert!(m.zones.len() >= 3); assert!(!m.ground.contains(&g::FORD)); let mut w = world(m);
    for cl in 0..4 { let at = |w: &World, p: (i32, i32)| w.nav.snap(cl, cm(p.0), cm(p.1)); let b = at(&w, m.starts[0]); for p in m.starts[1..].iter().copied().chain(m.zones.iter().map(|z| (z.x, z.y))) { let a = at(&w, p); assert!(w.nav.reachable(cl, a.0, a.1, b.0, b.1, 1), "classe {cl}, {p:?}"); } }
    for s in &m.starts { for y in -20..=20 { for x in -20..=20 { if x * x + y * y <= 400 { assert!(w.nav.at(0, s.0 / 100 + x, s.1 / 100 + y) != 255, "départ {s:?} encombré en {x},{y}"); } } } }
}
#[test] fn lieux_jouables() { for (size, n) in [(256, 2), (384, 2), (384, 4), (512, 4), (512, 6)] { let m = make(size, n).unwrap(); assert_eq!(m.starts.len(), n); playable(&m); } }
#[test] fn contenu_fidele() {
    let m = make(512, 4).unwrap(); assert!(count(&m, o::BRIDGE, o::BRIDGE) >= 2); assert!(count(&m, o::NAVE, o::TOWER) >= 1 && count(&m, o::FACTORY, o::FACTORY) >= 1 && count(&m, o::HOUSE, o::HOUSE) + count(&m, o::CIVIL, o::CIVIL) >= 20); assert!(count(&m, 0, 4) > 300, "bois"); assert!(m.ground.iter().filter(|q| **q == g::DEEP).count() > 20000);
    assert!(m.credit.contains("OpenStreetMap") && m.credit.contains("ODbL")); assert_eq!(m.to_bytes(), make(512, 4).unwrap().to_bytes(), "import non reproductible");
}
#[test] fn mer_et_refus() {
    let sea = |y: f64| { let l: Vec<String> = (-9..=9).map(|i| format!("{{\"lat\":{},\"lon\":{}}}", 49.44 - y / 111132.0, 1.09 + i as f64 * 0.001)).collect(); let r = |d: f64| format!("{{\"type\":\"way\",\"tags\":{{\"highway\":\"residential\"}},\"geometry\":[{{\"lat\":{0},\"lon\":1.08}},{{\"lat\":{0},\"lon\":1.10}}]}}", 49.44 + d); format!("{{\"elements\":[{{\"type\":\"way\",\"tags\":{{\"natural\":\"coastline\"}},\"geometry\":[{}]}},{},{},{}]}}", l.join(","), r(0.0002), r(0.0005), r(0.0008)) };
    let m = build("Côte", 49.44, 1.09, 384, 2, &sea(60.0), None).unwrap(); playable(&m); assert_eq!(m.ground[383 * 384 + 190], g::DEEP, "mer au sud"); assert_ne!(m.ground[20 * 384 + 190], g::DEEP, "terre au nord");
    assert_eq!(build("", 49.44, 1.09, 384, 2, &sea(-150.0), None).err(), Some("OSM_SEA")); assert_eq!(build("", 0.0, 0.0, 256, 2, "{\"elements\":[]}", None).err(), Some("OSM_EMPTY")); assert_eq!(build("", 0.0, 0.0, 256, 2, "<html>", None).err(), Some("OSM_BUSY")); assert_eq!(build("", 0.0, 0.0, 256, 2, "{\"elements\":[],\"remark\":\"runtime error\"}", None).err(), Some("OSM_BUSY"));
}
/// Une colline à l'est du point : elle doit se retrouver à l'est de la carte, une fois la rotation défaite.
#[test] fn relief_oriente() {
    let p = plan(49.44, 1.09, 512); let n = |k: &str| p[k].as_i64().unwrap(); let (w, h) = (n("nx") as usize * 256, n("ny") as usize * 256); let px = ((1.09 + 180.0) / 360.0 * 256.0 * 16384.0) as i64 - n("x") * 256; let rgb: Vec<u8> = (0..w * h).flat_map(|c| [128u8, if (c % w) as i64 > px + 12 { 40 } else { 0 }, 0]).collect();
    let m = build("", 49.44, 1.09, 512, 2, LIEU, Some(&Dem { x: n("x"), y: n("y"), w, rgb: &rgb })).unwrap(); let (sn, cs) = 0.35f32.sin_cos(); let z = |e: f32| m.hv((256.0 + e * cs) as i32, (256.0 - e * sn) as i32); assert!(z(200.0) > z(-200.0) + 500, "{} {}", z(200.0), z(-200.0)); assert!(m.credit.contains("Mapzen"));
}
#[test] fn ancien_format() { let mut m = MapData::blank("vieille", 64, 64); let mut b = m.to_bytes(); b.pop(); b[6] = b'1'; let v = MapData::from_bytes(&b).unwrap(); assert_eq!((v.name, v.credit), (m.name.clone(), String::new())); m.credit = "source".into(); assert_eq!(MapData::from_bytes(&m.to_bytes()).unwrap().credit, "source"); }
