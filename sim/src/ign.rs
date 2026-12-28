//! Données de l'IGN pour la France métropolitaine : BD TOPO (bâtiments, routes) et LiDAR HD (sol et sursol au pas de 1 m).
use crate::osm::{Elem, Ll, Member};
use serde::Deserialize;
use serde_json::{json, Map, Value};
pub const CREDIT: &str = "IGN BD TOPO, LiDAR HD (Licence Ouverte 2.0)";
/// Chemins des requêtes (service : `ign` dans options.json) pour un carré de demi-côté `r` mètres ; `Null` hors de France. Les listes se lisent page par page, tant qu'une page est pleine.
pub fn plan(lat: f64, lon: f64, r: f64) -> Value {
    if !((41.3..51.2).contains(&lat) && (-5.3..9.7).contains(&lon)) { return Value::Null; } let (x, y) = l93(lat, lon); let (x, y, r) = (x.round(), y.round(), r.ceil() + 24.0); let b = format!("{},{},{},{}", x - r, y - r, x + r, y + r); let n = (r * 2.0) as i64; let pages = |k: f64| (k * (r / 580.0).powi(2)).ceil().max(k) as i32;
    let v = |t: &str, m: i32| (0..m).map(|i| format!("/wfs/ows?SERVICE=WFS&VERSION=2.0.0&REQUEST=GetFeature&TYPENAMES=BDTOPO_V3:{t}&SRSNAME=CRS:84&BBOX={b},EPSG:2154&OUTPUTFORMAT=application/json&SORTBY=cleabs&COUNT=1000&STARTINDEX={}", i * 1000)).collect::<Vec<_>>();
    let g = |l: &str| format!("/wms-r/wms?SERVICE=WMS&VERSION=1.3.0&REQUEST=GetMap&LAYERS={l}&STYLES=&CRS=EPSG:2154&BBOX={b}&WIDTH={n}&HEIGHT={n}&FORMAT=image/x-bil;bits=32");
    json!({"x": x - r, "y": y + r, "n": n, "bati": v("batiment", pages(5.0)), "routes": v("troncon_de_route", pages(2.0)), "sol": g("IGNF_LIDAR-HD_MNT_ELEVATION.ELEVATIONGRIDCOVERAGE.LAMB93"), "sol2": g("ELEVATION.ELEVATIONGRIDCOVERAGE.HIGHRES"), "sursol": g("IGNF_LIDAR-HD_MNH_ELEVATION.ELEVATIONGRIDCOVERAGE.LAMB93")})
}
// Lambert 93 (EPSG:2154) : conique conforme sur l'ellipsoïde GRS80.
const N: f64 = 0.725_607_765_053_267; const C: f64 = 11_754_255.426_096; const X: f64 = 700_000.0; const Y: f64 = 12_655_612.049_876; const E: f64 = 0.081_819_191_042_816;
pub fn l93(lat: f64, lon: f64) -> (f64, f64) { let s = lat.to_radians().sin(); let q = s.atanh() - E * (E * s).atanh(); let (r, a) = (C * (-N * q).exp(), N * (lon - 3.0).to_radians()); (X + r * a.sin(), Y - r * a.cos()) }
/// Raster de flottants petit-boutistes : coin nord-ouest en Lambert 93, `n` × `n` points au pas de `step` mètres.
#[derive(Clone, Copy)] pub struct Grid<'a> { pub x: f64, pub y: f64, pub n: usize, pub step: f64, pub raw: &'a [u8] }
impl Grid<'_> { pub fn at(&self, lat: f64, lon: f64) -> Option<f32> { let (x, y) = l93(lat, lon); let (i, j) = ((x - self.x) / self.step, (self.y - y) / self.step); if i < 0.0 || j < 0.0 || i as usize >= self.n || j as usize >= self.n { return None; } let c = (j as usize * self.n + i as usize) * 4; let v = f32::from_le_bytes(self.raw.get(c..c + 4)?.try_into().ok()?); (-500.0..5000.0).contains(&v).then_some(v) } }
/// Réponses de l'IGN ; chacune peut manquer. `sol` : par ordre de préférence.
#[derive(Default)] pub struct Ign<'a> { pub bati: Vec<&'a str>, pub routes: Vec<&'a str>, pub sol: Vec<Grid<'a>>, pub sursol: Option<Grid<'a>> }
#[derive(Deserialize)] struct Page { features: Vec<Item> }
#[derive(Deserialize)] struct Item { geometry: Option<Shape>, #[serde(default)] properties: Map<String, Value> }
#[derive(Deserialize)] struct Shape { r#type: String, coordinates: Value }
impl Item {
    fn t(&self, k: &str) -> &str { self.properties.get(k).and_then(|v| v.as_str()).unwrap_or("") }
    fn n(&self, k: &str) -> Option<f64> { let v = self.properties.get(k)?; v.as_f64().or_else(|| v.as_str()?.parse().ok()) }
    /// Un élément par polygone ou par ligne, trous compris.
    fn split(&self, tags: &[(&str, String)]) -> Vec<Elem> {
        let Some(g) = &self.geometry else { return vec![] }; let list = |v: &Value| v.as_array().cloned().unwrap_or_default(); let line = |v: &Value| Member { geometry: list(v).iter().filter_map(|p| Some(Some(Ll { lat: p.get(1)?.as_f64()?, lon: p.get(0)?.as_f64()? }))).collect() };
        let l: Vec<Vec<Member>> = match g.r#type.as_str() { "LineString" => vec![vec![line(&g.coordinates)]], "MultiLineString" => list(&g.coordinates).iter().map(|l| vec![line(l)]).collect(), "Polygon" => vec![list(&g.coordinates).iter().map(line).collect()], "MultiPolygon" => list(&g.coordinates).iter().map(|p| list(p).iter().map(line).collect()).collect(), _ => vec![] };
        l.into_iter().map(|members| Elem { tags: tags.iter().filter(|t| !t.1.is_empty()).map(|(k, v)| (k.to_string(), v.clone())).chain([("src".into(), "ign".into())]).collect(), members, ..Default::default() }).collect()
    }
}
fn items(l: &[&str]) -> Vec<Item> { l.iter().filter_map(|t| serde_json::from_str::<Page>(t).ok()).flat_map(|p| p.features).filter(|f| matches!(f.t("etat_de_l_objet"), "" | "En service")).collect() }
impl Ign<'_> {
    pub fn empty(&self) -> bool { self.bati.is_empty() && self.sol.is_empty() }
    /// Bâtiments, traduits en étiquettes d'OpenStreetMap.
    pub(crate) fn bati(&self) -> Vec<Elem> {
        items(&self.bati).iter().flat_map(|f| { let num = |v: Option<f64>, min: f64| v.filter(|v| *v > min).map_or(String::new(), |v| format!("{v:.1}"));
            let b = match (f.t("nature"), f.t("usage_1")) { ("Serre" | "Tribune", _) => return vec![], ("Eglise" | "Chapelle", _) | (_, "Religieux") => "church", ("Château", _) => "public", (_, "Industriel") => "industrial", (_, "Agricole") => "barn", (_, "Commercial et services") => "commercial", (_, "Annexe") => "shed", _ => "yes" };
            // Codes des fichiers fonciers : un chiffre par matériau, zéros de remplissage compris.
            let code = |k: &str| f.t(k).trim_start_matches('0').chars().next().unwrap_or(' '); let wall = match code("materiaux_des_murs") { '1' | '2' => "stone", '3' | '5' => "concrete", '4' => "brick", '6' => "wood", _ => "" }; let roof = match code("materiaux_de_la_toiture") { '1' => "roof_tiles", '2' => "slate", '3' => "metal", _ => "" };
            f.split(&[("building", b.into()), ("start_date", f.t("date_d_apparition").into()), ("light", if f.properties.get("construction_legere") == Some(&Value::Bool(true)) { "yes".into() } else { String::new() }), ("building:levels", num(f.n("nombre_d_etages"), 0.0)), ("height", num(f.n("hauteur"), 1.0)), ("roof:height", num(f.n("altitude_maximale_toit").zip(f.n("altitude_minimale_toit")).map(|(a, b)| a - b), 0.0)), ("building:material", wall.into()), ("roof:material", roof.into())]) }).collect()
    }
    /// Routes, avec la largeur réelle de la chaussée.
    pub(crate) fn routes(&self) -> Vec<Elem> {
        items(&self.routes).iter().flat_map(|f| { let up = f.n("position_par_rapport_au_sol").unwrap_or(0.0); if up < 0.0 { return vec![]; } let k = match f.t("nature") { "Type autoroutier" | "Bretelle" | "Piste cyclable" => return vec![], "Sentier" | "Escalier" => "path", "Chemin" => "track", "Route empierrée" => "service", _ => match f.t("importance") { "1" | "2" => "primary", "3" => "secondary", "4" => "tertiary", _ => "residential" } };
            f.split(&[("highway", k.into()), ("start_date", f.t("date_d_apparition").into()), ("width", f.n("largeur_de_chaussee").filter(|w| *w > 1.0).map_or(String::new(), |w| format!("{w:.1}"))), ("bridge", if up > 0.0 { "yes".into() } else { String::new() })]) }).collect()
    }
}
#[cfg(test)]
mod t { use super::*;
    /// Couple connu : centre de la basilique, relevé sur le service de l'IGN.
    #[test] fn lambert() { let p = l93(48.6316, 6.304038); assert!((p.0 - 943405.36).abs() < 0.05 && (p.1 - 6841917.04).abs() < 0.05, "{p:?}"); assert!(plan(60.17, 24.94, 300.0).is_null() && plan(48.6316, 6.304, 300.0)["bati"][1].as_str().unwrap().contains("STARTINDEX=1000")); }
}
