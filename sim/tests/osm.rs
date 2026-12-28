use sim::{fx::*, ign::Ign, map::*, osm::*, plan::kind, world::*};
/// Lieu fictif au format d'Overpass : fleuve à île en multipolygone, pont, rues, îlots, église, usine, bois.
const LIEU: &str = include_str!("lieu.json");
fn make(size: i32, n: usize) -> Result<MapData, &'static str> { build("Lieu", 49.44, 1.09, size, n, LIEU, None, &Ign::default(), None) }
fn world(m: &MapData) -> World { World::new(Setup { mode: 0, players: vec![], size: 100, fog: false, res: [0, 0], seed: 1, minutes: 0, deploy: false, share: 0 }, m.clone()) }
fn count(m: &MapData, a: u8, b: u8) -> usize { m.objs.iter().filter(|o| (a..=b).contains(&o.k)).count() }
fn playable(m: &MapData) {
    assert!(MapData::from_bytes(&m.to_bytes()).is_some()); assert!(m.zones.len() >= 3); assert!(!m.ground.contains(&g::FORD)); let mut w = world(m);
    for cl in 0..4 { let at = |w: &World, p: (i32, i32)| w.nav.snap(cl, cm(p.0), cm(p.1)); let b = at(&w, m.starts[0]); for p in m.starts[1..].iter().copied().chain(m.zones.iter().map(|z| (z.x, z.y))) { let a = at(&w, p); assert!(w.nav.reachable(cl, a.0, a.1, b.0, b.1, 1), "classe {cl}, {p:?}"); } }
    for s in &m.starts { for y in -20..=20 { for x in -20..=20 { if x * x + y * y <= 400 { assert!(w.nav.at(0, s.0 / 100 + x, s.1 / 100 + y) != 255, "départ {s:?} encombré en {x},{y}"); } } } }
}
#[test] fn lieux_jouables() { for (size, n) in [(256, 2), (384, 2), (384, 4), (512, 4), (512, 6)] { let m = make(size, n).unwrap(); assert_eq!(m.starts.len(), n); playable(&m); } }
#[test] fn contenu_fidele() {
    let m = make(512, 4).unwrap(); assert!(count(&m, o::BRIDGE, o::BRIDGE) >= 2); assert!([(kind::CHURCH, 1), (kind::TOWER, 1), (kind::WORKS, 1), (kind::HOUSE, 20)].iter().all(|(k, n)| m.plans.iter().filter(|p| p.kind == *k).count() >= *n) && m.plans.len() == count(&m, o::PLAN, o::PLAN)); assert!(count(&m, 0, 4) > 300, "bois"); assert!(m.ground.iter().filter(|q| **q == g::DEEP).count() > 20000);
    assert!(m.credit.contains("OpenStreetMap") && m.credit.contains("ODbL")); assert_eq!(m.to_bytes(), make(512, 4).unwrap().to_bytes(), "import non reproductible");
}
#[test] fn mer_et_refus() {
    let sea = |y: f64| { let l: Vec<String> = (-9..=9).map(|i| format!("{{\"lat\":{},\"lon\":{}}}", 49.44 - y / 111132.0, 1.09 + i as f64 * 0.001)).collect(); let r = |d: f64| format!("{{\"type\":\"way\",\"tags\":{{\"highway\":\"residential\"}},\"geometry\":[{{\"lat\":{0},\"lon\":1.08}},{{\"lat\":{0},\"lon\":1.10}}]}}", 49.44 + d); format!("{{\"elements\":[{{\"type\":\"way\",\"tags\":{{\"natural\":\"coastline\"}},\"geometry\":[{}]}},{},{},{}]}}", l.join(","), r(0.0002), r(0.0005), r(0.0008)) };
    let m = build("Côte", 49.44, 1.09, 384, 2, &sea(60.0), None, &Ign::default(), None).unwrap(); playable(&m); assert_eq!(m.ground[383 * 384 + 190], g::DEEP, "mer au sud"); assert_ne!(m.ground[20 * 384 + 190], g::DEEP, "terre au nord");
    assert_eq!(build("", 49.44, 1.09, 384, 2, &sea(-150.0), None, &Ign::default(), None).err(), Some("OSM_SEA")); assert_eq!(build("", 0.0, 0.0, 256, 2, "{\"elements\":[]}", None, &Ign::default(), None).err(), Some("OSM_EMPTY")); assert_eq!(build("", 0.0, 0.0, 256, 2, "<html>", None, &Ign::default(), None).err(), Some("OSM_BUSY")); assert_eq!(build("", 0.0, 0.0, 256, 2, "{\"elements\":[],\"remark\":\"runtime error\"}", None, &Ign::default(), None).err(), Some("OSM_BUSY"));
}
/// Une colline à l'est du point : elle doit se retrouver à l'est de la carte, une fois la rotation défaite.
#[test] fn relief_oriente() {
    let p = plan(49.44, 1.09, 512); let n = |k: &str| p[k].as_i64().unwrap(); let (w, h) = (n("nx") as usize * 256, n("ny") as usize * 256); let px = ((1.09 + 180.0) / 360.0 * 256.0 * 16384.0) as i64 - n("x") * 256; let rgb: Vec<u8> = (0..w * h).flat_map(|c| [128u8, if (c % w) as i64 > px + 12 { 40 } else { 0 }, 0]).collect();
    let m = build("", 49.44, 1.09, 512, 2, LIEU, Some(&Dem { x: n("x"), y: n("y"), w, rgb: &rgb }), &Ign::default(), None).unwrap(); let (sn, cs) = 0.35f32.sin_cos(); let z = |e: f32| m.hv((256.0 + e * cs) as i32, (256.0 - e * sn) as i32); assert!(z(200.0) > z(-200.0) + 500, "{} {}", z(200.0), z(-200.0)); assert!(m.credit.contains("Mapzen"));
}
#[test] fn ancien_format() { let mut m = MapData::blank("vieille", 64, 64); let raw = postcard::to_stdvec(&m).unwrap(); for (n, cut) in [(b'1', 4), (b'2', 3), (b'3', 2)] { let v = MapData::from_bytes(&[&b"RTSMAP"[..], &[n, 0], &raw[..raw.len() - cut]].concat()).unwrap(); assert_eq!((v.name, v.credit, v.roads.len()), (m.name.clone(), String::new(), 0)); } m.credit = "source".into(); assert_eq!(MapData::from_bytes(&m.to_bytes()).unwrap().credit, "source"); }
/// Une maison de l'IGN remplace celle d'OpenStreetMap, à l'emplacement attendu ; l'immeuble mansardé prend sa place si on le demande.
#[test] fn donnees_ign() {
    let (lat, lon) = (48.0, 2.0); let k = 111_320.0 * f64::to_radians(lat).cos(); let at = |e: f64, n: f64| format!("[{},{}]", lon + e / k, lat + n / 111_132.0); let ll = |e: f64, n: f64| format!("{{\"lat\":{},\"lon\":{}}}", lat + n / 111_132.0, lon + e / k);
    let ring = |x: f64, y: f64| [(0.0, 0.0), (14.0, 0.0), (14.0, 9.0), (0.0, 9.0), (0.0, 0.0)].map(|(a, b)| at(x + a, y + b)).join(","); let item = |x: f64, y: f64, d: &str| format!("{{\"geometry\":{{\"type\":\"MultiPolygon\",\"coordinates\":[[[{}]]]}},\"properties\":{{\"usage_1\":\"Résidentiel\",\"date_d_apparition\":\"{d}\",\"hauteur\":6.0}}}}", ring(x, y));
    let bati = format!("{{\"type\":\"FeatureCollection\",\"features\":[{},{},{}]}}", item(20.0, 10.0, "1900-01-01Z"), item(-60.0, 10.0, "1890-01-01Z"), item(-20.0, 40.0, "1987-01-01Z"));
    let road: Vec<String> = (-20..=20).map(|i| ll(i as f64 * 10.0, 0.0)).collect(); let json = format!("{{\"elements\":[{{\"type\":\"way\",\"tags\":{{\"highway\":\"residential\"}},\"geometry\":[{}]}},{{\"type\":\"way\",\"tags\":{{\"highway\":\"track\"}},\"geometry\":[{},{}]}},{{\"type\":\"way\",\"tags\":{{\"highway\":\"track\"}},\"geometry\":[{},{}]}}]}}", road.join(","), ll(0.0, 0.0), ll(0.0, 150.0), ll(0.0, 0.0), ll(0.0, -150.0));
    let make = |mark| build("", lat, lon, 384, 2, &json, None, &Ign { bati: vec![&bati], ..Default::default() }, mark).unwrap(); let m = make(None); assert!(m.credit.contains("Licence Ouverte")); assert_eq!(m.plans.len(), 2, "bâtiment d'après-guerre à retirer"); let p = m.plans.iter().max_by_key(|p| p.x).unwrap(); assert!((p.x - 21760).abs() < 100 && (p.y - 17840).abs() < 100, "{} {}", p.x, p.y); playable(&m);
    let m = make(Some((lat + 14.0 / 111_132.0, lon + 27.0 / k))); let p = m.plans.iter().find(|p| p.kind == kind::MANSARD).unwrap(); assert!((p.x - 21900).abs() < 100 && (p.yaw as i16).abs() < 200, "façade sur rue : {} {}", p.x, p.yaw); playable(&m);
}
/// Le relevé de Stalingrad (voir `assetgen/stalingrad.py`) donne une carte jouable qui garde ses lieux marquants.
#[test] fn releve_stalingrad() {
    let json = std::fs::read_to_string("../assetgen/stalingrad.json").unwrap(); let v: serde_json::Value = serde_json::from_str(&json).unwrap(); let f = |k: &str| v[k].as_f64().unwrap(); let m = build("Stalingrad", f("lat"), f("lon"), f("size") as i32, f("players") as usize, &json, None, &Ign::default(), None).unwrap(); playable(&m);
    assert!(m.plans.len() > 2500, "{} bâtiments", m.plans.len()); assert!(m.credit.contains("stalingrad1942-1943.ru") && !m.credit.contains("OpenStreetMap"));
    // Univermag, gare, maison de Pavlov, moulin : mètres sur la carte.
    for (x, y) in [(317, 950), (425, 402), (1682, 816), (1756, 932)] { assert!(m.plans.iter().any(|p| p.floors > 2 && p.has(x * 100, y * 100)), "lieu absent en {x},{y}"); }
}
