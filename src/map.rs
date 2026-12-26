//! Maps (tiles, walls, terrain, things placed on them) and sprite sheets.
use crate::data::Data;
use crate::gfx::{Img, Opt, O};
use crate::water::{Look, Pool, Sea, Wet};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub struct Frame {
    pub rect: (i32, i32, i32, i32),
    pub ox: f32,
    pub oy: f32,
    pub flip: bool,
    pub alpha: f32,
    /// The picture's name in the sheet (for the frame log).
    pub name: String,
}
pub struct Anim {
    pub frames: Vec<Frame>,
    /// Seconds for one full run through the frames.
    pub cycle: f32,
    /// 0 once, 1 loop, 3 there and back.
    pub mode: i32,
    pub next: String,
}
impl Anim {
    pub fn copy(&self) -> Anim {
        let frames = self.frames.iter().map(|f| Frame { rect: f.rect, ox: f.ox, oy: f.oy, flip: f.flip, alpha: f.alpha, name: f.name.clone() }).collect();
        Anim { frames, cycle: self.cycle, mode: self.mode, next: self.next.clone() }
    }
    pub fn frame(&self, t: f32, repeat: i32) -> &Frame {
        let n = self.frames.len();
        let per = (self.cycle / n as f32).max(0.001);
        let k = (t / per) as usize;
        let looped = repeat < 0 || (repeat == 0 && self.mode != 0) || (k / n) < repeat.max(1) as usize;
        &self.frames[if looped { k % n } else { n - 1 }]
    }
}
pub struct Sheet {
    pub img: Img,
    pub rects: HashMap<String, (i32, i32, i32, i32)>,
    pub anims: HashMap<String, Anim>,
}

fn js(v: &Value, k: &str) -> f32 {
    v[k].as_f64().unwrap_or(0.0) as f32
}

impl Sheet {
    pub fn load(dir: &Path, name: &str) -> Option<Sheet> {
        let img = Img::load(&dir.join(format!("{name}.png")))?;
        let mut rects = HashMap::new();
        for l in std::fs::read_to_string(crate::games::resolve(&dir.join(format!("{name}.txt")))).ok()?.lines() {
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() >= 4 {
                let n = |i: usize| c[i].parse().unwrap_or(0);
                rects.insert(c[0].to_string(), (n(1), 0, n(2), n(3)));
            }
        }
        let mut s = Sheet { img, rects, anims: HashMap::new() };
        if let Ok(t) = std::fs::read_to_string(crate::games::resolve(&dir.join(format!("{name}.json")))) {
            if let Ok(v) = serde_json::from_str::<Value>(&t) {
                for a in v["animation"].as_array().into_iter().flatten() {
                    if let Some((n, a)) = s.parse_anim(a) {
                        s.anims.entry(n).or_insert(a);
                    }
                }
            }
        }
        Some(s)
    }
    pub fn parse_anim(&self, a: &Value) -> Option<(String, Anim)> {
        let mirrored = a["is_reverse"].as_bool().unwrap_or(false);
        let frames: Vec<Frame> = a["frames"]
            .as_array()?
            .iter()
            .filter_map(|f| {
                let name = f["sprite_name"].as_str()?;
                let rect = *self.rects.get(name)?;
                Some(Frame { rect, ox: js(f, "offsetx"), oy: js(f, "offsety"), flip: f["flip"].as_bool().unwrap_or(false) != mirrored, alpha: f["alpha"].as_f64().unwrap_or(1.0) as f32, name: name.to_string() })
            })
            .collect();
        if frames.is_empty() {
            return None;
        }
        Some((
            a["name"].as_str()?.trim().to_string(),
            Anim { frames, cycle: js(a, "play_speed").max(0.01), mode: a["play_mode"].as_i64().unwrap_or(0) as i32, next: a["next_anim_name"].as_str().unwrap_or("").to_string() },
        ))
    }
}

/// Keeps sprite sheets in memory once loaded.
#[derive(Default)]
pub struct Sheets {
    pub dir: PathBuf,
    pub all: HashMap<String, Option<Rc<Sheet>>>,
    /// Sand blowing over the picture, loaded when the opening needs it.
    pub sand: Option<Img>,
}
impl Sheets {
    /// A sheet that was loaded before.
    pub fn peek(&self, name: &str) -> Option<&Sheet> {
        self.all.get(&name.to_lowercase())?.as_deref()
    }
    pub fn get(&mut self, name: &str) -> Option<Rc<Sheet>> {
        if name.is_empty() || name == "None" {
            return None;
        }
        let name = name.to_lowercase();
        if let Some(s) = self.all.get(&name) {
            return s.clone();
        }
        let s = Sheet::load(&self.dir, &name).map(Rc::new);
        self.all.insert(name, s.clone());
        s
    }
}

/// Something placed on a map.
#[derive(Clone, Debug, Default)]
pub struct Obj {
    pub id: i32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// How many dots it lies beside its tile; only effects do.
    pub off: (f32, f32),
    /// 0 bottom, 1 ground, 2 upper.
    pub layer: u8,
    /// The corners of a drawn line (a route people walk), in tiles.
    pub path: Vec<(i32, i32)>,
    /// The line closes (a polygon): its walkers go round and round.
    pub ring: bool,
    num: HashMap<String, i32>,
    txt: HashMap<String, String>,
}
impl Obj {
    /// A person made by the program: its kind, what it does when met and
    /// the script it plays.
    pub fn person(action: i32, script: i32) -> Obj {
        let num = [("object_type", 6), ("action_id", action), ("script_id", script), ("accept_action_direction", 15)];
        Obj { layer: 2, num: num.iter().map(|(k, v)| (k.to_string(), *v)).collect(), ..Obj::default() }
    }
    pub fn i(&self, k: &str) -> i32 {
        self.num.get(k).copied().unwrap_or(0)
    }
    /// Whether the data says no; saying nothing isn't no.
    pub fn no(&self, k: &str) -> bool {
        self.num.get(k) == Some(&0)
    }
    /// The tiles a drawn line leads over, one after another.
    pub fn tiles(&self) -> Vec<(i32, i32)> {
        let mut out: Vec<(i32, i32)> = Vec::new();
        let back = self.path.first().filter(|_| self.ring && self.path.first() != self.path.last());
        for &(x, y) in self.path.iter().chain(back) {
            let Some(&(a, b)) = out.last() else {
                out.push((x, y));
                continue;
            };
            let n = (x - a).abs().max((y - b).abs());
            out.extend((1..=n).map(|k| (a + (x - a) * k / n, b + (y - b) * k / n)));
        }
        if back.is_some() {
            out.pop();
        }
        out
    }
    pub fn s(&self, k: &str) -> &str {
        self.txt.get(k).map_or("", |s| s.as_str())
    }
    /// The number that opens a door-like area; some have only their own.
    pub fn region(&self) -> i32 {
        match self.i("object_id") {
            0 => -self.i("entity_id"),
            n => n,
        }
    }
    pub fn kind(&self) -> i32 {
        self.i("object_type")
    }
    /// The same thing on another layer.
    pub fn on(&self, layer: u8) -> Obj {
        Obj { layer, ..self.clone() }
    }
    pub fn covers(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w.max(1) && y >= self.y && y < self.y + self.h.max(1)
    }
}

