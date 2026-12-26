//! FFVI's opera: fourteen flat scenes, each a tree of pictures with one
//! animation and a camera, in three bundles that refer to one another. Kept as
//! `opera/<part>.json` (the tree and its curves) and `opera/<picture>.png`,
//! cut to what is drawn.
use crate::unity::{self, Bundle, Val};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};

pub const BUNDLES: [&str; 3] = ["ff6_opera_stage_event", "ff6_opera_opera_event", "ff6_opera_dance_stage"];
/// Which scene is which part of the performance (`MapLocalVariable` 7).
pub const PARTS: [(i32, &str); 14] = [
    (100, "ALL_ROOT_01"),
    (101, "ALL_ROOT_03"),
    (102, "ALL_ROOT_05"),
    (103, "ALL_ROOT_06"),
    (200, "ALL_ROOT00"),
    (201, "ALL_ROOT01"),
    (202, "ALL_ROOT02"),
    (203, "ALL_ROOT03"),
    (204, "ALL_ROOT04"),
    (205, "ALL_ROOT06"),
    (206, "ALL_ROOT07"),
    (300, "SDS_ROOT_00"),
    (301, "DS_ROOT_00"),
    (302, "DS_ROOT_01"),
];
const OBJECT: i32 = 1;
const PLACE: i32 = 4;
const CAMERA: i32 = 20;
const MATERIAL: i32 = 21;
const MESH_DRAW: i32 = 23;
const CLIP: i32 = 74;
const ANIMATOR: i32 = 95;
const GROUP: i32 = 210;
const SPRITE_DRAW: i32 = 212;
const DIRECTOR: i32 = 320;

