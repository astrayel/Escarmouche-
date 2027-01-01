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
        assert_eq!(w.units.iter().any(|u| u.kind == k::BRIDGER), p.rivers > 0, "poseurs de pont sur {}", p.name);
        for cl in 0..4 { for i in 1..p.players { let (a, b) = (m.starts[0], m.starts[i]); let a = w.nav.snap(cl, cm(a.0), cm(a.1)); let b = w.nav.snap(cl, cm(b.0), cm(b.1)); assert!(w.nav.reachable(cl, a.0, a.1, b.0, b.1, 1), "{} classe {cl} joueur {i}", p.name); } }
        assert!(m.objs.iter().filter(|o| o::built(o.k)).count() >= 5, "{}", p.name); assert!(m.zones.len() >= 5); }
}
/// Réglages au maximum : la carte se relit, tout le monde peut se rejoindre et un camion traverse la carte.
#[test] fn grande_carte() {
    let p = |size, players| Params { name: "max".into(), size, players, seed: 3, rivers: 6, hills: 3.0, forest: 3.0, villages: 27, ruins: 3.0, trenches: 3, mountains: 3.0, industry: 12, biome: 0, towns: vec![9, 0, 1, 2, 3, 4, 5, 6, 7, 8] };
    for p in [p(1024, 4), p(448, 5)] { let m = generate(&p); assert!(MapData::from_bytes(&m.to_bytes()).is_some_and(|q| q.roads == m.roads)); assert!(m.roads.len() > 40 && m.zones.len() > 20); let mut w = World::new(setup(p.players, 0, 0, 0, 1), m.clone()); assert_eq!(w.nav.wide.is_some(), p.size > 768);
        for cl in 0..4 { for i in 1..p.players { let (a, b) = (m.starts[0], m.starts[i]); let a = w.nav.snap(cl, cm(a.0), cm(a.1)); let b = w.nav.snap(cl, cm(b.0), cm(b.1)); assert!(w.nav.reachable(cl, a.0, a.1, b.0, b.1, 1), "{} m, classe {cl}, joueur {i}", p.size); } }
        if p.size < 768 { continue; } let (a, b) = (m.starts[0], m.starts[2]); let u = w.squad(k::TRUCK, 0, cm(a.0), cm(a.1), 0); let q = w.nav.snap(2, cm(b.0), cm(b.1)); w.order(&u, Ok_::Move, q.0, q.1, 0, false, 0, None); let far = |w: &World| w.get(u[0]).map_or(0, |v| dist(v.x, v.y, q.0, q.1)); let d = far(&w); assert!(d > 700 * M); for _ in 0..9000 { w.step(&[]); if far(&w) < 12 * M { break; } } assert!(far(&w) < 12 * M, "reste {} m sur {}", far(&w) / M, d / M); }
}
#[test] fn deplacement() { let mut w = arena(); let u = w.squad(k::RIFLE, 0, 20 * M, 64 * M, 16384); w.squad(k::TRUCK, 1, 120 * M, 10 * M, 0); w.order(&u, Ok_::Move, 60 * M, 70 * M, 0, false, 0, None); for _ in 0..460 { w.step(&[]); } for i in u { let q = w.get(i).unwrap(); assert!(dist(q.x, q.y, 60 * M, 70 * M) < 5 * M, "{} {}", q.x / M, q.y / M); assert!(q.q.is_empty()); } }
#[test] fn char_detruit_maison() {
    let mut m = flat(); m.objs.push(Obj { k: o::HOUSE, x: 6400, y: 6400, rot: 0, v: 4 | 2 << 4, w: 0 }); let mut s = setup(2, 0, 0, 0, 5); s.fog = false; let mut w = World::new(s, m);
    let t = w.squad(k::TANK, 0, 40 * M, 64 * M, 16384); let g = w.squad(k::RIFLE, 1, 62 * M, 70 * M, 0); w.order(&g, Ok_::Garrison, 64 * M, 64 * M, 1, false, 0, None); for _ in 0..200 { w.step(&[]); } assert!(!w.buildings[0].inside.is_empty(), "garnison"); assert_eq!(w.buildings[0].owner, 1);
    w.order(&t, Ok_::AttackB, 64 * M, 64 * M, 1, false, 0, None); for _ in 0..12000 { w.step(&[]); if w.buildings[0].down { break; } } assert!(w.buildings[0].down, "intégrité {}", w.buildings[0].integrity()); assert!(w.nav.free(0, 64 * M, 64 * M));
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
    let u = w.units.iter().find(|u| u.alive && u.owner == 0 && u.kind == k::RIFLE).unwrap().id; let r = w.zone_r(); w.apply(0, Cmd::Order { units: vec![u], k: Ok_::AMove, x: 64 * M, y: 64 * M, id: 0, queue: false, form: 0, face: None }); for _ in 0..200 { w.step(&[]); }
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
fn far(w: &mut World, p: u8) { let u = w.squad(k::HMG, p, [3, 124][p as usize] * M, 3 * M, 0); w.apply(p, Cmd::Mute { units: u, on: true }); }
fn run(w: &mut World, n: u32) { for _ in 0..n { w.step(&[]); } }
fn go(w: &mut World, u: &[u32], k: Ok_, x: i32, y: i32, id: u32) { w.order(u, k, x * M, y * M, id, false, 0, None); }
fn foggy(m: MapData) -> World { World::new(setup(2, 0, 0, 0, 5), m) }
fn river(m: &mut MapData, k: u8) { for y in 0..128 { for x in 60..68 { m.ground[y * 128 + x] = k; } } }
#[test] fn gue_a_pied_seulement() {
    let mut m = flat(); river(&mut m, g::FORD); let mut w = World::new(Setup { fog: false, ..setup(2, 0, 0, 0, 5) }, m); for (cl, ok) in [(0, true), (1, true), (2, false), (3, false)] { assert_eq!(w.nav.reachable(cl, 50 * M, 64 * M, 80 * M, 64 * M, 1), ok, "classe {cl}"); }
    let r = w.squad(k::RIFLE, 0, 64 * M, 64 * M, 0); w.squad(k::TRUCK, 1, 84 * M, 64 * M, 0); far(&mut w, 1); w.step(&[]); assert!(r.iter().all(|&i| w.cover_of(w.get(i).unwrap()) == 0)); run(&mut w, 100); assert!(r.iter().filter_map(|&i| w.get(i)).filter(|u| u.x < 67 * M).all(|u| u.fire == 0), "tir depuis l'eau");
}
#[test] fn pont_releve_et_travee_reparee() {
    let mut m = flat(); river(&mut m, g::DEEP); m.objs.push(Obj { k: o::BRIDGE, x: 6400, y: 3000, rot: 0, v: 3, w: 0 }); let mut w = World::new(Setup { fog: false, ..setup(2, 0, 0, 0, 5) }, m); far(&mut w, 1); let link = |w: &mut World| { w.nav.flows.clear(); let t = w.tick; w.nav.reachable(3, 50 * M, 60 * M, 80 * M, 60 * M, t) };
    for _ in 0..6 { w.explode(64 * M, 30 * M, 40, cm(520), 500, 110, 0, 2); } assert!(!link(&mut w)); let s = w.squad(k::SAPPER, 0, 50 * M, 30 * M, 0); go(&mut w, &s, Ok_::Bridge, 62, 30, 0); run(&mut w, 1500); assert!(w.bridges[0].spans.iter().all(|s| *s > 0) && link(&mut w), "réparation {:?}", w.bridges[0].spans);
    for _ in 0..9 { w.explode(64 * M, 30 * M, 40, cm(520), 500, 110, 0, 2); } far(&mut w, 0); let b = w.squad(k::BRIDGER, 0, 50 * M, 70 * M, 0); go(&mut w, &b, Ok_::Bridge, 62, 70, 0); run(&mut w, 600); assert!(link(&mut w)); go(&mut w, &b, Ok_::Bridge, 64, 70, 0); run(&mut w, 600); assert!(!link(&mut w), "pont relevé"); go(&mut w, &b, Ok_::Bridge, 62, 90, 0); run(&mut w, 900); assert!(link(&mut w), "pont reposé");
}
#[test] fn tir_dirige_depuis_un_batiment() {
    let mut m = flat(); m.objs.push(Obj { k: o::HOUSE, x: 6400, y: 6400, rot: 0, v: 4 | 2 << 4, w: 0 }); let mut w = World::new(Setup { fog: false, ..setup(2, 0, 0, 0, 5) }, m); let g = w.squad(k::LMG, 0, 64 * M, 70 * M, 0); far(&mut w, 1); go(&mut w, &g, Ok_::Garrison, 64, 64, 1); run(&mut w, 200);
    for (x, y) in [(64, 100), (64, 28), (100, 64)] { go(&mut w, &g, Ok_::Ground, x, y, 0); let t = w.tick; run(&mut w, 120); for i in &g { let u = w.get(*i).unwrap(); assert!(u.in_b == 1 && u.fire > t && sim::fx::adiff(w.buildings[0].post_dir(u.post as usize - 1), heading(x * M - u.x, y * M - u.y)) < 13800, "{x},{y}"); } }
    let r = w.squad(k::SAPPER, 1, 100 * M, 66 * M, 0); run(&mut w, 900); let hp: i32 = r.iter().filter_map(|i| w.get(*i)).map(|u| u.hp).sum(); assert!(hp < unit(k::SAPPER).hp * 4 - 200, "ennemi dans le secteur : {hp}");
}
#[test] fn consigne_repli_moral() {
    let mut w = arena(); let a = w.squad(k::RIFLE, 0, 50 * M, 64 * M, 16384); let b = w.squad(k::TRUCK, 1, 75 * M, 64 * M, 0); far(&mut w, 1); w.apply(0, Cmd::Mute { units: a.clone(), on: true }); run(&mut w, 200); assert!(a.iter().all(|i| w.get(*i).unwrap().fire == 0), "consigne"); go(&mut w, &a, Ok_::Attack, 75, 64, b[0]); run(&mut w, 200); assert!(a.iter().any(|i| w.get(*i).unwrap().fire > 0), "ordre explicite");
    go(&mut w, &a, Ok_::Retreat, 0, 0, 0); run(&mut w, 300); let h = w.haven(0); assert!(a.iter().all(|i| { let u = w.get(*i).unwrap(); dist(u.x, u.y, h.0, h.1) < 12 * M }), "repli");
    let c = w.squad(k::SMG, 0, 90 * M, 30 * M, 0); for i in &c[..4] { w.units[(*i & 0xffff) as usize].hp = 1; let q = w.get(*i).unwrap().clone(); w.explode(q.x, q.y, 100, cm(60), 9000, 10, 1, 0); w.step(&[]); } let l: Vec<u32> = c.iter().copied().filter(|i| w.get(*i).is_some()).collect(); for i in &l { w.units[(*i & 0xffff) as usize].mor -= 60; } run(&mut w, 20); assert!(!l.is_empty() && l.iter().all(|i| w.get(*i).unwrap().rout), "fuite"); w.apply(0, Cmd::Order { units: l.clone(), k: Ok_::Move, x: 100 * M, y: 30 * M, id: 0, queue: false, form: 0, face: None }); run(&mut w, 60); assert!(w.get(l[0]).unwrap().x < 90 * M); run(&mut w, 1200); assert!(!w.get(l[0]).unwrap().rout, "ralliement");
}
#[test] fn ligne_de_vue_camouflage_fumee() {
    let mut m = flat(); m.objs.push(Obj { k: o::HOUSE, x: 6400, y: 6400, rot: 16384, v: 6 | 2 << 4, w: 0 }); let mut w = foggy(m.clone()); let s = w.squad(k::RIFLE, 0, 50 * M, 64 * M, 0); far(&mut w, 1); run(&mut w, 11); assert!(w.seen(0, 58 * M, 64 * M) && w.seen(0, 50 * M, 100 * M) && !w.seen(0, 76 * M, 64 * M), "masque du bâtiment"); let _ = s;
    m.objs.clear(); for x in (70..90).step_by(2) { for y in (50..80).step_by(2) { m.objs.push(Obj { k: 0, x: x * 100 + 50, y: y * 100 + 50, rot: 0, v: 0, w: 0 }); } } let mut w = foggy(m.clone()); let a = w.squad(k::RIFLE, 0, 50 * M, 64 * M, 0); let e = w.squad(k::SAPPER, 1, 72 * M, 64 * M, 0); for (p, u) in [(0, a), (1, e.clone())] { w.apply(p, Cmd::Mute { units: u, on: true }); } run(&mut w, 11); assert!(!w.seen(0, 88 * M, 64 * M), "bois"); run(&mut w, 100); assert!(!w.spots(0, w.get(e[0]).unwrap()), "camouflage"); w.units[(e[0] & 0xffff) as usize].fire = w.tick; run(&mut w, 12); assert!(w.spots(0, w.get(e[0]).unwrap()), "démasqué par son tir");
    m.objs.clear(); let mut w = foggy(m); let g = w.squad(k::GRENADIER, 0, 40 * M, 64 * M, 16384); w.squad(k::TRUCK, 1, 80 * M, 64 * M, 0); far(&mut w, 1); far(&mut w, 0); run(&mut w, 11); assert!(w.seen(0, 80 * M, 64 * M)); go(&mut w, &g, Ok_::Smoke, 60, 64, 0); run(&mut w, 120); assert!(w.smokes.len() == 2 && !w.seen(0, 80 * M, 64 * M) && !w.los(40 * M, 64 * M, 150, 80 * M, 64 * M, 150, [0, 0]), "fumée"); run(&mut w, 700); assert!(w.smokes.is_empty() && w.seen(0, 80 * M, 64 * M));
}
#[test] fn tranchee() { let mut w = arena(); let r = w.squad(k::SAPPER, 0, 60 * M, 64 * M, 0); far(&mut w, 1); w.order(&r, Ok_::Dig, 60 * M, 64 * M, 0, false, 1, Some(16384)); run(&mut w, 400); for i in r { let u = w.get(i).unwrap(); assert!(w.cover_of(u) >= 74 && w.z(u.x, u.y) < -40, "{} {}", w.cover_of(u), w.z(u.x, u.y)); } assert!(w.nav.free(3, 60 * M, 64 * M)); }
#[test] fn defense_antiaerienne() {
    let down = |n: i32| (0..20).filter(|s| { let mut w = World::new(Setup { fog: false, ..setup(2, 0, 0, 0, *s) }, flat()); far(&mut w, 0); for i in 0..n { w.squad(k::FLAK, 1, (50 + i * 8) * M, 64 * M, 0); } if n == 0 { w.squad(k::RIFLE, 1, 64 * M, 64 * M, 0); } far(&mut w, 1); run(&mut w, 60); w.players[0].air_at = 0; w.players[0].air_left = 1; w.begun = 1; w.tick = 700; w.apply(0, Cmd::Air { x: 64 * M, y: 64 * M, dir: 0 }); let mut d = false; for _ in 0..200 { w.step(&[]); d |= w.ev.iter().any(|e| matches!(e, Ev::Flak { down: true, .. })); } d }).count();
    let (a, b, c) = (down(0), down(1), down(3)); assert!(a == 0 && b > 4 && b < 18 && c > 17, "{a} {b} {c}");
}
fn site(k: u8, v: u8, w: u8) -> World { let mut m = flat(); m.objs.push(Obj { k, x: 6400, y: 6400, rot: 0, v, w }); let mut w = World::new(Setup { fog: false, ..setup(2, 0, 0, 0, 5) }, m); far(&mut w, 0); far(&mut w, 1); w }
#[test] fn cheminee_abattue_sur_l_ennemi() {
    let mut w = site(o::STACK, 1, 0); let near = w.squad(k::RIFLE, 1, 64 * M, 74 * M, 0); let safe = w.squad(k::SAPPER, 1, 64 * M, 50 * M, 0); for u in [&near, &safe] { w.apply(1, Cmd::Mute { units: u.clone(), on: true }); } w.step(&[]);
    // appui conservé du seul côté sud (y décroissant) : la chute se fait vers y croissant
    for e in &mut w.buildings[0].elems { if e.side != 2 { e.hp = 1; } } w.explode(64 * M, 65 * M, 130, cm(300), 40, 100, 0, 1);
    assert!(w.buildings[0].down && w.falls.len() == 1, "{:?}", w.falls); let n = w.falls[0].at - w.tick; run(&mut w, n - 1); assert!(near.iter().filter(|i| w.get(**i).is_some()).count() >= 7, "avant l'impact"); let mut c = World::restore(&w.save()).unwrap(); run(&mut w, 2); run(&mut c, 2); assert_eq!(w.hash(), c.hash());
    assert!(near.iter().filter(|i| w.get(**i).is_none()).count() >= 2, "écrasés"); assert!(safe.iter().all(|i| w.get(*i).is_some())); assert!(w.falls.is_empty());
}
#[test] fn incendie() {
    let run_ = |v, wd| { let mut w = site(o::HOUSE, v, wd); w.buildings[0].burn = 90; run(&mut w, 6000); w.buildings[0].clone() }; let b = run_(4 | 2 << 4, 3); assert!(!b.down && b.burn == 0 && b.soot > 60 && b.elems.iter().all(|e| !e.wall() || e.st == 0) && b.elems.iter().filter(|e| e.st == 2).count() > 3, "pierre : {} {}", b.burn, b.integrity());
    let b = run_(4 | 2 << 4, 3 | 2 << 4); assert!(b.elems.iter().all(|e| e.k != sim::build::Ek::Roof || e.st == 0), "la tôle ne brûle pas"); let mut w = site(o::BUNKER, 1, 0); for _ in 0..20 { w.explode(64 * M, 64 * M, 100, cm(100), 1, 1, NONE, 4); } assert_eq!(w.buildings[0].burn, 0);
}
#[test] fn mur_protege_du_souffle() {
    let hurt = |wall: bool| { let mut w = site(o::HOUSE, 6 | 2 << 4, 3); if !wall { w.buildings[0].down = true; } let s = w.squad(k::RIFLE, 1, 64 * M, 69 * M, 0); w.step(&[]); let hp = |w: &World| s.iter().filter_map(|i| w.get(*i)).map(|u| u.hp).sum::<i32>(); let a = hp(&w); w.explode(64 * M, 59 * M, 100, cm(1400), 200, 1, 0, 0); w.step(&[]); a - hp(&w) }; let (a, b) = (hurt(true), hurt(false)); assert!(a > 0 && a * 2 < b, "{a} {b}");
}
#[test] fn niveaux() { // même armée, places échangées : l'expert l'emporte sur l'ancien niveau facile
    assert_eq!(sim::rules::rules().ai.len(), 10); let m = generate(&official()[0]); let won: Vec<bool> = std::thread::scope(|t| { let l: Vec<_> = (0..6u8).map(|i| { let m = m.clone(); t.spawn(move || { let mut s = setup(2, 0, 100, 4, i as u64 / 2); s.minutes = 40; s.players[0].ai = 10; if i % 2 > 0 { s.players[0].start = 1; s.players[1].start = 0; } let mut w = World::new(s, m); while w.winner == NONE && w.tick < 60000 { w.step(&[]); } w.winner == 0 }) }).collect(); l.into_iter().map(|h| h.join().unwrap()).collect() }); assert!(won.iter().filter(|w| **w).count() > 3, "{won:?}");
}
#[test] fn recrutement_libre() {
    let mut s = setup(3, 0, 200, 0, 5); for p in &mut s.players[..2] { p.army = RECRUIT; } s.players[2] = PSetup { ai: 5, ..s.players[1].clone() }; s.players[2].start = 2; let mut m = flat(); m.starts.push((6400, 2000)); let mut w = World::new(s, m); let [total, max] = budget(200);
    let worth = |w: &World, p: u8| w.units.iter().filter(|u| u.alive && u.owner == p).map(|u| unit(u.kind).points() * 840 / unit(u.kind).squad).sum::<i32>() / 840; let count = |w: &World, p: u8, k: u8| w.units.iter().filter(|u| u.alive && u.owner == p && u.kind == k).count();
    assert!(w.begun == 0 && w.players[0].pop == 0 && w.players[0].points == total, "déploiement imposé"); let c = w.start_of(0); assert!(w.seen(0, c.0, c.1) && !w.seen(0, 108 * M, 64 * M), "zone visible sans troupe"); assert!(w.players[2].pop > 150 && w.players[2].pop <= max && worth(&w, 2) + w.players[2].points == total, "l'IA recrute");
    w.apply(0, Cmd::Recruit { kind: k::HTANK, n: 3 }); w.apply(0, Cmd::Recruit { kind: k::RIFLE, n: 2 }); w.apply(0, Cmd::Recruit { kind: 99, n: 1 }); assert_eq!((count(&w, 0, k::HTANK), count(&w, 0, k::RIFLE)), (3, 16)); assert_eq!(worth(&w, 0) + w.players[0].points, total);
    let l: Vec<_> = w.units.iter().filter(|u| u.alive && u.owner == 0 && u.kind == k::HTANK).map(|u| (u.id, u.x, u.y)).collect(); assert!((0..3).all(|i| (0..i).all(|j| dist(l[i].1, l[i].2, l[j].1, l[j].2) > 3 * M)), "chars rangés sans se chevaucher");
    w.apply(1, Cmd::Dismiss { units: vec![l[0].0] }); assert_eq!(count(&w, 0, k::HTANK), 3, "renvoi par un autre joueur"); w.apply(0, Cmd::Dismiss { units: vec![l[0].0, l[0].0] }); assert_eq!(count(&w, 0, k::HTANK), 2); assert_eq!(worth(&w, 0) + w.players[0].points, total);
    // Camion chargé puis renvoyé : les passagers restent ; escouade renvoyée depuis un camion.
    w.apply(0, Cmd::Recruit { kind: k::TRUCK, n: 1 }); let id = |w: &World, k: u8| w.units.iter().find(|u| u.alive && u.owner == 0 && u.kind == k).unwrap().id; let (t, r) = (id(&w, k::TRUCK), id(&w, k::RIFLE)); let sq: Vec<u32> = { let q = w.get(r).unwrap().squad; w.units.iter().filter(|u| u.alive && u.squad == q).map(|u| u.id).collect() };
    let board = |w: &mut World, sq: &[u32], t: u32| { w.apply(0, Cmd::Order { units: sq.to_vec(), k: Ok_::Board, x: 0, y: 0, id: t, queue: false, form: 0, face: None }); run(w, 200); assert_eq!(w.get(t).unwrap().cargo.len(), 8); }; board(&mut w, &sq, t);
    w.apply(0, Cmd::Dismiss { units: vec![t] }); assert!(w.get(t).is_none() && sq.iter().all(|&i| w.get(i).unwrap().in_u == 0)); w.apply(0, Cmd::Recruit { kind: k::TRUCK, n: 1 }); let t = id(&w, k::TRUCK); board(&mut w, &sq, t); w.apply(0, Cmd::Dismiss { units: vec![r] }); assert!(w.get(t).unwrap().cargo.is_empty() && count(&w, 0, k::RIFLE) == 8); assert_eq!(worth(&w, 0) + w.players[0].points, total);
    // Mines posées : plus de remboursement. Effectif et points plafonnés.
    w.apply(0, Cmd::Recruit { kind: k::SAPPER, n: 1 }); let s = id(&w, k::SAPPER); let q = w.get(s).unwrap().clone(); w.apply(0, Cmd::Order { units: vec![s], k: Ok_::Mine, x: q.x, y: q.y, id: 0, queue: false, form: 0, face: None }); run(&mut w, 200); assert!(!w.mines.is_empty()); w.apply(0, Cmd::Dismiss { units: vec![s] }); assert!(w.get(s).is_some(), "mines gratuites");
    for _ in 0..9 { w.apply(0, Cmd::Recruit { kind: k::RIFLE, n: 20 }); } assert!(w.players[0].pop <= max && w.players[0].pop > max - 8); let mut c = World::restore(&w.save()).unwrap(); assert_eq!(c.players[0].points, w.players[0].points); c.apply(0, Cmd::Muster { army: 2 }); assert_eq!(c.players[0].made as i32, c.players[0].pop);
    // Joueur 1 prêt sans recrue : armée équilibrée d'office. Ensuite, plus rien ne se recrute.
    for p in 0..2 { w.apply(p, Cmd::Ready { on: true }); } w.step(&[]); assert!(w.begun > 0 && w.players[1].pop > 150 && w.players[1].points < total / 20); let n = w.players[0].pop; for c in [Cmd::Recruit { kind: 0, n: 1 }, Cmd::Muster { army: 0 }, Cmd::Dismiss { units: vec![id(&w, k::RIFLE)] }] { w.apply(0, c); } assert_eq!(w.players[0].pop, n); run(&mut w, 100); assert_eq!(w.winner, NONE);
    let mut w = World::new(setup(2, 0, 100, 0, 5), flat()); let p = w.players[0].pop; w.begun = 0; w.apply(0, Cmd::Recruit { kind: 0, n: 1 }); assert_eq!(w.players[0].pop, p, "armée fixe");
}
/// Une ligne de murs nord-sud à x = 64 m, de `rows` assises.
fn walled(rows: u8) -> World { let mut m = flat(); for i in 0..63 { sim::edit::Put { k: o::WALL as i32, x: 6450, y: 200 + i * 200, rot: 0, v: 0, w: rows as u32 - 1 }.add(&mut m); } World::new(Setup { fog: false, ..setup(2, 0, 0, 0, 5) }, m) }
#[test] fn murs_empiles() {
    let pass = |w: &mut World, cl| { w.nav.flows.clear(); let t = w.tick; w.nav.reachable(cl, 50 * M, 64 * M, 80 * M, 64 * M, t) };
    for (rows, foot, track, eye) in [(1, true, true, true), (2, false, true, false), (4, false, true, false), (5, false, false, false)] { let mut w = walled(rows); assert_eq!((pass(&mut w, 0), pass(&mut w, 3), w.los(60 * M, 64 * M, 150, 70 * M, 64 * M, 150, [0; 2])), (foot, track, eye), "{rows} assises"); }
    // le haut tombe sans la base, puis une brèche rend le passage et la vue
    let mut w = walled(4); let i = w.props.iter().position(|p| p.y == cm(6400)).unwrap(); let p = w.props[i].clone(); w.explode(p.x, p.y, 320, cm(150), 200, 100, 0, 0); assert!(w.props[i].hp > 0 && w.props[i].rows().count() < 3, "{:?}", w.props[i]);
    for _ in 0..6 { w.explode(p.x, p.y, 20, cm(260), 400, 100, 0, 0); } assert!(w.props[i].hp == 0 && w.props[i].rows().count() == 0 && pass(&mut w, 0) && w.los(60 * M, 64 * M, 150, 70 * M, 64 * M, 150, [0; 2]));
    let mut w = walled(2); let t = w.squad(k::TANK, 0, 54 * M, 64 * M, 16384); far(&mut w, 0); far(&mut w, 1); go(&mut w, &t, Ok_::Move, 76, 64, 0); run(&mut w, 700); assert!(w.get(t[0]).unwrap().x > 70 * M && w.props.iter().any(|p| p.hp == 0), "char arrêté"); assert_eq!(World::restore(&w.save()).unwrap().hash(), w.hash());
}
#[test] fn construction_au_degre() {
    let mut s = setup(2, 1, 0, 0, 5); s.res = [9000, 9000]; let mut w = World::new(s, flat()); w.step(&[]); let h = w.buildings.iter().find(|b| b.owner == 0).unwrap().clone(); let rot = 6007; // 33°
    let (x, y) = (0..64u16).map(|a| polar(a * 1024, 20 * M)).map(|d| (h.x + d.0, h.y + d.1)).find(|p| w.can_place(1, p.0, p.1, rot, 0)).expect("place"); w.apply(0, Cmd::Build { def: 1, x, y, rot }); let b = w.buildings.last().unwrap().clone(); assert!(b.rot == rot && (b.x, b.y) == (x, y));
    let (dx, dy) = polar(rot + 16384, b.area().hx * 2 + 4 * M); let p = w.snug(1, x + dx, y + dy, rot, 0); assert!(w.can_place(1, p.0, p.1, rot, 0)); assert!((dist(x, y, p.0, p.1) - b.area().hx * 2 - 2 * M).abs() < 40, "2 m de passage : {}", dist(x, y, p.0, p.1));
    for _ in 0..3000 { w.step(&[]); } let id = b.id; let g = w.squad(k::RIFLE, 0, b.exit(300).0, b.exit(300).1, 0); w.order(&g, Ok_::Garrison, b.x, b.y, id, false, 0, None); run(&mut w, 200); assert!(!w.buildings[id as usize - 1].inside.is_empty() || w.buildings[id as usize - 1].cap() == 0, "garnison");
}
#[test] fn nouveautes_carte_et_editeur() {
    use sim::{edit::Put, look::{At, Edit, Span}};
    let mut m = flat();
    // Largeur de bâtiment de 1 à 4 et persistance RTSMAP5
    for dep in 1..=4u32 {
        assert!(Put { k: o::HOUSE as i32, x: (20 + dep as i32 * 22) * 100, y: 3000, rot: 0, v: 4 | 2 << 4 | dep << 16, w: 0 }.add(&mut m), "dep {dep}");
    }
    // Église avec et sans clocher
    let n0 = m.objs.len();
    assert!(Put { k: o::NAVE as i32, x: 3000, y: 6000, rot: 0, v: 5 | 2 << 4 | (1 << 20), w: 0 }.add(&mut m));
    assert_eq!(m.objs.len(), n0 + 2, "église avec clocher");
    let n1 = m.objs.len();
    assert!(Put { k: o::NAVE as i32, x: 6000, y: 6000, rot: 0, v: 5 | 2 << 4, w: 0 }.add(&mut m));
    assert_eq!(m.objs.len(), n1 + 1, "église sans clocher");
    // Écriteau libre
    let h = m.objs[0].clone();
    assert!(m.restyle(&h, At { side: 0, f: 0, i: 0 }, Span::Storey, Edit::Text("BOULANGERIE".into())));
    // Route avec signalisation horizontale et trottoir
    assert!(sim::edit::road(&mut m, 0, 3.0, true, 4, &[(15.0, 90.0), (50.0, 90.0), (80.0, 95.0)]));
    // Nouvelles essences d'arbres (51..=55)
    for k in 51..=55 { assert!(Put { k, x: (20 + (k - 51) * 8) * 100, y: 11000, rot: 0, v: 0, w: 0 }.add(&mut m), "arbre {k}"); }
    // Eau, roue à eau + collage d'un bâtiment moulin/scierie + éléments de port
    for y in 0..128 { for x in 90..118 { m.ground[y * 128 + x] = g::DEEP; for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { m.height[(y + b) * 129 + x + a] = (WATER - 170) as i16; } } }
    assert!(Put { k: o::WHEEL as i32, x: 9200, y: 5000, rot: 0, v: 0, w: 0 }.add(&mut m));
    let snug = Put { k: o::FACTORY as i32, x: 8700, y: 5000, rot: 0, v: 4 | 2 << 4, w: 0 }.snug(&m);
    assert!((snug.x, snug.y) != (8700, 5000) && dist(snug.x, snug.y, 9200, 5000) < 850, "collage sur roue : {},{}", snug.x, snug.y);
    assert!(Put { k: o::QUAY as i32, x: 9100, y: 7500, rot: 0, v: 0, w: 0 }.add(&mut m));
    assert!(Put { k: o::BARGE as i32, x: 10200, y: 7500, rot: 0, v: 0, w: 0 }.add(&mut m));
    assert!(Put { k: o::LIGHTHOUSE as i32, x: 8700, y: 7500, rot: 0, v: 0, w: 0 }.add(&mut m));
    let bytes = m.to_bytes(); assert_eq!(&bytes[..8], b"RTSMAP5\0");
    let m2 = MapData::from_bytes(&bytes).expect("relecture RTSMAP5");
    assert_eq!(m2.roads[0].mark, 4);
    assert_eq!(m2.look(&m2.objs[0]).faces[&(0, 0)].text, "BOULANGERIE");
    let w = World::bare(m2);
    for dep in 1..=4u8 { assert_eq!(w.buildings[dep as usize - 1].dep, dep); }
    assert!(w.trees.iter().any(|t| t.k == 9));
}
#[test] fn unites_fluviales_et_aeriennes() {
    let mut m = flat();
    for y in 0..128 { for x in 50..78 { m.ground[y * 128 + x] = g::DEEP; for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { m.height[(y + b) * 129 + x + a] = (WATER - 170) as i16; } } }
    m.objs.push(Obj { k: o::BRIDGE, x: 6400, y: 6400, rot: 0, v: 7, w: 0 });
    let mut s = setup(2, 1, 0, 0, 7); s.fog = false; s.res = [9000, 9000];
    let mut w = World::new(s, m);
    for u in &mut w.units { if u.owner == 1 { u.mute = true; } }
    assert!(w.has_water());
    // Un bateau passe sous un pont permanent mais ne sort pas de l'eau
    assert!(w.nav.reachable(4, 64 * M, 30 * M, 64 * M, 95 * M, 1));
    assert!(!w.nav.free(4, 30 * M, 64 * M));
    let boat = w.squad(k::BOAT, 0, 53 * M, 40 * M, 0)[0];
    let inf = w.squad(k::RIFLE, 0, 44 * M, 40 * M, 0);
    w.order(&inf, Ok_::Board, 0, 0, boat, false, 0, None); run(&mut w, 350);
    assert_eq!(w.get(boat).unwrap().cargo.len(), 8, "embarquement fluvial");
    w.order(&[boat], Ok_::Unload, 74 * M, 84 * M, 0, false, 0, None); run(&mut w, 900);
    assert!(w.get(boat).unwrap().cargo.is_empty() && inf.iter().all(|i| w.get(*i).unwrap().x > 76 * M), "débarquement rive est");
    // Combat aérien : un chasseur intercepte et abat un avion de reconnaissance
    let f = w.squad(k::FIGHTER, 0, 20 * M, 20 * M, 16384)[0];
    let rec = w.squad(k::RECON, 1, 95 * M, 20 * M, 0)[0];
    w.units[(rec & 0xffff) as usize].hp = 180;
    w.order(&[f], Ok_::Attack, 95 * M, 20 * M, rec, false, 0, None); run(&mut w, 900);
    assert!(w.get(rec).is_none(), "chasseur abat l'avion de reconnaissance");
    // Chantier naval et aérodrome
    let sy = (20..108).map(|y| (42 * M, y * M)).find(|&(x, y)| w.can_place(5, x, y, 0, 0)).expect("place chantier naval");
    let af = (20..40).map(|x| (x * M, 95 * M)).find(|&(x, y)| w.can_place(6, x, y, 0, 0)).expect("place aérodrome");
    let nb = w.buildings.len();
    w.apply(0, Cmd::Build { def: 5, x: sy.0, y: sy.1, rot: 0 });
    w.apply(0, Cmd::Build { def: 6, x: af.0, y: af.1, rot: 0 });
    assert_eq!(w.buildings.len(), nb + 2, "chantier naval et aérodrome posés");
}
#[test] fn modes_siege_ctf_assaut_vagues() {
    let m = generate(&official()[0]);
    for mode in [MODE_SIEGE, MODE_CTF, MODE_ASSAULT, MODE_WAVES] {
        let mut s = setup(2, mode, 100, 5, 11 + mode as u64);
        s.minutes = 15;
        let mut a = World::new(s.clone(), m.clone());
        let mut b = World::new(s, m.clone());
        for _ in 0..500 { a.step(&[]); b.step(&[]); }
        assert_eq!(a.hash(), b.hash(), "déterminisme mode {mode}");
        let bytes = a.save();
        let mut c = World::restore(&bytes).expect("restore");
        let mut d = World::restore(&bytes).expect("restore 2");
        assert_eq!(c.hash(), a.hash(), "sauvegarde mode {mode}");
        run(&mut c, 40); run(&mut d, 40);
        assert_eq!(c.hash(), d.hash(), "reprise mode {mode}");
        match mode {
            MODE_SIEGE => assert!(a.mode_end > 0),
            MODE_CTF => assert_eq!(a.ctf_flags.len(), 2),
            MODE_ASSAULT => assert!(!a.assault_order.is_empty()),
            MODE_WAVES => { run(&mut a, 200); assert!(a.wave >= 1, "première vague lancée"); }
            _ => {}
        }
    }
}
#[test] fn equilibre_formations_et_magie() {
    let r = rules();
    let rifle = &r.units[k::RIFLE as usize];
    let sniper = &r.units[k::SNIPER as usize];
    assert!(sniper.w[0].dmg >= rifle.hp, "sniper oneshot un fantassin ({} < {})", sniper.w[0].dmg, rifle.hp);
    assert!(sim::magic::MAGIC_POWERS.len() >= 50, "au moins 50 pouvoirs magiques");
    // Formations distinctes : ligne plus large que colonne, carré équilibré, coin en V
    let mut w = arena();
    let sq = w.squad(k::RIFLE, 0, 30 * M, 60 * M, 0);
    let spread = |w: &mut World, form: u8| -> (i64, i64) {
        w.order(&sq, Ok_::Move, 80 * M, 60 * M, 0, false, form, None);
        let xs: Vec<i64> = sq.iter().filter_map(|&id| w.get(id).and_then(|u| u.q.first()).map(|o| o.x as i64)).collect();
        let ys: Vec<i64> = sq.iter().filter_map(|&id| w.get(id).and_then(|u| u.q.first()).map(|o| o.y as i64)).collect();
        (xs.iter().max().unwrap() - xs.iter().min().unwrap(), ys.iter().max().unwrap() - ys.iter().min().unwrap())
    };
    let (dx_line, dy_line) = spread(&mut w, 1);
    let (dx_col, dy_col) = spread(&mut w, 2);
    let (dx_wedge, dy_wedge) = spread(&mut w, 3);
    assert!(dy_line > dy_col, "ligne plus large que colonne (dy_line={dy_line}, dy_col={dy_col})");
    assert!(dx_col > dx_line, "colonne plus profonde que ligne (dx_col={dx_col}, dx_line={dx_line})");
    assert!(dx_wedge > 0 && dy_wedge > 0, "formation en coin étalée en X et Y");
    // Format ouvert d'unité personnalisée + pouvoir magique
    let js_ok = r#"{"format":"escarmouche-unit-v1","id":"test_mage","name":{"fr":"Mage","en":"Mage"},"weapon1":"rifle_std","weapon2":"frag_grenade","stats":{"hp":260,"speed":320},"magic":{"id":"fireball"}}"#;
    let u_ok = sim::rules::parse_custom_unit(js_ok).expect("parse escarmouche-unit-v1");
    assert_eq!(u_ok.magic, "fireball");
    assert_eq!(u_ok.hp, 260);
    assert_eq!(u_ok.w.len(), 2);
    assert_eq!(sim::magic::SECRET_CODE, "ARCANA1914");
}