pub struct TileAnim {
    pub frames: Vec<(u16, u32)>,
    pub total: u32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Cover {
    Clear,
    Solid,
    Mixed,
}

/// See `field::Regions::ms`.
pub const HELD: i32 = -100;

pub struct Map {
    pub id: i32,
    pub dir: PathBuf,
    pub w: i32,
    pub h: i32,
    pub wrap: bool,
    /// One of the worlds, walked in small (`Data::is_world`).
    pub world: bool,
    sheet: Img,
    cols: i32,
    cover: Vec<Cover>,
    /// bottom, ground, upper, ceiling; tile number + 1.
    pub layers: [Vec<u16>; 4],
    water: [Vec<u16>; 4],
    pub anims: HashMap<u16, TileAnim>,
    pub walls: [Vec<u8>; 3],
    pub terrain: Vec<u8>,
    damage: Vec<u8>,
    pub blocked_for: Vec<Vec<u8>>,
    pub encounter_cells: Vec<i32>,
    pub objs: Vec<Obj>,
    pub far: Vec<Pane>,
    pub near: Vec<Pane>,
    /// The part of the sheet that is this place (FFVI's MapRange), in tiles:
    /// left, top, width, height. Nothing shows beyond it.
    pub range: (i32, i32, i32, i32),
    sea: Option<Sea>,
    pool: Option<Pool>,
    /// How the water of the lowest layer and of the others looks.
    looks: Option<[Look; 2]>,
    /// What scenes made of it (command Water), layer by layer: its look and
    /// how many dots higher it stands.
    tuned: std::sync::RwLock<[(Option<Look>, i32); 3]>,
    /// Each tile's colour on average, with how much of it is solid as its
    /// alpha: seen from far off in the view from the air.
    means: Vec<u32>,
    /// What shows where there is no map (the tile group's `backdrop`).
    /// Scripts may change it (BackdropColor).
    pub backdrop: std::sync::atomic::AtomicU32,
    /// How many of a figure's lowest rows count as its body here (the tile
    /// group's `body_threshold`; only some of FFVI's maps set it).
    body: Option<i32>,
    /// Hidden passages (`hidden_passage.json`): which passage each place
    /// belongs to (0 none), the two-picture tiles that draw them (first
    /// picture hidden, second see-through), and the passage the party is in.
    passage: Vec<u16>,
    passage_tiles: std::collections::HashSet<u16>,
    pub reveal: std::sync::atomic::AtomicU16,
}
/// Which tiles of a layer to draw: all; all but those over the hidden
/// passage the party is in; only those; only those over other passages.
#[derive(Clone, Copy)]
enum Pick {
    All,
    Shut,
    Open,
    Cover,
}
/// A map in small, and which tiles it covers.
pub struct Small {
    pub img: Img,
    part: (i32, i32, i32, i32),
}
impl Small {
    /// Where a tile lies on the picture when it is shown `w` by `h` large.
    pub fn spot(&self, x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
        let (px, py, pw, ph) = self.part;
        (((x - px) * 2 + 1) * w / (pw * 2), ((y - py) * 2 + 1) * h / (ph * 2))
    }
}
/// A picture behind or over the whole map (FarBGLayer, NearBGLayer): skies and
/// hills; clouds, their shadows, rain, the dark round a lamp.
pub struct Pane {
    /// 1 and up, as scenes call them (遠景１, 近景１).
    pub n: u8,
    img: Img,
    /// The sheet's size, and how the picture fills it: a left and a right (top
    /// and bottom) edge used once, the middle repeated between them.
    size: (i32, i32),
    across: (i32, i32, i32),
    down: (i32, i32, i32),
    /// It goes round without end (auto_scroll).
    auto: bool,
    speed: (f32, f32),
    /// How fast it follows the view, across and down (0 stays put).
    follow: (f32, f32),
    /// Where the layer is put (its offset).
    at: (f32, f32),
    /// Which of nine points of the view it hangs from, row by row, where it
    /// doesn't follow the view.
    pivot: i32,
    /// It darkens by its colour, whatever its alpha (blend_type 2).
    dark: bool,
    /// How solid it is round the party; solid beyond this picture's edge.
    mask: Option<Img>,
    /// The effect that fills the sheet instead of a picture (its map object):
    /// mist, sparks, filmed on 512 by 512 dots.
    pub film: i32,
    /// Whether it shows before any scene says so.
    pub on: bool,
}

impl Pane {
    fn read(dir: &Path, l: &Value, name: &str) -> Option<Pane> {
        let props = |k: &str| l["properties"].as_array().into_iter().flatten().find(|q| q["name"] == k).map(|q| &q["value"]);
        let num = |k: &str| props(k).map_or(0.0, |v| v.as_f64().unwrap_or(f64::from(u8::from(v.as_bool().unwrap_or(false)))) as f32);
        let word = |k: &str| props(k).and_then(|v| v.as_str()).unwrap_or("");
        let file = |p: &str| p.rsplit('/').next().unwrap_or("").to_lowercase();
        let first = word("textures").split(',').next().unwrap_or("");
        let film = if num("screen_effect") > 0.0 { num("asset_id") as i32 } else { 0 };
        let img = if film > 0 { Img::new(512, 512) } else { Img::load(&dir.join(file(if first.is_empty() { l["image"].as_str().unwrap_or("") } else { first })))? };
        let mask = Some(word("mask_asset")).filter(|m| !m.is_empty()).and_then(|m| Img::load(&dir.join(format!("{}.png", m.to_lowercase()))));
        let when = |k: &str, on: &str| if num(on) > 0.0 { num(k) } else { 0.0 };
        let n = |k: &str| num(k) as i32;
        let or = |a: i32, b: i32| if a > 0 { a } else { b };
        Some(Pane {
            n: name.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or(1),
            size: (or(n("width"), img.w), or(n("height"), img.h)),
            across: (n("h_left_width"), or(n("h_center_width"), img.w), n("h_right_width")),
            down: (n("v_top_height"), or(n("v_center_height"), img.h), n("v_bottom_height")),
            auto: num("auto_scroll") > 0.0,
            speed: (when("h_speed", "auto_scroll"), when("v_speed", "auto_scroll")),
            follow: (when("h_manual_speed_scale", "h_manual_scroll"), when("v_manual_speed_scale", "v_manual_scroll")),
            // Filmed ones start at the map's corner whatever their offset says
            // (FFII maps 184 and 187: no seam where it would put one).
            at: if film > 0 { (0.0, 0.0) } else { (l["offsetx"].as_f64().unwrap_or(0.0) as f32, l["offsety"].as_f64().unwrap_or(0.0) as f32) },
            pivot: n("pivot_type"),
            dark: num("blend_type") == 2.0,
            mask,
            film,
            on: props("active").and_then(|v| v.as_bool()).unwrap_or(true),
            img,
        })
    }
    /// The picture's column for one of the sheet's; -1 beyond its edges.
    fn column(&self, k: i32) -> i32 {
        let (l, c, r) = self.across;
        let w = self.size.0;
        let u = if l + r == 0 {
            k.rem_euclid(c)
        } else if k < 0 || k >= w {
            return -1;
        } else if k < l {
            k
        } else if k >= w - r {
            l + c + k - (w - r)
        } else {
            l + (k - l) % c
        };
        u % self.img.w
    }
    /// Whether it repeats up and down without end.
    fn round(&self) -> bool {
        self.auto && self.speed.1 != 0.0 || self.down.0 + self.down.2 == 0 && self.size.1 > self.img.h
    }
    /// The same for rows; the middle repeats from the lower edge up. A picture
    /// behind the map goes on with its edge where our taller view passes it.
    fn row(&self, k: i32, near: bool) -> i32 {
        let (t, c, b) = self.down;
        let h = self.size.1;
        let round = self.round();
        let k = if round {
            k
        } else if near && !(0..h).contains(&k) {
            return -1;
        } else {
            k.clamp(0, h - 1)
        };
        let u = if k < t && !round {
            k
        } else if k >= h - b && !round {
            t + c + k - (h - b)
        } else {
            t + c - 1 - (h - b - 1 - k).rem_euclid(c)
        };
        u.rem_euclid(self.img.h)
    }
}
fn data16(l: &Value) -> Vec<u16> {
    l["data"].as_array().map_or(Vec::new(), |a| a.iter().map(|v| v.as_i64().unwrap_or(0) as u16).collect())
}
fn read(p: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(crate::games::resolve(p)).ok()?).ok()
}

