//! Arithmétique entière déterministe : positions en 1/1024 m, angles sur 16 bits.
use serde::{Deserialize, Serialize};
pub const M: i32 = 1024;
pub const TPS: u32 = 20;
pub fn cm(v: i32) -> i32 { (v as i64 * M as i64 / 100) as i32 }
pub fn isqrt(v: i64) -> i64 {
    if v <= 0 { return 0; }
    let mut x = 1i64 << ((64 - v.leading_zeros()).div_ceil(2));
    loop { let y = (x + v / x) >> 1; if y >= x { return x; } x = y; }
}
pub fn d2(ax: i32, ay: i32, bx: i32, by: i32) -> i64 { let (dx, dy) = ((ax - bx) as i64, (ay - by) as i64); dx * dx + dy * dy }
pub fn dist(ax: i32, ay: i32, bx: i32, by: i32) -> i32 { isqrt(d2(ax, ay, bx, by)) as i32 }
/// Sinus en Q14.
pub fn sin(a: u16) -> i32 {
    let q = a >> 14; let r = (a & 16383) as i64; let x = if q & 1 == 1 { 16384 - r } else { r };
    let x2 = x * x >> 14;
    let v = x * (25736 - (x2 * (10584 - (x2 * (1306 - (x2 * 77 >> 14)) >> 14)) >> 14)) >> 14;
    let v = v.min(16384) as i32; if q >= 2 { -v } else { v }
}
pub fn cos(a: u16) -> i32 { sin(a.wrapping_add(16384)) }
/// Cap : 0 = +y, 16384 = +x (identique à rotation.y dans Godot, y sim = z monde).
pub fn heading(dx: i32, dy: i32) -> u16 {
    if dx == 0 && dy == 0 { return 0; }
    let (ax, ay) = (dx.unsigned_abs() as i64, dy.unsigned_abs() as i64); let (mn, mx) = (ax.min(ay), ax.max(ay));
    let t = (mn << 14) / mx; let mut a = (8192 * t + ((2847 * t >> 14) * (16384 - t))) >> 14;
    if ax > ay { a = 16384 - a; }
    if dy < 0 { a = 32768 - a; }
    if dx < 0 { a = -a; }
    a as u16
}
pub fn turn(from: u16, to: u16, max: u16) -> u16 { let d = to.wrapping_sub(from) as i16; if d.unsigned_abs() <= max { to } else if d > 0 { from.wrapping_add(max) } else { from.wrapping_sub(max) } }
pub fn adiff(a: u16, b: u16) -> u16 { (a.wrapping_sub(b) as i16).unsigned_abs() }
pub fn polar(a: u16, r: i32) -> (i32, i32) { ((sin(a) as i64 * r as i64 >> 14) as i32, (cos(a) as i64 * r as i64 >> 14) as i32) }
/// Tourne un vecteur du cap `a` ; exact aux quarts de tour.
pub fn spin(a: u16, x: i32, y: i32) -> (i32, i32) {
    match a { 0 => (x, y), 16384 => (y, -x), 32768 => (-x, -y), 49152 => (-y, x), _ => { let (s, c, x, y) = (sin(a) as i64, cos(a) as i64, x as i64, y as i64); ((x * c + y * s + 8192 >> 14) as i32, (y * c - x * s + 8192 >> 14) as i32) } }
}
/// Cap d'un quart de tour entier : l'objet suit la trame de 1 m.
pub fn square(a: u16) -> bool { a & 16383 == 0 }
#[derive(Clone, Serialize, Deserialize)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u32 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); (z ^ (z >> 31)) as u32 }
    pub fn below(&mut self, n: i32) -> i32 { if n <= 0 { 0 } else { ((self.next() as u64 * n as u64) >> 32) as i32 } }
    pub fn range(&mut self, a: i32, b: i32) -> i32 { a + self.below(b - a + 1) }
    pub fn pct(&mut self, p: i32) -> bool { self.below(100) < p }
}
#[cfg(test)]
mod t {
    use super::*;
    #[test] fn trig() {
        for i in 0..1000u32 { let a = (i * 65) as u16; let r = a as f64 / 65536.0 * std::f64::consts::TAU; assert!((sin(a) as f64 / 16384.0 - r.sin()).abs() < 0.002, "{a}");
            let h = heading((r.sin() * 5000.0) as i32, (r.cos() * 5000.0) as i32); assert!(adiff(h, a) < 60, "{a} {h}"); let (x, y) = spin(a, 20480, -7000); let (x, y) = spin(a.wrapping_neg(), x, y); assert!((x - 20480).abs() < 12 && (y + 7000).abs() < 12, "{a} {x} {y}"); }
        assert_eq!(isqrt(1 << 40), 1 << 20); assert_eq!(isqrt(99), 9);
    }
}
