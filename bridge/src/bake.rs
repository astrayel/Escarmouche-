//! Conversion des textures du jeu (masque d'équipe, normales en repère objet) pour les logiciels 3D.
use godot::builtin::{Vector2, Vector3};
fn byte(v: f32) -> u8 { (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8 }
/// Teinte d'équipe appliquée comme dans common.gdshaderinc ; `team` en linéaire.
pub fn dye(a: &[u8], side: usize, team: [f32; 3]) -> Vec<u8> {
    let lin: Vec<f32> = (0..256).map(|i| (i as f32 / 255.0).powf(2.2)).collect(); let mut o = vec![255; side * side * 4];
    for (o, a) in o.chunks_exact_mut(4).zip(a.chunks_exact(4)) { let c = [lin[a[0] as usize], lin[a[1] as usize], lin[a[2] as usize]]; let (l, m) = ((c[0] + c[1] + c[2]) / 3.0 * 2.6, a[3] as f32 / 255.0); for k in 0..3 { o[k] = byte((c[k] + (l * team[k] - c[k]) * m).max(0.0).powf(1.0 / 2.2)); } }
    o
}
/// Normales objet -> tangentes (convention glTF, vert vers le haut), ou l'inverse si `back` ; l'alpha, rugosité du jeu, est recopié. `t` : quatre flottants par sommet.
pub fn tangent(nrm: &[Vector3], t: &[f32], uv: &[Vector2], idx: &[i32], src: &[u8], side: usize, back: bool) -> Vec<u8> {
    let s = side as f32; let mut o: Vec<u8> = src.chunks_exact(4).flat_map(|c| if back { [128, 255, 128, c[3]] } else { [128, 128, 255, c[3]] }).collect();
    // deux passes : les bords débordent d'un texel, puis l'intérieur des triangles l'emporte
    for edge in [1.0, 0.0] { for f in idx.chunks_exact(3) {
        let v = [f[0] as usize, f[1] as usize, f[2] as usize]; let q = v.map(|i| uv[i] * s - Vector2::new(0.5, 0.5)); let area = (q[1] - q[0]).cross(q[2] - q[0]); if area.abs() < 1e-6 { continue; }
        let tg = v.map(|i| Vector3::new(t[i * 4], t[i * 4 + 1], t[i * 4 + 2])); let sign = t[v[0] * 4 + 3]; let span = |f: fn(&Vector2) -> f32| (q.iter().map(f).fold(f32::MAX, f32::min), q.iter().map(f).fold(f32::MIN, f32::max)); let ((x0, x1), (y0, y1)) = (span(|p| p.x), span(|p| p.y));
        for y in (y0 - edge).floor().max(0.0) as usize..=((y1 + edge).ceil().max(0.0) as usize).min(side - 1) { for x in (x0 - edge).floor().max(0.0) as usize..=((x1 + edge).ceil().max(0.0) as usize).min(side - 1) {
            let p = Vector2::new(x as f32, y as f32); let mut w = [(q[2] - q[1]).cross(p - q[1]) / area, (q[0] - q[2]).cross(p - q[2]) / area, 0.0]; w[2] = 1.0 - w[0] - w[1]; let out = (0..3).any(|k| w[k] * area.abs() < -edge * 1.5 * (q[(k + 2) % 3] - q[(k + 1) % 3]).length()); if out { continue; }
            let mix = |a: [Vector3; 3]| a[0] * w[0] + a[1] * w[1] + a[2] * w[2]; let (n, tg) = (mix(v.map(|i| nrm[i])), mix(tg)); let b = n.cross(tg) * sign; let i = (y * side + x) * 4; let m = Vector3::new(src[i] as f32, src[i + 1] as f32, src[i + 2] as f32) / 127.5 - Vector3::ONE;
            if back { let r = tg * m.x + b * m.y + n * m.z; let r = r / r.length().max(1e-6); for (k, c) in [r.x, r.y, r.z].into_iter().enumerate() { o[i + k] = byte(c * 0.5 + 0.5); } continue; }
            // inverse de la base (t, b, n) par ses vecteurs réciproques
            let det = tg.dot(b.cross(n)); if det.abs() < 1e-6 { continue; } let r = Vector3::new(m.dot(b.cross(n)), m.dot(n.cross(tg)), m.dot(tg.cross(b))) * det.signum(); let r = r / r.length().max(1e-6); for (k, c) in [r.x, r.y, r.z.max(0.05)].into_iter().enumerate() { o[i + k] = byte(c * 0.5 + 0.5); }
        } }
    } }
    o
}
/// Alpha de `a` remplacé par le canal vert de `g` (rugosité glTF), ou l'inverse : vert tiré de l'alpha.
pub fn rough(a: &[u8], g: Option<&[u8]>) -> Vec<u8> { match g { Some(g) => a.chunks_exact(4).zip(g.chunks_exact(4)).flat_map(|(a, g)| [a[0], a[1], a[2], g[1]]).collect(), None => a.chunks_exact(4).flat_map(|c| [255, c[3], 0, 255]).collect() } }
#[test]
fn tangent_round_trip() {
    let n = [Vector3::new(0.0, 0.0, 1.0); 3]; let t = [0.0, 1.0, 0.0, 1.0].repeat(3); let uv = [Vector2::new(0.0, 0.0), Vector2::new(1.0, 0.0), Vector2::new(0.0, 1.0)]; let src = [200, 100, 220, 77].repeat(64);
    let there = tangent(&n, &t, &uv, &[0, 1, 2], &src, 8, false); let back = tangent(&n, &t, &uv, &[0, 1, 2], &there, 8, true); let unit = |c: &[u8]| { let v = Vector3::new(c[0] as f32, c[1] as f32, c[2] as f32) / 127.5 - Vector3::ONE; v / v.length() };
    assert_ne!(there[..3], src[..3]); assert_eq!(back[3], 77); assert!((unit(&back) - unit(&src)).length() < 0.03); assert_eq!(rough(&src, Some(&rough(&there, None))), src);
}