/// Wall numbers: 1 shut on all sides, 2 top, 3 right, 4 bottom, 5 left,
/// 6 top and bottom, 7 left and right.  Sides count 0 up, 1 right, 2 down, 3 left.
/// 8 to 11 line slanting stairs and are never stood on (`stair`).
pub fn edge(wall: u8, side: usize) -> bool {
    match wall {
        0 => false,
        1 => true,
        2..=5 => side == wall as usize - 2,
        6 => side % 2 == 0,
        7 => side % 2 == 1,
        8..=11 => true,
        _ => false,
    }
}
/// The tiles along slanting stairs (FFVI only): a step towards one goes on
/// slantwise, over the stairs.  10 lies above and 8 below stairs that rise to
/// the right, 11 above and 9 below those that rise to the left; from its other
/// two sides each is a wall (all sixteen ways measured in the original).
/// Answers the sideways and the up or down half of the step.
pub fn stair(wall: u8, dir: usize) -> Option<(usize, usize)> {
    match (wall, dir) {
        (8, 1) | (10, 0) => Some((1, 0)),
        (8, 2) | (10, 3) => Some((3, 2)),
        (9, 2) | (11, 1) => Some((1, 2)),
        (9, 3) | (11, 0) => Some((3, 0)),
        _ => None,
    }
}

pub fn read_objs(p: &Path) -> Vec<Obj> {
    fn walk(l: &Value, out: &mut Vec<Obj>) {
        let name = l["name"].as_str().unwrap_or("");
        let layer = if name.starts_with("Bottom") {
            0
        } else if name.starts_with("Ground") {
            1
        } else {
            2
        };
        for o in l["objects"].as_array().into_iter().flatten() {
            let mut b = Obj { id: o["id"].as_i64().unwrap_or(0) as i32, name: o["name"].as_str().unwrap_or("").into(), layer, ..Obj::default() };
            let f = |k: &str| js(o, k);
            b.x = (f("x") / 16.0).floor() as i32;
            b.y = (f("y") / 16.0).floor() as i32 - i32::from(!o["gid"].is_null());
            b.off = (f("x").rem_euclid(16.0), f("y").rem_euclid(16.0));
            b.w = (f("width") / 16.0).round() as i32;
            b.h = (f("height") / 16.0).round() as i32;
            b.ring = o["polyline"].is_null() && !o["polygon"].is_null();
            b.path = o[if b.ring { "polygon" } else { "polyline" }].as_array().into_iter().flatten().map(|p| (((f("x") + js(p, "x")) / 16.0).floor() as i32, ((f("y") + js(p, "y")) / 16.0).floor() as i32)).collect();
            for q in o["properties"].as_array().into_iter().flatten() {
                let k = q["name"].as_str().unwrap_or("").to_string();
                match &q["value"] {
                    Value::Bool(v) => {
                        b.num.insert(k, *v as i32);
                    }
                    Value::Number(v) => {
                        b.num.insert(k, v.as_f64().unwrap_or(0.0) as i32);
                    }
                    Value::String(s) => {
                        b.txt.insert(k, s.clone());
                    }
                    _ => {}
                }
            }
            out.push(b);
        }
        for x in l["layers"].as_array().into_iter().flatten() {
            walk(x, out);
        }
    }
    let mut out = Vec::new();
    if let Some(v) = read(p) {
        walk(&v, &mut out);
    }
    out
}

