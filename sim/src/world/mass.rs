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
        mode: MASS, size:0, fog:true, res:[0,0], seed, minutes:0, deploy:false, share:0
    };
    let mut w = World::new(setup,m);
    for p in 0..2 {
        for i in 0..(count/2) as i32 {
            if i % 8 == 0 { w.next_squad += 1; }
            let slot = initial(case,p,i,(count/2) as i32);
            let id = w.spawn(k::RIFLE,p,w.next_squad-1,slot.x,slot.y,slot.dir);
            set_slot(w.get_mut(id)?,case,slot,i,(count/2) as i32,0);
        }
    }
    w.index();
    w.vision();
    w.ev.clear();
    Some(w)
}

#[derive(Clone, Copy)]
struct Slot { x:i32, y:i32, dir:u16 }

fn initial(case: &str, p: u8, i:i32, n:i32) -> Slot {
    let sign = if p == 0 { 1 } else { -1 };
    let gap = match case { "front" => 16, "pont" if p == 0 => 10, _ => 120 };
    let width = n.min(200);
    Slot {
        x:CENTER*M - sign*(gap*M + i/width*3*M/2),
        y:MID*M + (2*(i%width)-width+1)*3*M/4,
        dir:if p == 0 { 16384 } else { 49152 },
    }
}

fn set_slot(u:&mut Unit, case:&str, s:Slot, i:i32, n:i32, order:i32) {
    u.x=s.x; u.y=s.y; u.px=s.x; u.py=s.y; u.wx=s.x; u.wy=s.y;
    u.dir=s.dir; u.pdir=s.dir; u.tdir=s.dir; u.ptdir=s.dir;
    u.q.clear();
    let (dx,dy) = polar(s.dir,80*M);
    let (k,x,y) = match order {
        1 => (Ok_::AMove,s.x+dx,s.y+dy),
        2 => (Ok_::Move,s.x+dx,s.y+dy),
        3 => (Ok_::Hold,s.x,s.y),
        _ => match case {
        "pont" if u.owner == 0 => {
            let places = initial("front",0,i,n);
            let depth = if n>16000 { cm(65) } else { M };
            (Ok_::Move,(CENTER+96)*M - i/n.min(200)*depth,places.y)
        }
        "plaine" => (Ok_::Move,s.x+dx,s.y+dy),
        _ => return,
        },
    };
    let (x,y) = (x.clamp(2*M,(2*CENTER-2)*M),y.clamp(2*M,(2*MID-2)*M));
    u.q.push(Order { k,x,y,gx:x,gy:y,id:0 });
}

/// Les coordonnées du segment et l’espacement sont en centimètres.
/// Le même rectangle sert à la prévisualisation et à la validation.
pub struct Formation {
    pub size:i32, pub columns:i32, pub rows:i32, pub outline:[(i32,i32);4],
    pub forward:(i32,i32), pub valid:bool,
    kind:u8, order:i32, origin:(i32,i32), tangent:(i32,i32), pitch:i32, length:i32, dir:u16,
}

// Les fantassins du prototype partagent le gabarit et les files du pont.
pub const INFANTRY:[u8;10] = [k::RIFLE,k::SABRE,k::SMG,k::LMG,k::SNIPER,
    k::GRENADIER,k::SAPPER,k::FLAMER,k::OFFICER,k::MEDIC];

// Camp puis 1 à 8 segments (4 coordonnées, pas, inversion, ordre, type, effectif).
// Les tracés simples à sept champs utilisent la répartition uniforme.
pub struct Deployment {
    pub groups: Vec<Formation>,
    pub conflict: bool,
}

impl Deployment {
    pub fn valid(&self) -> bool {
        !self.conflict && self.groups.iter().all(|f| f.valid)
    }
}

pub fn deployment(w:&World, args:&[i32]) -> Option<Deployment> {
    let (&team, segments) = args.split_first()?;
    let stride = if segments.len()%7==0 && segments.len()<=56 {7} else {9};
    let count = segments.len()/stride;
    if w.setup.mode != MASS || w.tick != 0 || !(0..=1).contains(&team)
        || segments.len()%stride != 0 || !(1..=8).contains(&count) { return None; }
    let n = w.units.len()/2;
    let mut groups = Vec::with_capacity(count);
    let mut conflict = false;
    let mut remaining = n;
    for (i,s) in segments.chunks_exact(stride).enumerate() {
        let size = if stride==9 { usize::try_from(s[8]).ok()? }
            else { n/count + usize::from(i < n%count) };
        remaining = remaining.checked_sub(size)?;
        let kind = if stride==9 { u8::try_from(s[7]).ok()? } else { k::RIFLE };
        if !INFANTRY.contains(&kind) || unit(kind).radius != unit(k::RIFLE).radius
            || unit(kind).speed > 440 { return None; }
        let f = formation(w,team,&s[..7],size as i32,kind)?;
        if f.valid && groups.iter().any(|g:&Formation| g.valid && f.intersects(g)) {
            conflict = true;
        }
        groups.push(f);
    }
    (remaining==0).then_some(Deployment { groups, conflict })
}

