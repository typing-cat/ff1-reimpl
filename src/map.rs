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
        let frames = self.frames.iter().map(|f| Frame { rect: f.rect, ox: f.ox, oy: f.oy, flip: f.flip, alpha: f.alpha }).collect();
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
        for l in std::fs::read_to_string(dir.join(format!("{name}.txt"))).ok()?.lines() {
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() >= 4 {
                let n = |i: usize| c[i].parse().unwrap_or(0);
                rects.insert(c[0].to_string(), (n(1), 0, n(2), n(3)));
            }
        }
        let mut s = Sheet { img, rects, anims: HashMap::new() };
        if let Ok(t) = std::fs::read_to_string(dir.join(format!("{name}.json"))) {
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
                let rect = *self.rects.get(f["sprite_name"].as_str()?)?;
                Some(Frame { rect, ox: js(f, "offsetx"), oy: js(f, "offsety"), flip: f["flip"].as_bool().unwrap_or(false) != mirrored, alpha: f["alpha"].as_f64().unwrap_or(1.0) as f32 })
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
    num: HashMap<String, i32>,
    txt: HashMap<String, String>,
}
impl Obj {
    pub fn i(&self, k: &str) -> i32 {
        self.num.get(k).copied().unwrap_or(0)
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

pub struct Map {
    pub id: i32,
    pub dir: PathBuf,
    pub w: i32,
    pub h: i32,
    pub wrap: bool,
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
    far: Option<Far>,
    sea: Option<Sea>,
    pool: Option<Pool>,
    /// How the water of the lowest layer and of the others looks.
    looks: Option<[Look; 2]>,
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
struct Far {
    img: Img,
    speed: (f32, f32),
    follow: f32,
}

fn data16(l: &Value) -> Vec<u16> {
    l["data"].as_array().map_or(Vec::new(), |a| a.iter().map(|v| v.as_i64().unwrap_or(0) as u16).collect())
}
fn read(p: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

/// Wall numbers: 1 shut on all sides, 2 top, 3 right, 4 bottom, 5 left,
/// 6 top and bottom, 7 left and right.  Sides count 0 up, 1 right, 2 down, 3 left.
pub fn edge(wall: u8, side: usize) -> bool {
    match wall {
        0 => false,
        1 => true,
        2..=5 => side == wall as usize - 2,
        6 => side % 2 == 0,
        7 => side % 2 == 1,
        _ => false,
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
            far: None,
            sea: None,
            pool: None,
            looks: None,
            sheet,
        };
        for i in 0..cols * rows {
            let (sx, sy) = m.tile_at(i as u16);
            let mut solid = 0;
            for y in 0..16 {
                for x in 0..16 {
                    solid += i32::from(m.sheet.px[((sy + y) * m.sheet.w + sx + x) as usize] >> 24 > 127);
                }
            }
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
        let far = d.root.join("map").join("far");
        if id == 1 {
            m.sea = Sea::load(&far);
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
        Ok(m)
    }
    fn walk_layers(&mut self, d: &Data, l: &Value, op: f32) {
        let name = l["name"].as_str().unwrap_or("");
        let op = op * l["opacity"].as_f64().unwrap_or(1.0) as f32;
        match l["type"].as_str().unwrap_or("") {
            "tilelayer" => {
                if let Some(i) = ["BottomLayer", "GroundLayer", "UpperLayer", "CeilLayer"].iter().position(|x| *x == name) {
                    self.layers[i] = data16(l);
                } else if let Some(i) = ["BottomWater", "GroundWater", "UpperWater"].iter().position(|x| *x == name) {
                    self.water[i] = data16(l);
                }
            }
            "group" if name == "WaterGroup" => self.looks = Some([true, false].map(|b| Look::read(&l["properties"], b))),
            "imagelayer" if name.starts_with("FarBG") && self.id != 1 => {
                let mut p: HashMap<&str, f32> = HashMap::new();
                let mut tex = String::new();
                for q in l["properties"].as_array().into_iter().flatten() {
                    let k = q["name"].as_str().unwrap_or("");
                    p.insert(k, q["value"].as_f64().unwrap_or(0.0) as f32);
                    if k == "textures" {
                        tex = q["value"].as_str().unwrap_or("").split(',').next().unwrap_or("").into();
                    }
                }
                if tex.is_empty() {
                    tex = l["image"].as_str().unwrap_or("").into();
                }
                let f = tex.rsplit('/').next().unwrap_or("").to_lowercase();
                if let Some(img) = Img::load(&d.root.join("map").join("far").join(f)) {
                    let g = |k: &str| p.get(k).copied().unwrap_or(0.0);
                    self.far = Some(Far { img, speed: (g("h_speed"), g("v_speed")), follow: g("h_manual_speed_scale") });
                }
            }
            _ => {}
        }
        for x in l["layers"].as_array().into_iter().flatten() {
            self.walk_layers(d, x, op);
        }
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
        self.wall_kind(x, y, layer) == 1
    }
    /// Whether a step in a direction runs into a wall or a closed edge.
    pub fn step_blocked(&self, x: i32, y: i32, dir: usize, layer: u8) -> bool {
        use crate::field::{DX, DY};
        let to = self.wall_kind(x + DX[dir], y + DY[dir], layer);
        let from = self.wall_kind(x, y, layer);
        edge(to, (dir + 2) % 4) || (from != 1 && edge(from, dir))
    }
    pub fn hurts(&self, x: i32, y: i32) -> bool {
        self.idx(x, y).and_then(|i| self.damage.get(i)).is_some_and(|&v| v != 0)
    }
    pub fn blocked_for(&self, x: i32, y: i32, ride: i32) -> bool {
        let Some(i) = self.idx(x, y) else { return true };
        self.blocked_for.get(ride as usize - 1).and_then(|l| l.get(i)).copied().unwrap_or(0) != 0
    }

    pub fn draw_far(&self, dst: &mut Img, camx: i32, camy: i32, time: f32, rough: bool) {
        dst.clear(0xff000000);
        if let Some(f) = &self.far {
            let (iw, ih) = (f.img.w, f.img.h);
            if iw >= dst.w {
                // A painted view: keep it centred.
                let x = (dst.w - iw) / 2;
                dst.blit(&f.img, x, (dst.h - ih) / 2);
            } else {
                let ox = (camx as f32 * f.follow - time * f.speed.0) as i32;
                let oy = (camy as f32 * f.follow - time * f.speed.1) as i32;
                let mut y = -oy.rem_euclid(ih);
                while y < dst.h {
                    let mut x = -ox.rem_euclid(iw);
                    while x < dst.w {
                        dst.blit(&f.img, x, y);
                        x += iw;
                    }
                    y += ih;
                }
            }
        }
        if let (1, Some(sea)) = (self.id, &self.sea) {
            let covered = |x: i32, y: i32| {
                let Some(i) = self.idx(x, y) else { return false };
                // Changing tiles may leave gaps later, so they don't count.
                self.layers[..2].iter().any(|l| l[i].checked_sub(1).is_some_and(|t| self.cover.get(t as usize) == Some(&Cover::Solid) && !self.anims.contains_key(&t)))
            };
            sea.draw(dst, camx, camy, time, rough, &covered);
        }
    }
    /// Draws one tile layer.  `open` tells which doors, chests and changing
    /// grounds are open and for how long (ms); 0 is closed, -1 not such a place.
    pub fn draw_layer(&self, dst: &mut Img, n: usize, camx: i32, camy: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32) {
        let l = &self.layers[n];
        if !l.is_empty() {
            self.draw_tiles(dst, l, camx, camy, ms, open);
        }
        if n < 3 && !self.water[n].is_empty() {
            self.draw_water(dst, n, camx, camy, ms, open);
        }
    }
    /// The tile a place shows right now, as some take turns.
    fn shown(&self, t: u16, ms: u32, tx: i32, ty: i32, open: &dyn Fn(i32, i32) -> i32) -> Option<u16> {
        let t = t.checked_sub(1)?;
        let Some(a) = self.anims.get(&t) else { return Some(t) };
        let since = open(tx, ty);
        if a.frames[0].1 <= 1 {
            return Some(a.frames[usize::from(since > 0)].0);
        }
        // Ground tied to an event changes once and stays; the rest loops.
        let mut k = if since >= 0 { (since as u32).min(a.total - 1) } else { ms % a.total };
        for f in &a.frames {
            if k < f.1 {
                return Some(f.0);
            }
            k -= f.1;
        }
        Some(t)
    }
    #[allow(clippy::too_many_arguments)]
    fn draw_tiles(&self, dst: &mut Img, l: &[u16], camx: i32, camy: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32) {
        for ty in camy.div_euclid(16)..=(camy + dst.h - 1).div_euclid(16) {
            for tx in camx.div_euclid(16)..=(camx + dst.w - 1).div_euclid(16) {
                let Some(i) = self.idx(tx, ty) else { continue };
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
    fn draw_water(&self, dst: &mut Img, n: usize, camx: i32, camy: i32, ms: u32, open: &dyn Fn(i32, i32) -> i32) {
        let (Some(pool), Some(looks)) = (&self.pool, &self.looks) else { return };
        let mut wet = Vec::new();
        for ty in camy.div_euclid(16)..=(camy + dst.h - 1).div_euclid(16) {
            for tx in camx.div_euclid(16)..=(camx + dst.w - 1).div_euclid(16) {
                let Some(i) = self.idx(tx, ty) else { continue };
                let Some(m) = self.water[n][i].checked_sub(1) else { continue };
                let Some(g) = self.layers[n].get(i).and_then(|&t| self.shown(t, ms, tx, ty, open)) else { continue };
                wet.push(Wet { x: tx * 16 - camx, y: ty * 16 - camy, mask: self.tile_at(m), ground: self.tile_at(g) });
            }
        }
        if !wet.is_empty() {
            pool.draw(dst, &self.sheet, &looks[usize::from(n > 0)], &wet, (camx, camy), ms as f32 / 1000.0);
        }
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

/// A figure standing in the trees: its feet and legs show faintly through them.
pub fn draw_frame_in_trees(dst: &mut Img, s: &Sheet, f: &Frame, x: f32, y: f32, o: Opt) {
    let (rx, ry, w, h) = f.rect;
    // Rows whose middle lies within the lower share of the picture.
    let low = ((FOREST_BODY * h as f32 - 0.5).ceil().max(0.0) as i32).min(h);
    let px = (x + f.ox).round() as i32 + (16 - w) / 2;
    let py = (y - f.oy).round() as i32 + 16 - h;
    let alpha = (o.alpha as f32 * f.alpha) as u32;
    let flip = f.flip != o.flip;
    dst.part(&s.img, rx, ry, w, h - low, px, py, Opt { flip, alpha, ..o });
    let faint = (alpha as f32 * FOREST_ALPHA) as u32;
    dst.part(&s.img, rx, ry + h - low, w, low, px, py + h - low, Opt { flip, alpha: faint, ..o });
}
