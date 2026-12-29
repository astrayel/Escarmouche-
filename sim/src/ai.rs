//! IA adverse : évaluation, économie, regroupement, assauts. Déterministe, exécutée sur chaque poste.
use crate::{fx::*, rules::*, world::*};
/// mem : 0 phase, 1 tick du dernier assaut, 2 cible x, 3 cible y, 4 compteur, 5 défense
pub fn think(w: &mut World, p: u8) {
    let s = skill(w.players[p as usize].ai); let period = s.period; if (w.tick + p as u32 * 13) % period != 0 { return; }
    let me = &w.players[p as usize]; let team = me.team; let mut out: Vec<Cmd> = vec![];
    let mine: Vec<&Unit> = w.units.iter().filter(|u| u.alive && u.owner == p && u.in_u == 0 && !u.rout).collect(); if mine.is_empty() && !w.has_econ() { return; }
    let foes: Vec<&Unit> = w.units.iter().filter(|u| u.alive && w.foe(p, u.owner) && w.spots(team, u)).collect();
    let st = w.start_of(p); let home = w.buildings.iter().find(|b| b.owner == p && b.def == 0 && !b.down).map(|b| (b.x, b.y)).unwrap_or(st);
    let clock = w.tick / period; let ord = |units: Vec<u32>, k: Ok_, x: i32, y: i32, id: u32| Cmd::Order { units, k, x, y, id, queue: false, form: 0, face: None };
    // Mode Vagues : l'IA ennemie pousse directement vers la base des défenseurs.
    if w.setup.mode == MODE_WAVES && team != 0 {
        let tgt = w.buildings.iter().find(|b| !b.down && b.owner != NONE && w.team(b.owner) == 0).map(|b| (b.x, b.y)).unwrap_or_else(|| w.start_of(0));
        let idle_ids: Vec<u32> = mine.iter().filter(|u| u.q.is_empty() && u.tgt == 0).map(|u| u.id).collect();
        if !idle_ids.is_empty() { out.push(ord(idle_ids, Ok_::AMove, tgt.0, tgt.1, 0)); }
        w.ai_cmds.extend(out.into_iter().map(|c| (p, c))); return;
    }
    if w.has_econ() { economy(w, p, s, home, &mine, &mut out); } let mine: Vec<&Unit> = mine.into_iter().filter(|u| u.squad % 10 >= s.lazy).collect();
    let idle = |u: &&&Unit| u.q.is_empty() && u.tgt == 0 && u.in_b == 0; let fighter = |u: &&&Unit| !unit(u.kind).w.is_empty() && u.kind != k::SAPPER; let by = |s: u32| -> Vec<u32> { mine.iter().filter(|u| u.squad == s).map(|u| u.id).collect() }; let mut used: Vec<u32> = vec![];
    let worth = |u: &Unit| { let d = unit(u.kind); d.points() * 100 / d.squad };
    // Mode CTF : ramener le drapeau capturé, récupérer le nôtre, lancer des raids sur le drapeau ennemi.
    if w.setup.mode == MODE_CTF {
        if let Some(own) = w.ctf_flags.iter().find(|f| f.team == team) {
            if let Some(ef) = w.ctf_flags.iter().find(|f| f.team != team && f.carrier != 0 && w.get(f.carrier).is_some_and(|u| u.owner == p)) {
                out.push(ord(vec![ef.carrier], Ok_::Move, own.home_x, own.home_y, 0));
                if let Some(u) = w.get(ef.carrier) { used.push(u.squad); }
            }
            if own.carrier != 0 || own.x != own.home_x || own.y != own.home_y {
                let near: Vec<u32> = mine.iter().filter(fighter).filter(|u| !used.contains(&u.squad) && !unit(u.kind).class.boat()).take(16).map(|u| u.id).collect();
                if !near.is_empty() { out.push(ord(near, Ok_::AMove, own.x, own.y, 0)); }
            }
            if let Some(ef) = w.ctf_flags.iter().find(|f| f.team != team && f.carrier == 0) {
                if let Some(l) = mine.iter().filter(idle).filter(|u| !used.contains(&u.squad) && !unit(u.kind).class.craft()).min_by_key(|u| d2(u.x, u.y, ef.x, ef.y)) {
                    used.push(l.squad); out.push(ord(by(l.squad), Ok_::AMove, ef.x, ef.y, 0));
                }
            }
        }
    }
    // Mode Assaut : concentrer l'effort sur le secteur actif.
    if w.setup.mode == MODE_ASSAULT {
        if let Some(&zi) = w.assault_order.get(w.assault_stage as usize) {
            let z = &w.zones[zi as usize];
            let squad_ids: Vec<u32> = mine.iter().filter(fighter).filter(idle).filter(|u| !used.contains(&u.squad) && d2(u.x, u.y, z.x, z.y) > (18 * M as i64).pow(2)).map(|u| u.id).collect();
            if !squad_ids.is_empty() { out.push(ord(squad_ids, Ok_::AMove, z.x, z.y, 0)); }
        }
    }
    // Aviation : éclaireurs patrouillent, chasseurs interceptent les aéronefs ennemis, bombardiers frappent les concentrations.
    for u in mine.iter().filter(|u| unit(u.kind).class.air() && u.q.is_empty()) {
        if u.kind == k::FIGHTER {
            if let Some(ea) = foes.iter().filter(|f| unit(f.kind).class.air()).min_by_key(|f| d2(f.x, f.y, u.x, u.y)) {
                out.push(ord(vec![u.id], Ok_::Attack, ea.x, ea.y, ea.id)); continue;
            }
        }
        if let Some(f) = foes.iter().min_by_key(|f| d2(f.x, f.y, u.x, u.y)) {
            out.push(ord(vec![u.id], Ok_::AMove, f.x, f.y, 0));
        } else if clock % 3 == 0 {
            let (tx, ty) = (0..w.players.len() as u8).find(|&q| w.foe(p, q) && w.players[q as usize].alive).map_or((w.w * M / 2, w.h * M / 2), |q| w.start_of(q));
            out.push(ord(vec![u.id], Ok_::Patrol, tx, ty, 0));
        }
    }
    // Barrage : mortiers et canons visent le groupe le plus dense à leur portée.
    if s.barrage > 0 { for u in mine.iter().filter(|u| matches!(u.kind, k::MORTAR | k::GUN | k::MONITOR) && u.q.first().is_none_or(|o| o.k == Ok_::Attack)) { let mut b = (0, 0); let r = World::reach(u) * 95 / 100; w.near(u.x, u.y, r, |_, t, d| if w.team(t.owner) != team && w.spots(team, t) && !t.moving && w.weapon_for(u, t, isqrt(d) as i32).is_some() && (unit(u.kind).w[0].arc || w.sees(u, t)) { let mut v = 0; w.near(t.x, t.y, 5 * M, |_, q, _| if w.team(q.owner) == team { v -= 2 * worth(q); } else { v += worth(q) * (100 - w.cover_of(q) / 2) / 100; }); if (v, t.id) > b { b = (v, t.id); } }); if b.0 >= s.barrage * 100 { if u.tgt != b.1 { out.push(ord(vec![u.id], Ok_::Attack, 0, 0, b.1)); } } else if !u.q.is_empty() { out.push(Cmd::Stop { units: vec![u.id] }); } } }
    // Antichars et chars : la cible la plus rentable, sans quitter la position.
    if s.hunt { for u in mine.iter().filter(|u| matches!(u.kind, k::ATGUN | k::TANK | k::HTANK | k::LTANK | k::GUNBOAT) && u.tgt != 0) { let reach = World::reach(u) * 95 / 100; let mut l = vec![]; w.near(u.x, u.y, reach, |_, t, d| if w.team(t.owner) != team && w.spots(team, t) { if let Some(i) = w.weapon_for(u, t, isqrt(d) as i32) { let (a, dt) = (&unit(u.kind).w[i], unit(t.kind)); let dmg = if a.pen >= dt.armor { a.dmg } else { a.dmg * a.pen / dt.armor.max(1) / 2 }.min(t.hp); l.push((-(worth(t) as i64 * dmg as i64 * 100 / dt.hp as i64 * if t.hp <= dmg { 2 } else { 1 }), d, t.id)); } }); l.sort_unstable(); if let Some(a) = l.iter().take(8).find(|a| w.sees(u, w.get(a.2).unwrap())) { if a.2 != u.tgt { let to = u.q.iter().find(|o| o.k == Ok_::AMove).copied(); out.push(ord(vec![u.id], Ok_::Attack, 0, 0, a.2)); if let Some(o) = to { out.push(Cmd::Order { units: vec![u.id], k: Ok_::AMove, x: o.gx, y: o.gy, id: 0, queue: true, form: 0, face: None }); } } } } }
    // Repli défensif : ennemi près de la base.
    let threat = foes.iter().filter(|f| d2(f.x, f.y, home.0, home.1) < (45 * M as i64).pow(2)).min_by_key(|f| (d2(f.x, f.y, home.0, home.1), f.id));
    if let Some(t) = threat { let v: Vec<u32> = mine.iter().filter(fighter).filter(|u| u.tgt == 0 && d2(u.x, u.y, home.0, home.1) < (80 * M as i64).pow(2)).map(|u| u.id).collect(); if !v.is_empty() && clock % 3 == 0 { out.push(ord(v, Ok_::AMove, t.x, t.y, 0)); } }
    // Zones : une escouade libre par zone non tenue (hors Siège défenseur et Assaut).
    let mut zs: Vec<(i64, i32, i32)> = if matches!(w.setup.mode, MODE_ASSAULT | MODE_SIEGE) { vec![] } else { w.zones.iter().filter(|z| z.team != team || z.prog < 100).map(|z| (d2(z.x, z.y, home.0, home.1), z.x, z.y)).collect() }; zs.sort_unstable();
    for &(_, x, y) in zs.iter().take(s.zones) { if mine.iter().any(|u| u.q.first().is_some_and(|o| d2(o.gx, o.gy, x, y) < (6 * M as i64).pow(2)) || d2(u.x, u.y, x, y) < (8 * M as i64).pow(2) && !unit(u.kind).w.is_empty()) { continue; }
        if let Some(l) = mine.iter().filter(idle).filter(|u| !used.contains(&u.squad) && (unit(u.kind).class == Class::Horse || unit(u.kind).class == Class::Foot && matches!(u.kind, k::RIFLE | k::SMG | k::SABRE | k::GRENADIER))).min_by_key(|u| (d2(u.x, u.y, x, y) / if unit(u.kind).class == Class::Horse { 4 } else { 1 }, u.id)) { let s = l.squad; used.push(s); out.push(ord(by(s), Ok_::AMove, x, y, 0)); } }
    // Garnisons : fusils-mitrailleurs et snipers dans les maisons proches de l'axe.
    if clock % 4 == 1 { if let Some(l) = mine.iter().filter(idle).find(|u| matches!(u.kind, k::SNIPER | k::LMG | k::HMG) && !used.contains(&u.squad)) { if let Some(b) = w.buildings.iter().filter(|b| b.def == 255 && !b.down && b.owner == 255 && b.cap() > 3 && b.shape != 3 && d2(b.x, b.y, l.x, l.y) < (60 * M as i64).pow(2)).min_by_key(|b| (d2(b.x, b.y, l.x, l.y), b.id)) { let s = l.squad; used.push(s); out.push(ord(by(s), Ok_::Garrison, b.x, b.y, b.id)); } } }
    // Relève périodique des garnisons, sinon les fins de partie se figent.
    if clock % 32 == 31 { let v: Vec<u32> = mine.iter().filter(|u| u.in_b != 0 && u.tgt == 0).map(|u| u.id).collect(); if let (false, Some(z)) = (v.is_empty(), w.zones.iter().filter(|z| z.team != team).min_by_key(|z| (d2(z.x, z.y, home.0, home.1), z.x))) { out.push(ord(v, Ok_::AMove, z.x, z.y, 0)); } }
    // Point tenu le plus avancé : tranchées, barbelés et sacs de sable face à l'ennemi.
    let foe = (0..w.players.len() as u8).filter(|&q| w.foe(p, q) && w.players[q as usize].alive).map(|q| w.start_of(q)).min_by_key(|q| d2(q.0, q.1, home.0, home.1)).unwrap_or((w.w * M / 2, w.h * M / 2)); let front = w.zones.iter().filter(|z| z.team == team).max_by_key(|z| (d2(z.x, z.y, home.0, home.1), z.x)).map(|z| (z.x, z.y)).or_else(|| (w.setup.mode == MODE_SIEGE && team == 0).then_some(home));
    if let (true, Some((fx, fy))) = (s.dig > 0, front) { let h = heading(foe.0 - fx, foe.1 - fy);
        if clock % 5 == 3 { if let Some(u) = mine.iter().filter(idle).find(|u| unit(u.kind).class == Class::Foot && unit(u.kind).squad > 3 && !used.contains(&u.squad) && w.cover_of(u) < 50 && d2(u.x, u.y, fx, fy) < (24 * M as i64).pow(2)) { used.push(u.squad); let a = h.wrapping_add((u.squad as u16 % 5).wrapping_sub(2).wrapping_mul(5000)); let (dx, dy) = polar(a, 9 * M); out.push(Cmd::Order { units: by(u.squad), k: Ok_::Dig, x: fx + dx, y: fy + dy, id: 0, queue: false, form: 1, face: Some(a) }); } }
        if (me.kit > 0 || w.has_econ() && me.res[0] > 4000) && clock % 2 == 0 { let n = w.tick.wrapping_mul(2654435761) >> 16; let a = h.wrapping_add((n % 7) as u16 * 3300).wrapping_sub(9900); let wire = n / 7 % 3 > 0; let (dx, dy) = polar(a, if wire { 17 } else { 7 } * M); out.push(Cmd::Defense { k: !wire as u8, x: fx + dx, y: fy + dy, rot: a }); } }
    // Retranchement sur place des escouades au repos.
    let mut dug: Vec<u32> = vec![]; for u in mine.iter().filter(idle).filter(|u| unit(u.kind).class == Class::Foot && unit(u.kind).squad > 1 && u.still > 60 && w.cover_of(u) < 60 && d2(u.x, u.y, home.0, home.1) > (15 * M as i64).pow(2)) { if dug.len() + 1 >= s.dig { break; } if used.contains(&u.squad) || dug.contains(&u.squad) { continue; } dug.push(u.squad); out.push(Cmd::Order { units: by(u.squad), k: Ok_::Dig, x: u.x, y: u.y, id: 0, queue: false, form: 1, face: Some(heading(foe.0 - u.x, foe.1 - u.y)) }); } used.extend(dug);
    // Travées détruites remises en état.
    if s.tactics && clock % 9 == 4 { if let (Some(s), Some(b)) = (mine.iter().filter(idle).find(|u| u.kind == k::SAPPER && !used.contains(&u.squad)), w.bridges.iter().filter(|b| !b.temp && b.spans.iter().any(|s| *s <= 0)).min_by_key(|b| (d2(b.x, b.y, home.0, home.1), b.x))) { used.push(s.squad); out.push(ord(by(s.squad), Ok_::Bridge, b.x, b.y, 0)); } }
    // Camions : une escouade à pied, déposée en retrait du premier point à prendre.
    if clock % 3 == 1 { for t in mine.iter().filter(|u| u.kind == k::TRUCK && u.q.is_empty()) { if !t.cargo.is_empty() { let z = zs.last().map_or(foe, |z| (z.1, z.2)); let l = dist(t.x, t.y, z.0, z.1); let (dx, dy) = polar(heading(t.x - z.0, t.y - z.1), (22 * M).min(l)); out.push(ord(vec![t.id], Ok_::Unload, z.0 + dx, z.1 + dy, 0)); }
        else if d2(t.x, t.y, home.0, home.1) > (70 * M as i64).pow(2) { out.push(ord(vec![t.id], Ok_::Move, home.0, home.1, 0)); }
        else if let Some(l) = mine.iter().filter(idle).filter(|u| matches!(u.kind, k::RIFLE | k::SMG | k::GRENADIER | k::LMG) && !used.contains(&u.squad) && d2(u.x, u.y, t.x, t.y) < (30 * M as i64).pow(2)).min_by_key(|u| (d2(u.x, u.y, t.x, t.y), u.id)) { used.push(l.squad); out.push(ord(by(l.squad), Ok_::Board, t.x, t.y, t.id)); } } }
    // Mines devant la zone la plus avancée.
    if s.tactics && clock % 6 == 2 { if let (Some(s), Some(z)) = (mine.iter().filter(idle).find(|u| u.kind == k::SAPPER && u.mines > 0), w.zones.iter().filter(|z| z.team == team).max_by_key(|z| d2(z.x, z.y, home.0, home.1))) { let n = w.tick.wrapping_mul(2654435761) >> 16; let (dx, dy) = polar(n as u16, 11 * M); out.push(ord(vec![s.id], Ok_::Mine, z.x + dx, z.y + dy, 0)); } }
    // Maisons piégées sur le chemin de l'ennemi.
    if s.tactics && clock % 12 == 7 { if let Some(s) = mine.iter().filter(idle).find(|u| u.kind == k::SAPPER && u.mines > 1) { if let Some(b) = w.buildings.iter().filter(|b| b.def == 255 && !b.down && b.inside.is_empty() && b.cap() > 5 && d2(b.x, b.y, s.x, s.y) < (70 * M as i64).pow(2) && w.charges.iter().all(|c| c.b != b.id)).min_by_key(|b| (d2(b.x, b.y, s.x, s.y), b.id)) { out.push(ord(vec![s.id], Ok_::Charge, b.x, b.y, b.id)); } } }
    let mut launched = false;
    // En Siège côté défenseur, ne pas dégarnir la citadelle.
    let hold_home = w.setup.mode == MODE_SIEGE && team == 0 || w.setup.mode == MODE_WAVES && team == 0;
    // Assaut : masse critique d'unités libres vers la cible la plus rentable.
    let free: Vec<&&Unit> = mine.iter().filter(fighter).filter(idle).filter(|u| !used.contains(&u.squad) && !unit(u.kind).class.air()).collect(); let need = if !w.has_econ() { (mine.len() / s.split).max(3) } else { s.need.min(w.setup.size as usize / 3) }; let last = me.mem[1] as u32;
    // Armée fixe : assauts par moitiés d'armée, l'autre moitié tient le terrain.
    let wave = me.mem[4] as u32; let half = w.setup.mode == MODE_FIXED && mine.len() > 60; let free: Vec<&&Unit> = free.into_iter().filter(|u| !half || (u.squad + wave) % 2 == 0).collect(); let need = if half { need / 2 } else { need };
    if !hold_home && w.tick > w.begun + 1200 && (free.len() >= need && w.tick > (if half { last } else { 0 }) + 20 * s.wait || !free.is_empty() && w.tick > last + 20 * s.rest) {
        let (cx, cy) = { let n = free.len() as i64; ((free.iter().map(|u| u.x as i64).sum::<i64>() / n) as i32, (free.iter().map(|u| u.y as i64).sum::<i64>() / n) as i32) }; let mut t: Vec<(i64, i32, i32, u32)> = vec![];
        for f in foes.iter().step_by(foes.len() / 60 + 1) { t.push((d2(f.x, f.y, cx, cy) / 1024, f.x, f.y, 0)); }
        for b in &w.buildings { if b.def != 255 && !b.down && w.foe(p, b.owner) { let prio = if w.setup.mode == MODE_SIEGE && b.def == 0 { 4 } else if b.def == 0 { 1 } else { 2 }; t.push((d2(b.x, b.y, cx, cy) / 1024 / prio, b.x, b.y, b.id)); } }
        if t.is_empty() { for (i, _s) in w.setup.players.iter().enumerate() { if w.foe(p, i as u8) && w.players[i].alive { let q = w.start_of(i as u8); t.push((d2(q.0, q.1, cx, cy) / 1024, q.0, q.1, 0)); } }
            if w.setup.mode == MODE_FIXED && clock % 3 != 0 { let n = w.tick.wrapping_mul(2654435761); t = vec![(0, (n >> 8) as i32 % (w.w * M), (n >> 4) as i32 % (w.h * M), 0)]; for q in &mut t { q.1 = q.1.abs(); q.2 = q.2.abs(); } } }
        t.sort_unstable(); if let Some(&(_, x, y, b)) = t.first() {
            let (mut fast, mut gun, mut rest, mut back, mut far) = (vec![], vec![], vec![], vec![], vec![]); for u in &free { match u.kind { k::CAV_SABRE | k::CAV_RIFLE | k::SIDECAR => fast.push(u.id), k::MORTAR | k::GUN if s.siege => far.push(u.id), k::MORTAR | k::GUN | k::ATGUN | k::HMG | k::FLAK | k::SNIPER | k::MEDIC | k::OFFICER => back.push(u.id), k::TANK | k::HTANK | k::GRENADIER | k::GUNBOAT | k::MONITOR if b != 0 => gun.push(u.id), _ => rest.push(u.id) } }
            if !rest.is_empty() { out.push(ord(rest, Ok_::AMove, x, y, 0)); } if !gun.is_empty() { out.push(ord(gun, Ok_::AttackB, x, y, b)); }
            // Appuis : en retrait, à portée de l'objectif.
            for (v, r) in [(back, 32), (far, 80)] { if !v.is_empty() { let h = heading(cx - x, cy - y); let (dx, dy) = polar(h, (r * M).min(dist(cx, cy, x, y))); out.push(ord(v, Ok_::AMove, x + dx, y + dy, 0)); } }
            if !fast.is_empty() { let h = heading(x - cx, y - cy).wrapping_add(if clock % 2 == 0 { 13000 } else { 52536 }); let (dx, dy) = if s.flank { polar(h, 26 * M) } else { (0, 0) }; let (fx, fy) = ((x + dx).clamp(2 * M, w.w * M - 2 * M), (y + dy).clamp(2 * M, w.h * M - 2 * M)); out.push(ord(fast.clone(), Ok_::AMove, fx, fy, 0)); if s.flank { out.push(Cmd::Order { units: fast, k: Ok_::AMove, x, y, id: 0, queue: true, form: 0, face: None }); } }
            // Écran devant l'objectif, à mi-tir de mortier.
            if s.smoke { if let Some(m) = mine.iter().find(|u| u.kind == k::MORTAR && u.smk > 0 && u.tgt == 0 && dist(u.x, u.y, x, y) < 100 * M) { let (dx, dy) = polar(heading(cx - x, cy - y), 14 * M); out.push(ord(vec![m.id], Ok_::Smoke, x + dx, y + dy, 0)); } }
            launched = true;
        } }
    // Aviation sur concentration.
    let me = &w.players[p as usize]; let ready = w.tick >= me.air_at && (!w.has_econ() && me.air_left > 0 || w.has_econ() && me.res[0] > 3500 && me.res[1] > 1300);
    // Passe de bombes : l'axe et le point qui détruisent le plus de valeur sur 48 m de long, position anticipée comprise.
    if s.raid > 0 && ready { let lead = rules().airstrike.delay as i32 + 12; let mut l: Vec<(i32, i32, i32)> = vec![]; for u in w.units.iter().filter(|u| u.alive && u.in_u == 0 && !unit(u.kind).class.air()) { let own = w.team(u.owner) == team; if !own && !w.spots(team, u) { continue; } let d = unit(u.kind); let v = worth(u) * u.hp.min(330) / d.hp * if u.in_b != 0 { 1 } else { 2 } / 2; let (dx, dy) = if u.moving { polar(u.dir, cm(d.speed) / 20 * lead * 6 / 10) } else { (0, 0) }; l.push((u.x + dx, u.y + dy, if own { -2 * v } else { v })); }
        let c: Vec<_> = l.iter().filter(|a| a.2 > 0).collect(); let floor = 100 * if w.has_econ() { let c = rules().airstrike.cost; s.raid.max(c[0] + c[1] * 2) } else { s.raid }; let mut best = (floor, 0, 0, 0u16); for a in c.iter().step_by(c.len() / 40 + 1) { let near: Vec<_> = l.iter().map(|q| (q.0 - a.0, q.1 - a.1, q.2)).filter(|q| q.0.abs() < 28 * M && q.1.abs() < 28 * M).collect(); for i in 0..8u16 { let h = i * 4096; let (dx, dy) = polar(h, 1024); let v: i32 = near.iter().filter(|q| { let along = (q.0 as i64 * dx as i64 + q.1 as i64 * dy as i64) / 1024; let side = (q.0 as i64 * dy as i64 - q.1 as i64 * dx as i64) / 1024; along.abs() < 24 * M as i64 && side.abs() < 5 * M as i64 }).map(|q| q.2).sum(); if v > best.0 { best = (v, a.0, a.1, h); } } }
        if best.0 > floor { out.push(Cmd::Air { x: best.1, y: best.2, dir: best.3 }); } }
    if launched { let t = w.tick as i32; let m = &mut w.players[p as usize].mem; m[1] = t; m[4] += 1; }
    // Franchissement : pont roulant si l'ennemi est inaccessible aux chars.
    if clock % 8 == 3 { if let Some((u, x, y)) = w.units.iter().find(|u| u.alive && u.owner == p && u.kind == k::BRIDGER && u.mines != 99 && u.q.is_empty()).map(|u| (u.id, u.x, u.y)) { let e = w.setup.players.iter().enumerate().find(|(i, _)| w.foe(p, *i as u8)).map(|(i, _)| w.start_of(i as u8)); if let Some(e) = e { let (ex, ey) = w.nav.snap(3, e.0, e.1); if !w.nav.reachable(3, x, y, ex, ey, w.tick) { let n = dist(x, y, ex, ey) / M; for i in 2..n { let (qx, qy) = (x + (ex - x) / n * i, y + (ey - y) / n * i); if w.cell(qx, qy).is_some_and(|c| w.map.ground[c] == crate::map::g::DEEP) { out.push(ord(vec![u], Ok_::Bridge, qx, qy, 0)); break; } } } } } }
    w.ai_cmds.extend(out.into_iter().map(|c| (p, c)));
}
fn economy(w: &World, p: u8, s: &Skill, home: (i32, i32), mine: &[&Unit], out: &mut Vec<Cmd>) {
    let me = &w.players[p as usize]; let own: Vec<_> = w.buildings.iter().filter(|b| b.owner == p && b.def != 255 && !b.down).collect(); let count = |d: u8| own.iter().filter(|b| b.def == d).count(); let mut res = w.funds(p); let r = rules();
    let mut plan: Vec<(u8, usize)> = vec![(0, 1), (1, 1), (3, 1), (2, 1), (6, 1)];
    if w.has_water() { plan.push((5, 1)); }
    plan.extend([(1, 2), (3, 2)]);
    let want = plan.into_iter().take(s.works + 2).find(|(d, n)| count(*d) < *n);
    let saving = want.is_some_and(|(d, _)| { let c = r.buildings[d as usize].cost; if res[0] >= c[0] * 10 && res[1] >= c[1] * 10 { let n = w.tick / 30; let center = if d == 5 { w.water_spot(p, home.0, home.1).unwrap_or(home) } else { home }; for i in 0..24u32 { let a = ((n + i).wrapping_mul(40503) & 0xffff) as u16; let (dx, dy) = polar(a, (if d == 5 { 6 } else { 14 } + (i % 5) as i32 * 5) * M); let (x, y, rot) = (center.0 + dx, center.1 + dy, (i % 2) as u16 * 16384); if w.can_place(d, x, y, rot, p) { out.push(Cmd::Build { def: d, x, y, rot }); return true; } } false } else { count(1) > 0 && mine.len() > s.thrift && w.tick % 1200 < 700 } }); if saving { return; }
    let n = |k: u8| mine.iter().filter(|u| u.kind == k).count() as i32 / unit(k).squad.max(1); let mix = [(k::RIFLE, 6), (k::SMG, 3), (k::LMG, 2), (k::GRENADIER, 3), (k::TANK, 4), (k::ACAR, 2), (k::CAV_RIFLE, 2), (k::CAV_SABRE, 1), (k::SNIPER, 1), (k::SAPPER, 1), (k::HMG, 2), (k::MORTAR, 2), (k::FLAMER, 1), (k::OFFICER, 1), (k::MEDIC, 1), (k::ATGUN, 2), (k::GUN, 1), (k::LTANK, 3), (k::HTANK, 1), (k::SIDECAR, 1), (k::FLAK, 1), (k::BOAT, 1), (k::GUNBOAT, 2), (k::MONITOR, 1), (k::RECON, 1), (k::FIGHTER, 2), (k::BOMBER, 1)];
    for b in &own { if b.done < b.need || !b.queue.is_empty() { continue; } let k = mix.iter().filter(|(k, _)| r.buildings[b.def as usize].id == unit(*k).at).min_by_key(|(k, q)| (n(*k) * 100 / q, *k)); if let Some((k, _)) = k { let c = unit(*k).cost; if res[0] >= c[0] * 10 && res[1] >= c[1] * 10 && me.pop + unit(*k).squad <= me.popmax { res[0] -= c[0] * 10; res[1] -= c[1] * 10; out.push(Cmd::Produce { b: b.id, kind: *k }); } } }
}