fn formation(w:&World, team:i32, args:&[i32], n:i32, kind:u8) -> Option<Formation> {
    let &[ax,ay,bx,by,pitch,flip,order] = args else {return None};
    if !(0..=3).contains(&order) || !(80..=300).contains(&pitch) || ![ax,bx].iter().all(|v| (0..=w.w*100).contains(v))
        || ![ay,by].iter().all(|v| (0..=w.h*100).contains(v)) { return None; }
    let (tx,ty) = (bx-ax,by-ay);
    let length = dist(ax,ay,bx,by);
    if length < pitch || n == 0 { return None; }
    let columns = (1 + length/pitch).min(n);
    let rows = (n+columns-1)/columns;
    let sign = if (ty < 0) ^ (team == 1) ^ (flip != 0) { -1 } else { 1 };
    let (fx,fy) = (ty*sign,-tx*sign);
    let mut plan = Formation {
        size:n, columns, rows, outline:[(0,0);4], forward:(fx,fy), valid:false,
        kind, order, origin:((ax+bx)/2,(ay+by)/2),
        tangent:(tx,ty), pitch, length, dir:heading(fx,fy),
    };
    plan.outline = [plan.point(0,0),plan.point(columns-1,0),
        plan.point(columns-1,rows-1),plan.point(0,rows-1)];
    let gap = if w.bridges.is_empty() { 1 } else { 10 };
    plan.valid = plan.outline.iter().all(|&(x,y)| {
        (200..=(w.h-2)*100).contains(&y) && (200..=(w.w-2)*100).contains(&x)
            && if team==0 { x <= (CENTER-gap)*100 } else { x >= (CENTER+gap)*100 }
    });
    Some(plan)
}

impl Formation {
    // Axe séparateur des deux rectangles orientés. Un diamètre de soldat
    // et 2 cm de marge pour les arrondis des coins et des places internes.
    fn intersects(&self, other:&Self) -> bool {
        for (x,y) in [self.tangent,self.forward,other.tangent,other.forward] {
            let interval = |f:&Self| {
                let v = f.outline.map(|(a,b)| i64::from(a)*i64::from(x)+i64::from(b)*i64::from(y));
                (*v.iter().min().unwrap(), *v.iter().max().unwrap())
            };
            let (a,b) = interval(self);
            let (c,d) = interval(other);
            let gap = i64::from(2*unit(k::RIFLE).radius+2)*i64::from(dist(0,0,x,y)+1);
            if c-b >= gap || a-d >= gap { return false; }
        }
        true
    }

    // Seuls les quatre coins sont nécessaires pendant le glissement.
    // Les positions individuelles sont calculées une fois au relâchement.
    fn point(&self, col:i32, row:i32) -> (i32,i32) {
        let component = |origin:i32,t:i32,f:i32| {
            let off = i64::from(2*col-self.columns+1)*i64::from(t)-2*i64::from(row)*i64::from(f);
            origin + (off*i64::from(self.pitch)/(2*i64::from(self.length))) as i32
        };
        (component(self.origin.0,self.tangent.0,self.forward.0),
         component(self.origin.1,self.tangent.1,self.forward.1))
    }

    fn slot(&self, index:i32) -> Slot {
        let (x,y) = self.point(index%self.columns,index/self.columns);
        Slot { x:cm(x), y:cm(y), dir:self.dir }
    }
}