#[test]
fn survie_jusqu_a_la_derniere_unite() {
    for (mode, kind) in [(MODE_FIXED, k::RIFLE), (MODE_FIXED, k::TRUCK), (MODE_RES, k::TRUCK), (MODE_CTF, k::TRUCK), (MODE_SIEGE, k::RIFLE)] {
        let mut w = arena();
        w.setup.mode = mode;
        w.squad(kind, 0, 20 * M, 64 * M, 0);
        w.squad(k::RIFLE, 1, 108 * M, 64 * M, 0);
        w.players[0].made = 1000;
        for _ in 0..60 { w.step(&[]); }
        if mode == MODE_SIEGE {
            assert_eq!(w.winner, 1, "QG absent");
            continue;
        }
        assert!(w.players[0].alive, "survivants de type {kind}, mode {mode}");
        assert_eq!(w.winner, NONE);
        for u in &mut w.units { if u.owner == 0 { u.alive = false; } }
        for _ in 0..20 { w.step(&[]); }
        assert!(!w.players[0].alive);
        assert_eq!(w.winner, 1);
    }
}

#[test]
fn poseurs_de_pont_selon_le_terrain() {
    let count = |w: &World, p| w.units.iter().filter(|u| u.alive && u.owner == p && u.kind == k::BRIDGER).count();
    let mut setup = setup(2, MODE_FIXED, 200, 0, 5);
    for army in 0..RECRUIT {
        setup.players[0].army = army;
        assert_eq!(count(&World::new(setup.clone(), flat()), 0), 0);
    }
    assert!(count(&World::with_deployment(setup.clone(), flat(), true), 0) > 0);
    for (width, length, expected) in [(8, 8, false), (30, 128, false), (8, 128, true), (20, 128, true)] {
        let mut m = flat();
        for y in 0..length { for x in 50..50 + width { m.ground[y * 128 + x] = g::DEEP; } }
        let w = World::new(setup.clone(), m);
        assert_eq!(count(&w, 0) > 0, expected, "{width} × {length}");
    }
    let mut basin = flat();
    basin.height.fill(500);
    for y in 40..86 { for x in 60..70 { basin.height[y * 129 + x] = 200; } }
    assert!(basin.fill_basin(64, 64));
    assert_eq!(count(&World::new(setup.clone(), basin), 0), 0);
    for p in &mut setup.players { p.army = RECRUIT; }
    setup.players[1].ai = 5;
    let mut w = World::new(setup.clone(), flat());
    assert_eq!(count(&w, 1), 0);
    w.apply(0, Cmd::Muster { army: 0 });
    assert_eq!(count(&w, 0), 0);
    let mut manual = World::new(setup.clone(), flat());
    manual.apply(0, Cmd::Recruit { kind: k::BRIDGER, n: 1 });
    assert_eq!(count(&manual, 0), 1);
    let mut m = flat();
    m.ground[60 * 128..68 * 128].fill(g::FORD);
    let mut w = World::restore(&World::new(setup, m).save()).unwrap();
    w.apply(0, Cmd::Muster { army: 0 });
    assert!(count(&w, 0) > 0);
}

