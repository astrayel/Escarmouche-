//! Batailles déterministes communes aux mesures CPU et aux vues Godot.
use super::*;

pub const LEVELS: [usize; 4] = [5000, 10000, 20000, 50000];
pub const CASES: [&str; 3] = ["plaine", "pont", "front"];
pub const CENTER: i32 = 384;
pub const MID: i32 = 192;

pub fn scenario(case: &str, count: usize, seed: u64) -> Option<World> {
    if count<2 || count % 2 != 0 {
        return None;
    }
    sides(case,[count/2,count/2],seed)
}

pub fn sides(case:&str, counts:[usize;2], seed:u64) -> Option<World> {
    battle(case,&counts,seed,None)
}

// Les cartes du jeu empruntent la navigation normale. Les arènes vides
// gardent le déplacement direct, y compris au-delà de deux camps.
pub fn battle(case:&str, counts:&[usize], seed:u64, terrain:Option<MapData>) -> Option<World> {
    if !(2..=8).contains(&counts.len()) || counts.contains(&0) || !CASES.contains(&case) { return None; }
    let total = counts.iter().try_fold(0usize,|a,n| a.checked_add(*n))?;
    let custom = terrain.is_some();
    let simple = !custom && counts.len()==2 && counts.iter().all(|n| *n<=25000);
    if total > (crate::map::SIDE as usize).pow(2) {return None;}
    let mut m = if let Some(map)=terrain { map } else {
        let mut width = CENTER*2;
        let mut height = MID*2;
        while total > ((width-6)*(height-6)) as usize && width<crate::map::SIDE {
            width = (width*2).min(crate::map::SIDE);
            height = width;
        }
        let mut m = MapData::blank(case,width,height);
        m.starts = vec![(12000, MID * 100), (64800, MID * 100)];
        m
    };
    if total > (m.w*m.h) as usize { return None; }
    let bridge = !custom && case=="pont";

    if bridge {
        let center=m.w/2;
        for y in 0..m.h {
            for x in center-6..center+6 {
                m.ground[(y*m.w+x) as usize] = g::DEEP;
                m.height[(y*(m.w+1)+x) as usize] = -350;
            }
        }
        m.objs.push(Obj { k: o::BRIDGE, x: center*100, y: m.h*50, rot: 0, v: 5, w: 0 });
    }
    let mut starts = if custom || simple { m.starts.clone() } else { Vec::new() };
    starts.truncate(counts.len());
    // Compléter les départs manquants par les points les plus éloignés.
    while starts.len()<counts.len() {
        let choices = [(1,2),(3,2),(2,1),(2,3),(1,1),(3,3),(1,3),(3,1)];
        let best = choices.iter().map(|(x,y)|(x*m.w*25,y*m.h*25))
            .max_by_key(|&(x,y)| starts.iter().map(|&(a,b)|d2(x,y,a,b)).min().unwrap_or(0))?;
        starts.push(best);
    }
    m.starts = starts.clone();
    let setup = Setup {
        players: (0..counts.len() as u8).map(|p| PSetup {
            name: format!("Camp {}",p+1), team:p, ai:0, color:p, army:0, start:p
        }).collect(),
        mode:MASS, size:if simple {0} else if custom || bridge {1} else {2},
        fog:true,res:[0,0],seed,minutes:0,deploy:false,share:0
    };
    let mut w=World::new(setup,m);
    w.units.try_reserve_exact(total).ok()?;
    w.mass_origins.try_reserve_exact(total).ok()?;
    let mut used=vec![false;(w.w*w.h) as usize];
    for (team,&number) in counts.iter().enumerate() {
        let p=team as u8;
        let n=number as i32;
        let (cx,cy)=(starts[team].0/100,starts[team].1/100);
        let mut points=Vec::new();
        if !simple {
            // Couronnes carrées sans tri, une position par cellule libre.
            'ring: for r in 0..=w.w.max(w.h) {
                for j in 0..(8*r).max(1) {
                    let (dx,dy)=ring(r,j);
                    let (x,y)=(cx+dx,cy+dy);
                    if x<2 || y<2 || x>=w.w-2 || y>=w.h-2 { continue; }
                    let c=(y*w.w+x) as usize;
                    let (x,y)=(x*M+M/2,y*M+M/2);
                    if used[c] || !w.nav.free(0,x,y) || w.bcell[c]!=0 || w.tcell[c]!=0 || w.pcell[c]!=0 || w.deck[c]!=0 { continue; }
                    used[c]=true;
                    points.push(Slot{x,y,dir:heading(w.w*M/2-x,w.h*M/2-y)});
                    if points.len()==number {break 'ring;}
                }
            }
            if points.len()!=number {return None;}
        }
        for i in 0..n {
            if i%8==0 {w.next_squad+=1;}
            let slot=if simple {initial(case,p,i,n)} else {points[i as usize]};
            w.mass_origins.push((slot.x,slot.y,slot.dir));
            let id=w.spawn(k::RIFLE,p,w.next_squad-1,slot.x,slot.y,slot.dir);
            set_slot(w.get_mut(id)?,if simple {case} else {"front"},slot,i,n,0);
        }
    }
    w.index();
    w.vision();
    w.ev.clear();
    Some(w)
}

