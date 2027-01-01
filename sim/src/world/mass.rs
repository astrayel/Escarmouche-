//! Batailles déterministes communes aux mesures CPU et aux vues Godot.
use super::*;

pub const LEVELS: [usize; 4] = [5000, 10000, 20000, 50000];
pub const CASES: [&str; 3] = ["plaine", "pont", "front"];
pub const CENTER: i32 = 384;
pub const MID: i32 = 192;

pub fn scenario(case: &str, count: usize, seed: u64) -> Option<World> {
    if !CASES.contains(&case) || !(2..=50000).contains(&count) || count % 2 != 0 {
        return None;
    }
    let mut m = MapData::blank(case, CENTER * 2, MID * 2);
    m.starts = vec![(12000, MID * 100), (64800, MID * 100)];
    if case == "pont" {
        for y in 0..m.h {
            for x in CENTER-6..CENTER+6 {
                m.ground[(y*m.w+x) as usize] = g::DEEP;
                m.height[(y*(m.w+1)+x) as usize] = -350;
            }
        }
        m.objs.push(Obj { k: o::BRIDGE, x: CENTER*100, y: MID*100, rot: 0, v: 5, w: 0 });
    }
    let setup = Setup {
        players: (0..2).map(|p| PSetup {
            name: format!("Camp {}",p+1), team:p, ai:0, color:p, army:0, start:p
        }).collect(),
        mode: DRILL, size:0, fog:true, res:[0,0], seed, minutes:0, deploy:false, share:0
    };
    let mut w = World::new(setup,m);
    // 200 hommes de front, profondeur croissante. Aucun changement de densité par palier.
    let width = (count/2).min(200) as i32;
    for p in 0..2 {
        let sign = if p == 0 { 1 } else { -1 };
        let dir = if p == 0 { 16384 } else { 49152 };
        let gap = match case { "front" => 16, "pont" if p == 0 => 10, _ => 120 };
        for i in 0..(count/2) as i32 {
            if i % 8 == 0 { w.next_squad += 1; }
            let x = CENTER*M - sign*(gap*M + i/width*3*M/2);
            let y = MID*M + (2*(i%width)-width+1)*3*M/4;
            let id = w.spawn(k::RIFLE,p,w.next_squad-1,x,y,dir);
            let goal = match case {
                "plaine" => Some((x+sign*80*M,y)),
                "pont" if p == 0 => Some(((CENTER+60)*M, MID*M)),
                _ => None,
            };
            if let Some((gx,gy)) = goal {
                w.get_mut(id)?.q.push(Order { k:Ok_::Move, x:gx,y:gy,gx,gy,id:0 });
            }
        }
    }
    w.index();
    w.vision();
    w.ev.clear();
    Some(w)
}

pub fn crossed(w: &World) -> usize {
    w.units.iter().filter(|u| u.alive && u.owner == 0 && u.x > (CENTER+10)*M).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limites_et_effectifs() {
        assert!(scenario("front", 50002, 1).is_none());
        assert!(scenario("front", 51, 1).is_none());
        assert!(scenario("absent", 5000, 1).is_none());
        let w = scenario("plaine", 50000, 42).unwrap();
        assert_eq!(w.players[0].pop, 25000);
        assert_eq!(w.players[1].pop, 25000);
        for (i,u) in w.units.iter().enumerate() {
            assert_eq!(u.id & 0xffff, i as u32);
            assert!(w.nav.free(0,u.x,u.y));
        }
    }

    #[test]
    fn repetition_et_passage() {
        for case in CASES {
            let mut a = scenario(case,400,42).unwrap();
            let mut b = World::restore(&a.save()).unwrap();
            let initial = a.units[0].x;
            for _ in 0..200 {
                a.step(&[]);
                b.step_observed(&[], |_| {});
                assert_eq!(a.hash(), b.hash(), "{case} pas {}",a.tick);
            }
            match case {
                "plaine" => assert!(a.units[0].x > initial+10*M),
                "pont" => assert!(crossed(&a)>0),
                _ => assert!(a.units.iter().any(|u| u.fire>0)),
            }
        }
    }
}
