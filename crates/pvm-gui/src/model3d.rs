//! Model 3D złożenia wczytany z eksportu OpenSCAD (`cad/build/<nazwa>/`).
//!
//! Części drukowane leżą w `stl/` w pozycji do druku; `asm/place.txt` podaje transformację
//! „montaż → druk” (druk = T + M·montaż, M = lustro Z), którą tu odwracamy.
//! Pliki `asm/*_asm.stl` są już w położeniu montażowym.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pvm_core::DesignInput;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl V3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn sub(self, o: V3) -> V3 {
        V3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn scale(self, k: f32) -> V3 {
        V3::new(self.x * k, self.y * k, self.z * k)
    }
    pub fn cross(self, o: V3) -> V3 {
        V3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn norm(self) -> V3 {
        let l = self.dot(self).sqrt();
        if l > 0.0 { self.scale(1.0 / l) } else { V3::new(0.0, 0.0, 1.0) }
    }
}

/// Grupa części — do przełączania widoczności i kolorowania.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Housing,
    Covers,
    Rotor,
    Shafts,
    Gears,
    Purchased,
}

impl Group {
    pub const ALL: [Group; 6] = [Group::Housing, Group::Covers, Group::Rotor, Group::Shafts, Group::Gears, Group::Purchased];
    pub fn label(self) -> &'static str {
        match self {
            Group::Housing => "Korpus / obudowa wieńca",
            Group::Covers => "Pokrywy",
            Group::Rotor => "Rotor + łopatki",
            Group::Shafts => "Wały",
            Group::Gears => "Koła zębate + jarzmo",
            Group::Purchased => "Łożyska, O-ringi, śruby",
        }
    }
}

pub struct Part {
    pub name: String,
    pub group: Group,
    pub tris: Vec<[V3; 3]>,
    pub normals: Vec<V3>,
    /// Środek obwiedni — do widoku rozstrzelonego.
    pub center: V3,
}

pub struct Model {
    pub dir: PathBuf,
    pub parts: Vec<Part>,
    pub min: V3,
    pub max: V3,
    pub triangles: usize,
}

impl Model {
    pub fn center(&self) -> V3 {
        self.min.add(self.max).scale(0.5)
    }
    pub fn radius(&self) -> f32 {
        self.max.sub(self.min).dot(self.max.sub(self.min)).sqrt() * 0.5
    }
}

fn group_of(name: &str) -> Group {
    match name {
        "stator" => Group::Housing,
        n if n.starts_with("ring_gear") => Group::Housing,
        "cover_front" | "cover_rear" | "gear_cover" | "valve_spool" => Group::Covers,
        "rotor" | "vanes_asm" => Group::Rotor,
        "shaft" | "output_shaft" => Group::Shafts,
        "sun_gear" | "planets_asm" => Group::Gears,
        n if n.starts_with("carrier") => Group::Gears,
        _ => Group::Purchased,
    }
}

// ------------------------------------------------------------------ STL

fn parse_ascii(text: &str) -> Result<Vec<[V3; 3]>, String> {
    let mut tris = Vec::new();
    let mut cur: Vec<V3> = Vec::with_capacity(3);
    for line in text.lines() {
        let mut it = line.split_whitespace();
        if it.next() == Some("vertex") {
            let mut c = [0.0f32; 3];
            for v in &mut c {
                *v = it
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| format!("zły wierzchołek: {line}"))?;
            }
            cur.push(V3::new(c[0], c[1], c[2]));
            if cur.len() == 3 {
                tris.push([cur[0], cur[1], cur[2]]);
                cur.clear();
            }
        }
    }
    Ok(tris)
}

fn parse_binary(b: &[u8]) -> Result<Vec<[V3; 3]>, String> {
    let n = b
        .get(80..84)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize)
        .ok_or("plik STL za krótki")?;
    if b.len() < 84 + n * 50 {
        return Err("uszkodzony binarny STL".into());
    }
    let f = |o: usize| f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    Ok((0..n)
        .map(|i| {
            let o = 84 + i * 50 + 12;
            let v = |k: usize| V3::new(f(o + k * 12), f(o + k * 12 + 4), f(o + k * 12 + 8));
            [v(0), v(1), v(2)]
        })
        .collect())
}

pub fn load_stl(path: &Path) -> Result<Vec<[V3; 3]>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]);
    if head.trim_start().starts_with("solid") && head.contains("facet") {
        parse_ascii(&String::from_utf8_lossy(&bytes))
    } else {
        parse_binary(&bytes)
    }
}

// ------------------------------------------------------------------ złożenie

/// Odwrócenie części do druku zapisane w `place.txt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flip {
    None,
    /// `1` — lustro Z (eksporty sprzed poprawki gwintu; zamieniały skrętność).
    MirrorZ,
    /// `2` — obrót 180° wokół osi X.
    RotX,
}