#[derive(Clone, Copy)]
struct Slot { x:i32, y:i32, dir:u16 }

fn ring(r:i32,j:i32)->(i32,i32) {
    if j<2*r {(j-r,-r)} else if j<4*r {(r,j-3*r)}
    else if j<6*r {(5*r-j,r)} else {(-r,7*r-j)}
}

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

pub(super) const HUNT:u32 = u32::MAX;

// Une cible vivante par camp, partagée pour réutiliser les champs de navigation.
pub(super) fn pursue(w:&mut World) {
    let mut targets=[None;8];
    for u in w.units.iter().filter(|u|u.alive) {
        targets[u.owner as usize].get_or_insert((u.x,u.y));
    }
    for u in w.units.iter_mut().filter(|u| u.alive && !u.rout) {
        let Some(o)=u.q.first_mut().filter(|o|o.id==HUNT) else {continue};
        if let Some((x,y))=targets.iter().enumerate().filter(|(p,_)|*p!=u.owner as usize)
            .filter_map(|(_,pos)|*pos).min_by_key(|&(x,y)|d2(x,y,u.x,u.y)) {
            if (o.x,o.y)!=(x,y) {u.wt=0;}
            o.x=x;o.y=y;o.gx=x;o.gy=y;
        }
    }
}

fn set_slot(u:&mut Unit, case:&str, s:Slot, i:i32, n:i32, order:i32) {
    u.x=s.x; u.y=s.y; u.px=s.x; u.py=s.y; u.wx=s.x; u.wy=s.y;
    u.dir=s.dir; u.pdir=s.dir; u.tdir=s.dir; u.ptdir=s.dir;
    u.q.clear();
    if order==4 || order==0 && case=="front" {
        u.q.push(Order{k:Ok_::AMove,x:s.x,y:s.y,gx:s.x,gy:s.y,id:HUNT});
        return;
    }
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

    u.q.push(Order { k,x,y,gx:x,gy:y,id:0 });
}

/// Les coordonnées du segment et l’espacement sont en centimètres.
/// Le même rectangle sert à la prévisualisation et à la validation.
pub struct Formation {
    pub automatic:bool,
    pub size:i32, pub columns:i32, pub rows:i32, pub outline:[(i32,i32);4],
    pub forward:(i32,i32), pub valid:bool,
    kind:u8, order:i32, origin:(i32,i32), tangent:(i32,i32), pitch:i32, length:i32, dir:u16,
}

// Rayon maximal des unités admises dans cette partie, recalculé au
// déploiement et au chargement, sans alourdir les parties de fusiliers.
pub(super) fn refresh_radius(w:&mut World) {
    w.mass_radius = w.units.iter().map(|u| cm(unit(u.kind).radius)).max().unwrap_or(cm(32));
}

pub const SUPPORT:[u8;12] = [k::CAV_SABRE,k::CAV_RIFLE,k::ACAR,k::LTANK,k::TANK,k::HTANK,
    k::MORTAR,k::GUN,k::ATGUN,k::HMG,k::FLAK,k::SIDECAR];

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
    if w.setup.mode != MASS || w.tick != 0 || !(0..w.players.len() as i32).contains(&team)
        || segments.len()%stride != 0 || !(1..=8).contains(&count) { return None; }
    let n = w.players[team as usize].pop as usize;
    let mut groups = Vec::with_capacity(count);
    let mut conflict = false;
    let mut remaining = n;
    for (i,s) in segments.chunks_exact(stride).enumerate() {
        let size = if stride==9 { usize::try_from(s[8]).ok()? }
            else { n/count + usize::from(i < n%count) };
        remaining = remaining.checked_sub(size)?;
        let kind = if stride==9 { u8::try_from(s[7]).ok()? } else { k::RIFLE };
        if !INFANTRY.contains(&kind) && !SUPPORT.contains(&kind) { return None; }
        let f = if s[..4]==[0;4] && w.setup.size!=0 {
            if size==0 || !(80..=600).contains(&s[4]) || s[4]<2*unit(kind).radius+4 || !(0..=4).contains(&s[6]) { return None; }
            let start = w.players[..team as usize].iter().map(|p|p.pop as usize).sum::<usize>()+n-remaining-size;
            let &(x,y,dir)=w.mass_origins.get(start)?;
            let pos=(x*100/M,y*100/M);
            Formation { automatic:true, size:size as i32, columns:1,rows:1,
                origin:pos,outline:[pos;4],tangent:(0,1),forward:polar(dir,100),
                length:1,pitch:s[4],kind,dir,order:s[6],valid:true }
        } else { formation(w,team,&s[..7],size as i32,kind)? };
        if f.valid && !f.automatic && groups.iter().any(|g:&Formation| g.valid && !g.automatic && f.intersects(g)) {
            conflict = true;
        }
        groups.push(f);
    }
    (remaining==0).then_some(Deployment { groups, conflict })
}

