//! Calculs déterministes communs au tir ciblé, au tir sur point et aux impacts.
use super::*;

pub fn low_stance(kind:u8, still:u16, supp:i32, engaged:bool, crawling:bool) -> bool {
    matches!(kind,k::LMG | k::SNIPER) && still > if engaged {12} else {200}
        || supp > if crawling {55} else {70}
}

impl World {
    /// Un tireur appuyé sur un obstacle bas doit pouvoir en dépasser le sommet.
    pub fn supported(&self,u:&Unit)->bool {
        if u.in_b!=0 || u.moving || u.rout || u.supp>70 || !matches!(u.kind,k::LMG|k::SNIPER) {return false;}
        let dir=self.get(u.tgt).map_or(u.dir,|q|heading(q.x-u.x,q.y-u.y));
        (1..=10).any(|i| {
            let (dx,dy)=polar(dir,i*M/2);
            self.cell(u.x+dx,u.y+dy).is_some_and(|c|{
                let p=self.pcell[c];
                p>0 && matches!(self.props[p as usize-1].k,o::SANDBAG|o::WALL)
            })
        })
    }

    pub(super) fn stance(&self,u:&Unit)->i32 {
        if u.rout { return if u.moving {150} else {92}; }
        let engaged=u.tgt!=0 || u.fire>0 && self.tick.saturating_sub(u.fire)<60;
        if low_stance(u.kind,u.still,u.supp,engaged,false) {
            return if self.supported(u) {100} else {42};
        }
        let variant=(u.id.wrapping_mul(2654435761)>>12)&1023;
        if engaged && u.still>30 && variant>=359 && u.kind!=k::FLAMER && u.hp*100>=unit(u.kind).hp*35 {98} else {150}
    }

    pub(super) fn blocked(&self,c:usize,x:i32,y:i32,z:i32,skip:[u32;2])->bool {
        if z < self.z(x,y) || self.screened(c,x,y,z) {return true;}
        for id in [self.bcell[c],self.towers.get(c).copied().unwrap_or(0)] {
            if id==0 || skip.contains(&(id as u32)) {continue;}
            let b=&self.buildings[id as usize-1];
            if b.blocks_shot(x,y,z-self.bz(b)) {return true;}
        }
        false
    }

    // Balayer également les premier et dernier segments. Les fumigènes masquent la
    // cible mais n'arrêtent pas un projectile déjà lancé.
    pub(super) fn intercept(&self,s:&Shell)->Option<(i32,i32,i32)> {
        let steps=(dist(s.x,s.y,s.tx,s.ty)/(M/4)/s.n as i32+1) as i64;
        let n=steps*s.n as i64;
        let from=self.cell(s.x,s.y).map_or(0,|c|self.bcell[c] as u32);
        for j in 1..=steps {
            let t=steps*(s.t-1) as i64+j;
            let at=|a:i32,b:i32| a+((b-a) as i64*t/n) as i32;
            let (x,y,z)=(at(s.x,s.tx),at(s.y,s.ty),at(s.z,s.tz));
            let Some(c)=self.cell(x,y) else {continue};
            if self.blocked(c,x,y,z,[from,0]) {return Some((x,y,z));}
        }
        None
    }

    fn armor(t:&Unit, x:i32,y:i32,top:bool)->i32 {
        let d=unit(t.kind);
        if d.armor<20 || !(d.class.vehicle() || d.class.boat()) {return d.armor;}
        let diff=adiff(t.dir,heading(x-t.x,y-t.y));
        let pct=if top {45} else if diff<8192 {100} else if diff<24576 {75} else {55};
        (d.armor*pct+99)/100
    }

    pub(super) fn effective(w:&Weapon,t:&Unit,x:i32,y:i32)->i32 {
        let d=unit(t.kind);
        let armor=Self::armor(t,x,y,w.arc);
        if d.class.vehicle() || d.class.boat() {
            if w.splash>0 {return Self::pierce(w.dmg,w.pen,armor);}
            if w.k==Wk::Sabre || w.pen<armor || d.armor>=30 && !matches!(w.k,Wk::Cannon|Wk::Hmg) {return 0;}
        }
        if w.pen<armor {w.dmg*w.pen/armor/2} else {w.dmg}
    }

