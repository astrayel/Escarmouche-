//! Attribution des départs d’une nouvelle partie. Le numéro de place sert aussi
//! aux ordres réseau, on permute donc les coordonnées de la copie de la carte.
use super::{PSetup, SLOTS};
use std::cmp::Reverse;

const PAIRS: usize = SLOTS * (SLOTS - 1) / 2;
type Distances = [[i64; SLOTS]; SLOTS];
type Score = ([i64; PAIRS], Reverse<i64>, Reverse<usize>);

fn score(distances: &Distances, players: &[PSetup], order: &[usize]) -> Score {
    let mut enemies = [0; PAIRS];
    let mut count = 0;
    let mut allies = 0;
    let mut changes = 0;
    for (i, p) in players.iter().enumerate() {
        let slot = p.start as usize;
        changes += usize::from(order[slot] != slot);
        for q in &players[..i] {
            let d = distances[order[slot]][order[q.start as usize]];
            if p.team == q.team {
                allies += d;
            } else {
                enemies[count] = d;
                count += 1;
            }
        }
    }
    // Maximiser la plus petite distance adverse, puis la suivante, etc.
    // À égalité, rapprocher les alliés puis conserver les places d’origine.
    enemies[..count].sort_unstable();
    (enemies, Reverse(allies), Reverse(changes))
}

pub(super) fn distribute(points: &mut [(i32, i32)], players: &[PSetup]) {
    if points.len() > SLOTS || players.len() < 2 || players.len() > points.len() {
        return;
    }
    let mut slots = Vec::new();
    for p in players {
        let i = p.start as usize;
        if i >= points.len() || slots.contains(&i) {
            return;
        }
        slots.push(i);
    }
    // Au plus 8! possibilités. Les places libres restent candidates, même
    // quand les joueurs occupent des lignes non consécutives du salon.
    fn visit(order: &mut [usize], slots: &[usize], depth: usize, evaluate: &mut impl FnMut(&[usize])) {
        if depth == slots.len() {
            evaluate(order);
            return;
        }
        let slot = slots[depth];
        for i in 0..order.len() {
            if !slots[..depth].contains(&i) {
                order.swap(slot, i);
                visit(order, slots, depth + 1, evaluate);
                order.swap(slot, i);
            }
        }
    }
    // Les arrondis au centimètre de la génération ne doivent pas départager
    // deux configurations symétriques avant de comparer les autres distances.
    let mut distances = [[0; SLOTS]; SLOTS];
    for (i, &(x, y)) in points.iter().enumerate() {
        for (j, &(a, b)) in points[..i].iter().enumerate() {
            let d2 = (i64::from(x) - i64::from(a)).pow(2) + (i64::from(y) - i64::from(b)).pow(2);
            let metres = (sim::fx::isqrt(d2) + 50) / 100;
            distances[i][j] = metres;
            distances[j][i] = metres;
        }
    }
    let mut order: Vec<_> = (0..points.len()).collect();
    let mut best = points.to_vec();
    let mut current = score(&distances, players, &order);
    visit(&mut order, &slots, 0, &mut |candidate| {
        let value = score(&distances, players, candidate);
        if value > current {
            current = value;
            for (p, &index) in best.iter_mut().zip(candidate) {
                *p = points[index];
            }
        }
    });
    points.copy_from_slice(&best);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Session};
    use sim::map::MapData;

    fn player(start: u8, team: u8) -> PSetup {
        PSetup { name: String::new(), team, ai: 0, color: start, army: 0, start }
    }

    #[test]
    fn duel_sur_huit_places() {
        let mut m = MapData::blank("Plaine", 128, 128);
        m.starts = vec![(2000, 2000), (6400, 2000), (10800, 2000), (10800, 6400),
                        (10800, 10800), (6400, 10800), (2000, 10800), (2000, 6400)];
        let mut s = Session::solo("A");
        s.set_map(m);
        s.edit(|l| l.slots[1].kind = Kind::Ai);
        assert_eq!(s.start(5), 0);
        let starts = &s.map.as_ref().unwrap().starts;
        assert_eq!(&starts[..2], &[(2000, 2000), (10800, 10800)]);
        assert_eq!(s.player(), 0);
        assert_eq!(s.setup.unwrap().players[1].start, 1);
    }

    #[test]
    fn quatre_camps_et_places_vides() {
        let mut points = [(0, 0), (5000, 0), (10000, 0), (10000, 5000), (10000, 10000), (5000, 10000), (0, 10000), (0, 5000)];
        let original = points;
        let players = [player(0, 0), player(1, 1), player(3, 2), player(7, 3)];
        distribute(&mut points, &players);
        for p in &players {
            let (x, y) = points[p.start as usize];
            assert!(x != 5000 && y != 5000);
        }
        let once = points;
        distribute(&mut points, &players);
        assert_eq!(once, points);
        assert!(original.iter().all(|p| points.contains(p)));
    }

    #[test]
    fn deux_equipes_entrelacees() {
        let mut points = [(0, 0), (0, 5000), (10000, 5000), (10000, 0)];
        distribute(&mut points, &[player(0, 0), player(1, 1), player(2, 0), player(3, 1)]);
        assert_eq!(points[0].0, points[2].0);
        assert_eq!(points[1].0, points[3].0);
        assert_ne!(points[0].0, points[1].0);
    }
}