fn formation(w:&World, team:i32, args:&[i32], n:i32, kind:u8) -> Option<Formation> {
    let &[ax,ay,bx,by,pitch,flip,order] = args else {return None};
    if !(0..=4).contains(&order) || !(80..=600).contains(&pitch) || pitch < 2*unit(kind).radius+4 || ![ax,bx].iter().all(|v| (0..=w.w*100).contains(v))
        || ![ay,by].iter().all(|v| (0..=w.h*100).contains(v)) { return None; }
    let (tx,ty) = (bx-ax,by-ay);
    let length = dist(ax,ay,bx,by);
    if length < pitch || n == 0 { return None; }
    let columns = (1 + length/pitch).min(n);
    let rows = (n+columns-1)/columns;
    let sign = if (ty < 0) ^ (team == 1) ^ (flip != 0) { -1 } else { 1 };
    let (fx,fy) = (ty*sign,-tx*sign);
    let mut plan = Formation {
        automatic:false, size:n, columns, rows, outline:[(0,0);4], forward:(fx,fy), valid:false,
        kind, order, origin:((ax+bx)/2,(ay+by)/2),
        tangent:(tx,ty), pitch, length, dir:heading(fx,fy),
    };
    plan.outline = [plan.point(0,0),plan.point(columns-1,0),
        plan.point(columns-1,rows-1),plan.point(0,rows-1)];
    let radius = unit(kind).radius+2;
    let edge = radius.max(200);
    let gap = if w.bridges.is_empty() { radius.max(100) } else { 1000 };
    plan.valid = plan.outline.iter().all(|&(x,y)| {
        (edge..=w.h*100-edge).contains(&y) && (edge..=w.w*100-edge).contains(&x)
            && (w.setup.size!=0 || if team==0 { x <= CENTER*100-gap } else { x >= CENTER*100+gap })
    });
    Some(plan)
}

impl Formation {
    // Longueurs maximales des deux modèles .msh, arrondies au-dessus
    // avec une marge de déploiement. Le pas latéral reste indépendant.
    pub fn depth(&self) -> i32 {
        self.pitch.max(match self.kind {
            k::HTANK => 730, k::TANK => 530, k::LTANK => 410,
            k::ACAR => 480, k::SIDECAR | k::FLAK => 290,
            k::GUN => 470, k::ATGUN => 510, k::HMG => 210,
            k::CAV_RIFLE | k::CAV_SABRE => 330,
            _ => 0,
        })
    }

    // Axe séparateur des deux rectangles orientés. Somme des rayons
    // et 2 cm de marge pour les arrondis des coins et des places internes.
    fn intersects(&self, other:&Self) -> bool {
        for (x,y) in [self.tangent,self.forward,other.tangent,other.forward] {
            let interval = |f:&Self| {
                let v = f.outline.map(|(a,b)| i64::from(a)*i64::from(x)+i64::from(b)*i64::from(y));
                (*v.iter().min().unwrap(), *v.iter().max().unwrap())
            };
            let (a,b) = interval(self);
            let (c,d) = interval(other);
            let gap = i64::from(unit(self.kind).radius+unit(other.kind).radius+2)*i64::from(dist(0,0,x,y)+1);
            if c-b >= gap || a-d >= gap { return false; }
        }
        true
    }

    // Seuls les quatre coins sont nécessaires pendant le glissement.
    // Les positions individuelles sont calculées une fois au relâchement.
    fn point(&self, col:i32, row:i32) -> (i32,i32) {
        let component = |origin:i32,t:i32,f:i32| {
            let lateral = i64::from(2*col-self.columns+1)*i64::from(t)*i64::from(self.pitch);
            let back = 2*i64::from(row)*i64::from(f)*i64::from(self.depth());
            origin + ((lateral-back)/(2*i64::from(self.length))) as i32
        };
        (component(self.origin.0,self.tangent.0,self.forward.0),
         component(self.origin.1,self.tangent.1,self.forward.1))
    }

    fn slot(&self, index:i32) -> Slot {
        let (x,y) = self.point(index%self.columns,index/self.columns);
        Slot { x:cm(x), y:cm(y), dir:self.dir }
    }
}

