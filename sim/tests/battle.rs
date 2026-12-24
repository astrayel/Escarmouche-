use sim::{fx::*, map::*, mapgen::*, rules::*, world::*};
fn setup(n: usize, mode: u8, size: u16, ai: u8, seed: u64) -> Setup { Setup { mode, players: (0..n).map(|i| PSetup { name: format!("J{i}"), team: i as u8, ai, color: i as u8, army: 0, start: i as u8 }).collect(), size, fog: true, res: [600, 150], seed, minutes: 0, deploy: false, share: 0 } }
fn flat() -> MapData { let mut m = MapData::blank("plat", 128, 128); m.starts = vec![(2000, 6400), (10800, 6400)]; m }
fn arena() -> World { let mut s = setup(2, 0, 0, 0, 5); s.fog = false; World::new(s, flat()) }
#[test] fn deterministe_et_sauvegarde() {
    let m = generate(&official()[0]); let mut a = World::new(setup(2, 0, 200, 3, 9), m.clone()); let mut b = World::new(setup(2, 0, 200, 3, 9), m);
    for t in 0..2400 { a.step(&[]); b.step(&[]); if t % 100 == 0 { assert_eq!(a.hash(), b.hash(), "tick {t}"); } }
    let mut c = World::restore(&a.save()).unwrap(); assert_eq!(c.hash(), a.hash()); for _ in 0..50 { c.step(&[]); } assert!(a.players.iter().map(|p| p.lost).sum::<u32>() > 5, "aucun combat");
}
#[test] fn cartes_valides() {
    for p in official() { let m = generate(&p); assert!(MapData::from_bytes(&m.to_bytes()).is_some()); let mut w = World::new(setup(p.players, 0, 100, 0, 1), m.clone());
        for cl in 0..4 { for i in 1..p.players { let (a, b) = (m.starts[0], m.starts[i]); let a = w.nav.snap(cl, cm(a.0), cm(a.1)); let b = w.nav.snap(cl, cm(b.0), cm(b.1)); assert!(w.nav.reachable(cl, a.0, a.1, b.0, b.1, 1), "{} classe {cl} joueur {i}", p.name); } }
        assert!(m.objs.iter().filter(|o| o.k == o::HOUSE).count() >= 5, "{}", p.name); assert!(m.zones.len() >= 5); }
}
#[test] fn deplacement() { let mut w = arena(); let u = w.squad(k::RIFLE, 0, 20 * M, 64 * M, 16384); w.squad(k::TRUCK, 1, 120 * M, 10 * M, 0); w.order(&u, Ok_::Move, 60 * M, 70 * M, 0, false, 0, None); for _ in 0..460 { w.step(&[]); } for i in u { let q = w.get(i).unwrap(); assert!(dist(q.x, q.y, 60 * M, 70 * M) < 5 * M, "{} {}", q.x / M, q.y / M); assert!(q.q.is_empty()); } }
#[test] fn char_detruit_maison() {
    let mut m = flat(); m.objs.push(Obj { k: o::HOUSE, x: 6400, y: 6400, rot: 0, v: 4 | 2 << 4, w: 0 }); let mut s = setup(2, 0, 0, 0, 5); s.fog = false; let mut w = World::new(s, m);
    let t = w.squad(k::TANK, 0, 40 * M, 64 * M, 16384); let g = w.squad(k::RIFLE, 1, 62 * M, 70 * M, 0); w.order(&g, Ok_::Garrison, 64 * M, 64 * M, 1, false, 0, None); for _ in 0..200 { w.step(&[]); } assert!(!w.buildings[0].inside.is_empty(), "garnison"); assert_eq!(w.buildings[0].owner, 1);
    w.order(&t, Ok_::AttackB, 64 * M, 64 * M, 1, false, 0, None); for _ in 0..6000 { w.step(&[]); if w.buildings[0].down { break; } } assert!(w.buildings[0].down, "intégrité {}", w.buildings[0].integrity()); assert!(w.nav.free(0, 64 * M, 64 * M));
}
#[test] fn mines_grenades_barbeles_avions() {
    let mut w = arena(); let s = w.squad(k::SAPPER, 0, 60 * M, 64 * M, 0); w.order(&s, Ok_::Mine, 64 * M, 64 * M, 0, false, 0, None); for _ in 0..300 { w.step(&[]); } assert_eq!(w.mines.len(), 4); w.order(&s, Ok_::Move, 20 * M, 20 * M, 0, false, 0, None);
    let t = w.squad(k::ACAR, 1, 64 * M, 74 * M, 0); w.order(&t, Ok_::Move, 64 * M, 54 * M, 0, false, 0, None); for _ in 0..200 { w.step(&[]); } assert!(w.mines.len() < 4);
    let g = w.squad(k::GRENADIER, 0, 90 * M, 90 * M, 0); let r = w.squad(k::RIFLE, 1, 90 * M, 104 * M, 0); for _ in 0..900 { w.step(&[]); } assert!(r.iter().filter(|i| w.get(**i).is_some()).count() < 8); let _ = g;
    let lost = w.players[1].lost; w.squad(k::RIFLE, 1, 30 * M, 100 * M, 0); w.players[0].air_at = 0; w.apply(0, Cmd::Air { x: 30 * M, y: 100 * M, dir: 0 }); for _ in 0..200 { w.step(&[]); } assert!(w.players[1].lost > lost + 2); assert!(w.height.iter().any(|h| *h < -40));
}
#[test] fn pont_roulant_et_travee() {
    let mut m = flat(); for y in 0..128 { for x in 60..68 { m.ground[y * 128 + x] = g::DEEP; } } m.objs.push(Obj { k: o::BRIDGE, x: 6400, y: 3000, rot: 0, v: 3, w: 0 }); let mut s = setup(2, 0, 0, 0, 5); s.fog = false; let mut w = World::new(s, m); w.squad(k::RIFLE, 1, 120 * M, 120 * M, 0); w.squad(k::RIFLE, 0, 5 * M, 5 * M, 0);
    assert!(w.nav.reachable(3, 50 * M, 60 * M, 80 * M, 60 * M, 1)); for _ in 0..6 { w.explode(64 * M, 30 * M, 40, cm(520), 500, 110, 0, 2); } assert!(w.bridges[0].spans.iter().any(|s| *s <= 0)); w.nav.flows.clear(); assert!(!w.nav.reachable(3, 50 * M, 60 * M, 80 * M, 60 * M, 1));
    let b = w.squad(k::BRIDGER, 0, 50 * M, 60 * M, 0); w.order(&b, Ok_::Bridge, 62 * M, 60 * M, 0, false, 0, None); for _ in 0..500 { w.step(&[]); } assert_eq!(w.bridges.len(), 2); w.nav.flows.clear(); assert!(w.nav.reachable(3, 50 * M, 60 * M, 80 * M, 60 * M, 999)); let t = w.squad(k::TANK, 0, 50 * M, 60 * M, 0); w.order(&t, Ok_::Move, 80 * M, 60 * M, 0, false, 0, None); for _ in 0..700 { w.step(&[]); } assert!(w.get(t[0]).unwrap().x > 75 * M);
}
#[test] fn transport() { let mut w = arena(); let c = w.squad(k::TRUCK, 0, 20 * M, 64 * M, 0)[0]; w.squad(k::TRUCK, 1, 120 * M, 10 * M, 0); let r = w.squad(k::RIFLE, 0, 26 * M, 64 * M, 0); w.order(&r, Ok_::Board, 0, 0, c, false, 0, None); for _ in 0..200 { w.step(&[]); } assert_eq!(w.get(c).unwrap().cargo.len(), 8); w.order(&[c], Ok_::Unload, 90 * M, 64 * M, 0, false, 0, None); for _ in 0..400 { w.step(&[]); } assert!(w.get(c).unwrap().cargo.is_empty()); assert!(r.iter().all(|i| w.get(*i).unwrap().x > 80 * M)); }
#[test] fn deploiement_et_partage() {
    let mut s = setup(4, 0, 100, 0, 5); s.deploy = true; s.share = 3; for p in &mut s.players { p.team = p.start % 2; } let mut m = flat(); m.starts = vec![(2000, 3000), (10800, 3000), (2000, 9800), (10800, 9800)]; let mut w = World::new(s, m);
    let u = w.units.iter().find(|u| u.alive && u.owner == 0 && u.kind == k::RIFLE).unwrap().id; let r = w.zone_r(0); w.apply(0, Cmd::Order { units: vec![u], k: Ok_::AMove, x: 64 * M, y: 64 * M, id: 0, queue: false, form: 0, face: None }); for _ in 0..200 { w.step(&[]); }
    let c = w.start_of(0); w.apply(0, Cmd::Place { units: vec![(u, c.0 + 5 * M, c.1, 777)] }); let q = w.get(u).unwrap(); assert!(dist(q.x, q.y, c.0 + 5 * M, c.1) < 2 * M && q.dir == 777, "pose libre"); w.apply(1, Cmd::Place { units: vec![(u, 0, 0, 0)] }); assert_eq!(w.get(u).unwrap().dir, 777, "unité d'un autre joueur");
    w.apply(0, Cmd::Place { units: vec![(u, 64 * M, 64 * M, 0)] });
    let q = w.get(u).unwrap(); let a = w.start_of(0); assert!(w.begun == 0 && dist(q.x, q.y, a.0, a.1) <= r + M); assert_eq!(w.players.iter().map(|p| p.lost).sum::<u32>(), 0); for p in 0..4 { w.apply(p, Cmd::Ready { on: true }); } w.step(&[]); assert!(w.begun > 0);
    assert!(w.may(2, 0) && !w.may(1, 0)); w.apply(0, Cmd::GiveUnits { units: vec![u], to: 2 }); assert_eq!(w.get(u).unwrap().owner, 2); let f = w.funds(0); w.apply(0, Cmd::Give { to: 2, res: [100, 0] }); assert_eq!(f, w.funds(0)); assert_eq!(w.players[0].res[0], 5000);
}
#[test] fn etage_detruit_et_charges() {
    let mut m = flat(); m.objs.push(Obj { k: o::HOUSE, x: 6400, y: 6400, rot: 0, v: 4 | 4 << 4, w: 0 }); let mut s = setup(2, 0, 0, 0, 5); s.fog = false; let mut w = World::new(s, m); let g = w.squad(k::LMG, 1, 64 * M, 70 * M, 0); w.squad(k::RIFLE, 0, 5 * M, 5 * M, 0); w.order(&g, Ok_::Garrison, 64 * M, 64 * M, 1, false, 0, None); for _ in 0..200 { w.step(&[]); }
    assert!(g.iter().all(|i| { let u = w.get(*i).unwrap(); u.in_b == 1 && u.post > 0 && w.buildings[0].elems[u.post as usize - 1].f == 3 }), "postés au dernier étage");
    for e in &mut w.buildings[0].elems { if e.k == sim::build::Ek::Slab && e.f == 3 { e.st = 2; } } let hp: i32 = g.iter().map(|i| w.get(*i).unwrap().hp).sum(); w.explode(64 * M, 60 * M, 900, cm(120), 1, 10, 0, 1); for _ in 0..12 { w.step(&[]); } assert!(g.iter().map(|i| w.get(*i).map_or(0, |u| u.hp)).sum::<i32>() < hp * 2 / 3, "chute");
    let s = w.squad(k::SAPPER, 0, 64 * M, 72 * M, 0)[0]; w.order(&[s], Ok_::Charge, 64 * M, 64 * M, 1, false, 0, None); for _ in 0..400 { w.step(&[]); if !w.charges.is_empty() { break; } } assert!(!w.charges.is_empty() || w.buildings[0].down); w.apply(0, Cmd::Detonate); for _ in 0..80 { w.step(&[]); } assert!(w.buildings[0].down);
}
