//! Chaque leçon se termine en jouant sa solution, avec plusieurs graines. `BAVARD=20` joue 20 graines et détaille la durée des consignes.
use sim::{drill::*, fx::TPS, rules::*, world::*};
const LIMIT: u32 = 100 * TPS; // par consigne
fn play(k: u8, part: usize, seed: u64, solve: bool) -> Result<Vec<u32>, String> {
    let (mut w, mut d) = Drill::open(k, part, seed).unwrap(); let mut t = vec![]; let mut from = 0;
    for _ in 0..20 + seed * 37 % 200 { w.step(&[]); d.poll(&mut w); } // le temps de lire
    if solve { for c in d.solve(&w) { w.apply(0, c); } }
    while d.step().is_some() {
        w.step(&[]); if w.tick % 3 == 0 && d.poll(&mut w) { t.push((w.tick - from) / TPS); from = w.tick; if d.fail { return Err(format!("troupes perdues, consigne {}", d.step + 1)); } if solve { for c in d.solve(&w) { w.apply(0, c); } } }
        if w.tick - from > LIMIT { return Err(format!("consigne {} sans fin : {}", d.step + 1, d.step().unwrap().ok)); }
    }
    assert_eq!(w.winner, NONE); Ok(t)
}
#[test] fn solutions() {
    let n = std::env::var("BAVARD").map_or(4, |n| n.parse().unwrap()); let loud = n > 4; let next = std::sync::atomic::AtomicUsize::new(0);
    let all: Vec<_> = (0..k::N as u8).flat_map(|k| (0..lessons()[k as usize].parts.len()).map(move |p| (k, p))).collect();
    let work = || { let mut bad = vec![]; while let Some(&(k, p)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
        let id = &unit(k).id; let r: Vec<_> = (0..n).map(|s| play(k, p, s, true)).collect(); let e: Vec<_> = r.iter().filter_map(|r| r.as_ref().err()).collect();
        if loud { println!("{id} {} : {} échecs {:?} ; durées {:?}", p + 1, e.len(), e.first(), r.iter().filter_map(|r| r.as_ref().ok()).take(4).collect::<Vec<_>>()); }
        if !e.is_empty() { bad.push(format!("{id} {} : {}", p + 1, e[0])); }
    } bad };
    let bad: Vec<_> = std::thread::scope(|s| (0..std::thread::available_parallelism().map_or(1, |n| n.get())).map(|_| s.spawn(work)).collect::<Vec<_>>().into_iter().flat_map(|h| h.join().unwrap()).collect());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
#[test] fn textes() {
    assert_eq!(lessons().iter().map(|l| l.unit.as_str()).collect::<Vec<_>>(), rules().units.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(), "une leçon par unité, dans l'ordre des règles");
    for l in lessons() { for s in l.parts.iter().flat_map(|p| p.steps.iter().map(|s| &s.text).chain([&p.title])).chain(&l.plus).chain(&l.minus).flatten() { assert!(!s.is_empty() && !s.replace("{k_", "").contains('{'), "{} : {s}", l.unit); } }
}