    fn pierce(power:i32,pen:i32,armor:i32)->i32 {
        if pen>=armor {power} else if pen*2>=armor {power*pen/armor/4} else {0}
    }

    pub(super) fn accuracy(u:&Unit,w:&Weapon,ds:i32)->i32 {
        if matches!(w.k,Wk::Flame|Wk::Sabre) {return w.acc*10;}
        let mut a=w.acc*10*(100-ds/(cm(w.range)/45).max(1)).max(0)/100;
        if u.moving && !unit(u.kind).class.air() {a=a*if w.k==Wk::Rifle {40} else {60}/100;}
        a*(100-u.supp.min(110)*6/10)/100
    }

    pub(super) fn spread(&mut self,u:&Unit,w:&Weapon,ds:i32)->(i32,i32) {
        let mut e=cm(60+ds/M*3)*(130-w.acc).max(10)/60;
        if u.moving && !unit(u.kind).class.air() { e*=2; }
        e=e*(100+u.supp.min(110))/100;
        // Rayon proportionnel à la racine du tirage pour une densité uniforme.
        let radius=(e as i64*isqrt(self.rng.below(1<<20) as i64) as i64/1024) as i32;
        polar(self.rng.next() as u16,radius)
    }

    pub(super) fn saturate(&mut self,u:&Unit,w:&Weapon,x:i32,y:i32,z:i32) {
        let mut nearby=vec![];
        self.near_foe(self.team(u.owner),x,y,5*M/2,|q,r| {
            if q.in_b==0 && !unit(q.kind).class.air() &&
                self.los(u.x,u.y,z,q.x,q.y,self.eye(q),[u.in_b,0]) {
                nearby.push((r,q.id));
            }
        });
        nearby.sort_unstable();
        let mut hit=false;
        for (r,id) in nearby {
            let Some(q)=self.get(id) else {continue};
            let ds=dist(u.x,u.y,q.x,q.y);
            if ds<cm(w.min) || ds>cm(w.range) {continue;}
            let radius=cm(unit(q.kind).radius).max(M);
            let power=Self::effective(w,q,u.x,u.y);
            let chance=Self::accuracy(u,w,ds)*(100-self.cover_from(q,u.x,u.y))/100;
            let dmg=if !hit && power>0 && r<(radius as i64).pow(2) && self.rng.below(1000)<chance {
                hit=true; power*self.rng.range(80,120)/100
            } else {0};
            self.hits.push((id,dmg,if dmg>0 {w.supp} else {w.supp/2},u.owner,w.k==Wk::Flame));
        }
        self.ev.push(Ev::Shot{id:u.id,k:w.k,x:u.x,y:u.y,z,tx:x,ty:y,tz:self.foot_z(x,y)+60,hit});
    }

