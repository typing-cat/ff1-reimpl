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
/// The tag a property's name carries in an animation.
const LOW: u32 = 0x0fff_ffff;
/// The slopes and the shade a material adds to its picture.
type Maps = (i64, i64);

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
fn f_of(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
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
    /// Slopes and shade: which pairs there are, whole, and cut to a picture.
    maps: Vec<Maps>,
    whole: HashMap<i64, Option<unity::Image>>,
    reliefs: BTreeMap<String, unity::Image>,
    /// The pairs of the nodes of the part being read.
    of_node: HashMap<usize, usize>,
}
impl Opera {
    pub fn new(list: Vec<Bundle>) -> Opera {
        Opera { sheets: list.iter().map(|_| HashMap::new()).collect(), books: Books::new(list), pics: BTreeMap::new(), names: HashMap::new(), maps: vec![], whole: HashMap::new(), reliefs: BTreeMap::new(), of_node: HashMap::new() }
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
    /// What a material does with light (`six_light.rs`), and its maps.
    fn matter(&mut self, link: &Val) -> (Value, Option<usize>) {
        let Some((MATERIAL, m)) = self.books.rec(link.link().0) else { return (Value::Null, None) };
        let shader = self.books.rec(m.at("m_Shader").link().0).map_or(String::new(), |s| s.1.at("m_ParsedForm").at("m_Name").s().to_string());
        let (kind, queue) = match shader.rsplit('/').next().unwrap_or("") {
            "LastOperaCastleStageSetFrontNew" => ("front", 2452),
            "LastOperaCastleStageSetBackNew" => ("back", 2000),
            "LastOperaChara" => ("figure", 2451),
            _ => ("plain", 3000),
        };
        let own = m.at("m_CustomRenderQueue").i();
        let p = m.at("m_SavedProperties");
        let floats = p.at("m_Floats").list();
        let v: Map<String, Value> = floats.iter().filter(|f| crate::six_light::NAMES.contains(&f.at("first").s())).map(|f| (f.at("first").s().to_string(), num(f.at("second").f()))).collect();
        let map = |k: &str| p.at("m_TexEnvs").list().iter().find(|t| t.at("first").s() == k).map_or(0, |t| t.at("second").at("m_Texture").link().0);
        let pair = (map("_NormalTex"), map("_OcclusionTex"));
        let maps = (kind != "plain" && pair != (0, 0)).then(|| {
            self.maps.iter().position(|m| *m == pair).unwrap_or_else(|| {
                self.maps.push(pair);
                self.maps.len() - 1
            })
        });
        let rim = m.at("m_ShaderKeywords").s().contains("_USE_RIM_LIGHT");
        (json!({"kind": kind, "queue": if own >= 0 { own } else { queue }, "rim": rim, "v": v, "relief": maps.map(|n| n.to_string())}), maps)
    }
    /// The slopes and shade that belong to a picture, at half its size as the
    /// original takes them.
    fn relief(&mut self, id: i64, maps: usize) -> Option<()> {
        let file = format!("{}.{maps}", self.pics.get(&id)?.file);
        if self.reliefs.contains_key(&file) {
            return None;
        }
        let k = *self.books.at.get(&id)?;
        let s = self.books.list[k].sprite(self.books.list[k].get(id)?).ok()?;
        let (tex, rect, off) = s.on_sheet();
        let (tw, th) = self.sheets[k].get(&tex).map(|t| (t.w as f32, t.h as f32))?;
        let (normal, shade) = self.maps[maps];
        for t in [normal, shade] {
            if !self.whole.contains_key(&t) {
                let im = self.books.at.get(&t).and_then(|&k| self.books.list[k].get(t).map(|o| (k, o))).and_then(|(k, o)| self.books.list[k].texture(o).map_err(|e| eprintln!("opera relief: {e}")).ok());
                self.whole.insert(t, im);
            }
        }
        let p = &self.pics[&id];
        let (x0, y0, full) = (f_of(&p.row[5]), f_of(&p.row[6]), f_of(&p.row[1]));
        let (w, h) = (p.dots.w.div_ceil(2), p.dots.h.div_ceil(2));
        // The mean over a piece two dots wide.
        let mean = |t: &unity::Image, u: f32, v: f32| -> [u32; 3] {
            let span = |c: f32, n: usize, of: f32| {
                let (a, b) = ((c - 1.0 / of) * n as f32, (c + 1.0 / of) * n as f32);
                let a = a.round().clamp(0.0, n as f32 - 1.0) as usize;
                (a, (b.round() as usize).clamp(a + 1, n))
            };
            let ((xa, xb), (ya, yb)) = (span(u, t.w, tw), span(v, t.h, th));
            let mut sum = [0u32; 3];
            for y in ya..yb {
                for x in xa..xb {
                    (0..3).for_each(|c| sum[c] += t.px[(y * t.w + x) * 4 + c] as u32);
                }
            }
            sum.map(|s| s / ((xb - xa) * (yb - ya)) as u32)
        };
        let mut px = Vec::with_capacity(w * h * 4);
        for j in 0..h {
            for i in 0..w {
                let (x, y) = (x0 + 2.0 * i as f32 + 1.0, full - (y0 + 2.0 * j as f32 + 1.0));
                let (u, v) = ((rect[0] + x - off[0]) / tw, 1.0 - (rect[1] + y - off[1]) / th);
                let n = self.whole[&normal].as_ref().map_or([128, 128, 255], |t| mean(t, u, v));
                let o = self.whole[&shade].as_ref().map_or(255, |t| mean(t, u, v)[0]);
                px.extend([n[0] as u8, n[1] as u8, n[2] as u8, o as u8]);
            }
        }
        self.reliefs.insert(file, unity::Image { w, h, px });
        None
    }
    /// Colour and picture of the plain sheets (a figure's shadow).
    fn sheet(&self, link: &Val) -> Value {
        let Some((MATERIAL, m)) = self.books.rec(link.link().0) else { return Value::Null };
        let p = m.at("m_SavedProperties");
        let of = |k: &str| p.at("m_Colors").list().iter().find(|c| c.at("first").s() == k).map(|c| all(c.at("second"), &["r", "g", "b", "a"]));
        let ae = p.at("m_Floats").list().iter().find(|f| f.at("first").s() == "_AEmission").map_or(0.0, |f| f.at("second").f());
        json!({"name": m.at("m_Name").s().to_lowercase(), "ae": num(ae), "queue": match m.at("m_CustomRenderQueue").i() { q if q >= 0 => q, _ => 3000 }, "col": of("_TintColor").or(of("_Color")).unwrap_or(json!([1, 1, 1, 1]))})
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
                    let id = v.at("m_Sprite").link().0;
                    let pic = self.pic(id);
                    let (matter, maps) = v.at("m_Materials").list().first().map_or((Value::Null, None), |m| self.matter(m));
                    if let Some(k) = maps {
                        self.of_node.insert(me, k);
                        self.relief(id, k);
                    }
                    n.insert("matter".into(), matter);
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
                    let keys: Vec<Value> = mine[0].iter().map(|k| {
                        // (an empty one: nothing is drawn)
                        let id = swaps.get(k[4].round() as usize).copied().unwrap_or(0);
                        let pic = self.pic(id);
                        if let Some(k) = self.of_node.get(&node).copied() {
                            self.relief(id, k);
                        }
                        json!([num(k[0]), pic.unwrap_or_default()])
                    }).collect();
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
                (23, a) if a & LOW == crc("_AEmission") & LOW => "ae",
                (_, a) => match crate::six_light::NAMES.iter().find(|n| crc(n) & LOW == a & LOW) {
                    Some(n) => n,
                    None => continue,
                },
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
        self.of_node.clear();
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
    /// Slopes and shade by file.
    pub fn reliefs(&self) -> impl Iterator<Item = (&String, &unity::Image)> {
        self.reliefs.iter()
    }
    /// All pictures met: file, box row, dots.
    pub fn pictures(&self) -> impl Iterator<Item = (&str, &Value, &unity::Image)> {
        self.pics.values().map(|p| (p.file.as_str(), &p.row, &p.dots))
    }
}
