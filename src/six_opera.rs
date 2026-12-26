//! FFVI's opera as it is performed: flat scenes of pictures with a camera,
//! cut to the music, with three lines to choose and three prompts to answer.
//! The times are those of the original's own timelines; the pictures come
//! from `extract_opera.rs`.
use crate::game::Game;
use crate::gfx::{self, Img};
use crate::platform as pad;
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;

/// How long each part is shown.
const SECS: [(i32, f32); 14] = [
    (100, 18.1333),
    (101, 79.55),
    (102, 24.0),
    (103, 19.05),
    (200, 20.0),
    (201, 35.0),
    (202, 30.0),
    (203, 13.1667),
    (204, 17.2333),
    (205, 33.6),
    (206, 90.6333),
    (300, 30.5),
    (301, 36.2812),
    (302, 50.0),
];
/// Part, second, the words; none: they go. Narration stands in the middle.
const WORDS: &[(i32, f32, &str, bool)] = &[
    (101, 11.133, "E0315_02_114_a_01", true),
    (101, 26.733, "", false),
    (101, 74.0, "E0315_02_114_a_02", false), // estimated
    (103, 11.1, "", false),
    (200, 5.0, "E0318_00_118_a_01", true),
    (200, 17.0, "", false),
    (201, 6.0, "E0318_01_118_a_01", false),
    (202, 0.0, "E0318_02_118_a_01", false),
    (202, 26.3, "E0318_03_118_a_01", false),
    (204, 14.0, "", false),
    (205, 10.6667, "E1039_00_118_a_01", false),
    (205, 14.0667, "", false),
    (205, 21.7, "E1039_00_118_a_02", false),
    (205, 22.9667, "", false),
    (206, 6.3666, "E0320_00_118_a_01", false),
    (206, 31.933, "E0320_00_118_a_02", false),
    (206, 58.8667, "", false),
    (206, 66.633, "E0320_00_118_a_03", false),
    (206, 74.6333, "", false),
    (301, 8.6, "E0330_00_114_a_02", false),
    (301, 9.3, "E0330_00_114_a_03", false),
    (301, 12.9, "E0330_00_114_a_04", false),
    (301, 25.4833, "E0330_00_114_a_05", false),
    (302, 2.2, "E0330_00_114_a_06", false),
    (302, 8.6833, "E0330_00_114_a_07", false),
    (302, 18.533, "E0330_00_114_a_08", false),
    (302, 27.2167, "E0330_00_114_a_09", false),
    (302, 36.7667, "E0330_00_114_a_10", false),
];
/// Part, second, piece (the sung ones: the English of seven).
const TUNES: &[(i32, f32, i32)] = &[(100, 0.0, 33), (101, 73.0, 85), (200, 0.6, 92), (300, 0.0, 37), (301, 0.0, 38), (302, 2.1, 99)];
/// Which line comes next: part, from, until, the question, the two lines,
/// the right one, and what is sung first when it was the wrong one.
struct Line {
    part: i32,
    from: f32,
    until: f32,
    asks: &'static str,
    lines: [&'static str; 2],
    right: usize,
    wrong: &'static str,
}
const LINES: [Line; 3] = [
    Line { part: 201, from: 0.0, until: 3.0, asks: "E0318_00_118_a_02", lines: ["E0318_00_118_c_01", "E0318_00_118_c_02"], right: 0, wrong: "E0318_03_118_a_02" },
    Line { part: 201, from: 30.0, until: 34.0, asks: "", lines: ["E0318_01_118_c_01", "E0318_01_118_c_02"], right: 1, wrong: "E0318_01_118_a_02" },
    Line { part: 202, from: 23.0, until: 26.0, asks: "", lines: ["E0318_02_118_c_01", "E0318_02_118_c_02"], right: 0, wrong: "E0318_02_118_a_02" },
];
/// When a chosen line is sung: part and second.
const SUNG: [(i32, f32); 3] = [(201, 6.0), (202, 0.0), (202, 26.3)];
/// The prompts: part, from, until, the seconds it blinks slowly, its picture.
const PROMPTS: [(i32, f32, f32, f32, &str); 3] = [(205, 7.6, 12.0, 2.4, "icon_dance"), (205, 18.9333, 25.0, 4.0667, "flowers"), (206, 1.0, 5.78, 2.78, "icon_throw_bouquet")];
/// From the start of part 205 until a missed prompt ends it all.
const TOO_LATE: f32 = 39.4;

struct Pic {
    img: Img,
    /// The whole picture's size, dots in a unit, the point it hangs from,
    /// and where the part that is kept begins.
    full: [f32; 2],
    dots: f32,
    pivot: [f32; 2],
    cut: [f32; 2],
}
enum Curve {
    /// `[start, a, b, c, d]` of `((a*t+b)*t+c)*t+d`, one list for each number.
    Run(Vec<Vec<[f32; 5]>>),
    Swap(Vec<(f32, String)>),
}
struct Track {
    node: usize,
    what: String,
    curve: Curve,
}
#[derive(Clone, Default)]
struct Node {
    up: Option<usize>,
    on: bool,
    pos: [f32; 3],
    rot: [f32; 4],
    scale: [f32; 3],
    half: Option<f32>,
    group: Option<[i32; 2]>,
    order: [i32; 2],
    /// A picture, its colour and whether it is turned over.
    pic: Option<String>,
    shown: bool,
    flat: bool,
    col: [f32; 4],
    flip: [bool; 2],
    light: f32,
    /// A plain sheet: how black, and whether it is a round shadow.
    dark: Option<(f32, bool)>,
}
struct Part {
    nodes: Vec<Node>,
    tracks: Vec<Track>,
}
type M = [[f32; 4]; 3];

fn f(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}
fn arr<const N: usize>(v: &Value) -> [f32; N] {
    std::array::from_fn(|k| f(&v[k]))
}
fn two(v: &Value) -> [i32; 2] {
    [f(&v[0]) as i32, f(&v[1]) as i32]
}
impl Part {
    fn load(dir: &std::path::Path, id: i32) -> Option<Part> {
        let v: Value = serde_json::from_slice(&std::fs::read(dir.join(format!("{id}.json"))).ok()?).ok()?;
        let nodes = v["nodes"]
            .as_array()?
            .iter()
            .map(|n| {
                let (flat, sheet) = (&n["flat"], &n["sheet"]);
                let kind = sheet["of"]["name"].as_str().unwrap_or("");
                Node {
                    up: usize::try_from(n["up"].as_i64().unwrap_or(-1)).ok(),
                    on: n["on"].as_bool().unwrap_or(false),
                    pos: arr(&n["pos"]),
                    rot: arr(&n["rot"]),
                    scale: arr(&n["scale"]),
                    half: n["half"].as_f64().map(|h| h as f32),
                    group: n["group"].is_array().then(|| two(&n["group"])),
                    order: two(if flat.is_object() { &flat["order"] } else { &sheet["order"] }),
                    pic: flat["pic"].as_str().map(|s| s.to_string()),
                    shown: flat["on"].as_bool().unwrap_or(true),
                    flat: flat.is_object(),
                    col: if flat.is_object() { arr(&flat["col"]) } else { [1.0; 4] },
                    flip: [flat["flip"][0].as_bool().unwrap_or(false), flat["flip"][1].as_bool().unwrap_or(false)],
                    light: 1.0,
                    dark: (kind.contains("shadow") || kind.contains("white")).then(|| (f(&sheet["of"]["ae"]), kind.contains("shadow"))),
                }
            })
            .collect();
        let tracks = v["tracks"]
            .as_array()?
            .iter()
            .map(|t| Track {
                node: t["node"].as_u64().unwrap_or(0) as usize,
                what: t["what"].as_str().unwrap_or("").to_string(),
                curve: if t["what"] == "pic" {
                    Curve::Swap(t["k"].as_array().into_iter().flatten().map(|k| (f(&k[0]), k[1].as_str().unwrap_or("").to_string())).collect())
                } else {
                    Curve::Run(t["c"].as_array().into_iter().flatten().map(|c| c.as_array().into_iter().flatten().map(arr).collect()).collect())
                },
            })
            .collect();
        Some(Part { nodes, tracks })
    }
    /// Everything at that second.
    fn at(&self, t: f32) -> Vec<Node> {
        let mut n = self.nodes.clone();
        for k in &self.tracks {
            let Some(n) = n.get_mut(k.node) else { continue };
            let runs = match &k.curve {
                Curve::Swap(l) => {
                    if let Some(p) = l.iter().rev().find(|p| p.0 <= t + 1e-4).or(l.first()) {
                        n.pic = Some(p.1.clone());
                    }
                    continue;
                }
                Curve::Run(r) => r,
            };
            let v = |i: usize| -> f32 {
                let Some(l) = runs.get(i) else { return 0.0 };
                let at = l.partition_point(|p| p[0] <= t + 1e-6);
                let Some(p) = l.get(at.saturating_sub(1)) else { return 0.0 };
                let x = if p[0] < -1e8 { 0.0 } else { (t - p[0]).max(0.0) };
                ((p[1] * x + p[2]) * x + p[3]) * x + p[4]
            };
            match k.what.as_str() {
                "pos" => n.pos = [v(0), v(1), v(2)],
                "rot" => n.rot = [v(0), v(1), v(2), v(3)],
                "scale" => n.scale = [v(0), v(1), v(2)],
                "euler" => n.rot = turned([v(0), v(1), v(2)]),
                "on" => n.on = v(0) > 0.5,
                "shown" => n.shown = v(0) > 0.5,
                "r" => n.col[0] = v(0),
                "g" => n.col[1] = v(0),
                "b" => n.col[2] = v(0),
                "a" => n.col[3] = v(0),
                "light" => n.light = v(0),
                "ae" => {
                    if let Some(d) = n.dark.as_mut() {
                        d.0 = v(0);
                    }
                }
                _ => {}
            }
        }
        n
    }
}
/// Unity's order of the three angles, in degrees.
fn turned(e: [f32; 3]) -> [f32; 4] {
    let [(sx, cx), (sy, cy), (sz, cz)] = e.map(|a| (a.to_radians() / 2.0).sin_cos());
    [cy * sx * cz + sy * cx * sz, sy * cx * cz - cy * sx * sz, cy * cx * sz - sy * sx * cz, cy * cx * cz + sy * sx * sz]
}
fn matrix(n: &Node) -> M {
    let ([x, y, z, w], s) = (n.rot, n.scale);
    let r = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ];
    std::array::from_fn(|i| [r[i][0] * s[0], r[i][1] * s[1], r[i][2] * s[2], n.pos[i]])
}
fn times(a: &M, b: &M) -> M {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum::<f32>() + if j == 3 { a[i][3] } else { 0.0 }))
}
/// Shrunk or grown with every dot's exact share.
fn resized(s: &Img, w: i32, h: i32, flip: [bool; 2]) -> Img {
    if w > s.w && h > s.h {
        let mut o = Img::new(w, h);
        o.px.fill(0);
        for y in 0..h {
            for x in 0..w {
                let (a, b) = (x * s.w / w, y * s.h / h);
                let (a, b) = (if flip[0] { s.w - 1 - a } else { a }, if flip[1] { s.h - 1 - b } else { b });
                o.px[(y * w + x) as usize] = s.px[(b * s.w + a) as usize];
            }
        }
        return o;
    }
    // First across, then down; the colours weighted by how solid they are.
    let shares = |n: i32, m: i32, turn: bool| -> Vec<Vec<(usize, f32)>> {
        let k = n as f32 / m as f32;
        (0..m)
            .map(|i| {
                let i = if turn { m - 1 - i } else { i };
                let (a, b) = (i as f32 * k, (i + 1) as f32 * k);
                (a.floor() as i32..(b.ceil() as i32).min(n)).map(|j| (j as usize, (b.min(j as f32 + 1.0) - a.max(j as f32)) / k)).filter(|s| s.1 > 1e-4).collect()
            })
            .collect()
    };
    let (across, down) = (shares(s.w, w, flip[0]), shares(s.h, h, flip[1]));
    let mut mid = vec![[0f32; 4]; (w * s.h) as usize];
    for y in 0..s.h as usize {
        let row = &s.px[y * s.w as usize..(y + 1) * s.w as usize];
        for (x, l) in across.iter().enumerate() {
            let o = &mut mid[y * w as usize + x];
            for &(j, k) in l {
                let (c, a) = (row[j], (row[j] >> 24) as f32 * k);
                o[0] += a;
                o[1] += (c >> 16 & 255) as f32 * a;
                o[2] += (c >> 8 & 255) as f32 * a;
                o[3] += (c & 255) as f32 * a;
            }
        }
    }
    let mut o = Img::new(w, h);
    for (y, l) in down.iter().enumerate() {
        for x in 0..w as usize {
            let mut q = [0f32; 4];
            for &(j, k) in l {
                let m = &mid[j * w as usize + x];
                (0..4).for_each(|i| q[i] += m[i] * k);
            }
            o.px[y * w as usize + x] = if q[0] < 0.5 { 0 } else { (q[0] + 0.5) as u32 * 0x100_0000 | (q[1] / q[0] + 0.5) as u32 * 0x1_0000 | (q[2] / q[0] + 0.5) as u32 * 0x100 | (q[3] / q[0] + 0.5) as u32 };
        }
    }
    o
}
/// Which way a picture lies on the screen: file, size, turned over.
type Cut = (String, i32, i32, [bool; 2]);
pub struct Stage {
    dir: std::path::PathBuf,
    rows: Value,
    pics: HashMap<String, Option<Rc<Pic>>>,
    cuts: HashMap<Cut, Rc<Img>>,
}
impl Stage {
    fn new(dir: std::path::PathBuf) -> Stage {
        let rows = std::fs::read(dir.join("pictures.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Stage { dir, rows, pics: HashMap::new(), cuts: HashMap::new() }
    }
    fn pic(&mut self, name: &str) -> Option<Rc<Pic>> {
        if let Some(p) = self.pics.get(name) {
            return p.clone();
        }
        let r = &self.rows[name];
        let p = Img::load(&self.dir.join(format!("{name}.png"))).filter(|_| r.is_array()).map(|img| Rc::new(Pic { img, full: arr(r), dots: f(&r[2]), pivot: [f(&r[3]), f(&r[4])], cut: [f(&r[5]), f(&r[6])] }));
        self.pics.insert(name.to_string(), p.clone());
        p
    }
    /// Draws a part as it stands at that second into `dst`, a picture of the
    /// original's 16:9.
    fn draw(&mut self, part: &Part, id: i32, t: f32, dst: &mut Img) {
        dst.px.fill(0xff00_0000);
        let nodes = part.at(t);
        let mut on = vec![false; nodes.len()];
        let mut ms: Vec<M> = Vec::with_capacity(nodes.len());
        let mut cam = None;
        let mut group: Vec<Option<[i32; 2]>> = vec![None; nodes.len()];
        for (k, n) in nodes.iter().enumerate() {
            let m = matrix(n);
            match n.up {
                Some(u) => {
                    on[k] = n.on && on[u];
                    ms.push(times(&ms[u], &m));
                    // The outermost one counts.
                    group[k] = group[u].or(n.group);
                }
                None => {
                    on[k] = n.on;
                    ms.push(m);
                    group[k] = n.group;
                }
            }
            if let (Some(h), true) = (n.half, on[k]) {
                cam = Some(([ms[k][0][3], ms[k][1][3], ms[k][2][3]], h));
            }
        }
        let Some((cam, half)) = cam else { return };
        let mut list: Vec<usize> = (0..nodes.len())
            .filter(|&k| on[k] && (nodes[k].flat && nodes[k].shown && nodes[k].pic.is_some() || nodes[k].dark.is_some()))
            // (the first act's hall has things behind the camera)
            .filter(|&k| id < 104 || ms[k][2][3] > cam[2] + 0.3)
            .collect();
        list.sort_by(|&a, &b| {
            let near = ms[b][2][3].total_cmp(&ms[a][2][3]);
            if (200..300).contains(&id) {
                // The castle's pictures keep out what lies behind them,
                // whatever its number.
                let key = |k: usize| group[k].unwrap_or([0, 0]);
                return key(a).cmp(&key(b)).then(near).then(nodes[a].order.cmp(&nodes[b].order));
            }
            let key = |k: usize| (group[k].unwrap_or(nodes[k].order), nodes[k].order);
            key(a).cmp(&key(b)).then(near)
        });
        let k = dst.h as f32 / 2.0 / half;
        let to = |m: &M, x: f32, y: f32| {
            let (a, b) = (m[0][0] * x + m[0][1] * y + m[0][3], m[1][0] * x + m[1][1] * y + m[1][3]);
            ((a - cam[0]) * k + dst_w2(dst), dst.h as f32 / 2.0 - (b - cam[1]) * k)
        };
        fn dst_w2(d: &Img) -> f32 {
            d.w as f32 / 2.0
        }
        let mut jobs = Vec::new();
        for i in list {
            let (n, m) = (&nodes[i], &ms[i]);
            if let Some((ae, round)) = n.dark {
                let (a, b) = (to(m, -0.5, 0.5), to(m, 0.5, -0.5));
                jobs.push(Job::Dark(a, b, (1.0 + ae).clamp(0.0, 1.0), round));
                continue;
            }
            let Some(p) = self.pic(n.pic.as_deref().unwrap()) else { continue };
            let place = |x: f32, y: f32| ((x - p.pivot[0] * p.full[0]) / p.dots, (p.full[1] - y - p.pivot[1] * p.full[1]) / p.dots);
            let (x0, y0) = place(p.cut[0], p.cut[1]);
            let (x1, y1) = place(p.cut[0] + p.img.w as f32, p.cut[1] + p.img.h as f32);
            let s = [if n.flip[0] { -1.0 } else { 1.0 }, if n.flip[1] { -1.0 } else { 1.0 }];
            let (a, b, c) = (to(m, x0 * s[0], y0 * s[1]), to(m, x1 * s[0], y0 * s[1]), to(m, x0 * s[0], y1 * s[1]));
            let col = [n.col[0] * n.light, n.col[1] * n.light, n.col[2] * n.light, n.col[3]];
            if (a.1 - b.1).abs() < 0.6 && (a.0 - c.0).abs() < 0.6 {
                let (w, h) = ((b.0 - a.0).abs().round() as i32, (c.1 - a.1).abs().round() as i32);
                if w < 1 || h < 1 || w > 4096 || h > 4096 {
                    continue;
                }
                let key = (n.pic.clone().unwrap(), w, h, [b.0 < a.0, c.1 < a.1]);
                let cut = self.cuts.entry(key).or_insert_with_key(|k| Rc::new(resized(&p.img, k.1, k.2, k.3))).clone();
                jobs.push(Job::Flat(cut, a.0.min(b.0).round() as i32, a.1.min(c.1).round() as i32, col));
            } else {
                jobs.push(Job::Slant(p, a, b, c, col));
            }
        }
        for j in &jobs {
            j.draw(dst);
        }
    }
}
enum Job {
    Flat(Rc<Img>, i32, i32, [f32; 4]),
    /// A picture lying at an angle: three of its corners.
    Slant(Rc<Pic>, (f32, f32), (f32, f32), (f32, f32), [f32; 4]),
    Dark((f32, f32), (f32, f32), f32, bool),
}
fn tinted(c: u32, k: &[u32; 4]) -> u32 {
    let p = |s: u32, k: u32| ((c >> s & 255) * k >> 8).min(255);
    p(24, k[3]) << 24 | p(16, k[0]) << 16 | p(8, k[1]) << 8 | p(0, k[2])
}
impl Job {
    fn draw(&self, dst: &mut Img) {
        let put = |d: &mut u32, c: u32| match c >> 24 {
            0 => {}
            255 => *d = c,
            a => *d = gfx::mix(*d, c, a + (a >> 7)),
        };
        match self {
            Job::Flat(s, x, y, col) => {
                let k = col.map(|c| (c.clamp(0.0, 4.0) * 256.0) as u32);
                let plain = k == [256; 4];
                let (x0, x1) = ((*x).max(0), (x + s.w).min(dst.w));
                if x0 >= x1 || k[3] == 0 {
                    return;
                }
                for yy in (*y).max(0)..(y + s.h).min(dst.h) {
                    let from = &s.px[((yy - y) * s.w + x0 - x) as usize..][..(x1 - x0) as usize];
                    let to = &mut dst.px[(yy * dst.w + x0) as usize..][..(x1 - x0) as usize];
                    if plain {
                        to.iter_mut().zip(from).for_each(|(d, c)| put(d, *c));
                    } else {
                        to.iter_mut().zip(from).for_each(|(d, c)| put(d, tinted(*c, &k)));
                    }
                }
            }
            Job::Slant(p, a, b, c, col) => {
                let k = col.map(|c| (c.clamp(0.0, 4.0) * 256.0) as u32);
                let (ux, uy, vx, vy) = (b.0 - a.0, b.1 - a.1, c.0 - a.0, c.1 - a.1);
                let det = ux * vy - uy * vx;
                if det.abs() < 1e-3 {
                    return;
                }
                let d = (b.0 + c.0 - a.0, b.1 + c.1 - a.1);
                let low = |v: [f32; 4]| v.into_iter().fold(f32::MAX, f32::min).floor() as i32;
                let top = |v: [f32; 4]| v.into_iter().fold(f32::MIN, f32::max).ceil() as i32;
                let (xs, ys) = ([a.0, b.0, c.0, d.0], [a.1, b.1, c.1, d.1]);
                for y in low(ys).max(0)..top(ys).min(dst.h) {
                    for x in low(xs).max(0)..top(xs).min(dst.w) {
                        let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                        let (u, v) = ((px * vy - py * vx) / det, (py * ux - px * uy) / det);
                        if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                            let c = p.img.px[(v * p.img.h as f32) as usize * p.img.w as usize + (u * p.img.w as f32) as usize];
                            put(&mut dst.px[(y * dst.w + x) as usize], tinted(c, &k));
                        }
                    }
                }
            }
            Job::Dark(a, b, k, round) => {
                let (w, h) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
                if *k <= 0.0 || w < 0.5 || h < 0.5 {
                    return;
                }
                let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
                for y in (y0.round() as i32).max(0)..((y0 + h).round() as i32).min(dst.h) {
                    let v = (y as f32 + 0.5 - y0) / h * 2.0 - 1.0;
                    for x in (x0.round() as i32).max(0)..((x0 + w).round() as i32).min(dst.w) {
                        let mut k = *k;
                        if *round {
                            // Darkest in the middle (`_UseGradient`; the shade's shape is estimated).
                            let u = (x as f32 + 0.5 - x0) / w * 2.0 - 1.0;
                            k *= (1.0 - (u * u + v * v)).max(0.0);
                        }
                        let d = &mut dst.px[(y * dst.w + x) as usize];
                        *d = gfx::mix(*d, 0xff00_0000, (k * 256.0) as u32);
                    }
                }
            }
        }
    }
}

/// Words that keep their own time: `<WAITnn>` holds for nn (hex) quarters of a
/// second, `<AUTO_P>` clears them (both measured in the original's second act).
struct Song {
    text: String,
    from: f32,
    middle: bool,
}
impl Song {
    fn new(g: &Game, key: &str, from: f32, middle: bool) -> Song {
        Song { text: g.d.msg(key).replace("(FULL_SPACE)", " ").replace("\\n", "\n"), from, middle }
    }
    /// The lines standing at that second, and whether all is said.
    fn at(&self, t: f32) -> (Vec<String>, bool) {
        let (mut now, mut page, mut rest) = (self.from, String::new(), self.text.as_str());
        while let Some(c) = rest.chars().next() {
            if t < now {
                return (lines(&page), false);
            }
            if let Some(tag) = rest.strip_prefix('<').and_then(|r| r.split_once('>')) {
                if let Some(n) = tag.0.strip_prefix("WAIT").and_then(|n| u32::from_str_radix(n, 16).ok()) {
                    now += n as f32 * 0.25;
                } else if tag.0 == "AUTO_P" {
                    page.clear();
                }
                rest = tag.1;
                continue;
            }
            // (how fast the letters come is estimated)
            if c != '\n' {
                now += 1.0 / 60.0;
            }
            page.push(c);
            rest = &rest[c.len_utf8()..];
        }
        (lines(&page), t >= now)
    }
}
fn lines(page: &str) -> Vec<String> {
    page.trim_start_matches('\n').split('\n').map(|l| l.to_string()).collect()
}

impl Game {
    fn opera_picture(&mut self, shot: &Img, black: f32) {
        // As wide as the screen, in the middle of its height.
        self.hi.clear(0xff00_0000);
        let top = (self.hi.h - shot.h) / 2;
        let at = (top * self.hi.w) as usize;
        self.hi.px[at..at + shot.px.len()].copy_from_slice(&shot.px);
        if black > 0.0 {
            self.hi.fade(0xff00_0000, black);
        }
    }
    fn opera_words(&mut self, song: &Option<Song>, t: f32) -> i32 {
        let Some(s) = song else { return 0 };
        let l = s.at(t).0;
        // In the original's picture 66 from the left and 108 down (of 1280x720),
        // the narration in the middle.
        let top = (self.hi.h - self.hi.w * 9 / 16) / 2 + 50;
        for (k, l) in l.iter().enumerate() {
            let y = top + 20 * k as i32;
            if s.middle {
                let w = self.hi.zone_w();
                let long = Img::new(1, 1).text_m(0, 0, l, gfx::WHITE);
                self.hi.text_m((w - long) / 2, y + 16, l, gfx::WHITE);
            } else {
                self.hi.text_m(34 - self.hi.ox, y, l, gfx::WHITE);
            }
        }
        top + 20 * l.len() as i32
    }
    /// The sign that asks for the button, and the one it is pressed with.
    fn opera_prompt(&mut self, st: &mut Stage, name: &str, bright: bool, pressed: bool) {
        let (x, y) = (self.hi.zone_w() + self.hi.ox - 90, (self.hi.h + self.hi.w * 9 / 16) / 2 - 90);
        let top = if pressed { 0xff8a_74e0 } else { 0xff52_35a4 };
        self.hi.disc(x, y, 19, 0xffd8_d0f0);
        self.hi.disc(x, y, 17, top);
        if let Some(p) = st.pic(name) {
            self.hi.stretch(&p.img, 0, 0, p.img.w, p.img.h, x - p.img.w * 2 / 3, y - p.img.h * 2 / 3, p.img.w * 4 / 3, p.img.h * 4 / 3, gfx::O);
        }
        if bright {
            self.key_cap(crate::ui::Key::Ok, x - 12, y + 36);
        }
    }
    /// Plays the performance from that part on. True when it failed.
    pub fn opera(&mut self, first: i32) -> bool {
        let parts: &[i32] = match first {
            100 => &[100],
            101 => &[101, 102, 103],
            200 => &[200, 201, 202, 203, 204, 205, 206, 300],
            _ => &[301, 302],
        };
        let screen = std::mem::replace(&mut self.screen, "opera");
        let mut st = Stage::new(self.d.root.join("opera"));
        // A test plays it right by itself.
        let sure = self.probe.contains_key("undying") && !self.probe.contains_key("opera");
        let mut song: Option<Song> = None;
        // Seconds since the first part began, the pauses for a late press left out.
        let mut since = 0.0f32;
        let (mut chosen, mut late, mut fails) = ([None; 3], None::<f32>, None::<&str>);
        let mut shot = Img::new(self.hi.w, self.hi.w * 9 / 16);
        let mut before: Option<Vec<u32>> = None;
        for &id in parts {
            let Some(part) = Part::load(&st.dir, id) else { continue };
            let secs = SECS.iter().find(|s| s.0 == id).map_or(0.0, |s| s.1);
            // The big pictures cut to size before it starts, not while it runs.
            for k in 0..=(secs as i32) {
                st.draw(&part, id, k as f32, &mut shot);
            }
            let (mut t, mut clock) = (0.0f32, 0.0f32);
            let (mut said, mut tuned, mut answered) = (0, 0, [None; 3]);
            let words: Vec<_> = WORDS.iter().filter(|w| w.0 == id).collect();
            let tunes: Vec<_> = TUNES.iter().filter(|w| w.0 == id).collect();
            let mut cursor = 0;
            while t < secs && fails.is_none() {
                if shot.w != self.hi.w {
                    shot = Img::new(self.hi.w, self.hi.w * 9 / 16);
                    st.cuts.clear();
                }
                // What is sung now: a chosen line first shows whether it was right.
                for (k, l) in LINES.iter().enumerate() {
                    if l.part == id && t >= l.from && chosen[k].is_none() && t < l.until && !l.asks.is_empty() && song.is_none() {
                        song = Some(Song::new(self, l.asks, since, false));
                    }
                    if SUNG[k].0 == id && t >= SUNG[k].1 && chosen[k].is_some_and(|c| c != l.right) {
                        fails = Some(l.wrong);
                    }
                }
                if fails.is_some() {
                    break;
                }
                while said < words.len() && t >= words[said].1 {
                    song = (!words[said].2.is_empty()).then(|| Song::new(self, words[said].2, since, words[said].3));
                    said += 1;
                }
                while tuned < tunes.len() && t >= tunes[tuned].1 {
                    self.mixer().lock().unwrap().music_id = 0;
                    self.music(tunes[tuned].2);
                    tuned += 1;
                }
                st.draw(&part, id, t, &mut shot);
                if let Some(b) = before.as_ref().filter(|b| t < 0.5 && b.len() == shot.px.len()) {
                    gfx::mix_in(&mut shot, b, 1.0 - t / 0.5);
                }
                self.opera_picture(&shot, 0.0);
                let below = self.opera_words(&song, since);
                // The line to choose; the time runs on.
                let mut stops = false;
                for (k, l) in LINES.iter().enumerate().filter(|(_, l)| l.part == id) {
                    if chosen[k].is_some() || t < l.from {
                        continue;
                    }
                    if answered[k].is_none() {
                        answered[k] = Some(());
                        cursor = if sure { l.right } else { 0 };
                    }
                    let y = below.max((self.hi.h - self.hi.w * 9 / 16) / 2 + 74) + 14;
                    for (j, key) in l.lines.iter().enumerate() {
                        let words = self.d.msg(key).split('<').next().unwrap_or("").to_string();
                        self.hi.text_m(56 - self.hi.ox, y + 24 * j as i32, &words, if j == cursor { gfx::YELLOW } else { gfx::WHITE });
                    }
                    self.finger(50 - self.hi.ox, y - 3 + 24 * cursor as i32);
                    if self.nav() & (pad::UP | pad::DOWN) != 0 {
                        cursor = 1 - cursor;
                        self.move_sound();
                    }
                    if self.hit(pad::OK) || t >= l.until {
                        if self.hit(pad::OK) {
                            self.ok_sound();
                        }
                        chosen[k] = Some(cursor);
                    }
                }
                for (k, p) in PROMPTS.iter().enumerate().filter(|(_, p)| p.0 == id) {
                    let done = answered[k];
                    if t < p.1 || done.is_some() {
                        continue;
                    }
                    let into = clock - p.1;
                    let pace = if into > p.3 { 1.2 } else { 0.75 };
                    self.opera_prompt(&mut st, p.4, (into * pace * 2.0) as i32 % 2 == 0, false);
                    if self.hit(pad::OK) || sure {
                        answered[k] = Some(());
                        self.ok_sound();
                    } else if t + self.dt >= p.2 {
                        // Too late: the picture waits, the music doesn't.
                        late.get_or_insert(since);
                        stops = true;
                    }
                }
                self.end_frame();
                clock += self.dt;
                since += self.dt;
                if !stops {
                    t += self.dt;
                }
                // (part 205 begins 115.4 s into the performance)
                if late.is_some() && since >= 115.4 + TOO_LATE {
                    fails = Some("");
                }
            }
            if fails.is_some() {
                break;
            }
            // The first act's three parts melt into one another; the others
            // are cut.
            before = (first == 101).then(|| shot.px.clone());
            st.cuts.clear();
            st.pics.clear();
        }
        if let Some(wrong) = fails {
            self.opera_fails(&shot, wrong);
        } else {
            self.mixer().lock().unwrap().stop_music(0.0);
        }
        self.f.fade = (0xff00_0000, 1.0);
        self.f.fade_to = (1.0, 1.0);
        self.screen = screen;
        fails.is_some()
    }
    /// The picture stands, the music stops, the wrong line, an apology, boos.
    fn opera_fails(&mut self, shot: &Img, wrong: &str) {
        self.mixer().lock().unwrap().stop_music(0.0);
        self.se(200);
        let mut t = 0.0;
        let sorry = if wrong.is_empty() { "E1039_00_118_a_03" } else { "E0318_03_118_a_03" };
        for (key, least) in [(wrong, 4.3f32), (sorry, 1.5)] {
            let from = t;
            let song = (!key.is_empty()).then(|| Song::new(self, key, t, false));
            if key == sorry {
                self.se(141);
            }
            while t < from + least || song.as_ref().is_some_and(|s| !s.at(t).1) {
                self.opera_picture(shot, 0.0);
                self.opera_words(&song, t);
                self.end_frame();
                t += self.dt;
            }
        }
        let from = t;
        while t < from + 1.0 {
            self.opera_picture(shot, t - from);
            self.end_frame();
            t += self.dt;
        }
        self.se(140);
    }
}