fn clear(w:&World, kind:u8, x:i32,y:i32) -> bool {
    let edge=cm(unit(kind).radius).max(M);
    if x<edge || y<edge || x>=w.w*M-edge || y>=w.h*M-edge {return false;}
    let c=w.cell(x,y).unwrap();
    w.nav.free(ci(unit(kind).class),x,y) && w.bcell[c]==0 && w.tcell[c]==0 && w.pcell[c]==0
}

fn available(w:&World,kind:u8,x:i32,y:i32,ignore:impl Fn(&Unit)->bool)->bool {
    if !clear(w,kind,x,y) {return false;}
    let r=cm(unit(kind).radius);
    let mut ok=true;
    w.near(x,y,r+w.mass_radius,|_,other,d| {
        if !ignore(other) && d<i64::from(r+cm(unit(other.kind).radius)).pow(2) {ok=false;}
    });
    ok
}

fn refresh(w:&mut World) {
    refresh_radius(w);
    for v in &mut w.vis { v.fill(0); }
    w.index();
    w.vision();
}

// Commande locale sur une plage d’indices stables [début, fin[.
// Déplacement instantané avant le départ, puis ordres de terrain.
pub fn action(w:&mut World,args:&[i32])->bool {
    let &[op,first,end,cx,cy,kind]=args else {return false};
    if w.setup.mode!=MASS || first<0 || end<=first || end as usize>w.units.len()
        || !(-6..=-1).contains(&op) || !(0..w.w*100).contains(&cx) || !(0..w.h*100).contains(&cy) {return false;}
    let range=first as usize..end as usize;
    let u=&w.units[range.start];
    let owner=u.owner;
    if w.units[range.clone()].iter().any(|v|v.owner!=owner) {return false;}
    let (x,y)=(cm(cx),cm(cy));
    if op == -6 {
        let Some(target)=w.units.get(kind as usize).filter(|v|v.alive && v.owner!=owner) else {return false;};
        if end!=first+1 || !u.alive {return false;}
        let (x,y,id)=(target.x,target.y,target.id);
        let u=&mut w.units[range.start];
        u.q.clear();
        u.tgt=id;
        u.stuck=0;
        u.q.push(Order{k:Ok_::Attack,x,y,gx:x,gy:y,id});
        return true;
    }
    if op == -1 {
        let Ok(kind)=u8::try_from(kind) else {return false};
        if w.tick!=0 || end-first!=1 || !u.alive || (!SUPPORT.contains(&kind) && !INFANTRY.contains(&kind))
            || !available(w,kind,x,y,|v| v.id==u.id) {return false;}
        let s=Slot{x,y,dir:u.dir};
        let mut next=World::fresh_unit(u.id,kind,owner,u.squad,x,y,u.dir);
        set_slot(&mut next,"front",s,0,1,4);
        w.units[range.start]=next;
        refresh(w);
        return true;
    }
    let Some(leader)=w.units[range.clone()].iter().find(|u|u.alive) else {return false;};
    let (sx,sy,n)=w.units[range.clone()].iter().filter(|u|u.alive)
        .fold((0i64,0i64,0i64),|(a,b,n),u|(a+u.x as i64,b+u.y as i64,n+1));
    let (mx,my)=((sx/n) as i32,(sy/n) as i32);
    if op!=-5 && !w.nav.free(ci(unit(leader.kind).class),x,y) {return false;}
    for u in w.units[range].iter_mut().filter(|u|u.alive) {
        let (tx,ty)=if op==-5 {(u.x,u.y)} else {
            let tx=(x+u.x-mx).clamp(M,(w.w-1)*M);
            let ty=(y+u.y-my).clamp(M,(w.h-1)*M);
            w.nav.snap(ci(unit(u.kind).class),tx,ty)
        };
        let k=match op {-2=>Ok_::Hold,-4=>Ok_::Move,_=>Ok_::AMove};
        u.tgt=0;u.work=0;u.wt=0;u.stuck=0;u.q.clear();
        u.q.push(Order{k,x:tx,y:ty,gx:x,gy:y,id:if op==-5 {HUNT} else {0}});
        if op==-3 {u.q.push(Order{k:Ok_::Hold,x:tx,y:ty,gx:x,gy:y,id:0});}
    }
    true
}

pub fn reset(w:&mut World)->bool {
    if w.setup.mode!=MASS || w.tick!=0 || w.mass_origins.len()!=w.units.len() {return false;}
    w.mass_layouts=Default::default();
    let mut squad=0;
    let mut idx=0;
    for (p,player) in w.players.iter().enumerate() {
        for i in 0..player.pop {
            if i%8==0 {squad+=1;}
            let (x,y,dir)=w.mass_origins[idx];
            let u=&mut w.units[idx];
            *u=World::fresh_unit(u.id,k::RIFLE,p as u8,squad,x,y,dir);
            set_slot(u,if w.setup.size==0 {&w.map.name} else {"front"},Slot{x,y,dir},i,player.pop,0);
            idx+=1;
        }
    }
    refresh(w);
    true
}