/// Aucune modification partielle en cas de tracé invalide. Un seul entier
/// rétablit le placement initial du camp indiqué.
pub fn place(w:&mut World, args:&[i32]) -> bool {
    if w.setup.mode != MASS || w.tick != 0 { return false; }
    let Some(&team @ 0..=1) = args.first() else { return false; };
    let plan = if args.len()==1 { None } else {
        let Some(p) = deployment(w,args).filter(Deployment::valid) else { return false; };
        Some(p)
    };
    let n = w.units.len() as i32/2;
    let case = w.map.name.as_str();
    // Identifiants stables pour les unités. Les escouades de deux formations
    // ne se mélangent jamais, même si la dernière est incomplète.
    let mut slots = plan.iter().flat_map(|p| &p.groups).flat_map(|f| {
        let squad = unit(f.kind).squad.max(1);
        (0..f.size).map(move |i| (f.slot(i), f.kind, f.order, i%squad))
    });
    let per_team = ((n+7)/8) as u32;
    let base = w.next_squad - (2-team as u32)*per_team;
    for (i,u) in w.units.iter_mut().filter(|u|u.owner==team as u8).enumerate() {
        let i = i as i32;
        let (s,kind,order,squad) = if let Some((s,kind,order,offset)) = slots.next() {
            (s,kind,order,w.next_squad+(u.id & 0xffff)-offset as u32)
        } else {
            (initial(case,team as u8,i,n),k::RIFLE,0,base+i as u32/8)
        };
        *u = World::fresh_unit(u.id,kind,u.owner,squad,s.x,s.y,s.dir);
        set_slot(u,case,s,i,n,order);
    }
    for v in &mut w.vis { v.fill(0); }
    w.index();
    w.vision();
    true
}

// Les trois cartes du prototype sont des plaines, avec au plus une rivière.
// Viser directement la place finale, sauf pour la traversée. Huit files
// partagent le tablier. Les destinations distinctes dégagent la sortie.
pub(super) fn waypoint(w: &World, u: &Unit, x: i32, y: i32) -> (i32,i32) {
    if w.bridges.is_empty() { return (x,y); }
    let cx = CENTER*M;
    let cy = MID*M;
    let sign = (x-cx).signum();
    let along = (u.x-cx)*sign;
    if along >= 10*M || (x-cx).abs() < 10*M { return (x,y); }
    let lane = ((u.y-cy+cm(288)).div_euclid(cm(72))).clamp(0,7);
    let mid = cy + cm(lane*72-252);
    if along < -12*M || along < -6*M && (u.y-cy).abs() > cm(270) {
        (cx-sign*11*M,mid)
    } else {
        (cx+sign*13*M,mid)
    }
}

/// Les voisins déjà traités ont leur position finale, les autres gardent
/// leur place. Réserver le premier pas libre sans pousser toute la colonne.
/// L'index de début de pas est élargi d'un déplacement maximal par voisin.
pub(super) fn advance(w: &World, u: &mut Unit, dx: i32, dy: i32) -> bool {
    let diameter = 2*cm(unit(k::RIFLE).radius);
    let limit = i64::from(diameter).pow(2);
    let range = diameter + 2*cm(22);
    let (x,y) = (u.x,u.y);
    let valid = |a:i32,b:i32| {
        let (nx,ny) = (x+a,y+b);
        if nx < M || ny < M || nx >= (w.w-1)*M || ny >= (w.h-1)*M { return false; }
        if !w.bridges.is_empty() && (nx-CENTER*M).abs() < 6*M+diameter/2
            && (ny-MID*M).abs() > 3*M-diameter/2 { return false; }
        w.nav.free(0,nx,ny)
    };
    let mut straight = valid(dx,dy);
    let mut near = [(0,0);16];
    let mut n = 0;
    w.near(x,y,range,|_,other,_| {
        if d2(x+dx,y+dy,other.x,other.y) < limit { straight = false; }
        if n < near.len() { near[n] = (other.x,other.y); }
        n += 1;
    });
    let (a,b) = if straight { (dx,dy) } else {
        if n > near.len() { return false; }
        let side = if u.id & 1 == 0 { 1 } else { -1 };
        let diagonal = |s| ((dx-dy*s)*7/10, (dy+dx*s)*7/10);
        let options = [(dx/2,dy/2), diagonal(side), diagonal(-side),
            (dx/4-dy*side*9/10,dy/4+dx*side*9/10),
            (dx/4+dy*side*9/10,dy/4-dx*side*9/10)];
        let Some(step) = options.into_iter().find(|&(a,b)| valid(a,b)
            && near[..n].iter().all(|&(ox,oy)| d2(x+a,y+b,ox,oy)>=limit))
        else { return false };
        step
    };
    u.x += a;
    u.y += b;
    true
}

pub fn crossed(w: &World) -> usize {
    w.units.iter().filter(|u| u.alive && u.owner == 0 && u.x > (CENTER+10)*M).count()
}