#[test]
fn crateres_impacts_repetes() {
    let x = 64 * M;
    let centre = 64 * 129 + 64;
    let mut m = flat();
    m.height.fill(500);
    m.objs.push(Obj { k: o::CRATER, x: 3200, y: 3200, rot: 0, v: 20, w: 0 });
    let mut w = World::new(setup(2, MODE_FIXED, 0, 0, 5), m);
    assert_eq!(w.height[32 * 129 + 32], 330, "cratère de la carte inchangé");
    for legacy in [false, true] {
        w.legacy_craters = legacy;
        for r in [cm(250), cm(300), cm(600), cm(1200)] {
            w.height.fill(500);
            w.ev.clear();
            for _ in 0..10 {
                w.explode(x, x, w.z(x, x), r, 100, 50, 0, 0);
            }
            let radius = if legacy { r * 2 / 3 } else { r * 2 / 3 * 85 / 100 };
            assert!(w.ev.iter().any(|e| matches!(e, Ev::Boom { r: value, .. } if *value == r)));
            assert!(w.ev.iter().any(|e| matches!(e, Ev::Crater { r: value, .. } if *value == radius)));
            assert_eq!(500 - w.height[centre], if legacy { 170 } else { 136 });
        }
    }
    let mut w = arena();
    w.height[centre] = -95;
    w.explode(x, x, -95, cm(300), 100, 50, 0, 0);
    assert_eq!(w.height[centre], -95, "tranchée préservée");
}