/// Aucune modification partielle en cas de tracé invalide. Un seul entier
/// rétablit le placement initial du camp indiqué.
pub fn place(w:&mut World, args:&[i32]) -> bool {
    if w.setup.mode != MASS || w.tick != 0 { return false; }
    let Some(&team) = args.first().filter(|&&p| (0..w.players.len() as i32).contains(&p)) else { return false; };
    let plan = if args.len()==1 { None } else {
        let Some(p) = deployment(w,args).filter(Deployment::valid) else { return false; };
        Some(p)
    };
    let n = w.players[team as usize].pop;
    let wide = plan.as_ref().is_some_and(|p| p.groups.iter().any(|g| unit(g.kind).radius>32));
    let case = if w.setup.size==0 {w.map.name.as_str()} else {"front"};
    // Identifiants stables pour les unités. Les escouades de deux formations
    // ne se mélangent jamais, même si la dernière est incomplète.
    if w.mass_origins.len()!=w.units.len() {return false;}
    let offset=w.players[..team as usize].iter().map(|p|p.pop as usize).sum::<usize>();
    if n==0 {return false;}
    let original=|i:usize| {
        let (x,y,dir)=w.mass_origins[offset+i];
        Slot{x,y,dir}
    };
    let mut slots=Vec::with_capacity(n as usize);
    let mut automatic=vec![0;n as usize];
    if let Some(plan)=&plan {
        for f in &plan.groups {
            let squad=unit(f.kind).squad.max(1);
            for i in 0..f.size {
                let slot=if f.automatic {original(slots.len())} else {f.slot(i)};
                if f.automatic {automatic[slots.len()]=f.depth();}
                slots.push((slot,f.kind,f.order,i%squad));
            }
        }
    } else {
        for i in 0..n {slots.push((original(i as usize),k::RIFLE,0,i%8));}
    }
    // Une opération sur un groupe ne doit pas annuler les placements
    // et ordres individuels déjà donnés dans les autres groupes.
    let mut keep=vec![false;n as usize];
    let last=&w.mass_layouts[team as usize];
    if args.len()==last.len() && args.len()>1 && (args.len()-1)%9==0 {
        let mut start=0;
        let mut previous=0;
        for (now,old) in args[1..].chunks_exact(9).zip(last[1..].chunks_exact(9)) {
            let end=start+now[8] as usize;
            if start==previous && now==old {
                for i in start..end {
                    let u=&w.units[offset+i];
                    keep[i]=true;
                    automatic[i]=0;
                    slots[i].0=Slot{x:u.x,y:u.y,dir:u.dir};
                    slots[i].1=u.kind;
                }
            }
            start=end;
            previous+=old[8] as usize;
        }
    }
    // Vérifier les obstacles et tous les autres camps avant de modifier le monde.
    let mut bins=std::collections::HashMap::<(i32,i32),Vec<(i32,i32,i32)>>::new();
    let mut reserve=|s:Slot,k:u8| {
        if !available(w,k,s.x,s.y,|u|u.owner==team as u8) {return false;}
        let (cx,cy,r)=(s.x/(5*M),s.y/(5*M),cm(unit(k).radius));
        for x in cx-1..=cx+1 {for y in cy-1..=cy+1 {
            if bins.get(&(x,y)).is_some_and(|l|l.iter().any(|&(a,b,b_r)|d2(s.x,s.y,a,b)<i64::from(r+b_r).pow(2))) {return false;}
        }}
        bins.entry((cx,cy)).or_default().push((s.x,s.y,r));
        true
    };
    // Réserver d’abord les tracés manuels. Les véhicules automatiques
    // occupent des cellules adaptées à leur longueur autour du départ.
    for (i,&(s,k,_,_)) in slots.iter().enumerate() {
        if automatic[i]==0 && !reserve(s,k) {return false;}
    }
    let mut cursors=std::collections::BTreeMap::new();
    let home=original(0);
    for (i,(s,k,_,_)) in slots.iter_mut().enumerate() {
        if automatic[i]==0 || unit(*k).radius==32 && reserve(*s,*k) {continue;}
        let pitch=cm(automatic[i]);
        let cursor=cursors.entry(pitch).or_insert((0,0));
        loop {
            let (r,j)=*cursor;
            if i64::from(r)*i64::from(pitch)>i64::from(w.w.max(w.h))*i64::from(M) {return false;}
            *cursor=if j+1>=(8*r).max(1) {(r+1,0)} else {(r,j+1)};
            let (dx,dy)=ring(r,j);
            let (x,y)=(home.x+dx*pitch,home.y+dy*pitch);
            let slot=Slot{x,y,dir:home.dir};
            if reserve(slot,*k) {*s=slot;break;}
        }
    }
    let base = w.next_squad - w.players[team as usize..].iter()
        .map(|p| ((p.pop+7)/8) as u32).sum::<u32>();
    for (i,u) in w.units.iter_mut().filter(|u|u.owner==team as u8).enumerate() {
        if keep[i] {continue;}
        let i = i as i32;
        let (s,kind,order,within)=slots[i as usize];
        let squad=if plan.is_some() {w.next_squad+(u.id-65536)-within as u32} else {base+i as u32/8};
        *u = World::fresh_unit(u.id,kind,u.owner,squad,s.x,s.y,s.dir);
        set_slot(u,case,s,i,n,order);
        if matches!(order,1|2) {
            let o=&mut u.q[0];
            o.x=o.x.clamp(2*M,(w.w-2)*M);
            o.y=o.y.clamp(2*M,(w.h-2)*M);
            if w.setup.size==1 {(o.x,o.y)=w.nav.snap(ci(unit(kind).class),o.x,o.y);}
            o.gx=o.x;o.gy=o.y;
        }
        // Translation rigide des formations pour que les emplacements sur
        // la rive droite conservent aussi les distances entre véhicules.
        if wide && case=="pont" && team==0 && order==0 {
            let (x,y) = (s.x+(CENTER+8)*M,s.y);
            u.q[0] = Order { k:Ok_::Move,x,y,gx:x,gy:y,id:0 };
        }
    }
    w.mass_layouts[team as usize]=args.to_vec();
    refresh(w);
    true
}