/// Diagnostic de fin de mesure, hors du chronométrage du pas.
pub fn overlaps(w: &mut World) -> usize {
    w.index();
    let mut pairs = 0;
    let diameter = 2 * cm(unit(k::RIFLE).radius);
    for u in w.units.iter().filter(|u| u.alive) {
        w.near(u.x,u.y,diameter,|_,other,d| {
            if u.id < other.id && d < i64::from(diameter).pow(2) { pairs += 1; }
        });
    }
    pairs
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
    fn draw_and_restore() {
        let mut w = scenario("front",5000,42).unwrap();
        let base = w.hash();
        let spec = [0,33000,10000,34500,28000,120,0,1];
        assert!(!place(&mut w,&[0,32000,10000,39000,30000,120,0,0]));
        assert!(!place(&mut w,&[0,30000,10000,30000,10000,120,0,0]));
        assert_eq!(w.hash(),base);
        assert!(place(&mut w,&spec));
        assert_ne!(w.hash(),base);
        assert_eq!(overlaps(&mut w),0);
        assert_eq!(w.units[0].q[0].k,Ok_::AMove);
        let dir = w.units[0].dir;
        let mut reversed = spec;
        reversed[6] = 1;
        assert!(place(&mut w,&reversed));
        assert_eq!(w.units[0].dir,dir.wrapping_add(32768));
        assert!(place(&mut w,&[0]));
        assert_eq!(w.hash(),base);
        assert!(place(&mut w,&[1,43000,28000,43000,10000,80,0,0]));
        assert_eq!(overlaps(&mut w),0);
        w.step(&[]);
        assert!(!place(&mut w,&spec));
    }

    #[test]
    fn groups_are_independent() {
        let mut w = scenario("front",5000,42).unwrap();
        let mut spec = vec![0,33000,5000,34000,12000,120,0,1,
            33000,16000,34000,23000,150,0,0,33000,27000,34000,34000,100,1,1];
        assert!(place(&mut w,&spec));
        assert_eq!(overlaps(&mut w),0);
        assert_eq!(w.units[833].q[0].k,Ok_::AMove);
        assert!(w.units[834].q.is_empty());
        assert_eq!(w.units[1667].q[0].k,Ok_::AMove);
        let hash = w.hash();
        spec[8..12].copy_from_slice(&[30000,8000,37000,8000]);
        assert!(deployment(&w,&spec).unwrap().conflict);
        assert!(!place(&mut w,&spec));
        spec.pop();
        assert!(!place(&mut w,&spec));
        assert_eq!(w.hash(),hash);
    }

    #[test]
    fn mixed_infantry() {
        let mut w = scenario("front",400,42).unwrap();
        let base = w.hash();
        let mut spec = [0,33000,5000,34000,12000,120,0,3,1,63,
            33000,16000,34000,23000,150,0,2,3,137];
        for kind in INFANTRY {
            spec[8] = kind as i32;
            assert!(place(&mut w,&spec));
            let u = &w.units[62];
            let d = unit(kind);
            assert_eq!((u.kind,u.hp,u.mines,u.smk),(kind,d.hp,d.mines,d.smoke));
            assert_eq!(u.mag[0],d.w.first().map_or(0, |w| w.mag));
            assert_eq!(u.q[0].k,Ok_::Hold);
            assert_ne!(u.squad,w.units[63].squad);
            assert_eq!(w.units[63].q[0].k,Ok_::Move);
            assert_eq!(w.units[199].kind,k::LMG);
            assert_eq!(w.units[200].kind,k::RIFLE);
            assert_eq!(overlaps(&mut w),0);
        }
        let hash = w.hash();
        for (i,value) in [(7,4),(8,k::TANK as i32),(9,64),(9,-1),(18,0)] {
            let mut bad = spec;
            bad[i] = value;
            assert!(!place(&mut w,&bad));
            assert_eq!(w.hash(),hash);
        }
        assert!(place(&mut w,&[0]));
        assert_eq!(w.hash(),base);
    }

    #[test]
    fn formation_dense() {
        let mut w = scenario("plaine",20000,42).unwrap();
        for p in 0..2 {
            let x = if p==0 { 35000 } else { 41800 };
            assert!(place(&mut w,&[p,x,6500,x,31500,80,0,0]));
        }
        for i in 0..360 {
            w.step(&[]);
            if i%20 == 19 { assert_eq!(overlaps(&mut w),0,"pas {}",w.tick); }
        }
        assert!(w.nav.flows.is_empty());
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
                assert_eq!(overlaps(&mut a),0,"{case} pas {}",a.tick);
                if case=="pont" {
                    assert!(a.units.iter().all(|u| (u.x-CENTER*M).abs() >= 6*M || (u.y-MID*M).abs() <= 3*M-cm(32)));
                }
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
