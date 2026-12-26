//! Solides en chute : pans de murs, toits, tours, corps et épaves. Purement visuel, sans effet sur la simulation.
use crate::scene::{mul, tilt, xf};
const G: f32 = 9.8;
const LIE: f32 = std::f32::consts::FRAC_PI_2;
type V3 = [f32; 3];
/// Impact au sol à signaler aux particules : position, habillage du bâtiment (255 : poussière seule), ampleur.
pub type Thud = (V3, u8, f32);
/// Impact ou souffle du tic courant, qui donne leur élan aux solides.
#[derive(Clone, Copy)]
pub struct Blast { pub p: V3, pub r: f32 }
impl Blast {
    /// Direction horizontale et force (0 à 1) du souffle le plus fort en `p`.
    pub fn at(l: &[Blast], p: V3) -> Option<(f32, f32)> { l.iter().map(|b| { let (x, z) = (p[0] - b.p[0], p[2] - b.p[2]); (x.atan2(z), 1.0 - (x * x + z * z + (p[1] - b.p[1]).powi(2)).sqrt() / (b.r * 1.3)) }).filter(|a| a.1 > 0.0).max_by(|a, b| a.1.total_cmp(&b.1)) }
}
enum Move { /* autour d'une arête au sol : pivot, durée */ Hinge(V3, f32), Free, /* à plat, puis enfoui */ Rest }
pub struct Body { pub b: u16, pub col: [f32; 4], pub cus: [f32; 4], pub key: u32, pub at: u32, m: [f32; 12], how: Move, /* centre, et son écart à l'origine du modèle */ p: V3, c: V3, v: V3, /* cap vers lequel le solide verse, angle, vitesse */ dir: f32, ang: f32, w: f32, /* demi-hauteur debout ; longueur d'une tour */ tall: f32, wait: f32, t: f32, life: f32, skin: u8, brittle: bool }
impl Body {
    fn new(b: u16, m: [f32; 12], col: [f32; 4], cus: [f32; 4], key: u32, skin: u8, dir: f32, tall: f32) -> Self { Self { b, col, cus, key, at: 0, m, how: Move::Free, p: [m[3], m[7], m[11]], c: [0.0; 3], v: [0.0; 3], dir, ang: 0.0, w: 0.0, tall, wait: 0.0, t: 0.0, life: 0.0, skin, brittle: false } }
    /// Bascule d'un bloc autour de `pivot` ; `tall` > 0 : pièce unique de cette hauteur.
    #[allow(clippy::too_many_arguments)]
    pub fn hinge(b: u16, m: [f32; 12], col: [f32; 4], cus: [f32; 4], key: u32, skin: u8, dir: f32, tall: f32, pivot: V3, dur: f32) -> Self { Self { how: Move::Hinge(pivot, dur), ..Self::new(b, m, col, cus, key, skin, dir, tall) } }
    /// Chute libre ; `c` : centre dans le repère du modèle, `h` : trois tirages de 0 à 1.
    #[allow(clippy::too_many_arguments)]
    pub fn drop(b: u16, m: [f32; 12], col: [f32; 4], cus: [f32; 4], key: u32, skin: u8, dir: f32, c: V3, v: V3, w: f32, wait: f32, h: V3) -> Self {
        let mut s = Self::new(b, m, col, cus, key, skin, dir, c[1].max(0.25)); s.c = [0, 1, 2].map(|i| m[i * 4] * c[0] + m[i * 4 + 1] * c[1] + m[i * 4 + 2] * c[2]); for i in 0..3 { s.p[i] += s.c[i]; }
        s.col[3] = (s.col[3] + 0.2).min(1.0); /* poussière */ s.v = v; s.w = w; s.wait = wait; s.life = 7.0 + 9.0 * h[0]; s.brittle = h[1] < 0.5; s
    }
    /// Position courante.
    pub fn matrix(&self) -> [f32; 12] {
        let (o, c) = match self.how { Move::Hinge(q, _) => (q, [0, 1, 2].map(|i| self.m[i * 4 + 3] - q[i])), _ => (self.p, self.c.map(|v| -v)) }; let mut m = self.m; for i in 0..3 { m[i * 4 + 3] = c[i]; } let mut r = mul(tilt(self.dir, self.ang), m); for i in 0..3 { r[i * 4 + 3] += o[i]; } r
    }
    /// Faux quand le solide a disparu.
    pub fn step(&mut self, dt: f32, ground: &impl Fn(f32, f32) -> f32, thuds: &mut Vec<Thud>) -> bool {
        if self.wait > 0.0 { self.wait -= dt; return true; } self.t += dt;
        match self.how {
            Move::Hinge(q, dur) => { let k = (self.t / dur).min(1.0); self.ang = 1.5 * k.powf(2.7); if k < 1.0 { return true; }
                if self.tall > 0.0 { let mut r = 1.0; while r < self.tall { let (x, z) = (q[0] + self.dir.sin() * r, q[2] + self.dir.cos() * r); thuds.push(([x, ground(x, z), z], self.skin, 1.6)); r += 1.6; } } else { let m = self.matrix(); thuds.push(([m[3], ground(m[3], m[11]), m[11]], self.skin, 0.8)); } false }
            Move::Free => {
                self.v[1] -= G * dt; for i in 0..3 { self.p[i] += self.v[i] * dt; } self.ang += self.w * dt; let g = ground(self.p[0], self.p[2]); let h = self.tall * self.ang.cos().abs() + 0.14; if self.p[1] - h > g { return true; }
                self.p[1] = g + h; let hard = -self.v[1]; if hard > 3.0 { thuds.push(([self.p[0], g, self.p[2]], self.skin, (hard * 0.09).min(1.0))); if self.brittle { return false; } }
                // au contact : rebond amorti, frottement, et le pan verse jusqu'à plat
                self.v = [self.v[0] * 0.55, if hard > 3.0 { hard * 0.15 } else { 0.0 }, self.v[2] * 0.55]; let s = if self.w < 0.0 { -1.0 } else { 1.0 }; self.w = self.w * 0.96 + s * self.ang.sin().abs().max(0.15) * 9.0 * dt; if self.tall < 0.3 || self.ang.abs() >= LIE - 0.05 { if self.tall >= 0.3 { self.ang = s * LIE; self.p[1] = g + 0.14; } self.how = Move::Rest; self.t = 0.0; } true }
            Move::Rest => { self.p[1] -= (self.t - self.life).clamp(0.0, 1.0) * 0.25 * dt; self.t < self.life + 3.0 }
        }
    }
}
/// Trajectoire d'un corps ou d'une épave, fonction du temps seul.
#[derive(Clone, Copy)]
pub struct Arc_ { pub v: V3, /* instant du contact */ pub end: f32, /* tours complets, basculement final */ pub turns: f32, pub lean: f32, /* cap de la rotation */ pub dir: f32, /* hauteur du centre de rotation, appui final */ pub mid: f32, pub base: f32 }
impl Arc_ {
    /// `drop` : hauteur de chute au-dessus du sol.
    pub fn new(dir: f32, out: f32, up: f32, drop: f32) -> Self { Self { v: [dir.sin() * out, up, dir.cos() * out], end: (up + (up * up + 2.0 * G * drop.max(0.0)).sqrt()) / G, turns: 0.0, lean: 0.0, dir, mid: 0.5, base: 0.0 } }
    /// Transformation à l'instant `t` d'un modèle posé en `m`.
    pub fn at(&self, m: &[f32; 12], t: f32, ground: &impl Fn(f32, f32) -> f32) -> [f32; 12] {
        let k = (t / self.end.max(0.01)).min(1.0); let u = t.min(self.end); let (x, z) = (m[3] + self.v[0] * u, m[11] + self.v[2] * u); let g = ground(x, z); let y = if k < 1.0 { (m[7] + self.v[1] * u - G * 0.5 * u * u).max(g) } else { g };
        let mut r = *m; (r[3], r[7], r[11]) = (0.0, -self.mid, 0.0); let mut r = mul(tilt(self.dir, (self.turns * std::f32::consts::TAU + self.lean) * k), r); if k >= 1.0 && self.lean == 0.0 { r = mul(rake(x, z, ground), r); } r[3] += x; r[7] += y + self.mid + self.base * k; r[11] += z; r
    }
}
/// Inclinaison du sol.
fn rake(x: f32, z: f32, ground: &impl Fn(f32, f32) -> f32) -> [f32; 12] { let (a, b) = (ground(x - 0.8, z) - ground(x + 0.8, z), ground(x, z - 0.8) - ground(x, z + 0.8)); let s = a.hypot(b) / 1.6; if s < 0.02 { return xf([0.0; 3], 0.0, [1.0; 3]); } tilt(a.atan2(b), s.min(1.0).atan()) }
#[cfg(test)]
mod t {
    use super::*;
    const I: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 5.2, 0.0, 0.0, 1.0, 0.0];
    #[test] fn chute_et_repos() {
        for h in [[0.5, 0.9, 0.0], [0.5, 0.1, 0.0]] { let mut b = Body::drop(0, I, [0.0; 4], [0.0; 4], 0, 3, 0.0, [0.0, 1.3, 0.0], [0.0, 0.0, 1.0], 1.0, 0.1, h); let mut l = vec![]; let mut n = 0; while b.step(0.016, &|_, _| 0.0, &mut l) { n += 1; assert!(n < 4000 && b.p[1] > -1.0); if n == 300 { assert!(b.p[1] < 0.2 && matches!(b.how, Move::Rest), "{} {}", b.p[1], b.ang); } } assert!(!l.is_empty()); assert_eq!(n > 300, h[1] > 0.5); }
    }
    #[test] fn bascule() { let mut m = I; m[7] = 0.0; let mut b = Body::hinge(0, m, [0.0; 4], [0.0; 4], 0, 4, 0.0, 10.0, [0.0, 0.0, 1.0], 3.0); let mut l = vec![]; let mut t = 0.0; while b.step(0.02, &|_, _| 0.0, &mut l) { t += 0.02; } assert!((t - 3.0f32).abs() < 0.1 && l.len() >= 5 && l.iter().all(|a| a.0[2] > 1.0)); let q = b.matrix(); assert!(q[6] < 0.0 && q[9] > 0.99, "sommet vers +z : {q:?}"); }
    #[test] fn corps_projete() { let a = Arc_::new(0.0, 3.0, 4.0, 2.6); let mut m = I; m[7] = 2.6; let g = |_: f32, _: f32| 0.0; let q = a.at(&m, 0.2, &g); assert!(q[7] > 2.6); let q = a.at(&m, 9.0, &g); assert!(q[7].abs() < 1e-4 && q[11] > 2.0); }
}