// Les trois cartes du prototype sont des plaines, avec au plus une rivière.
// Viser directement la place finale, sauf pour la traversée. Le nombre de files
// dépend du gabarit. Les destinations distinctes dégagent la sortie.
pub(super) fn waypoint(w: &World, u: &Unit, x: i32, y: i32) -> (i32,i32) {
    if w.bridges.is_empty() { return (x,y); }
    let cx = CENTER*M;
    let cy = MID*M;
    let sign = (x-cx).signum();
    let along = (u.x-cx)*sign;
    if along >= 10*M || (x-cx).abs() < 10*M { return (x,y); }
    let r = unit(u.kind).radius;
    let pitch = 2*r+8;
    let lanes = (if r>32 { 560/pitch } else { 600/pitch }).max(1);
    let lane = (u.y-cy+cm(lanes*pitch/2)).div_euclid(cm(pitch)).clamp(0,lanes-1);
    let mid = cy+cm((2*lane+1-lanes)*pitch/2);
    if r>32 {
        // Guider les véhicules vers le centre avant la culée. Garder une
        // cible devant eux pour éviter un demi-tour sur le point d’entrée.
        let lateral = (u.y-mid).abs();
        if along < -12*M && lateral > 2*M { return (cx-sign*10*M,mid); }
        if along < -6*M && (lateral > cm(40) || (u.y-cy).abs()>cm(295-r)) {
            return (u.x+sign*(lateral/2).clamp(cm(40),2*M),mid);
        }
        return (cx+sign*13*M,mid);
    }
    if along < -12*M || along < -6*M && (u.y-cy).abs() > cm(300-r) {
        (cx-sign*11*M,mid)
    } else {
        (cx+sign*13*M,mid)
    }
}