/// The records of all three; their numbers are unique across them.
pub struct Books {
    list: Vec<Bundle>,
    at: HashMap<i64, usize>,
}
/// A picture: its box in dots, the dots in one unit, what it turns about.
struct Pic {
    file: String,
    row: Value,
    dots: unity::Image,
}
impl Books {
    pub fn new(list: Vec<Bundle>) -> Books {
        let mut at = HashMap::new();
        for (k, b) in list.iter().enumerate() {
            for o in &b.objs {
                at.entry(o.id).or_insert(k);
            }
        }
        Books { list, at }
    }
    fn rec(&self, id: i64) -> Option<(i32, Val)> {
        let b = &self.list[*self.at.get(&id)?];
        let o = b.get(id)?;
        Some((o.class, b.record(o).ok()?))
    }
    /// (one of them has an older double in another bundle)
    fn root(&self, name: &str) -> Option<i64> {
        let end = format!("/prefabs/{}.prefab", name.to_lowercase());
        self.list.iter().flat_map(|b| &b.container).filter(|c| c.0.to_lowercase().ends_with(&end)).last().map(|c| c.1)
    }
}
fn num(f: f32) -> Value {
    json!(((f as f64) * 1e5).round() / 1e5)
}
fn all(v: &Val, k: &[&str]) -> Value {
    k.iter().map(|k| num(v.at(k).f())).collect()
}
fn crc(s: &str) -> u32 {
    let mut c = !0u32;
    for b in s.bytes() {
        c ^= b as u32;
        for _ in 0..8 {
            c = c >> 1 ^ (0xedb8_8320 & (c & 1).wrapping_neg());
        }
    }
    !c
}
pub struct Opera {
    books: Books,
    pics: BTreeMap<i64, Pic>,
    names: HashMap<String, i64>,
    sheets: Vec<HashMap<i64, unity::Image>>,
}
impl Opera {
    pub fn new(list: Vec<Bundle>) -> Opera {
        Opera { sheets: list.iter().map(|_| HashMap::new()).collect(), books: Books::new(list), pics: BTreeMap::new(), names: HashMap::new() }
    }
    /// The file name of a picture, cut out and kept for later.
    fn pic(&mut self, id: i64) -> Option<String> {
        if let Some(p) = self.pics.get(&id) {
            return Some(p.file.clone());
        }
        let k = *self.books.at.get(&id)?;
        let b = &self.books.list[k];
        let o = b.get(id).filter(|o| o.class == unity::SPRITE)?;
        let (v, s) = (b.record(o).ok()?, b.sprite(o).ok()?);
        let im = b.sprite_image(&s, &mut self.sheets[k]).ok()?;
        // Only what isn't clear.
        let seen = |x: usize, y: usize| im.px[(y * im.w + x) * 4 + 3] > 0;
        let rows: Vec<usize> = (0..im.h).filter(|&y| (0..im.w).any(|x| seen(x, y))).collect();
        let (y0, y1) = (*rows.first()?, rows.last()? + 1);
        let x0 = (0..im.w).find(|&x| (y0..y1).any(|y| seen(x, y)))?;
        let x1 = (0..im.w).rfind(|&x| (y0..y1).any(|y| seen(x, y)))? + 1;
        let mut px = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
        for y in y0..y1 {
            px.extend_from_slice(&im.px[(y * im.w + x0) * 4..(y * im.w + x1) * 4]);
        }
        let mut file = s.name.to_lowercase();
        while self.names.contains_key(&file) {
            file.push('_');
        }
        let pivot = v.at("m_Pivot");
        let row = json!([im.w, im.h, num(v.at("m_PixelsToUnits").f()), num(pivot.at("x").f()), num(pivot.at("y").f()), x0, y0]);
        self.names.insert(file.clone(), id);
        self.pics.insert(id, Pic { file: file.clone(), row, dots: unity::Image { w: x1 - x0, h: y1 - y0, px } });
        Some(file)
    }
    /// Colour and picture of the plain sheets (a figure's shadow).
    fn sheet(&self, link: &Val) -> Value {
        let Some((MATERIAL, m)) = self.books.rec(link.link().0) else { return Value::Null };
        let p = m.at("m_SavedProperties");
        let of = |k: &str| p.at("m_Colors").list().iter().find(|c| c.at("first").s() == k).map(|c| all(c.at("second"), &["r", "g", "b", "a"]));
        let ae = p.at("m_Floats").list().iter().find(|f| f.at("first").s() == "_AEmission").map_or(0.0, |f| f.at("second").f());
        json!({"name": m.at("m_Name").s().to_lowercase(), "ae": num(ae), "col": of("_TintColor").or(of("_Color")).unwrap_or(json!([1, 1, 1, 1]))})
    }
    fn walk(&mut self, object: i64, up: i64, path: &str, nodes: &mut Vec<Value>, paths: &mut HashMap<u32, usize>, clips: &mut Vec<i64>) {
        let Some((OBJECT, o)) = self.books.rec(object) else { return };
        let me = nodes.len();
        let name = o.at("m_Name").s().to_string();
        let path = if up < 0 { String::new() } else if path.is_empty() { name } else { format!("{path}/{name}") };
        let parts: Vec<(i32, Val)> = o.at("m_Component").list().iter().filter_map(|c| self.books.rec(c.at("component").link().0)).collect();
        // (the lettering on it is ours to write)
        let Some((_, place)) = parts.iter().find(|p| p.0 == PLACE) else { return };
        paths.insert(crc(&path), me);
        let mut n = Map::new();
        n.insert("up".into(), json!(up));
        n.insert("on".into(), json!(up < 0 || o.at("m_IsActive").yes()));
        n.insert("pos".into(), all(place.at("m_LocalPosition"), &["x", "y", "z"]));
        n.insert("rot".into(), all(place.at("m_LocalRotation"), &["x", "y", "z", "w"]));
        n.insert("scale".into(), all(place.at("m_LocalScale"), &["x", "y", "z"]));
        for (class, v) in &parts {
            let order = json!([v.at("m_SortingLayer").i(), v.at("m_SortingOrder").i()]);
            match *class {
                CAMERA if v.at("m_TargetTexture").link().0 == 0 => {
                    n.insert("half".into(), num(v.at("orthographic size").f()));
                }
                GROUP if v.at("m_Enabled").yes() => {
                    n.insert("group".into(), order);
                }
                SPRITE_DRAW => {
                    let pic = self.pic(v.at("m_Sprite").link().0);
                    let flat = json!({"on": v.at("m_Enabled").yes(), "pic": pic, "order": order, "col": all(v.at("m_Color"), &["r", "g", "b", "a"]), "flip": [v.at("m_FlipX").yes(), v.at("m_FlipY").yes()]});
                    n.insert("flat".into(), flat);
                }
                MESH_DRAW if v.at("m_Enabled").yes() => {
                    let s = v.at("m_Materials").list().first().map_or(Value::Null, |m| self.sheet(m));
                    n.insert("sheet".into(), json!({"order": order, "of": s}));
                }
                ANIMATOR | DIRECTOR if up < 0 => {
                    let l = if *class == ANIMATOR { v.at("m_Controller") } else { v.at("m_PlayableAsset") };
                    clips.push(l.link().0);
                }
                _ => {}
            }
        }
        nodes.push(Value::Object(n));
        for c in place.at("m_Children").list() {
            if let Some((_, t)) = self.books.rec(c.link().0) {
                self.walk(t.at("m_GameObject").link().0, me as i64, &path, nodes, paths, clips);
            }
        }
    }
    /// The animation: from the timeline if there is one, else the animator's.
    fn clip_of(&self, from: &[i64]) -> Option<Val> {
        let mut found = None;
        for id in from {
            let Some((_, v)) = self.books.rec(*id) else { continue };
            for t in v.at("m_Tracks").list() {
                let Some((_, t)) = self.books.rec(t.link().0) else { continue };
                for c in t.at("m_Clips").list() {
                    let Some((_, a)) = self.books.rec(c.at("m_Asset").link().0) else { continue };
                    if let Some((CLIP, k)) = self.books.rec(a.at("m_Clip").link().0) {
                        return Some(k);
                    }
                }
            }
            if let Some((CLIP, k)) = v.at("m_AnimationClips").list().first().and_then(|l| self.books.rec(l.link().0)) {
                found = Some(k);
            }
        }
        found
    }
    /// The curves as pieces `[start, a, b, c, d]` of `((a*t+b)*t+c)*t+d`.
    fn tracks(&mut self, v: &Val, paths: &HashMap<u32, usize>) -> Vec<Value> {
        let c = v.at("m_MuscleClip").at("m_Clip").at("data");
        let count = c.at("m_StreamedClip").at("curveCount").i() as usize;
        let mut curves: Vec<Vec<Vec<f32>>> = vec![vec![]; count];
        let w: Vec<u32> = c.at("m_StreamedClip").at("data").list().iter().map(|v| v.i() as u32).collect();
        let mut p = 0;
        while p + 1 < w.len() {
            let (t, n) = (f32::from_bits(w[p]), w[p + 1] as usize);
            p += 2;
            for k in w[p..].chunks_exact(5).take(n) {
                if let Some(c) = curves.get_mut(k[0] as usize) {
                    // (the first piece starts at minus infinity)
                    c.push([if t < -1e9 { -1e9 } else { t }].into_iter().chain(k[1..].iter().map(|b| f32::from_bits(*b))).collect());
                }
            }
            p += n * 5;
        }
        curves.extend(c.at("m_ConstantClip").at("data").list().iter().map(|f| vec![vec![-1e9, 0.0, 0.0, 0.0, f.f()]]));
        let swaps: Vec<i64> = v.at("m_ClipBindingConstant").at("pptrCurveMapping").list().iter().map(|l| l.link().0).collect();
        let (mut out, mut at) = (vec![], 0);
        for b in v.at("m_ClipBindingConstant").at("genericBindings").list() {
            let (class, attr) = (b.at("typeID").i(), b.at("attribute").i() as u32);
            let n = match (class, attr) {
                (4, 1 | 3 | 4) => 3,
                (4, 2) => 4,
                _ => 1,
            };
            let from = at;
            at += n;
            let Some(&node) = paths.get(&(b.at("path").i() as u32)) else { continue };
            let Some(mine) = curves.get(from..at) else { continue };
            if b.at("isPPtrCurve").yes() {
                if class == SPRITE_DRAW as i64 {
                    let keys: Vec<Value> = mine[0].iter().filter_map(|k| Some(json!([num(k[0]), self.pic(*swaps.get(k[4].round() as usize)?)?]))).collect();
                    out.push(json!({"node": node, "what": "pic", "k": keys}));
                }
                continue;
            }
            let what = match (class, attr) {
                (4, 1) => "pos",
                (4, 2) => "rot",
                (4, 3) => "scale",
                (4, 4) => "euler",
                (1, a) if a == crc("m_IsActive") => "on",
                (212, a) if a == crc("m_Enabled") => "shown",
                (212, a) if a == crc("m_Color.r") => "r",
                (212, a) if a == crc("m_Color.g") => "g",
                (212, a) if a == crc("m_Color.b") => "b",
                (212, a) if a == crc("m_Color.a") => "a",
                (_, a) if a & 0x0fff_ffff == crc("_AmbientIntensity") & 0x0fff_ffff => "light",
                (23, a) if a & 0x0fff_ffff == crc("_AEmission") & 0x0fff_ffff => "ae",
                _ => continue,
            };
            let c: Vec<Value> = mine.iter().map(|k| k.iter().map(|p| p.iter().map(|f| num(*f)).collect::<Value>()).collect::<Value>()).collect();
            out.push(json!({"node": node, "what": what, "c": c}));
        }
        out
    }
    /// One scene as text.
    pub fn part(&mut self, prefab: &str) -> Result<String, String> {
        let root = self.books.root(prefab).ok_or("not there")?;
        let (mut nodes, mut paths, mut clips) = (vec![], HashMap::new(), vec![]);
        self.walk(root, -1, "", &mut nodes, &mut paths, &mut clips);
        let clip = self.clip_of(&clips).ok_or("no animation")?;
        let tracks = self.tracks(&clip, &paths);
        Ok(json!({"end": num(clip.at("m_MuscleClip").at("m_StopTime").f()), "nodes": nodes, "tracks": tracks}).to_string())
    }
    /// The signs of the three prompts.
    pub fn signs(&mut self) {
        for b in 0..self.books.list.len() {
            let ids: Vec<i64> = self.books.list[b].objs.iter().filter(|o| o.class == unity::SPRITE).map(|o| o.id).collect();
            for id in ids {
                let name = self.books.rec(id).map_or(String::new(), |r| r.1.at("m_Name").s().to_string());
                if matches!(name.as_str(), "icon_dance" | "icon_throw_bouquet") {
                    self.pic(id);
                }
            }
        }
    }
    /// All pictures met: file, box row, dots.
    pub fn pictures(&self) -> impl Iterator<Item = (&str, &Value, &unity::Image)> {
        self.pics.values().map(|p| (p.file.as_str(), &p.row, &p.dots))
    }
}