impl Map {
    /// Folder of a map below `gamedata/map`.
    pub fn folder(d: &Data, id: i32) -> PathBuf {
        let a = d.s("map", id, "map_name").to_lowercase();
        let parts: Vec<&str> = a.split('_').collect();
        let group = parts[..parts.len().min(2)].join("_");
        d.root.join("map").join(group).join(a)
    }
    pub fn load(d: &Data, id: i32) -> Result<Map, String> {
        let dir = Map::folder(d, id);
        let t = read(&dir.join("tilemap.json")).ok_or(format!("map {id}: {} is missing", dir.display()))?;
        let ts = &t["tilesets"][0];
        let sheet = dir.parent().unwrap().join(ts["image"].as_str().unwrap_or("").to_lowercase());
        let mut sheet = Img::load(&sheet).ok_or(format!("{} is missing", sheet.display()))?;
        // The tile sheets are stored bottom row first; turn them the right way up.
        sheet.flip_v();
        let (w, h) = (t["width"].as_i64().unwrap_or(1) as i32, t["height"].as_i64().unwrap_or(1) as i32);
        let cols = sheet.w / 16;
        let rows = sheet.h / 16;
        let mut m = Map {
            id,
            dir: dir.clone(),
            w,
            h,
            wrap: d.i("map", id, "loop_type") == 3,
            world: d.is_world(id),
            cols,
            cover: Vec::new(),
            layers: Default::default(),
            water: Default::default(),
            anims: HashMap::new(),
            walls: Default::default(),
            terrain: Vec::new(),
            damage: Vec::new(),
            blocked_for: Vec::new(),
            encounter_cells: Vec::new(),
            objs: Vec::new(),
            far: Vec::new(),
            near: Vec::new(),
            range: (0, 0, w, h),
            sea: None,
            pool: None,
            looks: None,
            tuned: Default::default(),
            means: Vec::new(),
            backdrop: std::sync::atomic::AtomicU32::new(0xff000000),
            body: None,
            passage: Vec::new(),
            passage_tiles: Default::default(),
            reveal: Default::default(),
            sheet,
        };
        for i in 0..cols * rows {
            let (sx, sy) = m.tile_at(i as u16);
            let mut solid = 0;
            let mut sum = [0u32; 3];
            for y in 0..16 {
                for x in 0..16 {
                    let p = m.sheet.px[((sy + y) * m.sheet.w + sx + x) as usize];
                    if p >> 24 > 127 {
                        solid += 1;
                        for (k, v) in sum.iter_mut().enumerate() {
                            *v += p >> (16 - 8 * k) & 255;
                        }
                    }
                }
            }
            let n = (solid as u32).max(1);
            m.means.push(((solid as u32 * 255 / 256) << 24) | (sum[0] / n) << 16 | (sum[1] / n) << 8 | sum[2] / n);
            m.cover.push(match solid {
                0 => Cover::Clear,
                256 => Cover::Solid,
                _ => Cover::Mixed,
            });
        }
        for x in ts["tiles"].as_array().into_iter().flatten() {
            let frames: Vec<(u16, u32)> = x["animation"].as_array().into_iter().flatten().map(|a| (a["tileid"].as_i64().unwrap_or(0) as u16, a["duration"].as_i64().unwrap_or(1) as u32)).collect();
            if frames.len() > 1 {
                let total = frames.iter().map(|f| f.1).sum();
                m.anims.insert(x["id"].as_i64().unwrap_or(0) as u16, TileAnim { frames, total });
            }
        }
        m.walk_layers(d, &t, 1.0);
        for i in 0..3 {
            if m.layers[i].is_empty() {
                m.layers[i] = vec![0; (w * h) as usize];
            }
        }
        if m.water.iter().any(|l| l.iter().any(|&t| t != 0)) {
            m.pool = Pool::load(&d.root.join("effect"));
        }
        if let Some(c) = read(&dir.join("collision.json")) {
            fn walls(l: &Value, m: &mut Map) {
                let n = l["name"].as_str().unwrap_or("");
                if let Some(i) = ["BottomCollision", "GroundCollision", "UpperCollision"].iter().position(|x| *x == n) {
                    m.walls[i] = data16(l).into_iter().map(|v| v as u8).collect();
                }
                for x in l["layers"].as_array().into_iter().flatten() {
                    walls(x, m);
                }
            }
            walls(&c, &mut m);
        }
        let bytes = |f: &str| -> Vec<Vec<u16>> { read(&dir.join(f)).map_or(Vec::new(), |v| v["layers"].as_array().into_iter().flatten().map(data16).collect()) };
        m.terrain = bytes("attribute.json").into_iter().next().unwrap_or_default().into_iter().map(|v| v as u8).collect();
        m.damage = bytes("damage.json").into_iter().next().unwrap_or_default().into_iter().map(|v| v as u8).collect();
        m.blocked_for = bytes("transportation.json").into_iter().map(|l| l.into_iter().map(|v| v as u8).collect()).collect();
        if let Some(v) = read(&dir.join("encount_grid.json")) {
            m.encounter_cells = v["cells"].as_array().into_iter().flatten().map(|c| c.as_str().and_then(|s| s.parse().ok()).or(c.as_i64().map(|i| i as i32)).unwrap_or(0)).collect();
        }
        m.objs = read_objs(&dir.join("entity_default.json"));
        if let Some(o) = m.objs.iter().find(|o| o.kind() == 27 && o.w > 0 && o.h > 0) {
            m.range = (o.x.max(0), o.y.max(0), o.w.min(w - o.x.max(0)), o.h.min(h - o.y.max(0)));
            let (l, t, rw, rh) = m.range;
            for s in m.layers.iter_mut().chain(m.water.iter_mut()) {
                for (i, v) in s.iter_mut().enumerate() {
                    let (x, y) = (i as i32 % w, i as i32 / w);
                    if x < l || y < t || x >= l + rw || y >= t + rh {
                        *v = 0;
                    }
                }
            }
        }
        if let Some(v) = read(&dir.join("hidden_passage.json")) {
            m.read_passages(&v);
        }
        Ok(m)
    }
    fn walk_layers(&mut self, d: &Data, l: &Value, op: f32) {
        let name = l["name"].as_str().unwrap_or("");
        let op = op * l["opacity"].as_f64().unwrap_or(1.0) as f32;
        // "#aarrggbb", the colour around the map.
        for q in l["properties"].as_array().into_iter().flatten().filter(|q| q["name"] == "body_threshold") {
            self.body = q["value"].as_i64().map(|v| v as i32);
        }
        for q in l["properties"].as_array().into_iter().flatten().filter(|q| q["name"] == "backdrop") {
            if let Some(c) = q["value"].as_str().and_then(|v| u32::from_str_radix(v.trim_start_matches('#'), 16).ok()) {
                self.backdrop.store(c | 0xff000000, std::sync::atomic::Ordering::Relaxed);
            }
        }
        match l["type"].as_str().unwrap_or("") {
            "tilelayer" => {
                if let Some(i) = ["BottomLayer", "GroundLayer", "UpperLayer", "CeilLayer"].iter().position(|x| *x == name) {
                    self.layers[i] = data16(l);
                } else if let Some(i) = ["BottomWater", "GroundWater", "UpperWater"].iter().position(|x| *x == name) {
                    self.water[i] = data16(l);
                }
            }
            "group" if name == "WaterGroup" => self.looks = Some([true, false].map(|b| Look::read(&l["properties"], b, d.game))),
            // The worlds' sea: its light map and colours are the map's own.
            "imagelayer" if name.starts_with("FarBG") && l["image"].as_str().is_some_and(|i| i.to_lowercase().contains("water_controller")) => {
                self.sea = Sea::load(&d.root.join("map").join("far"), l["image"].as_str().unwrap_or(""), &l["properties"]);
            }
            "imagelayer" => {
                if let Some(p) = Pane::read(&d.root.join("map").join("far"), l, name) {
                    if name.starts_with("Near") { &mut self.near } else { &mut self.far }.push(p);
                }
            }
            _ => {}
        }
        for x in l["layers"].as_array().into_iter().flatten() {
            self.walk_layers(d, x, op);
        }
    }
    /// Marks the hidden passages: each run of joined places is one passage,
    /// and the passage tiles just beside one (the wall it goes through) go
    /// with it.
    fn read_passages(&mut self, v: &Value) {
        fn cells(l: &Value, out: &mut Vec<bool>) {
            if l["type"] == "tilelayer" {
                for (i, x) in data16(l).into_iter().enumerate() {
                    if x != 0 && i < out.len() {
                        out[i] = true;
                    }
                }
            }
            for x in l["layers"].as_array().into_iter().flatten() {
                cells(x, out);
            }
        }
        let n = (self.w * self.h) as usize;
        let mut hid = vec![false; n];
        cells(v, &mut hid);
        if !hid.contains(&true) {
            return;
        }
        // The two-picture tiles that lie in a passage draw it; ones that keep
        // changing quickly (water) are left alone.
        for l in &self.layers {
            for (i, &t) in l.iter().enumerate() {
                let Some(t) = t.checked_sub(1) else { continue };
                if hid.get(i) == Some(&true) && self.anims.get(&t).is_some_and(|a| a.frames.len() == 2 && a.frames[0].1 >= 100) {
                    self.passage_tiles.insert(t);
                }
            }
        }
        self.passage = vec![0; n];
        let mut next = 0u16;
        for s in 0..n {
            if !hid[s] || self.passage[s] != 0 {
                continue;
            }
            next += 1;
            let mut todo = vec![s];
            self.passage[s] = next;
            while let Some(i) = todo.pop() {
                let (x, y) = ((i as i32) % self.w, (i as i32) / self.w);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if let Some(j) = self.idx(x + dx, y + dy) {
                        if hid[j] && self.passage[j] == 0 {
                            self.passage[j] = next;
                            todo.push(j);
                        }
                    }
                }
            }
        }
        for i in 0..n {
            if hid[i] || !self.layers.iter().any(|l| l.get(i).and_then(|t| t.checked_sub(1)).is_some_and(|t| self.passage_tiles.contains(&t))) {
                continue;
            }
            let (x, y) = ((i as i32) % self.w, (i as i32) / self.w);
            let near = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)].iter().find_map(|(dx, dy)| self.idx(x + dx, y + dy).filter(|&j| hid[j]).map(|j| self.passage[j]));
            self.passage[i] = near.unwrap_or(0);
        }
    }
    /// Rows of a figure's picture that nearly solid tiles cover here; what is
    /// above them, the original draws after those tiles.
    pub fn body_rows(&self, game: u8, h: i32) -> i32 {
        self.body.unwrap_or(if game == 6 { h / 4 } else { body_rows(h) }).clamp(0, h)
    }
    /// Whether a layer is wholly solid at a dot of the map as it is drawn.
    /// Tiles meant to let heads show over them have a slightly lower alpha
    /// (mostly 252).
    pub fn solid_dot(&self, n: usize, x: i32, y: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32, by: &crate::field::Slide) -> bool {
        let (x, y) = (x + by.at.0.floor() as i32, y - by.at.1.floor() as i32);
        let x = if by.v.0 != 0.0 { x.rem_euclid(self.w * 16) } else { x };
        let y = if by.v.1 != 0.0 { y.rem_euclid(self.h * 16) } else { y };
        let (tx, ty) = (x.div_euclid(16), y.div_euclid(16));
        let Some(i) = self.idx(tx, ty) else { return false };
        let Some(&t) = self.layers[n].get(i) else { return false };
        if self.opened(t, i) {
            return false;
        }
        let Some(t) = self.shown(t, ms, tx, ty, open) else { return false };
        match self.cover.get(t as usize) {
            Some(Cover::Solid) => true,
            Some(Cover::Mixed) => {
                let (sx, sy) = self.tile_at(t);
                self.sheet.px[((sy + y.rem_euclid(16)) * self.sheet.w + sx + x.rem_euclid(16)) as usize] >> 24 == 255
            }
            _ => false,
        }
    }
    /// The hidden passage a place is in (0 none).
    pub fn passage_at(&self, x: i32, y: i32) -> u16 {
        self.idx(x, y).and_then(|i| self.passage.get(i)).copied().unwrap_or(0)
    }
    /// Where a tile is on the (upright) sheet: numbered left to right, top to bottom.
    fn tile_at(&self, t: u16) -> (i32, i32) {
        let t = t as i32;
        ((t % self.cols) * 16, (t / self.cols) * 16)
    }
    pub fn norm(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        if self.wrap {
            Some((x.rem_euclid(self.w), y.rem_euclid(self.h)))
        } else {
            (x >= 0 && y >= 0 && x < self.w && y < self.h).then_some((x, y))
        }
    }
    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        self.norm(x, y).map(|(x, y)| (y * self.w + x) as usize)
    }
    pub fn terrain_at(&self, x: i32, y: i32) -> i32 {
        self.idx(x, y).and_then(|i| self.terrain.get(i)).map_or(0, |&v| v as i32)
    }
    fn wall_kind(&self, x: i32, y: i32, layer: u8) -> u8 {
        let Some(i) = self.idx(x, y) else { return 1 };
        let w = &self.walls[layer as usize];
        if w.is_empty() {
            // Maps with a single wall layer use it for everybody.
            return match self.walls.iter().find(|w| !w.is_empty()) {
                Some(w) => w.get(i).copied().unwrap_or(1),
                None => 0,
            };
        }
        w.get(i).copied().unwrap_or(1)
    }
    pub fn wall(&self, x: i32, y: i32, layer: u8) -> bool {
        matches!(self.wall_kind(x, y, layer), 1 | 8..=11)
    }
    /// Whether a step runs onto slanting stairs, and which way they lead.
    pub fn stairs(&self, x: i32, y: i32, dir: usize, layer: u8) -> Option<(usize, usize)> {
        use crate::field::{DX, DY};
        stair(self.wall_kind(x + DX[dir], y + DY[dir], layer), dir)
    }
    /// Whether a step in a direction runs into a wall or a closed edge.
    pub fn step_blocked(&self, x: i32, y: i32, dir: usize, layer: u8) -> bool {
        use crate::field::{DX, DY};
        let to = self.wall_kind(x + DX[dir], y + DY[dir], layer);
        let from = self.wall_kind(x, y, layer);
        edge(to, (dir + 2) % 4) || (!matches!(from, 1 | 8..=11) && edge(from, dir))
    }
    pub fn hurts(&self, x: i32, y: i32) -> bool {
        self.idx(x, y).and_then(|i| self.damage.get(i)).is_some_and(|&v| v != 0)
    }
    pub fn blocked_for(&self, x: i32, y: i32, ride: i32) -> bool {
        let Some(i) = self.idx(x, y) else { return true };
        self.blocked_for.get(ride as usize - 1).and_then(|l| l.get(i)).copied().unwrap_or(0) != 0
    }

    /// `shift` is how far a scene has slid the pictures (FFVI's layer
    /// scrolls).
    pub fn draw_far(&self, dst: &mut Img, camx: i32, camy: i32, time: f32, rough: bool, shift: (f32, f32), show: &dyn Fn(&Pane) -> bool) {
        dst.clear(self.backdrop.load(std::sync::atomic::Ordering::Relaxed));
        for p in self.far.iter().filter(|p| show(p)) {
            self.draw_pane(dst, p, camx, camy, time, shift, None, None);
        }
        if let Some(sea) = &self.sea {
            let covered = |x: i32, y: i32| {
                let Some(i) = self.idx(x, y) else { return false };
                // Changing tiles may leave gaps later, so they don't count.
                self.layers[..2].iter().any(|l| l[i].checked_sub(1).is_some_and(|t| self.cover.get(t as usize) == Some(&Cover::Solid) && !self.anims.contains_key(&t)))
            };
            sea.draw(dst, camx, camy, time, rough, &covered);
        }
    }
    /// Lays a picture under or over the map. The original's view is 320 by
    /// 180; its corner on the map's own part times `follow` is the picture's
    /// place there, and the picture moves right and up by its speeds in dots a
    /// second (measured in FFVI, maps 609, 178, 66 and 334). Our view is
    /// taller: the same picture shows in its middle. `hole` is where the
    /// party stands on the screen and how wide its mask is opened.
    pub fn draw_pane(&self, dst: &mut Img, p: &Pane, camx: i32, camy: i32, time: f32, shift: (f32, f32), hole: Option<((f32, f32), f32)>, film: Option<&Img>) {
        if p.film > 0 && film.is_none() {
            return;
        }
        let (sx, sy) = ((dst.w - 320) as f32 / 2.0, (dst.h - 180) as f32 / 2.0);
        let (x0, y0) = ((camx - self.range.0 * 16) as f32 + sx, (camy - self.range.1 * 16) as f32 + sy);
        // Filmed mist doesn't slide in a room smaller than the view.
        let (x0, y0) = if p.film > 0 { (x0.max(0.0), y0.max(0.0)) } else { (x0, y0) };
        let hang = |k: i32, view: i32, size: i32| k as f32 / 2.0 * (view - size) as f32;
        let own = |follow: f32, at: f32| if follow == 0.0 { at } else { follow * at };
        let ox = p.follow.0 * x0 - own(p.follow.0, p.at.0) - if p.follow.0 == 0.0 { hang(p.pivot % 3, 320, p.size.0) } else { 0.0 } - sx - time * p.speed.0 - shift.0;
        let oy = p.follow.1 * y0 - p.at.1 - if p.follow.1 == 0.0 { hang(p.pivot / 3, 180, p.size.1) } else { 0.0 } - sy + time * p.speed.1 - shift.1;
        let (ox, mut oy) = (ox.floor() as i32, oy.floor() as i32);
        let near = self.near.iter().any(|n| std::ptr::eq(n, p));
        // A picture behind the map that is tall enough covers our taller view.
        if !near && !p.round() && p.size.1 >= dst.h {
            oy = oy.clamp(0, p.size.1 - dst.h);
        }
        let cols: Vec<i32> = (0..dst.w).map(|x| p.column(x + ox)).collect();
        for y in 0..dst.h {
            let r = p.row(y + oy, near);
            if r < 0 {
                continue;
            }
            let row = &film.unwrap_or(&p.img).px[(r * p.img.w) as usize..((r + 1) * p.img.w) as usize];
            let line = &mut dst.px[(y * dst.w) as usize..((y + 1) * dst.w) as usize];
            for (x, (d, &u)) in line.iter_mut().zip(&cols).enumerate() {
                if u < 0 {
                    continue;
                }
                let c = row[u as usize];
                if p.film > 0 {
                    crate::fx_paint::put_sheet(d, c);
                    continue;
                }
                let mut a = c >> 24;
                if a == 0 {
                    continue;
                }
                let k = match (&p.mask, hole) {
                    (Some(m), Some((at, wide))) if wide > 0.0 => {
                        let f = |v: f32, at: f32, n: i32| (((v + 0.5 - at) / wide + n as f32 / 2.0) as i32).clamp(0, n - 1);
                        m.px[(f(y as f32, at.1, m.h) * m.w + f(x as f32, at.0, m.w)) as usize] >> 24
                    }
                    _ => 255,
                };
                *d = if p.dark {
                    let f = |s: u32| ((*d >> s & 255) * (255 * 255 - k * (255 - (c >> s & 255))) / (255 * 255)) << s;
                    0xff000000 | f(16) | f(8) | f(0)
                } else {
                    a = a * k / 255;
                    if a == 255 { c } else { crate::gfx::mix(*d, c, a + (a >> 7)) | 0xff000000 }
                };
            }
        }
    }
    /// Draws one tile layer.  `open` tells which doors, chests and changing
    /// grounds are open and for how long (ms); 0 is closed, -1 not such a place.
    pub fn draw_layer(&self, dst: &mut Img, n: usize, camx: i32, camy: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32) {
        let l = &self.layers[n];
        if !l.is_empty() {
            self.draw_tiles(dst, l, camx, camy, ms, open, if n >= 2 { Pick::Shut } else { Pick::All });
        }
        if n < 3 && !self.water[n].is_empty() {
            self.draw_water(dst, n, camx, camy, ms, open);
        }
    }
    /// A layer that a scene slides: off its place, and round and round while
    /// it moves by itself.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_slid(&self, dst: &mut Img, n: usize, camx: i32, camy: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32, by: &crate::field::Slide) {
        let (x, y) = (camx + by.at.0.floor() as i32, camy - by.at.1.floor() as i32);
        if by.v == (0.0, 0.0) || self.wrap {
            return self.draw_layer(dst, n, x, y, ms, open);
        }
        let (w, h) = (self.w * 16, self.h * 16);
        let (x, y) = (if by.v.0 != 0.0 { x.rem_euclid(w) } else { x }, if by.v.1 != 0.0 { y.rem_euclid(h) } else { y });
        for ky in 0..=if by.v.1 != 0.0 { (dst.h - 1) / h + 1 } else { 0 } {
            for kx in 0..=if by.v.0 != 0.0 { (dst.w - 1) / w + 1 } else { 0 } {
                self.draw_layer(dst, n, x - kx * w, y - ky * h, ms, open);
            }
        }
    }
    /// Just the tiles of a layer that cover hidden passages: shut ones stay
    /// even where the roofs are lifted; the one the party walks in lies
    /// under them, so they are seen going through.
    pub fn draw_passages(&self, dst: &mut Img, n: usize, camx: i32, camy: i32, ms: u32, open: bool) {
        if !self.passage_tiles.is_empty() && !self.layers[n].is_empty() {
            self.draw_tiles(dst, &self.layers[n], camx, camy, ms, &|_, _| -1, if open { Pick::Open } else { Pick::Cover });
        }
    }
    /// Whether a place's tile covers the hidden passage the party is in.
    fn opened(&self, t: u16, i: usize) -> bool {
        let r = self.reveal.load(std::sync::atomic::Ordering::Relaxed);
        r != 0 && self.passage.get(i) == Some(&r) && t.checked_sub(1).is_some_and(|t| self.passage_tiles.contains(&t))
    }
    /// The tile a place shows right now, as some take turns.
    fn shown(&self, t: u16, ms: u32, tx: i32, ty: i32, open: &dyn Fn(i32, i32) -> i32) -> Option<u16> {
        let t = t.checked_sub(1)?;
        let Some(a) = self.anims.get(&t) else { return Some(t) };
        // A hidden passage stays hidden, and shows through only while the
        // party walks in it.
        if self.passage_tiles.contains(&t) {
            let p = self.passage_at(tx, ty);
            return Some(a.frames[usize::from(p != 0 && p == self.reveal.load(std::sync::atomic::Ordering::Relaxed))].0);
        }
        let since = open(tx, ty);
        if a.frames[0].1 <= 1 && since > HELD {
            return Some(a.frames[usize::from(since > 0)].0);
        }
        if since <= HELD {
            // On the border of two pictures the earlier one shows
            // (`MapTileUVData.GetCurrentTileId`).
            let at = (HELD - since) as u64 * a.total as u64;
            let mut end = 0;
            let f = a.frames.iter().find(|f| {
                end += f.1 as u64 * 1_000_000;
                at <= end
            });
            return f.or(a.frames.last()).map(|f| f.0);
        }
        // Ground tied to an event changes once and stays; the rest loops.
        let mut k = match since {
            0.. => (since as u32).min(a.total - 1),
            _ => ms % a.total,
        };
        for f in &a.frames {
            if k < f.1 {
                return Some(f.0);
            }
            k -= f.1;
        }
        Some(t)
    }
    #[allow(clippy::too_many_arguments)]
    fn draw_tiles(&self, dst: &mut Img, l: &[u16], camx: i32, camy: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32, pick: Pick) {
        for ty in camy.div_euclid(16)..=(camy + dst.h - 1).div_euclid(16) {
            for tx in camx.div_euclid(16)..=(camx + dst.w - 1).div_euclid(16) {
                let Some(i) = self.idx(tx, ty) else { continue };
                let go = match pick {
                    Pick::All => true,
                    Pick::Shut => !self.opened(l[i], i),
                    Pick::Open => self.opened(l[i], i),
                    Pick::Cover => !self.opened(l[i], i) && l[i].checked_sub(1).is_some_and(|t| self.passage_tiles.contains(&t)),
                };
                if !go {
                    continue;
                }
                let Some(t) = self.shown(l[i], ms, tx, ty, open) else { continue };
                let c = self.cover.get(t as usize).copied().unwrap_or(Cover::Clear);
                if c == Cover::Clear {
                    continue;
                }
                let (sx, sy) = self.tile_at(t);
                let (dx, dy) = (tx * 16 - camx, ty * 16 - camy);
                if c == Cover::Solid {
                    let (x0, x1) = (dx.max(0), (dx + 16).min(dst.w));
                    for y in dy.max(0)..(dy + 16).min(dst.h) {
                        let s = ((sy + y - dy) * self.sheet.w + sx + x0 - dx) as usize;
                        let n = (x1 - x0) as usize;
                        let o = (y * dst.w + x0) as usize;
                        dst.px[o..o + n].copy_from_slice(&self.sheet.px[s..s + n]);
                    }
                } else {
                    dst.part(&self.sheet, sx, sy, 16, 16, dx, dy, O);
                }
            }
        }
    }
    /// Towns and caves mark their water with tiles of their own, which lie over
    /// the ground of the same layer.
    /// The water settings as the map has them, for layer `n`.
    pub fn look(&self, n: usize) -> Option<Look> {
        self.looks.as_ref().map(|l| l[usize::from(n > 0)].clone())
    }
    /// Sets the water of a layer; none puts the map's own back.
    pub fn tune_water(&self, n: usize, look: Option<Look>, up: i32) {
        self.tuned.write().unwrap()[n] = (look, up);
    }
    fn draw_water(&self, dst: &mut Img, n: usize, camx: i32, camy: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32) {
        let (Some(pool), Some(looks)) = (&self.pool, &self.looks) else { return };
        let (own, up) = self.tuned.read().unwrap()[n].clone();
        let look = own.unwrap_or_else(|| looks[usize::from(n > 0)].clone());
        let mut wet = Vec::new();
        // Water moved up or down lies over other ground than its own.
        if up != 0 {
            let mut masks = Vec::new();
            for ty in (camy + up).div_euclid(16)..=(camy + up + dst.h - 1).div_euclid(16) {
                for tx in camx.div_euclid(16)..=(camx + dst.w - 1).div_euclid(16) {
                    let Some(m) = self.idx(tx, ty).and_then(|i| self.water[n][i].checked_sub(1)) else { continue };
                    masks.push((tx * 16 - camx, ty * 16 - camy - up, self.tile_at(m)));
                }
            }
            for ty in camy.div_euclid(16)..=(camy + dst.h - 1).div_euclid(16) {
                for tx in camx.div_euclid(16)..=(camx + dst.w - 1).div_euclid(16) {
                    let Some(g) = self.idx(tx, ty).and_then(|i| self.shown(self.layers[n][i], ms, tx, ty, open)) else { continue };
                    wet.push(Wet { x: tx * 16 - camx, y: ty * 16 - camy, mask: (0, 0), ground: self.tile_at(g) });
                }
            }
            pool.draw(dst, &self.sheet, &look, &wet, Some(&masks), (camx, camy), ms as f32 / 1000.0);
            return;
        }
        for ty in camy.div_euclid(16)..=(camy + dst.h - 1).div_euclid(16) {
            for tx in camx.div_euclid(16)..=(camx + dst.w - 1).div_euclid(16) {
                let Some(i) = self.idx(tx, ty) else { continue };
                let Some(m) = self.water[n][i].checked_sub(1) else { continue };
                let Some(g) = self.layers[n].get(i).and_then(|&t| self.shown(t, ms, tx, ty, open)) else { continue };
                wet.push(Wet { x: tx * 16 - camx, y: ty * 16 - camy, mask: self.tile_at(m), ground: self.tile_at(g) });
            }
        }
        if !wet.is_empty() {
            pool.draw(dst, &self.sheet, &look, &wet, None, (camx, camy), ms as f32 / 1000.0);
        }
    }
    /// The tiles one place of the map shows, top layer first (the view from
    /// the air), leaving out clear ones.
    pub fn stack(&self, tx: i32, ty: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32) -> [u16; 3] {
        let mut o = [u16::MAX; 3];
        let Some(i) = self.idx(tx, ty) else { return o };
        let mut n = 0;
        for l in self.layers[..3].iter().rev() {
            let Some(t) = l.get(i).and_then(|&t| self.shown(t, ms, tx, ty, open)) else { continue };
            if self.cover.get(t as usize).is_some_and(|c| *c != Cover::Clear) {
                o[n] = t;
                n += 1;
            }
        }
        o
    }
    /// The colour a place's tiles show at a dot; nothing where all is clear.
    /// `coarse` takes each tile's average colour, for ground far off.
    pub fn dot(&self, stack: &[u16; 3], wx: i32, wy: i32, coarse: bool) -> Option<u32> {
        for &t in stack.iter().take_while(|&&t| t != u16::MAX) {
            let p = if coarse {
                self.means[t as usize]
            } else {
                let (sx, sy) = self.tile_at(t);
                self.sheet.px[((sy + (wy & 15)) * self.sheet.w + sx + (wx & 15)) as usize]
            };
            if p >> 24 >= 128 {
                return Some(p | 0xff000000);
            }
        }
        None
    }
    /// A square of sea that can be laid again and again, for the view from the
    /// air; only the world map has one.
    pub fn sea_patch(&self, side: i32, time: f32, rough: bool) -> Option<Img> {
        let sea = self.sea.as_ref()?;
        let mut o = Img::new(side, side);
        sea.draw_even(&mut o, 0, 0, time, rough);
        Some(o)
    }
    /// The world in small, pale on dark blue.  `size` is the longest side.
    pub fn small(&self, size: i32) -> Small {
        let long = self.w.max(self.h);
        let (w, h) = ((self.w * size / long).max(1), (self.h * size / long).max(1));
        let mut o = Img::new(w, h);
        for y in 0..h {
            for x in 0..w {
                o.px[(y * w + x) as usize] = match self.terrain_at(x * self.w / w, y * self.h / h) {
                    16 | 18 | 10..=12 => 0xb4081c50,
                    7 => 0xc8587ca4,
                    5 | 6 | 8 | 9 | 19 => 0xc8a0b4dc,
                    13..=15 => 0xc87c9cb4,
                    _ => 0xc86c8cc0,
                };
            }
        }
        Small { img: o, part: (0, 0, self.w, self.h) }
    }
}