/// Les voisins déjà traités ont leur position finale, les autres gardent
/// leur place. Réserver le premier pas libre sans pousser toute la colonne.
/// L'index de début de pas est élargi d'un déplacement maximal par voisin.
pub(super) fn advance(w: &World, u: &mut Unit, dx: i32, dy: i32) -> bool {
    let def = unit(u.kind);
    let radius = cm(def.radius);
    // Avant la voie unique, laisser passer le véhicule le plus avancé.
    // Deux véhicules symétriques ne doivent pas se coincer sur les culées.
    if w.setup.size==0 && !w.bridges.is_empty() && def.radius>=137 {
        let side = (CENTER*M-u.x).signum();
        let ahead = (CENTER*M-u.x).abs();
        if ahead>9*M && ahead<18*M && dx*side>0 && (u.y-MID*M).abs()<9*M {
            let priority = |q:&Unit| ((CENTER*M-q.x)*side,(q.y-MID*M).abs(),q.id);
            let mut wait = false;
            w.near(u.x,u.y,11*M,|_,q,_| {
                let dist = (CENTER*M-q.x)*side;
                if dist>4*M && unit(q.kind).radius>=137 && q.owner==u.owner
                    && (q.y-MID*M).abs()<9*M && q.q.first().is_some_and(|o| (o.x-CENTER*M)*side>0)
                    && priority(q)<priority(u) { wait = true; }
            });
            if wait { return false; }
        }
    }
    // L’index date du début du pas. Le side-car peut parcourir 0,79 m
    // en fuite. La marge de 22 cm suffit pour les fantassins seuls.
    let margin = if w.mass_radius<=cm(32) { cm(23) } else { cm(82) };
    let range = radius + w.mass_radius + 2*margin;
    let (x,y) = (u.x,u.y);
    let valid = |a:i32,b:i32| {
        let (nx,ny) = (x+a,y+b);
        let edge = radius.max(M);
        if nx < edge || ny < edge || nx >= w.w*M-edge || ny >= w.h*M-edge { return false; }
        if w.setup.size==0 && !w.bridges.is_empty() && (nx-CENTER*M).abs() < 6*M+radius
            && (ny-MID*M).abs() > 3*M-radius { return false; }
        w.nav.free(ci(def.class),nx,ny)
    };
    let mut straight = valid(dx,dy);
    let mut near = [(0,0,0i64);32];
    let mut n = 0;
    w.near(x,y,range,|_,other,d| {
        let sum = radius + cm(unit(other.kind).radius);
        if d > i64::from(sum+margin).pow(2) { return; }
        let limit = i64::from(sum).pow(2);
        if d2(x+dx,y+dy,other.x,other.y) < limit { straight = false; }
        if n < near.len() { near[n] = (other.x,other.y,limit); }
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
            && near[..n].iter().all(|&(ox,oy,limit)| d2(x+a,y+b,ox,oy)>=limit))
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

    for u in w.units.iter().filter(|u| u.alive) {
        let radius = cm(unit(u.kind).radius);
        w.near(u.x,u.y,radius+w.mass_radius,|_,other,d| {
            let diameter = radius + cm(unit(other.kind).radius);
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
        assert!(scenario("front",usize::MAX-1,1).is_none());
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
        assert_eq!(w.units[834].q[0].id,HUNT);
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
        for (i,value) in [(7,5),(8,k::BOAT as i32),(9,64),(9,-1),(18,0)] {
            let mut bad = spec;
            bad[i] = value;
            assert!(!place(&mut w,&bad));
            assert_eq!(w.hash(),hash);
        }
        assert!(place(&mut w,&[0]));
        assert_eq!(w.hash(),base);
    }

    #[test]
    fn asymmetric() {
        let mut w = sides("front",[79,31],42).unwrap();
        let base = w.hash();
        for kind in SUPPORT {
            let spec = [1,44000,5000,44000,30000,450,0,1,kind as i32,31];
            assert!(place(&mut w,&spec));
            assert_eq!(w.units[109].kind,kind);
            if kind==k::HTANK {
                let f = deployment(&w,&spec).unwrap().groups.remove(0);
                assert_eq!(f.point(0,1).0-f.point(0,0).0,730);
            }
            assert_eq!(overlaps(&mut w),0);
            assert!(place(&mut w,&[1]));
            assert_eq!(w.hash(),base);
        }
        assert!(!place(&mut w,&[0,32000,5000,32000,30000,150,0,1,21,79]));
        assert!(place(&mut w,&[0,32000,5000,32000,30000,450,0,1,21,79]));
        assert!(place(&mut w,&[0]));
        assert_eq!(w.hash(),base);
        assert!(sides("front",[0,10],42).is_none());
    }

    #[test]
    fn bridge_sizes() {
        for kind in SUPPORT {
            let mut w = sides("pont",[3,5],42).unwrap();
            assert!(place(&mut w,&[0,37000,18750,37000,19650,450,0,0,kind as i32,3]));
            for _ in 0..1200 {
                w.step(&[]);
                assert_eq!(overlaps(&mut w),0,"{} {}",kind,w.tick);
                if crossed(&w)==3 { break; }
            }
            assert!(crossed(&w)==3,"pont {}",kind);
        }
    }

    #[test]
    fn mixed_bridge() {
        let mut w = sides("pont",[18,7],42).unwrap();
        assert!(place(&mut w,&[0,36800,17000,36800,18400,175,0,0,7,6,
            36500,18900,36500,19500,450,0,0,21,2,
            36800,20100,36800,21600,150,0,0,1,10]));
        for _ in 0..1200 {
            w.step(&[]);
            assert_eq!(overlaps(&mut w),0,"pas {}",w.tick);
        }
        for kind in [k::CAV_SABRE,k::HTANK,k::RIFLE] {
            assert!(w.units.iter().any(|u| u.owner==0 && u.kind==kind && u.x>(CENTER+10)*M),"type {}",kind);
        }
    }

    #[test]
    fn mixed_sizes() {
        let mut w = sides("plaine",[45,81],42).unwrap();
        assert!(place(&mut w,&[0,35000,12000,35000,18000,450,0,0,21,15,
            35000,20000,35000,24500,175,0,0,8,30]));
        assert!(place(&mut w,&[1,41800,12000,41800,24500,100,0,0,1,81]));
        let mut other = World::restore(&w.save()).unwrap();
        for _ in 0..500 {
            w.step(&[]);
            other.step(&[]);
            assert_eq!(overlaps(&mut w),0,"pas {}",w.tick);
        }
        assert_eq!(w.hash(),other.hash());
    }

    #[test]
    fn individual_survives_another_group() {
        let mut w=sides("front",[10,12],42).unwrap();
        let mut plan=[0,31000,6000,31000,12000,150,0,1,1,5,31000,20000,31000,27000,150,0,1,1,5];
        assert!(place(&mut w,&plan));
        assert!(action(&mut w,&[-1,0,1,20000,7000,3]));
        assert!(action(&mut w,&[-2,0,1,21000,8000,0]));
        plan[10]=32000;
        assert!(place(&mut w,&plan));
        assert_eq!((w.units[0].x,w.units[0].kind,w.units[0].q[0].k),(200*M,3,Ok_::Hold));
    }

    #[test]
    fn shipped_maps() {
        let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../game/maps");
        let mut tested=0;
        for entry in std::fs::read_dir(path).unwrap() {
            let path=entry.unwrap().path();
            if path.extension().and_then(|e|e.to_str())!=Some("rtsmap") {continue;}
            let map=MapData::from_bytes(&std::fs::read(&path).unwrap()).unwrap();
            let mut w=battle("front",&[4;8],42,Some(map)).unwrap_or_else(||panic!("{path:?}"));
            for _ in 0..3 {w.step(&[]);}
            assert_eq!(overlaps(&mut w),0,"{path:?}");
            tested+=1;
        }
        assert!(tested>0);
    }

    #[test]
    fn free_battle() {
        let mut map=MapData::blank("pont",128,128);
        map.starts=vec![(3000,3000),(9000,9000)];
        map.ground[32*128+32]=g::DEEP;
        let mut w=battle("front",&[4,5,6,7,8,9,10,11],42,Some(map)).unwrap();
        assert_eq!(w.players.len(),8);
        let before=w.hash();
        assert!(place(&mut w,&[7,0,0,0,0,450,0,4,21,11]));
        assert_eq!(overlaps(&mut w),0);
        assert!(reset(&mut w));
        assert_eq!(w.hash(),before);
        assert!(!action(&mut w,&[-1,0,1,3250,3250,1]));
        assert!(action(&mut w,&[-1,0,1,6300,6300,3]));
        assert!(!action(&mut w,&[-1,1,2,6300,6300,1]));
        assert!(action(&mut w,&[-2,0,1,6400,6700,0]));
        assert_eq!(w.units[0].q[0].k,Ok_::Hold);
        assert!(action(&mut w,&[-3,1,4,5400,6700,0]));
        assert_eq!(w.units[1].q.len(),2);
        assert!(reset(&mut w));
        assert_eq!(w.hash(),before);
        w.step(&[]);
        assert!(!action(&mut w,&[-1,0,1,6000,6000,1]));
        assert!(action(&mut w,&[-3,0,1,6400,6700,0]));
        assert!(w.units[2].q[0].x!=w.units[2].x || w.units[2].q[0].y!=w.units[2].y);
    }

    #[test]
    fn pursuit_and_capture() {
        let mut w=battle("front",&[1,1,1],42,None).unwrap();
        assert!(action(&mut w,&[-1,0,1,15000,10000,1]));
        assert!(action(&mut w,&[-1,1,2,35000,10000,1]));
        assert!(action(&mut w,&[-1,2,3,64000,10000,1]));
        w.step(&[]);
        assert_eq!(w.units[0].q[0].x,350*M);
        w.remove(w.units[1].id);
        for _ in 0..20 {w.step(&[]);}
        assert!(w.units[0].q[0].x>600*M);
        assert!(action(&mut w,&[-3,0,1,16000,10000,0]));
        for _ in 0..150 {w.step(&[]);}
        assert_eq!(w.units[0].q[0].k,Ok_::Hold);
        assert!((w.units[0].x-160*M).abs()<M);
    }

    #[test]
    fn wide_ids() {
        let w=battle("front",&[65537,1],42,None).unwrap();
        let mut w=World::restore(&w.save()).unwrap();
        assert!(!action(&mut w,&[-6,0,1,0,0,65536]));
        assert!(action(&mut w,&[-6,0,1,0,0,65537]));
        assert_eq!(w.units[0].q[0].id,w.units[65537].id);
        for i in [0,65535,65536,65537] {
            let u=&w.units[i];
            assert_eq!(w.get(u.id).unwrap().id,u.id);
        }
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
