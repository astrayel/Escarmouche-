//! IA adverse : évaluation, économie, regroupement, assauts. Déterministe, exécutée sur chaque poste.
use crate::{fx::*, rules::*, world::*};
/// mem : 0 phase, 1 tick du dernier assaut, 2 cible x, 3 cible y, 4 compteur, 5 défense
pub fn think(w: &mut World, p: u8) {
    let lvl = w.players[p as usize].ai as i32; let period = [0, 90, 50, 30][lvl.min(3) as usize]; if (w.tick + p as u32 * 13) % period != 0 { return; }
    let me = &w.players[p as usize]; let team = me.team; let mut out: Vec<Cmd> = vec![];
    let mine: Vec<&Unit> = w.units.iter().filter(|u| u.alive && u.owner == p && u.in_u == 0).collect(); if mine.is_empty() && w.setup.mode == 0 { return; }
    let foes: Vec<&Unit> = w.units.iter().filter(|u| u.alive && w.foe(p, u.owner) && w.seen(team, u.x, u.y)).collect(); let crowd = |x: i32, y: i32, r: i32| { let (mut a, mut b) = (0i64, 0i64); w.near(x, y, r * M, |_, u, _| if w.team(u.owner) == team { a += 1 } else { b += 1 }); (a, b) };
    let st = w.start_of(p); let home = w.buildings.iter().find(|b| b.owner == p && b.def == 0 && !b.down).map(|b| (b.x, b.y)).unwrap_or(st);
    let clock = w.tick / period; let ord = |units: Vec<u32>, k: Ok_, x: i32, y: i32, id: u32| Cmd::Order { units, k, x, y, id, queue: false, form: 0, face: None };
    if w.setup.mode == 1 { economy(w, p, lvl, home, &mine, &mut out); }
    let idle = |u: &&&Unit| u.q.is_empty() && u.tgt == 0 && u.in_b == 0; let fighter = |u: &&&Unit| !unit(u.kind).w.is_empty() && u.kind != k::SAPPER;
    // Repli défensif : ennemi près de la base.
    let threat = foes.iter().filter(|f| d2(f.x, f.y, home.0, home.1) < (45 * M as i64).pow(2)).min_by_key(|f| (d2(f.x, f.y, home.0, home.1), f.id));
    if let Some(t) = threat { let v: Vec<u32> = mine.iter().filter(fighter).filter(|u| u.tgt == 0 && d2(u.x, u.y, home.0, home.1) < (80 * M as i64).pow(2)).map(|u| u.id).collect(); if !v.is_empty() && clock % 3 == 0 { out.push(ord(v, Ok_::AMove, t.x, t.y, 0)); } }
    // Zones : une escouade libre par zone non tenue.
    let mut used: Vec<u32> = vec![]; let mut zs: Vec<(i64, i32, i32)> = w.zones.iter().filter(|z| z.team != team || z.prog < 100).map(|z| (d2(z.x, z.y, home.0, home.1), z.x, z.y)).collect(); zs.sort_unstable();
    for &(_, x, y) in zs.iter().take(1 + lvl as usize * 2) { if mine.iter().any(|u| u.q.first().is_some_and(|o| d2(o.gx, o.gy, x, y) < (6 * M as i64).pow(2)) || d2(u.x, u.y, x, y) < (8 * M as i64).pow(2) && !unit(u.kind).w.is_empty()) { continue; }
        if let Some(l) = mine.iter().filter(idle).filter(|u| !used.contains(&u.squad) && (unit(u.kind).class == Class::Horse || unit(u.kind).class == Class::Foot && matches!(u.kind, k::RIFLE | k::SMG | k::SABRE | k::GRENADIER))).min_by_key(|u| (d2(u.x, u.y, x, y) / if unit(u.kind).class == Class::Horse { 4 } else { 1 }, u.id)) { let s = l.squad; used.push(s); out.push(ord(mine.iter().filter(|u| u.squad == s).map(|u| u.id).collect(), Ok_::AMove, x, y, 0)); } }
    // Garnisons : fusils-mitrailleurs et snipers dans les maisons proches de l'axe.
    if clock % 4 == 1 { if let Some(l) = mine.iter().filter(idle).find(|u| matches!(u.kind, k::SNIPER | k::LMG | k::HMG) && !used.contains(&u.squad)) { if let Some(b) = w.buildings.iter().filter(|b| b.def == 255 && !b.down && b.owner == 255 && b.cap() > 3 && b.shape != 3 && d2(b.x, b.y, l.x, l.y) < (60 * M as i64).pow(2)).min_by_key(|b| (d2(b.x, b.y, l.x, l.y), b.id)) { let s = l.squad; used.push(s); out.push(ord(mine.iter().filter(|u| u.squad == s).map(|u| u.id).collect(), Ok_::Garrison, b.x, b.y, b.id)); } } }
    // Relève périodique des garnisons, sinon les fins de partie se figent.
    if clock % 32 == 31 { let v: Vec<u32> = mine.iter().filter(|u| u.in_b != 0 && u.tgt == 0).map(|u| u.id).collect(); if let (false, Some(z)) = (v.is_empty(), w.zones.iter().filter(|z| z.team != team).min_by_key(|z| (d2(z.x, z.y, home.0, home.1), z.x))) { out.push(ord(v, Ok_::AMove, z.x, z.y, 0)); } }
    // Mines devant la zone la plus avancée.
    if lvl > 1 && clock % 6 == 2 { if let (Some(s), Some(z)) = (mine.iter().filter(idle).find(|u| u.kind == k::SAPPER && u.mines > 0), w.zones.iter().filter(|z| z.team == team).max_by_key(|z| d2(z.x, z.y, home.0, home.1))) { let n = w.tick.wrapping_mul(2654435761) >> 16; let (dx, dy) = polar(n as u16, 11 * M); out.push(ord(vec![s.id], Ok_::Mine, z.x + dx, z.y + dy, 0)); } }
    // Maisons piégées sur le chemin de l'ennemi.
    if lvl > 1 && clock % 12 == 7 { if let Some(s) = mine.iter().filter(idle).find(|u| u.kind == k::SAPPER && u.mines > 1) { if let Some(b) = w.buildings.iter().filter(|b| b.def == 255 && !b.down && b.inside.is_empty() && b.cap() > 5 && d2(b.x, b.y, s.x, s.y) < (70 * M as i64).pow(2) && w.charges.iter().all(|c| c.b != b.id)).min_by_key(|b| (d2(b.x, b.y, s.x, s.y), b.id)) { out.push(ord(vec![s.id], Ok_::Charge, b.x, b.y, b.id)); } } }
    let mut launched = false;
    // Assaut : masse critique d'unités libres vers la cible la plus rentable.
    let free: Vec<&&Unit> = mine.iter().filter(fighter).filter(idle).filter(|u| !used.contains(&u.squad)).collect(); let need = if w.setup.mode == 0 { (mine.len() / [1, 5, 4, 3][lvl as usize]).max(3) } else { [99, 26, 34, 40][lvl as usize].min(w.setup.size as usize / 3) }; let last = me.mem[1] as u32;
    // Armée fixe : assauts par moitiés d'armée, l'autre moitié tient le terrain.
    let wave = me.mem[4] as u32; let half = w.setup.mode == 0 && mine.len() > 60; let free: Vec<&&Unit> = free.into_iter().filter(|u| !half || (u.squad + wave) % 2 == 0).collect(); let need = if half { need / 2 } else { need };
    if w.tick > w.begun + 1200 && (free.len() >= need && w.tick > (if half { last } else { 0 }) + 20 * [0, 80, 60, 50][lvl as usize] || !free.is_empty() && w.tick > last + 20 * [0, 160, 110, 85][lvl as usize]) {
        let (cx, cy) = { let n = free.len() as i64; ((free.iter().map(|u| u.x as i64).sum::<i64>() / n) as i32, (free.iter().map(|u| u.y as i64).sum::<i64>() / n) as i32) }; let mut t: Vec<(i64, i32, i32, u32)> = vec![];
        for f in foes.iter().step_by(foes.len() / 60 + 1) { let near = crowd(f.x, f.y, 14).1; t.push((d2(f.x, f.y, cx, cy) / 1024 + near * [0, 0, 20000, 60000][lvl as usize], f.x, f.y, 0)); }
        for b in &w.buildings { if b.def != 255 && !b.down && w.foe(p, b.owner) { t.push((d2(b.x, b.y, cx, cy) / 1024 / if b.def == 0 { 1 } else { 2 }, b.x, b.y, b.id)); } }
        if t.is_empty() { for (i, s) in w.setup.players.iter().enumerate() { if w.foe(p, i as u8) && w.players[i].alive { let q = w.start_of(i as u8); let _ = s; t.push((d2(q.0, q.1, cx, cy) / 1024, q.0, q.1, 0)); } }
            if w.setup.mode == 0 && clock % 3 != 0 { let n = w.tick.wrapping_mul(2654435761); t = vec![(0, (n >> 8) as i32 % (w.w * M), (n >> 4) as i32 % (w.h * M), 0)]; for q in &mut t { q.1 = q.1.abs(); q.2 = q.2.abs(); } } }
        t.sort_unstable(); if let Some(&(_, x, y, b)) = t.first() {
            let (mut fast, mut gun, mut rest, mut back) = (vec![], vec![], vec![], vec![]); for u in &free { match u.kind { k::CAV_SABRE | k::CAV_RIFLE | k::SIDECAR => fast.push(u.id), k::MORTAR | k::GUN | k::ATGUN | k::HMG | k::SNIPER | k::MEDIC | k::OFFICER => back.push(u.id), k::TANK | k::HTANK | k::GRENADIER if b != 0 => gun.push(u.id), _ => rest.push(u.id) } }
            if !rest.is_empty() { out.push(ord(rest, Ok_::AMove, x, y, 0)); } if !gun.is_empty() { out.push(ord(gun, Ok_::AttackB, x, y, b)); }
            // Appuis : en retrait, à portée de l'objectif.
            if !back.is_empty() { let h = heading(cx - x, cy - y); let (dx, dy) = polar(h, (32 * M).min(dist(cx, cy, x, y))); out.push(ord(back, Ok_::AMove, x + dx, y + dy, 0)); }
            if !fast.is_empty() { let h = heading(x - cx, y - cy).wrapping_add(if clock % 2 == 0 { 13000 } else { 52536 }); let (dx, dy) = if lvl > 1 { polar(h, 26 * M) } else { (0, 0) }; let (fx, fy) = ((x + dx).clamp(2 * M, w.w * M - 2 * M), (y + dy).clamp(2 * M, w.h * M - 2 * M)); out.push(ord(fast.clone(), Ok_::AMove, fx, fy, 0)); if lvl > 1 { out.push(Cmd::Order { units: fast, k: Ok_::AMove, x, y, id: 0, queue: true, form: 0, face: None }); } }
            launched = true;
        } }
    // Aviation sur concentration.
    let me = &w.players[p as usize]; if lvl > 1 && w.tick >= me.air_at && (w.setup.mode == 0 && me.air_left > 0 || me.res[0] > 3500 && me.res[1] > 1300) { if let Some((n, f)) = foes.iter().step_by((foes.len() / 60).max(1)).map(|f| (crowd(f.x, f.y, 12).1, f)).max_by_key(|a| (a.0, a.1.id)) { let safe = crowd(f.x, f.y, 16).0; if n >= 12 && safe * 3 < n { out.push(Cmd::Air { x: f.x, y: f.y, dir: f.dir }); } } }
    if launched { let t = w.tick as i32; let m = &mut w.players[p as usize].mem; m[1] = t; m[4] += 1; }
    // Franchissement : pont roulant si l'ennemi est inaccessible aux chars.
    if clock % 8 == 3 { if let Some((u, x, y)) = w.units.iter().find(|u| u.alive && u.owner == p && u.kind == k::BRIDGER && u.mines != 99 && u.q.is_empty()).map(|u| (u.id, u.x, u.y)) { let e = w.setup.players.iter().enumerate().find(|(i, _)| w.foe(p, *i as u8)).map(|(i, _)| w.start_of(i as u8)); if let Some(e) = e { let (ex, ey) = w.nav.snap(3, e.0, e.1); if !w.nav.reachable(3, x, y, ex, ey, w.tick) { let n = dist(x, y, ex, ey) / M; for i in 2..n { let (qx, qy) = (x + (ex - x) / n * i, y + (ey - y) / n * i); if w.cell(qx, qy).is_some_and(|c| w.map.ground[c] == crate::map::g::DEEP) { out.push(ord(vec![u], Ok_::Bridge, qx, qy, 0)); break; } } } } } }
    w.ai_cmds.extend(out.into_iter().map(|c| (p, c)));
}
fn economy(w: &World, p: u8, lvl: i32, home: (i32, i32), mine: &[&Unit], out: &mut Vec<Cmd>) {
    let me = &w.players[p as usize]; let own: Vec<_> = w.buildings.iter().filter(|b| b.owner == p && b.def != 255 && !b.down).collect(); let count = |d: u8| own.iter().filter(|b| b.def == d).count(); let mut res = w.funds(p); let r = rules();
    let want = [(0u8, 1usize), (1, 1), (3, 1), (2, 1), (1, 2), (3, 2)].into_iter().take(if lvl == 1 { 4 } else { 6 }).find(|(d, n)| count(*d) < *n);
    let saving = want.is_some_and(|(d, _)| { let c = r.buildings[d as usize].cost; if res[0] >= c[0] * 10 && res[1] >= c[1] * 10 { let n = w.tick / 30; for i in 0..24u32 { let a = ((n + i).wrapping_mul(40503) & 0xffff) as u16; let (dx, dy) = polar(a, (14 + (i % 5) as i32 * 5) * M); let (x, y, rot) = (home.0 + dx, home.1 + dy, (i % 2) as u8); if w.can_place(d, x, y, rot, p) { out.push(Cmd::Build { def: d, x, y, rot }); return true; } } false } else { count(1) > 0 && mine.len() > 24 * lvl as usize && w.tick % 1200 < 700 } }); if saving { return; }
    let n = |k: u8| mine.iter().filter(|u| u.kind == k).count() as i32 / unit(k).squad.max(1); let mix = [(k::RIFLE, 6), (k::SMG, 3), (k::LMG, 2), (k::GRENADIER, 3), (k::TANK, 4), (k::ACAR, 2), (k::CAV_RIFLE, 2), (k::CAV_SABRE, 1), (k::SNIPER, 1), (k::SAPPER, 1), (k::HMG, 2), (k::MORTAR, 2), (k::FLAMER, 1), (k::OFFICER, 1), (k::MEDIC, 1), (k::ATGUN, 2), (k::GUN, 1), (k::LTANK, 3), (k::HTANK, 1), (k::SIDECAR, 1)];
    for b in &own { if b.done < b.need || b.queue.len() >= if lvl == 3 { 2 } else { 1 } { continue; } let k = mix.iter().filter(|(k, _)| r.buildings[b.def as usize].id == unit(*k).at).min_by_key(|(k, s)| (n(*k) * 100 / s, *k)); if let Some((k, _)) = k { let c = unit(*k).cost; if res[0] >= c[0] * 10 && res[1] >= c[1] * 10 && me.pop + unit(*k).squad <= me.popmax { res[0] -= c[0] * 10; res[1] -= c[1] * 10; out.push(Cmd::Produce { b: b.id, kind: *k }); } } }
}
