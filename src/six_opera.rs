//! FFVI's opera as it is performed: flat scenes of pictures with a camera,
//! cut to the music, with three lines to choose and three prompts to answer.
//! The times are those of the original's own timelines; the pictures come
//! from `extract_opera.rs`.
use crate::game::Game;
use crate::gfx::{self, Img};
use crate::platform as pad;
use crate::six_light::{self as light, Dot, Matter, Place, NAMES, PLAIN_RELIEF};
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
    matter: Matter,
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
                    matter: if flat.is_object() { Matter::read(&n["matter"]) } else { Matter { queue: f(&sheet["of"]["queue"]) as i32, ..Matter::default() } },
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
                        n.pic = Some(p.1.clone()).filter(|p| !p.is_empty());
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
                "ae" => {
                    if let Some(d) = n.dark.as_mut() {
                        d.0 = v(0);
                    }
                }
                w => {
                    if let Some(k) = NAMES.iter().position(|n| *n == w) {
                        n.matter.v[k] = v(0);
                    }
                }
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
/// The colour between the four dots around a place, weighted by how solid they are.
fn between(s: &Img, at: (f32, f32)) -> u32 {
    let (x, y) = (at.0.floor(), at.1.floor());
    let (fx, fy) = (((at.0 - x) * 16.0) as u32, ((at.1 - y) * 16.0) as u32);
    let dot = |dx: i32, dy: i32| s.px[((y as i32 + dy).clamp(0, s.h - 1) * s.w + (x as i32 + dx).clamp(0, s.w - 1)) as usize];
    let four = [(dot(0, 0), (16 - fx) * (16 - fy)), (dot(1, 0), fx * (16 - fy)), (dot(0, 1), (16 - fx) * fy), (dot(1, 1), fx * fy)];
    if four.iter().all(|f| f.0 == four[0].0) {
        return four[0].0;
    }
    let (mut a, mut c) = (0, [0u32; 3]);
    for (p, k) in four {
        let k = (p >> 24) * k;
        a += k;
        c[0] += (p >> 16 & 255) * k;
        c[1] += (p >> 8 & 255) * k;
        c[2] += (p & 255) * k;
    }
    if a < 128 { 0 } else { (a / 256) << 24 | (c[0] / a) << 16 | (c[1] / a) << 8 | c[2] / a }
}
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
    /// The pictures cut to size, with the draw they were last used in and how often.
    cuts: HashMap<Cut, (Rc<Img>, Option<Rc<Img>>, u32, u32)>,
    drawn: u32,
    /// Sizes asked for: when last, and in how many pictures running.
    asked: HashMap<Cut, (u32, u32)>,
    /// The pictures are being cut before the part starts.
    early: bool,
    reliefs: HashMap<String, Option<Rc<Img>>>,
}
/// Dots of cut pictures kept at most (4 bytes each).
const KEPT: usize = 12_000_000;
impl Stage {
    /// Slow zooms cut a picture anew every frame: those not needed twice go
    /// first, then whatever the last picture didn't show.
    fn tidy(&mut self) {
        self.drawn += 1;
        let now = self.drawn;
        self.asked.retain(|_, a| a.0 + 1 >= now);
        let dots = |c: &HashMap<Cut, (Rc<Img>, Option<Rc<Img>>, u32, u32)>| c.values().map(|e| e.0.px.len() * (1 + usize::from(e.1.is_some()))).sum::<usize>();
        let last = self.drawn - 1;
        if dots(&self.cuts) > KEPT {
            self.cuts.retain(|_, e| e.2 >= last || e.3 > 1);
        }
        if dots(&self.cuts) > KEPT {
            self.cuts.retain(|_, e| e.2 >= last);
        }
    }
    fn new(dir: std::path::PathBuf) -> Stage {
        let rows = std::fs::read(dir.join("pictures.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Stage { dir, rows, pics: HashMap::new(), cuts: HashMap::new(), drawn: 0, asked: HashMap::new(), early: false, reliefs: HashMap::new() }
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
        self.tidy();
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
        // First what stands (up to queue 2500), nearest first within its
        // layer, then what is laid over it, farthest first.
        list.sort_by(|&a, &b| {
            let key = |k: usize| (nodes[k].matter.queue > 2500, group[k].unwrap_or(nodes[k].order), nodes[k].order, nodes[k].matter.queue);
            let near = ms[a][2][3].total_cmp(&ms[b][2][3]);
            key(a).cmp(&key(b)).then(if nodes[a].matter.queue > 2500 { near.reverse() } else { near })
        });
        let k = dst.h as f32 / 2.0 / half;
        let mid = (dst.w as f32 / 2.0, dst.h as f32 / 2.0);
        let to = |m: &M, x: f32, y: f32| {
            let (a, b) = (m[0][0] * x + m[0][1] * y + m[0][3], m[1][0] * x + m[1][1] * y + m[1][3]);
            ((a - cam[0]) * k + mid.0, mid.1 - (b - cam[1]) * k)
        };
        let mut depth = vec![f32::MAX; dst.px.len()];
        for i in list {
            let (n, m) = (&nodes[i], &ms[i]);
            if let Some((ae, round)) = n.dark {
                let (a, b) = (to(m, -0.5, 0.5), to(m, 0.5, -0.5));
                darken(dst, &depth, m[2][3], a, b, (1.0 + ae).clamp(0.0, 1.0), round);
                continue;
            }
            let name = n.pic.as_deref().unwrap();
            let Some(p) = self.pic(name) else { continue };
            let relief = n.matter.relief.as_ref().and_then(|r| self.relief(&format!("{name}.{r}")));
            let (whole, relief) = (&p.img, relief.as_deref());
            let place = |x: f32, y: f32| ((x - p.pivot[0] * p.full[0]) / p.dots, (p.full[1] - y - p.pivot[1] * p.full[1]) / p.dots);
            let (x0, y0) = place(p.cut[0], p.cut[1]);
            let (x1, y1) = place(p.cut[0] + p.img.w as f32, p.cut[1] + p.img.h as f32);
            let s = [if n.flip[0] { -1.0 } else { 1.0 }, if n.flip[1] { -1.0 } else { 1.0 }];
            let corners = [(x0 * s[0], y0 * s[1]), (x1 * s[0], y0 * s[1]), (x0 * s[0], y1 * s[1])];
            let [a, b, c] = corners.map(|(x, y)| to(m, x, y));
            let near = corners.map(|(x, y)| m[2][0] * x + m[2][1] * y + m[2][3]);
            let (ux, uy, vx, vy) = (b.0 - a.0, b.1 - a.1, c.0 - a.0, c.1 - a.1);
            let det = ux * vy - uy * vx;
            if det.abs() < 1e-3 {
                continue;
            }
            // How near it is over the screen: a slope across and one down.
            let (du, dv) = (near[1] - near[0], near[2] - near[0]);
            let (gx, gy) = ((du * vy - dv * uy) / det, (dv * ux - du * vx) / det);
            let shade = |u: f32, v: f32| relief.map_or(PLAIN_RELIEF, |r| r.px[((v * r.h as f32) as usize).min(r.h as usize - 1) * r.w as usize + ((u * r.w as f32) as usize).min(r.w as usize - 1)]);
            if uy.abs() < 0.6 && vx.abs() < 0.6 {
                let (w, h) = (ux.abs().round() as i32, vy.abs().round() as i32);
                if w < 1 || h < 1 || w > 4096 || h > 4096 {
                    continue;
                }
                let turned = [ux < 0.0, vy < 0.0];
                let exact = self.steady(name, w, h, turned);
                // Otherwise out of a copy halved until it is just larger.
                let (mut cw, mut ch) = (p.img.w, p.img.h);
                while !exact && cw / 2 >= w && ch / 2 >= h {
                    (cw, ch) = (cw / 2, ch / 2);
                }
                let (cut, rim) = if exact { self.cut(name, &p, w, h, turned, n.matter.rim) } else { self.cut(name, &p, cw, ch, turned, n.matter.rim) };
                let (cut, rim) = (&*cut, rim.as_deref());
                let (zx, zy) = (cw as f32 / w as f32, ch as f32 / h as f32);
                let (x, y) = (a.0.min(b.0).round() as i32, a.1.min(c.1).round() as i32);
                let box_ = Place { x: (x, x + w), y: (y, y + h), near: [near[0] + gx * (x as f32 + 0.5 - a.0) + gy * (y as f32 + 0.5 - a.1), gx, gy] };
                light::paint(dst, &mut depth, &box_, &n.matter, n.col, t, |sx, sy| {
                    let (c, edge) = if exact {
                        let k = ((sy - y) * w + sx - x) as usize;
                        (cut.px[k], rim.map_or(0, |r| r.px[k]))
                    } else {
                        let at = (((sx - x) as f32 + 0.5) * zx - 0.5, ((sy - y) as f32 + 0.5) * zy - 0.5);
                        (between(cut, at), rim.map_or(0, |r| between(r, at)))
                    };
                    if c >> 24 == 0 {
                        return None;
                    }
                    let (u, v) = ((sx - x) as f32 + 0.5, (sy - y) as f32 + 0.5);
                    let (u, v) = (u / w as f32, v / h as f32);
                    Some(Dot { c, rim: edge, relief: shade(if turned[0] { 1.0 - u } else { u }, if turned[1] { 1.0 - v } else { v }) })
                });
            } else {
                let rimmed = n.matter.rim;
                let far = (ux + vx, uy + vy);
                let ends = |p: [f32; 4]| (p.into_iter().fold(f32::MAX, f32::min).floor() as i32, p.into_iter().fold(f32::MIN, f32::max).ceil() as i32);
                let (xs, ys) = (ends([0.0, ux, vx, far.0].map(|x| x + a.0)), ends([0.0, uy, vy, far.1].map(|y| y + a.1)));
                let box_ = Place { x: xs, y: ys, near: [near[0] + gx * (xs.0 as f32 + 0.5 - a.0) + gy * (ys.0 as f32 + 0.5 - a.1), gx, gy] };
                light::paint(dst, &mut depth, &box_, &n.matter, n.col, t, |sx, sy| {
                    let (px, py) = (sx as f32 + 0.5 - a.0, sy as f32 + 0.5 - a.1);
                    let (u, v) = ((px * vy - py * vx) / det, (py * ux - px * uy) / det);
                    if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                        return None;
                    }
                    let c = whole.px[(v * whole.h as f32) as usize * whole.w as usize + (u * whole.w as f32) as usize];
                    let mark = rimmed && light::marked(c);
                    Some(Dot { c: if mark { 0x8000_0000 } else { c }, rim: if mark { 0x80ff_ffff } else { 0 }, relief: shade(u, v) })
                });
            }
        }
    }
    fn relief(&mut self, file: &str) -> Option<Rc<Img>> {
        self.reliefs.entry(file.to_string()).or_insert_with(|| Img::load(&self.dir.join(format!("{file}.png"))).map(Rc::new)).clone()
    }
    /// A picture at its size on the screen; its marked dots apart, if it has any.
    /// Whether a picture of this size is ready or worth cutting: it has been
    /// the same for a while. One that grows or shrinks is a new size at
    /// every frame.
    fn steady(&mut self, name: &str, w: i32, h: i32, turned: [bool; 2]) -> bool {
        let key = (name.to_string(), w, h, turned);
        if self.early || self.cuts.contains_key(&key) {
            return true;
        }
        let now = self.drawn;
        let a = self.asked.entry(key).or_insert((now, 0));
        if a.0 != now {
            *a = (now, a.1 + 1);
        }
        a.1 >= 20
    }
    fn cut(&mut self, name: &str, p: &Pic, w: i32, h: i32, turned: [bool; 2], rim: bool) -> (Rc<Img>, Option<Rc<Img>>) {
        let now = self.drawn;
        let had = self.cuts
            .entry((name.to_string(), w, h, turned))
            .or_insert_with(|| {
                if !rim {
                    return (Rc::new(resized(&p.img, w, h, turned)), None, now, 0);
                }
                let (mut own, mut marks) = (Img::new(p.img.w, p.img.h), Img::new(p.img.w, p.img.h));
                for (k, &c) in p.img.px.iter().enumerate() {
                    let mark = light::marked(c);
                    own.px[k] = if mark { 0x8000_0000 } else { c };
                    marks.px[k] = if mark { 0x80ff_ffff } else { c & 0xff00_0000 };
                }
                (Rc::new(resized(&own, w, h, turned)), Some(Rc::new(resized(&marks, w, h, turned))), now, 0)
            });
        (had.2, had.3) = (now, had.3 + 1);
        (had.0.clone(), had.1.clone())
    }
}
/// A black sheet or a round shadow over what stands farther away.
fn darken(dst: &mut Img, depth: &[f32], near: f32, a: (f32, f32), b: (f32, f32), k: f32, round: bool) {
    let (w, h) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
    if k <= 0.0 || w < 0.5 || h < 0.5 {
        return;
    }
    let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
    for y in (y0.round() as i32).max(0)..((y0 + h).round() as i32).min(dst.h) {
        let v = (y as f32 + 0.5 - y0) / h * 2.0 - 1.0;
        for x in (x0.round() as i32).max(0)..((x0 + w).round() as i32).min(dst.w) {
            let at = (y * dst.w + x) as usize;
            if near > depth[at] + 1e-3 {
                continue;
            }
            let mut k = k;
            if round {
                // Darkest in the middle (`_UseGradient`; the shade's shape is estimated).
                let u = (x as f32 + 0.5 - x0) / w * 2.0 - 1.0;
                k *= (1.0 - (u * u + v * v)).max(0.0);
            }
            dst.px[at] = gfx::mix(dst.px[at], 0xff00_0000, (k * 256.0) as u32);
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
        // On a slow machine a picture stays for more than one frame.
        let mut rest = 0;
        let mut before: Option<Vec<u32>> = None;
        for &id in parts {
            let Some(part) = Part::load(&st.dir, id) else { continue };
            let secs = SECS.iter().find(|s| s.0 == id).map_or(0.0, |s| s.1);
            // The big pictures cut to size before it starts, not while it runs.
            st.early = true;
            for k in 0..=(secs as i32) {
                st.draw(&part, id, k as f32, &mut shot);
            }
            st.early = false;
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
                rest -= 1;
                let anew = rest < 0;
                if anew {
                    let began = std::time::Instant::now();
                    st.draw(&part, id, t, &mut shot);
                    rest = if sure { 0 } else { (began.elapsed().as_millis() as i32 / 14).min(3) };
                }
                if let Some(b) = before.as_ref().filter(|b| anew && t < 0.5 && b.len() == shot.px.len()) {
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