    pub(super) fn blast_hit(&self,u:&Unit,d:i64,x:i32,y:i32,z:i32,r:i32,dmg:i32,pen:i32,kind:u8,s:Option<&Shell>)->Option<(i32,i32)> {
        let def=unit(u.kind);
        let horizontal=(isqrt(d) as i32-cm(def.radius)).max(0);
        let center=if def.class.foot() {self.eye(u)-if u.in_b==0 {self.stance(u)*2/3} else {100}}
            else if def.class.air() {self.eye(u)} else {self.eye(u)-100};
        let vertical=((z-center).abs()-if def.class.foot(){50}else{120}).max(0);
        let l=isqrt((horizontal as i64).pow(2)+(cm(vertical) as i64).pow(2)) as i32;
        if l>=r {return None;}
        let mut power=dmg;
        let (ax,ay)=s.map_or((x,y),|p|(p.x,p.y));
        if def.class.vehicle() || def.class.boat() {
            let armor=Self::armor(u,ax,ay,s.is_some_and(|p|p.arc) || kind==2 || kind==3);
            power=Self::pierce(power,pen,armor);
            if l>M/2 {power/=3;}
        } else if def.armor>pen { power=power*pen/def.armor/3; }
        if def.class.foot() && kind==1 && r<cm(150) && l>0 {power/=2;}
        let cover=self.cover_from(u,x,y);
        let mut protection=100-cover*3/4;
        if u.in_b!=0 && kind<2 {protection=protection*60/100;}
        // À l'extérieur, vérifier aussi les crêtes et les façades entre impact et cible.
        let n=dist(x,y,u.x,u.y)/(M/3);
        for i in 1..n {
            let (px,py)=(x+(u.x-x)*i/n,y+(u.y-y)*i/n);
            let pz=z+(center-z)*i/n;
            if self.cell(px,py).is_some_and(|c|self.blocked(c,px,py,pz,[u.in_b,0])) {
                protection=protection*30/100;break;
            }
        }
        let scale=(r-l) as i64*protection as i64;
        let scale_by=|v:i32| (v as i64*scale/(r as i64*100)) as i32;
        Some((scale_by(power),scale_by((dmg/4).clamp(25,110))))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const X:i32=64*M+M/2;
    fn arena()->World {
        let mut m=MapData::blank("terrain",128,128);
        m.starts=vec![(2000,6400),(10800,6400)];
        let players=(0..2).map(|i|PSetup{name:format!("J{i}"),team:i,ai:0,color:i,army:0,start:i}).collect();
        World::new(Setup{mode:0,players,size:0,fog:false,res:[600,150],seed:5,minutes:0,deploy:false,share:0},m)
    }
    #[test]
    fn tir_au_sol_arrete_par_une_crete() {
        let mut w=arena();
        let a=w.spawn(k::TANK,0,1,X-20*M,X,16384);
        let b=w.spawn(k::RIFLE,1,2,X,X,0);
        w.index();
        for j in 59..70 {w.height[j*129+54]=800;}
        let mut u=w.get(a).unwrap().clone();
        assert!(!w.sees(&u,w.get(b).unwrap()));
        assert!(w.fire_at(&mut u,0,X,X,None));
        for _ in 0..20 {w.tick_shells();}
        assert!(w.ev.iter().any(|e|matches!(e,Ev::Boom{x,..} if *x<55*M)));
        assert!(w.hits.iter().all(|q|q.0!=b));
    }
    #[test]
    fn couvert_oriente_et_appui() {
        let mut w=arena();
        let id=w.spawn(k::LMG,0,1,X,X,16384);
        let mut u=w.get(id).unwrap().clone();
        u.still=250;
        assert_eq!(w.stance(&u),42);
        let i=w.props.len();
        w.add_prop(o::SANDBAG,X+M,X,16384);
        w.mark_prop(i);
        assert!(w.cover_from(&u,X+20*M,X)>w.cover_from(&u,X-20*M,X)+40);
        assert_eq!(w.stance(&u),100);
        assert!(w.los(X,X,w.eye(&u),X+20*M,X,150,[0;2]));
        u.supp=100;
        assert!(!w.los(X,X,w.eye(&u),X+20*M,X,150,[0;2]));
    }
    #[test]
    fn blindage_et_selection() {
        let mut w=arena();
        let id=w.spawn(k::HTANK,1,2,X,X,0);
        let t=w.get(id).unwrap();
        for k in [k::RIFLE,k::SNIPER,k::SABRE] {
            assert_eq!(World::effective(&unit(k).w[0],t,X,X-M),0);
        }
        let gun=&unit(k::TANK).w[0];
        assert!(World::effective(gun,t,X,X-M)>World::effective(gun,t,X,X+M));
        assert!(World::armor(t,X,X+M,true)<World::armor(t,X+M,X,false));
    }
    #[test]
    fn portee_minimale_mortier() {
        let mut w=arena();
        let id=w.spawn(k::MORTAR,0,1,X,X,0);
        let mut u=w.get(id).unwrap().clone();
        u.still=200;
        assert!(!w.fire_at(&mut u,0,X,X+8*M,None));
        assert!(w.shells.is_empty());
        assert!(w.fire_at(&mut u,0,X,X+20*M,None));
    }
    #[test]
    fn souffle_continu_et_tranchee() {
        let mut w=arena();
        let id=w.spawn(k::RIFLE,1,1,X,X,0);
        let q=w.get(id).unwrap().clone();
        let g=&unit(k::GRENADIER).w[0];
        let hit=|w:&World,d:i32,z:i32|w.blast_hit(&q,(d as i64).pow(2),X+d,X,z,
            cm(g.splash),g.dmg,g.pen,0,None).unwrap_or_default();
        let direct=hit(&w,0,30);
        assert!(direct.0>=q.hp);
        assert!(hit(&w,cm(380),30).0<5);
        assert!((hit(&w,0,400).0-hit(&w,0,401).0).abs()<4);
        let c=w.cell(X,X).unwrap();
        w.cover[c]=TRENCH;
        let protected=hit(&w,0,30);
        assert!(protected.0<q.hp && protected.1<direct.1);
    }
    #[test]
    fn evacuation_ne_soigne_pas() {
        let mut w=arena();
        let truck=w.spawn(k::TRUCK,1,1,X,X,0);
        let man=w.spawn(k::RIFLE,1,2,X,X,0);
        w.get_mut(truck).unwrap().cargo.push(man);
        let u=w.get_mut(man).unwrap();
        u.in_u=truck;u.hp=1;
        w.index();
        w.hits.push((truck,9999,0,0,true));
        w.apply_hits();
        let u=w.get(man).unwrap();
        assert_eq!((u.hp,u.in_u),(1,0));
    }
    #[test]
    fn breche_limitee_a_un_etage() {
        let mut b=Building::new(1,0,X,X,0,5,2,3,0);
        for side in [0,2] {
            let y=if side==0 {1} else {-1};
            let p=b.to_world(0,y*(b.dep as i32*M-M/2));
            assert!(b.blocks_shot(p.0,p.1,150));
            let e=b.elems.iter_mut().find(|e|e.wall() && e.side==side && e.lx==0 && e.f==0).unwrap();
            e.st=2;
            assert!(!b.blocks_shot(p.0,p.1,150));
            assert!(b.blocks_shot(p.0,p.1,150+b.fh()));
        }
    }
    #[test]
    fn huit_forts_et_supports_destructibles() {
        let mut count=0;
        for (i,m) in catalog().iter().enumerate().filter(|(_,m)|m.cat=="fort") {
            let mut b=Building::civil(1,i as u8,0,X,X,0,&PLAIN);
            let (r,rise,_)=b.fort().unwrap();
            let x=b.len as i32*100-r*66/100;
            let y=b.dep as i32*100-r*55/100;
            let p=b.to_world(cm(x),cm(y));
            let z=b.floors as i32*b.fh()+rise+30;
            let j=b.tower_support(x,0).unwrap();
            assert!(b.post_ok(j) && b.blocks_shot(p.0,p.1,z),"{}",m.id);
            b.elems[j].st=2;
            assert!(!b.post_ok(j) && !b.blocks_shot(p.0,p.1,z),"{}",m.id);
            count+=1;
        }
        assert_eq!(count,8);
    }
    #[test]
    fn saturation_ne_remplace_pas_le_tir_vise() {
        let mut w=arena();
        let a=w.spawn(k::RIFLE,0,1,X-20*M,X,16384);
        let b=w.spawn(k::RIFLE,1,2,X,X,49152);
        w.index();
        let mut u=w.get(a).unwrap().clone();
        u.still=100;
        u.tgt=b;
        let mut hits=[0;2];
        for (i,total) in hits.iter_mut().enumerate() {
            for _ in 0..2000 {
                u.cool=[0;2];
                if i==0 {w.fire(&mut u);} else {w.fire_at(&mut u,0,X,X,None);}
                *total+=w.hits.drain(..).filter(|q|q.0==b && q.1>0).count();
                w.ev.clear();
            }
        }
        assert!(hits[1]>0 && hits[1]<hits[0],"{hits:?}");
    }
}