/// Draws an animation frame with its feet on a tile.
pub fn draw_frame(dst: &mut Img, s: &Sheet, f: &Frame, x: f32, y: f32, o: Opt) {
    let (rx, ry, w, h) = f.rect;
    let px = (x + f.ox).round() as i32 + (16 - w) / 2;
    let py = (y - f.oy).round() as i32 + 16 - h;
    let alpha = (o.alpha as f32 * f.alpha) as u32;
    dst.part(&s.img, rx, ry, w, h, px, py, Opt { flip: f.flip != o.flip, alpha, ..o });
}

/// Share of a walker's picture, from the feet up, that is see-through in a forest.
pub const FOREST_BODY: f32 = 0.375;
/// How solid that lower part stays there.
pub const FOREST_ALPHA: f32 = 0.5625;

/// Rows of a picture that high whose middle lies within its lower share: the
/// original draws them apart from the rest ("body" and "head").
pub fn body_rows(h: i32) -> i32 {
    ((FOREST_BODY * h as f32 - 0.5).ceil().max(0.0) as i32).min(h)
}

/// A figure standing in the trees: its feet and legs show faintly through them.
pub fn draw_frame_in_trees(dst: &mut Img, s: &Sheet, f: &Frame, x: f32, y: f32, o: Opt) {
    let (rx, ry, w, h) = f.rect;
    let low = body_rows(h);
    let px = (x + f.ox).round() as i32 + (16 - w) / 2;
    let py = (y - f.oy).round() as i32 + 16 - h;
    let alpha = (o.alpha as f32 * f.alpha) as u32;
    let flip = f.flip != o.flip;
    dst.part(&s.img, rx, ry, w, h - low, px, py, Opt { flip, alpha, ..o });
    let faint = (alpha as f32 * FOREST_ALPHA) as u32;
    dst.part(&s.img, rx, ry + h - low, w, low, px, py + h - low, Opt { flip, alpha: faint, ..o });
}

#[cfg(test)]
mod tests {
    use super::{edge, stair};
    /// Measured in FFVI's original: each stair tile turns two of the four
    /// steps onto the stairs, and is a wall to the other two.
    #[test]
    fn stairs_turn_the_step() {
        let ways: Vec<_> = (8..=11).map(|w| [0, 1, 2, 3].map(|d| stair(w, d))).collect();
        let (ur, dl, dr, ul) = (Some((1, 0)), Some((3, 2)), Some((1, 2)), Some((3, 0)));
        assert_eq!(ways, [[None, ur, dl, None], [None, None, dr, ul], [ur, None, None, dl], [ul, dr, None, None]]);
        assert!((8..=11).all(|w| (0..4).all(|d| edge(w, d))));
        assert!((0..8).all(|w| (0..4).all(|d| stair(w, d).is_none())));
    }
}