/// (odwrócenie, przesunięcie) z `place.txt`.
fn read_places(path: &Path) -> Result<HashMap<String, (Flip, V3)>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut map = HashMap::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split(';').collect();
        if f.len() == 6 && f[0] == "PLACE" {
            let num = |s: &str| s.trim().parse::<f32>().map_err(|e| format!("place.txt: {e}"));
            let flip = match f[2].trim() {
                "1" => Flip::MirrorZ,
                "2" => Flip::RotX,
                _ => Flip::None,
            };
            map.insert(f[1].to_string(), (flip, V3::new(num(f[3])?, num(f[4])?, num(f[5])?)));
        }
    }
    Ok(map)
}

fn make_part(name: &str, tris: Vec<[V3; 3]>) -> Part {
    let normals = tris.iter().map(|t| t[1].sub(t[0]).cross(t[2].sub(t[0])).norm()).collect();
    let (mut lo, mut hi) = (V3::new(f32::MAX, f32::MAX, f32::MAX), V3::new(f32::MIN, f32::MIN, f32::MIN));
    for v in tris.iter().flatten() {
        lo = V3::new(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z));
        hi = V3::new(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z));
    }
    Part { name: name.to_string(), group: group_of(name), tris, normals, center: lo.add(hi).scale(0.5) }
}

pub fn load_model(dir: &Path) -> Result<Model, String> {
    let places = read_places(&dir.join("asm/place.txt"))?;
    let mut parts = Vec::new();
    let mut names: Vec<&String> = places.keys().collect();
    names.sort();
    for name in names {
        let Some(&(flip, t)) = places.get(name) else { continue };
        let tris = load_stl(&dir.join("stl").join(format!("{name}.stl")))?;
        // montaż = R⁻¹·(druk − T)
        let inv = |v: V3| {
            let d = v.sub(t);
            match flip {
                Flip::None => d,
                Flip::MirrorZ => V3::new(d.x, d.y, -d.z),
                Flip::RotX => V3::new(d.x, -d.y, -d.z),
            }
        };
        // lustro odwraca orientację trójkątów, obrót nie
        let tris = tris
            .into_iter()
            .map(|[a, b, c]| if flip == Flip::MirrorZ { [inv(a), inv(c), inv(b)] } else { [inv(a), inv(b), inv(c)] })
            .collect();
        parts.push(make_part(name, tris));
    }
    for name in ["vanes_asm", "planets_asm", "purchased_asm"] {
        let p = dir.join("asm").join(format!("{name}.stl"));
        if p.is_file() {
            parts.push(make_part(name, load_stl(&p)?));
        }
    }
    if parts.is_empty() {
        return Err("brak części w eksporcie".into());
    }
    let (mut lo, mut hi) = (V3::new(f32::MAX, f32::MAX, f32::MAX), V3::new(f32::MIN, f32::MIN, f32::MIN));
    let mut triangles = 0;
    for p in &parts {
        triangles += p.tris.len();
        for v in p.tris.iter().flatten() {
            lo = V3::new(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z));
            hi = V3::new(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z));
        }
    }
    Ok(Model { dir: dir.to_path_buf(), parts, min: lo, max: hi, triangles })
}

/// Katalog eksportu zgodny z bieżącym projektem (`projekt.json` == wejście), a jeśli brak —
/// katalog o nazwie projektu (model nieaktualny). Zwraca (katalog, czy_aktualny).
pub fn find_build_dir(root: &Path, input: &DesignInput) -> Option<(PathBuf, bool)> {
    let build = root.join("cad/build");
    let entries = std::fs::read_dir(&build).ok()?;
    let mut fallback = None;
    let slug = crate::export::slug(&input.name);
    for e in entries.flatten() {
        let dir = e.path();
        if !dir.join("asm/place.txt").is_file() {
            continue;
        }
        let same = std::fs::read_to_string(dir.join("projekt.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<DesignInput>(&t).ok())
            .is_some_and(|i| &i == input);
        if same {
            return Some((dir, true));
        }
        if dir.file_name().is_some_and(|n| n.to_string_lossy() == slug) {
            fallback = Some((dir, false));
        }
    }
    fallback
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_stl() {
        let s = "solid x\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid x\n";
        let t = parse_ascii(s).unwrap_or_default();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0][1], V3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn binary_stl() {
        let mut b = vec![0u8; 80];
        b.extend_from_slice(&1u32.to_le_bytes());
        for v in [0.0f32, 0.0, 1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&[0, 0]);
        let t = parse_binary(&b).unwrap_or_default();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0][2], V3::new(7.0, 8.0, 9.0));
    }

    #[test]
    fn place_file() {
        let dir = std::env::temp_dir().join(format!("pvm_place_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("place.txt");
        let _ = std::fs::write(&p, "PLACE;cover_rear;1;0;0;30.5\nPLACE;rotor;0;0;-2.25;-0.055\nPLACE;ring_gear_1;2;0;0;-12.2\n");
        let m = read_places(&p).unwrap_or_default();
        assert_eq!(m.get("cover_rear"), Some(&(Flip::MirrorZ, V3::new(0.0, 0.0, 30.5))));
        assert_eq!(m.get("rotor").map(|x| x.0), Some(Flip::None));
        assert_eq!(m.get("ring_gear_1").map(|x| x.0), Some(Flip::RotX));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
