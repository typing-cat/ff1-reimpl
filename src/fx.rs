//! The battle effects: moving dots, ribbons and shapes, driven by the numbers
//! the extractor took from the original.  Lengths are the original's own
//! units, one per dot of the 320x240 picture, with y pointing up.
use crate::fx_paint::{Look, Tex, V};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

type V3 = [f32; 3];
type Q = [f32; 4];

// ---- small sums ------------------------------------------------------------
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn each(a: V3, b: V3) -> V3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}
fn size_of(a: V3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn unit(a: V3) -> V3 {
    let l = size_of(a);
    if l > 1e-9 { mul(a, 1.0 / l) } else { [0.0, 0.0, 1.0] }
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn turn(q: Q, v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let t = mul(cross(u, v), 2.0);
    add(add(v, mul(t, q[3])), cross(u, t))
}
fn qmul(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
fn back(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}
fn axis(a: V3, r: f32) -> Q {
    let (s, c) = (r * 0.5).sin_cos();
    [a[0] * s, a[1] * s, a[2] * s, c]
}
/// Turned about z, then x, then y (radians).
fn euler(r: V3) -> Q {
    qmul(axis([0.0, 1.0, 0.0], r[1]), qmul(axis([1.0, 0.0, 0.0], r[0]), axis([0.0, 0.0, 1.0], r[2])))
}
/// The turn that points the z axis along `d`.
fn facing(d: V3) -> Q {
    let d = unit(d);
    let c = d[2];
    if c < -0.9999 {
        return [0.0, 1.0, 0.0, 0.0];
    }
    let a = cross([0.0, 0.0, 1.0], d);
    let w = 1.0 + c;
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2] + w * w).sqrt();
    [a[0] / l, a[1] / l, a[2] / l, w / l]
}

#[derive(Clone)]
struct Dice(u32);
impl Dice {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }
}
/// A steady random number for one dot and one purpose.
fn of(seed: u32, what: u32) -> f32 {
    let mut h = (seed ^ what.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

// ---- curves and colours ------------------------------------------------------
type Keys = Vec<[f32; 4]>;
#[derive(Clone, Debug)]
enum Curve {
    One(f32),
    Between(f32, f32),
    Line(f32, Keys),
    Lines(f32, Keys, f32, Keys),
}
fn on_keys(k: &Keys, t: f32) -> f32 {
    let Some(first) = k.first() else { return 1.0 };
    if t <= first[0] {
        return first[1];
    }
    for w in k.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if t < b[0] {
            if a[3].abs() > 1e8 || b[2].abs() > 1e8 {
                return a[1];
            }
            let d = b[0] - a[0];
            let s = (t - a[0]) / d;
            let (s2, s3) = (s * s, s * s * s);
            return (2.0 * s3 - 3.0 * s2 + 1.0) * a[1] + (s3 - 2.0 * s2 + s) * a[3] * d + (3.0 * s2 - 2.0 * s3) * b[1] + (s3 - s2) * b[2] * d;
        }
    }
    k[k.len() - 1][1]
}
impl Curve {
    fn at(&self, t: f32, r: f32) -> f32 {
        match self {
            Curve::One(v) => *v,
            Curve::Between(a, b) => a + (b - a) * r,
            Curve::Line(s, k) => s * on_keys(k, t),
            Curve::Lines(s, k, s2, m) => {
                let (a, b) = (s2 * on_keys(m, t), s * on_keys(k, t));
                a + (b - a) * r
            }
        }
    }
    fn is(&self, v: f32) -> bool {
        matches!(self, Curve::One(x) if *x == v)
    }
}
#[derive(Clone, Debug, Default)]
struct Shades {
    c: Vec<[f32; 4]>,
    a: Vec<[f32; 2]>,
    step: bool,
}
impl Shades {
    fn at(&self, t: f32) -> [f32; 4] {
        let mix = |i: usize, n: usize, time: &dyn Fn(usize) -> f32| -> (usize, usize, f32) {
            // i: first key at or after t
            if i == 0 {
                return (0, 0, 0.0);
            }
            if i >= n {
                return (n - 1, n - 1, 0.0);
            }
            if self.step {
                return (i, i, 0.0);
            }
            let (a, b) = (time(i - 1), time(i));
            (i - 1, i, if b > a { (t - a) / (b - a) } else { 0.0 })
        };
        let mut o = [1.0; 4];
        if !self.c.is_empty() {
            let i = self.c.iter().position(|k| k[0] >= t).unwrap_or(self.c.len());
            let (a, b, f) = mix(i, self.c.len(), &|i| self.c[i][0]);
            for k in 0..3 {
                o[k] = self.c[a][k + 1] + (self.c[b][k + 1] - self.c[a][k + 1]) * f;
            }
        }
        if !self.a.is_empty() {
            let i = self.a.iter().position(|k| k[0] >= t).unwrap_or(self.a.len());
            let (a, b, f) = mix(i, self.a.len(), &|i| self.a[i][0]);
            o[3] = self.a[a][1] + (self.a[b][1] - self.a[a][1]) * f;
        }
        o
    }
}
#[derive(Clone, Debug)]
enum Colour {
    One([f32; 4]),
    Between([f32; 4], [f32; 4]),
    Run(Shades),
    Runs(Shades, Shades),
    Any(Shades),
}
fn blend4(a: [f32; 4], b: [f32; 4], f: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f)
}
fn times4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| a[i] * b[i])
}
impl Colour {
    fn at(&self, t: f32, r: f32) -> [f32; 4] {
        match self {
            Colour::One(c) => *c,
            Colour::Between(a, b) => blend4(*a, *b, r),
            Colour::Run(g) => g.at(t),
            Colour::Runs(g, h) => blend4(h.at(t), g.at(t), r),
            Colour::Any(g) => g.at(r),
        }
    }
}

// ---- reading -----------------------------------------------------------------
fn f(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}
fn n(v: &Value) -> i32 {
    v.as_i64().unwrap_or(0) as i32
}
fn v3(v: &Value) -> V3 {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn v4(v: &Value) -> [f32; 4] {
    [f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3])]
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |a| a)
}
fn keys(v: &Value) -> Keys {
    list(v).iter().map(v4).collect()
}
fn curve(v: &Value) -> Curve {
    if let Some(r) = v.get("r") {
        Curve::Between(f(&r[0]), f(&r[1]))
    } else if v.get("m").is_some() {
        Curve::Lines(f(&v["s"]), keys(&v["k"]), f(&v["s2"]), keys(&v["m"]))
    } else if v.get("k").is_some() {
        Curve::Line(f(&v["s"]), keys(&v["k"]))
    } else {
        Curve::One(f(v))
    }
}
fn curves(v: &Value) -> Vec<Curve> {
    list(v).iter().map(curve).collect()
}
fn shades(v: &Value) -> Shades {
    Shades { c: list(&v["c"]).iter().map(v4).collect(), a: list(&v["a"]).iter().map(|k| [f(&k[0]), f(&k[1])]).collect(), step: n(&v["step"]) == 1 }
}
fn colour(v: &Value) -> Colour {
    if v.is_array() {
        Colour::One(v4(v))
    } else if let Some(h) = v.get("g2") {
        Colour::Runs(shades(&v["g"]), shades(h))
    } else if let Some(g) = v.get("g") {
        Colour::Run(shades(g))
    } else if let Some(g) = v.get("any") {
        Colour::Any(shades(g))
    } else if let Some(c) = v.get("c") {
        Colour::Between(v4(&c[0]), v4(&c[1]))
    } else {
        Colour::One([1.0; 4])
    }
}

struct Burst {
    time: f32,
    count: Curve,
    cycles: i32,
    gap: f32,
    chance: f32,
}
struct Shape {
    kind: i32,
    angle: f32,
    length: f32,
    thick: f32,
    donut: f32,
    radius: f32,
    pos: V3,
    rot: Q,
    scale: V3,
    align: bool,
    any: f32,
    round: f32,
    jitter: f32,
    arc: f32,
    arc_mode: i32,
    arc_speed: Curve,
    mesh: Option<Arc<Solid>>,
    on: i32,
}
struct Tiles {
    x: i32,
    y: i32,
    row: bool,
    any: bool,
    index: i32,
    frame: Curve,
    start: Curve,
    cycles: f32,
    fps: Option<f32>,
}
struct Move {
    v: Vec<Curve>,
    world: bool,
    orbit: Vec<Curve>,
    off: Vec<Curve>,
    out: Curve,
    times: Curve,
    spins: bool,
}
struct Limit {
    to: Curve,
    dampen: f32,
    drag: Curve,
    by_size: bool,
    by_speed: bool,
}
struct Noise {
    by: Vec<Curve>,
    freq: f32,
    octaves: i32,
    mul: f32,
    scale: f32,
    scroll: Curve,
    amount: Curve,
}
struct Trail {
    /// One band runs from dot to dot, instead of each drawing its own.
    joined: bool,
    ratio: f32,
    life: Curve,
    gap: f32,
    die: bool,
    by_size: bool,
    tint: bool,
    cols: Colour,
    along: Colour,
    width: Curve,
}
/// One kind of moving dot.
struct System {
    len: f32,
    speed: f32,
    again: bool,
    prewarm: bool,
    delay: Curve,
    world: bool,
    own_scale: bool,
    life: Curve,
    vel: Curve,
    size: Curve,
    size3: Vec<Curve>,
    rot: Curve,
    rot3: Vec<Curve>,
    turn: f32,
    grav: Curve,
    col: Colour,
    max: usize,
    rate: Curve,
    dist: Curve,
    bursts: Vec<Burst>,
    emits: bool,
    shape: Option<Shape>,
    sizes: Vec<Curve>,
    rots: Vec<Curve>,
    cols: Option<Colour>,
    tiles: Option<Tiles>,
    moves: Option<Move>,
    inherit: Option<Curve>,
    force: Vec<Curve>,
    force_world: bool,
    limit: Option<Limit>,
    noise: Option<Noise>,
    trail: Option<Trail>,
    /// (which node, when: 0 at birth, 2 at the end, what it takes over, chance)
    subs: Vec<(usize, i32, i32, f32)>,
}
struct Draw {
    mode: i32,
    mats: Vec<Option<usize>>,
    order: i32,
    fudge: f32,
    sort: i32,
    align: i32,
    vscale: f32,
    lscale: f32,
    pivot: V3,
    flip: [bool; 2],
    max: f32,
    meshes: Vec<Arc<Solid>>,
}
pub struct Solid {
    v: Vec<V3>,
    n: Vec<V3>,
    uv: Vec<[f32; 2]>,
    /// How solid each point is.
    a: Vec<f32>,
    i: Vec<[u32; 3]>,
}
struct Ribbon {
    mat: Option<usize>,
    order: i32,
    life: f32,
    gap: f32,
    width: Curve,
    cols: Colour,
}
struct Place {
    kind: i32,
    layer: usize,
    at: i32,
    delay: f32,
    once: bool,
    big: bool,
    /// Laid by one of FFVI's effects (its name begins EF_FF6_).
    six: bool,
}
struct Track {
    node: usize,
    what: String,
    c: Vec<Vec<[f32; 5]>>,
}
struct Clip {
    end: f32,
    again: bool,
    tracks: Vec<Track>,
}
/// A picture standing by itself: the size it has, or the field as it was seen
/// when a fight began.
struct Flat {
    mat: usize,
    order: i32,
    col: [f32; 4],
    size: Option<[f32; 2]>,
}
struct Node {
    up: i32,
    on: bool,
    pos: V3,
    rot: Q,
    scale: V3,
    ps: Option<System>,
    is_sub: bool,
    draw: Option<Draw>,
    solid: Option<(Arc<Solid>, usize, i32)>,
    ribbon: Option<Ribbon>,
    place: Option<Place>,
    clip: Option<Clip>,
    flat: Option<Flat>,
    /// One past the last node below this one.
    end: usize,
}
/// Something the effect does to those standing there or to the whole picture.
struct React {
    kind: i32,
    delay: f32,
    time: f32,
    fade: Keys,
    again: bool,
    who: i32,
    tint: Shades,
    weight: f32,
    c1: [f32; 4],
    c2: [f32; 4],
    cweight: f32,
    cspeed: f32,
    shake: i32,
    each: f32,
    fly: Option<Fly>,
    /// A story fight's: the pose taken (`MotionType`, turned over) or the way gone.
    pose: Option<(usize, bool)>,
    go: Option<Go>,
    /// What it did stays when its time is over (`isNotReset`).
    keep: bool,
    /// Dissolve: the picture of what goes first, and how much is left.
    melt: Option<(Arc<Tex>, Keys)>,
    /// Away from its place along curves, so far at most.
    sway: Option<(Keys, Keys, [f32; 2])>,
}
/// A way from one place to another along curves.  Places: 0 where it is,
/// 1 the target, 2 `a` and `b` themselves (from the middle, up), 3 its own
/// place in the line; `a2` and `b2` are added.
#[derive(Clone)]
pub struct Go {
    x: Keys,
    y: Keys,
    pub from: i32,
    pub to: i32,
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub a2: [f32; 2],
    pub b2: [f32; 2],
    high: f32,
}
impl Go {
    /// Where one is a part of the time (0 to 1) along the way.
    pub fn at(&self, k: f32, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
        let (x, y) = (on_keys(&self.x, k), on_keys(&self.y, k));
        (a.0 + (b.0 - a.0) * x, a.1 + (b.1 - a.1) * y + self.high * 4.0 * k * (1.0 - k))
    }
}
/// What an effect has its fighter do, and when.
#[derive(Clone)]
pub struct Deed {
    pub delay: f32,
    pub time: f32,
    pub pose: Option<(usize, bool)>,
    pub go: Option<Go>,
    /// The target crumbles away (`Dissolve`).
    pub dissolve: bool,
}
impl Deed {
    pub fn pose(delay: f32, motion: usize) -> Deed {
        Deed { delay, time: 0.0, pose: Some((motion, false)), go: None, dissolve: false }
    }
}
impl Effect {
    /// The poses and moves in it, in order.
    pub fn deeds(&self) -> Vec<Deed> {
        let mut v: Vec<Deed> = self.reacts.iter().filter(|r| r.pose.is_some() || r.go.is_some() || r.kind == 36).map(|r| Deed { delay: r.delay, time: r.time, pose: r.pose, go: r.go.clone(), dissolve: r.kind == 36 }).collect();
        v.sort_by(|a, b| a.delay.total_cmp(&b.delay));
        v
    }
}
struct Fly {
    x: Keys,
    y: Keys,
    from: i32,
    to: i32,
    node: usize,
}

/// An effect as it was read, ready to be played any number of times.
pub struct Effect {
    nodes: Vec<Node>,
    looks: Vec<Look>,
    reacts: Vec<React>,
    /// How far a map effect's own camera sees from its spot, in dots
    /// (its orthographic size; 0 when the copy of the files predates it).
    pub reach: f32,
    /// How deep the effect's own camera stands: parts well behind it aren't
    /// seen (FFV's meteor flies past it and out of the picture).
    cam_z: Option<f32>,
}

fn solid(v: &Value) -> Solid {
    let three = |k: &str| list(&v[k]).chunks_exact(3).map(|c| [f(&c[0]), f(&c[1]), f(&c[2])]).collect::<Vec<V3>>();
    let (p, i) = (three("v"), list(&v["i"]).chunks_exact(3).map(|c| [n(&c[0]) as u32, n(&c[1]) as u32, n(&c[2]) as u32]).collect());
    let mut uv: Vec<[f32; 2]> = list(&v["uv"]).chunks_exact(2).map(|c| [f(&c[0]), f(&c[1])]).collect();
    uv.resize(p.len(), [0.0; 2]);
    let mut nn = three("n");
    nn.resize(p.len(), [0.0, 0.0, 1.0]);
    Solid { a: vec![1.0; p.len()], v: p, n: nn, uv, i }
}
/// The mist's shape (EF_Plane_07_NY), four by four points: in the original's
/// pictures it thins out to nothing over its outer ring, though its file no
/// longer says so.
fn misty(id: &str, mut s: Solid) -> Solid {
    if id == "3323dc4657be6426" {
        for (a, uv) in s.a.iter_mut().zip(&s.uv) {
            *a = f32::from(uv.iter().all(|k| (0.2..0.8).contains(k)));
        }
    }
    s
}
/// The plain shapes every copy of the original's engine carries.
fn standard(name: &str) -> Solid {
    if name == "std10207" {
        // a ball half a unit in radius
        let (rows, cols) = (10usize, 16usize);
        let (mut v, mut uv, mut i) = (vec![], vec![], vec![]);
        for r in 0..=rows {
            for c in 0..=cols {
                let (a, b) = (r as f32 / rows as f32, c as f32 / cols as f32);
                let (s, y) = (a * std::f32::consts::PI).sin_cos();
                let (z, x) = (b * std::f32::consts::TAU).sin_cos();
                v.push([x * s * 0.5, -y * 0.5, z * s * 0.5]);
                uv.push([b, a]);
                if r < rows && c < cols {
                    let k = (r * (cols + 1) + c) as u32;
                    let d = cols as u32 + 1;
                    i.push([k, k + d, k + 1]);
                    i.push([k + 1, k + d, k + d + 1]);
                }
            }
        }
        let n = v.iter().map(|p| unit(*p)).collect();
        return Solid { a: vec![1.0; v.len()], v, n, uv, i };
    }
    Solid {
        v: vec![[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [-0.5, 0.5, 0.0], [0.5, 0.5, 0.0]],
        n: vec![[0.0, 0.0, -1.0]; 4],
        uv: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
        a: vec![1.0; 4],
        i: vec![[0, 3, 1], [3, 0, 2]],
    }
}

fn system(v: &Value, shape_of: &mut dyn FnMut(&str) -> Arc<Solid>) -> System {
    let e = &v["emit"];
    let opt = |k: &str| v.get(k).filter(|v| !v.is_null());
    let deg = |v: &Value| euler(mul(v3(v), std::f32::consts::PI / 180.0));
    System {
        len: f(&v["len"]).max(0.01),
        speed: f(&v["speed"]),
        again: n(&v["loop"]) != 0,
        prewarm: n(&v["prewarm"]) != 0,
        delay: curve(&v["delay"]),
        world: n(&v["world"]) == 1,
        own_scale: n(&v["scaling"]) == 1,
        life: curve(&v["life"]),
        vel: curve(&v["vel"]),
        size: curve(&v["size"]),
        size3: curves(&v["size3"]),
        rot: curve(&v["rot"]),
        rot3: curves(&v["rot3"]),
        turn: f(&v["turn"]),
        grav: curve(&v["grav"]),
        col: colour(&v["col"]),
        max: n(&v["max"]).clamp(0, 1000) as usize,
        rate: curve(&e["rate"]),
        dist: curve(&e["dist"]),
        bursts: list(&e["bursts"]).iter().map(|b| Burst { time: f(&b[0]), count: curve(&b[1]), cycles: n(&b[2]), gap: f(&b[3]).max(0.01), chance: f(&b[4]) }).collect(),
        emits: e.is_object(),
        shape: opt("shape").map(|s| Shape {
            kind: n(&s["type"]),
            angle: f(&s["angle"]).to_radians().clamp(0.0, 1.55),
            length: f(&s["length"]),
            thick: f(&s["thick"]).clamp(0.0, 1.0),
            donut: f(&s["donut"]),
            radius: f(&s["radius"]),
            pos: v3(&s["pos"]),
            rot: deg(&s["rot"]),
            scale: v3(&s["scale"]),
            align: n(&s["align"]) != 0,
            any: f(&s["rdir"]),
            round: f(&s["sdir"]),
            jitter: f(&s["rpos"]),
            arc: f(&s["arc"][0]).to_radians(),
            arc_mode: n(&s["arc"][1]),
            arc_speed: curve(&s["arc"][3]),
            mesh: s["mesh"].as_str().map(&mut *shape_of),
            on: n(&s["on"]),
        }),
        sizes: curves(&v["sizes"]),
        rots: curves(&v["rots"]),
        cols: opt("cols").map(colour),
        tiles: opt("tiles").map(|t| Tiles {
            x: n(&t["x"]).max(1),
            y: n(&t["y"]).max(1),
            row: n(&t["row"]) == 1,
            any: n(&t["any"]) == 1,
            index: n(&t["index"]),
            frame: curve(&t["frame"]),
            start: curve(&t["start"]),
            cycles: f(&t["cycles"]),
            fps: (n(&t["time"]) == 2).then(|| f(&t["fps"])),
        }),
        moves: opt("move").map(|m| {
            let (orbit, out, times) = (curves(&m["orbit"]), curve(&m["out"]), curve(&m["times"]));
            let spins = orbit.iter().any(|c| !c.is(0.0)) || !out.is(0.0);
            Move { v: curves(&m["v"]), world: n(&m["world"]) == 1, orbit, off: curves(&m["off"]), out, times, spins }
        }),
        inherit: opt("inherit").map(|m| curve(&m[1])),
        force: opt("force").map(|m| curves(&m["v"])).unwrap_or_default(),
        force_world: opt("force").is_some_and(|m| n(&m["world"]) == 1),
        limit: opt("limit").map(|m| Limit { to: curve(&m["to"]), dampen: f(&m["dampen"]).clamp(0.0, 1.0), drag: curve(&m["drag"]), by_size: n(&m["bysize"]) == 1, by_speed: n(&m["byvel"]) == 1 }),
        noise: opt("noise").map(|m| Noise {
            by: curves(&m["by"]),
            freq: f(&m["freq"]).max(0.001),
            octaves: n(&m["octaves"]).clamp(1, 4),
            mul: f(&m["mul"]),
            scale: f(&m["scale"]),
            scroll: curve(&m["scroll"]),
            amount: curve(&m["amount"]),
        }),
        trail: opt("trail").map(|m| Trail {
            joined: n(&m["mode"]) == 1,
            ratio: f(&m["ratio"]),
            life: curve(&m["life"]),
            gap: f(&m["gap"]),
            die: n(&m["die"]) == 1,
            by_size: n(&m["bysize"]) == 1,
            tint: n(&m["tint"]) == 1,
            cols: colour(&m["cols"]),
            along: colour(&m["along"]),
            width: curve(&m["width"]),
        }),
        subs: list(&v["subs"]).iter().map(|s| (n(&s[0]) as usize, n(&s[1]), n(&s[2]), f(&s[3]))).collect(),
    }
}

/// Pictures and shapes shared by all effects, read once.
pub struct Store {
    dir: std::path::PathBuf,
    modes: HashMap<String, (bool, [u8; 2])>,
    shapes: Value,
    solids: HashMap<String, Arc<Solid>>,
    ready: HashMap<String, Option<Arc<Effect>>>,
    order: Vec<String>,
}
impl Store {
    pub fn new(root: &Path) -> Store {
        let dir = root.join("effect");
        let mut modes = HashMap::new();
        for l in std::fs::read_to_string(dir.join("pictures.csv")).unwrap_or_default().lines() {
            let p: Vec<&str> = l.split(',').collect();
            if let [name, filter, u, v] = p[..] {
                modes.insert(name.to_string(), (filter != "0", [u.parse().unwrap_or(0), v.parse().unwrap_or(0)]));
            }
        }
        let shapes = std::fs::read(dir.join("shapes.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        Store { dir, modes, shapes, solids: HashMap::new(), ready: HashMap::new(), order: vec![] }
    }
    pub fn get(&mut self, name: &str) -> Option<Arc<Effect>> {
        if let Some(e) = self.ready.get(name) {
            return e.clone();
        }
        // A small handheld keeps only the most recent ones.
        if self.order.len() >= 24 {
            let old = self.order.remove(0);
            self.ready.remove(&old);
        }
        let e = self.read(name).map(Arc::new);
        self.ready.insert(name.to_string(), e.clone());
        self.order.push(name.to_string());
        e
    }
    fn read(&mut self, name: &str) -> Option<Effect> {
        let v: Value = serde_json::from_slice(&std::fs::read(crate::games::resolve(&self.dir.join(format!("{name}.json")))).ok()?).ok()?;
        let looks: Vec<Look> = {
            let mut raw: HashMap<String, Option<Arc<Tex>>> = HashMap::new();
            list(&v["mats"]).iter().map(|m| Look::read(m, &mut |n, bake| self.tex(&mut raw, n, bake))).collect()
        };
        let mut melts: HashMap<String, Arc<Tex>> = HashMap::new();
        for r in list(&v["nodes"]).iter().flat_map(|x| list(&x["react"])) {
            if let Some((n, t)) = r["melt"][0].as_str().and_then(|n| Some((n, self.tex(&mut HashMap::new(), n, None)?))) {
                melts.insert(n.to_string(), t);
            }
        }
        let (shapes, solids, own) = (&self.shapes, &mut self.solids, &v["shapes"]);
        let mut shape_of = |k: &str| {
            solids
                .entry(k.to_string())
                .or_insert_with(|| Arc::new(if k.starts_with("std") { standard(k) } else if own[k].is_object() { solid(&own[k]) } else { misty(k, solid(&shapes[k])) }))
                .clone()
        };
        let mats = |v: &Value| list(v).iter().map(|m| m.as_u64().map(|m| m as usize)).collect::<Vec<_>>();
        let mut nodes: Vec<Node> = vec![];
        let mut reacts = vec![];
        for x in list(&v["nodes"]) {
            for r in list(&x["react"]) {
                let c = &r["fly"];
                reacts.push(React {
                    kind: n(&r["type"]),
                    delay: f(&r["delay"]),
                    time: f(&r["time"]),
                    fade: keys(&r["fade"]),
                    again: n(&r["again"]) == 1,
                    who: n(&r["who"]),
                    tint: shades(&r["tint"]),
                    weight: f(&r["weight"]),
                    c1: v4(&r["c1"]),
                    c2: v4(&r["c2"]),
                    cweight: f(&r["cweight"]),
                    cspeed: f(&r["cspeed"]),
                    shake: n(&r["shake"]),
                    each: f(&r["each"]),
                    fly: c.is_object().then(|| Fly { x: keys(&c["x"]), y: keys(&c["y"]), from: n(&c["from"]), to: n(&c["to"]), node: n(&c["node"]) as usize }),
                    keep: n(&r["keep"]) == 1,
                    melt: r["melt"][0].as_str().and_then(|n| melts.get(n)).map(|t| (t.clone(), keys(&r["melt"][1]))),
                    sway: r["sway"].is_object().then(|| (keys(&r["sway"]["x"]), keys(&r["sway"]["y"]), [f(&r["sway"]["far"][0]), f(&r["sway"]["far"][1])])),
                    pose: r["pose"].is_array().then(|| (n(&r["pose"][0]).max(0) as usize, n(&r["pose"][1]) == 1)),
                    go: r["go"].is_object().then(|| {
                        let (g, two) = (&r["go"], |k: &str| [f(&r["go"][k][0]), f(&r["go"][k][1])]);
                        Go { x: keys(&g["x"]), y: keys(&g["y"]), from: n(&g["from"]), to: n(&g["to"]), a: two("a"), b: two("b"), a2: two("a2"), b2: two("b2"), high: f(&g["high"]) }
                    }),
                });
            }
            let d = x.get("draw").filter(|d| n(&d["on"]) == 1);
            let mesh = x["mesh"].as_str().map(&mut shape_of);
            nodes.push(Node {
                up: n(&x["up"]),
                on: n(&x["on"]) == 1,
                pos: v3(&x["pos"]),
                rot: v4(&x["rot"]),
                scale: v3(&x["scale"]),
                ps: x.get("ps").map(|p| system(p, &mut shape_of)),
                is_sub: false,
                draw: d.map(|d| Draw {
                    mode: n(&d["mode"]),
                    mats: mats(&d["mats"]),
                    order: n(&d["order"]),
                    fudge: f(&d["fudge"]),
                    sort: n(&d["sort"]),
                    align: n(&d["align"]),
                    vscale: f(&d["vscale"]),
                    lscale: f(&d["lscale"]),
                    pivot: v3(&d["pivot"]),
                    flip: [f(&d["flip"][0]) > 0.5, f(&d["flip"][1]) > 0.5],
                    max: f(&d["maxsize"]),
                    meshes: list(&d["meshes"]).iter().filter_map(|m| m.as_str()).map(&mut shape_of).collect(),
                }),
                solid: mesh.zip(x.get("solid").filter(|s| n(&s["on"]) == 1)).and_then(|(m, s)| Some((m, mats(&s["mats"]).first().copied()??, n(&s["order"])))),
                ribbon: x.get("ribbon").filter(|r| n(&r["on"]) == 1).map(|r| Ribbon {
                    mat: mats(&r["mats"]).first().copied().flatten(),
                    order: n(&r["order"]),
                    life: f(&r["life"]),
                    gap: f(&r["gap"]),
                    width: curve(&r["width"]),
                    cols: colour(&r["cols"]),
                }),
                place: x.get("place").map(|p| Place { kind: n(&p["use"]), layer: n(&p["layer"]).clamp(0, 4) as usize, at: n(&p["at"]), delay: f(&p["delay"]), once: n(&p["once"]) == 1, big: n(&p["big"]) == 1, six: x["name"].as_str().is_some_and(|k| k.starts_with("EF_FF6_")) }),
                clip: x.get("clip").map(|c| Clip {
                    end: f(&c["end"]),
                    again: n(&c["loop"]) == 1,
                    tracks: list(&c["tracks"])
                        .iter()
                        .map(|t| Track {
                            node: n(&t["node"]) as usize,
                            what: t["what"].as_str().unwrap_or("").to_string(),
                            c: list(&t["c"]).iter().map(|c| list(c).iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2]), f(&p[3]), f(&p[4])]).collect()).collect(),
                        })
                        .collect(),
                }),
                flat: x.get("flat").filter(|s| n(&s["on"]) == 1 && s["mat"].is_u64()).map(|s| Flat {
                    mat: n(&s["mat"]) as usize,
                    order: n(&s["order"]),
                    col: v4(&s["col"]),
                    size: s["pic"].is_array().then(|| [f(&s["pic"][1]), f(&s["pic"][2])]),
                }),
                end: 0,
            });
        }
        // Nodes follow their parents, so everything below one is a run of them.
        for i in (0..nodes.len()).rev() {
            let mut e = i + 1;
            while e < nodes.len() && nodes[e].up >= i as i32 {
                e = nodes[e].end.max(e + 1);
            }
            nodes[i].end = e;
        }
        let subs: Vec<usize> = nodes.iter().filter_map(|x| x.ps.as_ref()).flat_map(|p| p.subs.iter().map(|s| s.0)).collect();
        for s in subs {
            if let Some(x) = nodes.get_mut(s) {
                x.is_sub = true;
            }
        }
        let reach = list(&v["nodes"]).iter().map(|x| f(&x["ortho"])).fold(0.0, f32::max);
        let raw = list(&v["nodes"]);
        let cam_z = raw.iter().position(|x| f(&x["ortho"]) > 0.0).map(|mut i| {
            let mut z = 0.0;
            for _ in 0..64 {
                z += f(&raw[i]["pos"][2]);
                match raw[i]["up"].as_i64() {
                    Some(u) if u >= 0 && (u as usize) < raw.len() => i = u as usize,
                    _ => break,
                }
            }
            z
        });
        Some(Effect { nodes, looks, reacts, reach, cam_z })
    }
    fn tex(&self, raw: &mut HashMap<String, Option<Arc<Tex>>>, name: &str, bake: Option<&dyn Fn([u8; 4]) -> [u8; 4]>) -> Option<Arc<Tex>> {
        let (smooth, wrap) = self.modes.get(name).copied().unwrap_or((true, [0, 0]));
        let file = self.dir.join(format!("{name}.png"));
        match bake {
            Some(b) => Tex::load(&file, smooth, wrap, b).map(Arc::new),
            None => raw.entry(name.to_string()).or_insert_with(|| Tex::load(&file, smooth, wrap, &|c| c).map(Arc::new)).clone(),
        }
    }
}
pub type Shared = Arc<Mutex<Store>>;

// ---- playing -----------------------------------------------------------------
struct Dot {
    id: u32,
    seed: u32,
    age: f32,
    life: f32,
    pos: V3,
    vel: V3,
    /// All motion of the last step, for stretching along the way.
    went: V3,
    size: V3,
    rot: V3,
    way: f32,
    col: [f32; 4],
    base: Option<Q>,
    /// What a solid shape with a single turn turns about.
    spin: V3,
    trail: Vec<(V3, f32)>,
    trail_life: f32,
}
/// A place where a system puts out dots.
struct Source {
    t: f32,
    wait: f32,
    acc: f32,
    /// The dot of another system it follows.
    of: Option<(usize, u32)>,
    at: V3,
    vel: V3,
    /// Colour and size taken over from the dot it follows.
    col: [f32; 4],
    size: f32,
    done: bool,
}
#[derive(Default)]
struct Sys {
    dots: Vec<Dot>,
    src: Vec<Source>,
    left: Vec<(Vec<(V3, f32)>, [f32; 4], f32, f32)>,
    last_at: Option<V3>,
    scroll: f32,
    clock: f32,
}
struct State {
    pos: V3,
    rot: Q,
    scale: V3,
    on: bool,
    seen: bool,
    speed: f32,
    // in the world
    wp: V3,
    wq: Q,
    ws: V3,
    over: Vec<(String, f32)>,
    sys: Sys,
    tail: Vec<(V3, f32)>,
}
struct Cast {
    root: usize,
    layer: usize,
    /// A layer-4 part of FFVI's laid on each target that is drawn in front
    /// of the fighters rather than behind them (Ymir's Slime: its mud
    /// figure, EF_FF6_EskillEnergydrain _H01_4, covers the one it hits).
    /// Asked for as layer 5.
    front: bool,
    wait: f32,
    t: f32,
    reverse: bool,
    /// Moving from one place to another: which reaction, from, to.
    fly: Option<(usize, V3, V3)>,
    nodes: Vec<State>,
    started: bool,
}
/// An effect being played.
pub struct Show {
    fx: Arc<Effect>,
    casts: Vec<Cast>,
    /// Whether the next part placed is one of `Cast::front`.
    front_next: bool,
    pub t: f32,
    dice: Dice,
    next: u32,
    pub targets: Vec<usize>,
    pub from: usize,
    length: f32,
    /// The field that gives way when a fight begins, larger than the screen
    /// where the picture first draws back.
    seen: Option<(Arc<Tex>, [f32; 2])>,
    /// How wide the screen is in field dots (320 on a 4:3 screen), so the
    /// field of an opening covers all of a wider one.
    wide: f32,
}

/// Where someone stands: middle of the feet, size, and where its face and mouth are.
#[derive(Clone, Copy, Default)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub face: [f32; 2],
    pub mouth: [f32; 2],
}
impl Cast {
    /// Layer 5 is layer 4's parts that go in front (`front`).
    fn on_layer(&self, layer: usize) -> bool {
        match layer {
            5 => self.layer == 4 && self.front,
            4 => self.layer == 4 && !self.front,
            l => self.layer == l,
        }
    }
}
impl Spot {
    fn at(&self, k: i32, reverse: bool) -> V3 {
        let side = if reverse { -1.0 } else { 1.0 };
        let (x, y) = match k {
            1 => (0.5, 1.0),
            2 => (0.5, 0.5),
            3 => (0.5, 0.0),
            4 => (0.0, 1.0),
            6 => (0.0, 0.0),
            7 => (-0.5, 1.0),
            8 => (-0.5, 0.5),
            9 => (-0.5, 0.0),
            _ => (0.0, 0.5),
        };
        let extra = match k {
            10 => self.face,
            11 => self.mouth,
            _ => [0.0; 2],
        };
        [self.x + (x * self.w + extra[0]) * side, self.y + y * self.h + extra[1], 0.0]
    }
}

/// How someone or the backdrop is coloured by the effect, in the order given.
#[derive(Clone, Copy, PartialEq)]
pub struct Dye {
    /// Towards a run from one colour to another, picked by how bright a dot is:
    /// both colours, how far along the run it starts, and how strongly.
    pub run: ([f32; 3], [f32; 3], f32, f32),
    pub invert: f32,
    pub mul: [f32; 4],
    pub add: [f32; 3],
    /// A colour for the dark outline, and whether only that is left.
    pub rim: [f32; 4],
    pub hollow: bool,
}
pub const PLAIN: Dye = Dye { run: ([0.0; 3], [0.0; 3], 0.0, 0.0), invert: 0.0, mul: [1.0; 4], add: [0.0; 3], rim: [0.0; 4], hollow: false };
/// A foe about to act flashes like a photo negative without colour.
pub const ACTING: Dye = Dye { run: ([1.0; 3], [0.0; 3], 0.0, 1.0), ..PLAIN };
/// A foe that falls turns red while it crumbles.
pub const FALLING: Dye = Dye { mul: [1.0, 0.0, 0.0, 1.0], add: [0.03, 0.0, 0.11], ..PLAIN };

impl Show {
    /// `reverse`: the foes' side is the one acting.
    pub fn new(fx: Arc<Effect>, from: (usize, Spot), targets: &[(usize, Spot)], reverse: bool, seed: u32) -> Show {
        let mut s = Show { fx: fx.clone(), casts: vec![], front_next: false, t: 0.0, dice: Dice(seed | 1), next: 1, targets: targets.iter().map(|t| t.0).collect(), from: from.0, length: 0.0, seen: None, wide: 320.0 };
        let mut roots: Vec<usize> = (0..fx.nodes.len()).filter(|&i| fx.nodes[i].up == 0).collect();
        if roots.is_empty() {
            roots.push(0);
        }
        for r in roots {
            let x = &fx.nodes[r];
            let (kind, layer, at, delay, big) = x.place.as_ref().map_or((4, 0, 5, 0.0, false), |p| (p.kind, p.layer, p.at, p.delay, p.big));
            let once = kind != 4 || x.place.as_ref().is_some_and(|p| p.once);
            let spots: Vec<Spot> = match kind {
                2 | 3 => vec![from.1],
                _ => targets.iter().take(if once { 1 } else { 9 }).map(|t| t.1).collect(),
            };
            for q in spots {
                let mut pos = if kind == 1 { [0.0, 0.0, x.pos[2]] } else { q.at(at, reverse) };
                pos[2] = x.pos[2];
                // The frame log: where each part starts, in screen dots.
                let caster = [from.1.x, from.1.y];
                crate::trace::fx(if matches!(kind, 2 | 3) { "from" } else { "at" }, (MIDDLE.0 + pos[0], MIDDLE.1 - pos[1]), (MIDDLE.0 + caster[0], MIDDLE.1 - caster[1]), layer);
                let mut scale = x.scale;
                if big && q.w * q.h >= 4096.0 {
                    scale = mul(scale, 1.5);
                }
                s.front_next = kind == 4 && x.place.as_ref().is_some_and(|p| p.six);
                s.place(r, layer, delay, reverse, pos, scale, None);
                s.front_next = false;
            }
        }
        for (i, r) in fx.reacts.iter().enumerate() {
            if let Some(w) = &r.fly {
                for t in targets {
                    let (a, b) = (from.1.at(w.from, reverse), t.1.at(w.to, reverse));
                    crate::trace::fx("fly", (MIDDLE.0 + a[0], MIDDLE.1 - a[1]), (MIDDLE.0 + b[0], MIDDLE.1 - b[1]), 0);
                    s.place(w.node, 0, r.delay, reverse, a, fx.nodes[w.node].scale, Some((i, a, b)));
                }
            }
        }
        s
    }
    /// The way a fight begins, played over `field`; for the whole screen.
    pub fn opening(fx: Arc<Effect>, field: &crate::gfx::Img, seed: u32) -> Show {
        let seen = Some((Arc::new(Tex::of(field)), [field.w as f32, field.h as f32]));
        // The picture keeps the screen's shape: 240 rows to a screen's height.
        let wide = (240.0 * field.w as f32 / field.h.max(1) as f32).max(320.0);
        let mut s = Show { fx, casts: vec![], front_next: false, t: 0.0, dice: Dice(seed | 1), next: 1, targets: vec![], from: 0, length: 0.0, seen, wide };
        s.place(0, 0, 0.0, false, [0.0; 3], [1.0; 3], None);
        s
    }
    /// How long a map effect plays once before it is over (played out
    /// unseen at 60 steps a second, at most five seconds).
    pub fn running_secs(fx: Arc<Effect>) -> f32 {
        let here = Spot::default();
        let mut s = Show::new(fx, (0, here), &[(0, here)], false, 1);
        let mut t = 0.0;
        while t < 5.0 && s.step(1.0 / 60.0) {
            t += 1.0 / 60.0;
        }
        t
    }
    /// How long the moving parts of an opening take.
    pub fn secs(&self) -> f32 {
        self.fx.nodes[0].clip.as_ref().map_or(0.0, |c| c.end)
    }
    /// A number the opening sets for the battle behind it.
    pub fn told(&self, what: &str) -> Option<f32> {
        self.casts[0].nodes[0].over.iter().find(|o| o.0 == what).map(|o| o.1)
    }
    /// Whether the last part, which carries the party's figure, still shows.
    pub fn figure(&self) -> bool {
        self.casts[0].nodes.last().is_some_and(|s| s.on)
    }
    /// How much of the field still covers the battle.
    pub fn cover(&self) -> f32 {
        let c = &self.casts[0];
        let shot = c.nodes.iter().zip(&self.fx.nodes).find(|(_, x)| x.flat.as_ref().is_some_and(|f| f.size.is_none()));
        shot.and_then(|(s, _)| s.over.iter().find(|o| o.0 == "col.a" || o.0 == "_Transparency")).map_or(1.0, |o| o.1)
    }
    fn place(&mut self, root: usize, layer: usize, wait: f32, reverse: bool, pos: V3, scale: V3, fly: Option<(usize, V3, V3)>) {
        let e = &self.fx.nodes[root..self.fx.nodes[root].end];
        let mut nodes: Vec<State> = e
            .iter()
            .map(|x| State {
                pos: x.pos,
                rot: x.rot,
                scale: x.scale,
                on: x.on,
                seen: false,
                speed: x.ps.as_ref().map_or(1.0, |p| p.speed),
                wp: [0.0; 3],
                wq: [0.0, 0.0, 0.0, 1.0],
                ws: [1.0; 3],
                over: vec![],
                sys: Sys::default(),
                tail: vec![],
            })
            .collect();
        // The foes' side plays everything as in a mirror: it runs the usual way
        // round and only the finished picture is turned over.
        let side = |p: V3| if reverse { [-p[0], p[1], p[2]] } else { p };
        nodes[0].pos = side(pos);
        nodes[0].scale = scale;
        let fly = fly.map(|(i, a, b)| (i, side(a), side(b)));
        let front = layer == 4 && self.front_next;
        self.casts.push(Cast { root, layer, front, wait, t: 0.0, reverse, fly, nodes, started: false });
    }

    /// Moves everything on; `false` once nothing is left to see.
    pub fn step(&mut self, dt: f32) -> bool {
        // Long frames are taken in pieces, so fast dots don't jump.
        let pieces = (dt / 0.034).ceil().clamp(1.0, 4.0);
        let mut busy = false;
        for _ in 0..pieces as i32 {
            busy = self.advance(dt / pieces);
        }
        // Kefka's end takes 28 s; endless ones are cut.
        let longest = self.fx.reacts.iter().filter(|r| r.melt.is_some() || r.sway.is_some()).map(|r| r.delay + r.time).fold(12.0, f32::max);
        busy && self.t < longest
    }
    fn advance(&mut self, dt: f32) -> bool {
        self.t += dt;
        let fx = self.fx.clone();
        let mut busy = fx.reacts.iter().any(|r| r.kind != 11 && !r.again && (r.time < 15.0 || r.melt.is_some() || r.sway.is_some()) && self.t < r.delay + r.time);
        let mut endless = false;
        for c in &mut self.casts {
            let mut step = dt;
            if c.wait > 0.0 {
                c.wait -= dt;
                if c.wait > 0.0 {
                    busy = true;
                    continue;
                }
                step = -c.wait;
                c.wait = 0.0;
            }
            let first = !c.started;
            c.started = true;
            c.t += step;
            if let Some((r, a, b)) = c.fly {
                let r = &fx.reacts[r];
                let w = r.fly.as_ref().unwrap();
                let k = (c.t / r.time.max(0.01)).min(1.0);
                c.nodes[0].pos = [a[0] + (b[0] - a[0]) * on_keys(&w.x, k), a[1] + (b[1] - a[1]) * on_keys(&w.y, k), 0.0];
                if k >= 1.0 {
                    c.nodes[0].on = false;
                }
            }
            // clips first: they set what the rest of this step uses
            for i in 0..c.nodes.len() {
                if let Some(clip) = &fx.nodes[c.root + i].clip {
                    if c.t < clip.end {
                        busy = true;
                    }
                    let t = if clip.again { c.t % clip.end.max(0.01) } else { c.t.min(clip.end) };
                    for k in &clip.tracks {
                        let Some(s) = k.node.checked_sub(c.root).and_then(|n| c.nodes.get_mut(n)) else { continue };
                        s.play(k, t);
                    }
                }
            }
            for i in 0..c.nodes.len() {
                let up = fx.nodes[c.root + i].up;
                let (pp, pq, ps, pseen) = if i == 0 {
                    ([0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3], true)
                } else {
                    let p = &c.nodes[up as usize - c.root];
                    (p.wp, p.wq, p.ws, p.seen)
                };
                let s = &mut c.nodes[i];
                s.wp = add(pp, turn(pq, each(ps, s.pos)));
                s.wq = qmul(pq, s.rot);
                s.ws = each(ps, s.scale);
                // Well behind the camera: out of the picture.
                let behind = fx.cam_z.is_some_and(|z| s.wp[2] < z - 50.0);
                let seen = pseen && s.on && !behind;
                let x = &fx.nodes[c.root + i];
                if seen && !s.seen {
                    // switched on: starts over
                    s.sys = Sys::default();
                    s.tail.clear();
                    if let Some(p) = &x.ps {
                        if !x.is_sub && p.emits {
                            let wait = p.delay.at(0.0, self.dice.f());
                            s.sys.src.push(Source::new(wait));
                        }
                    }
                }
                s.seen = seen;
                if !seen && c.fly.is_none() {
                    s.sys.dots.clear();
                    s.sys.src.clear();
                }
                if !seen {
                    // whatever a thrown thing leaves behind still fades out
                    s.sys.src.clear();
                }
            }
            for i in 0..c.nodes.len() {
                let x = &fx.nodes[c.root + i];
                if let Some(p) = &x.ps {
                    let sp = c.nodes[i].speed;
                    let mut st = step * sp;
                    if first && p.prewarm {
                        st += p.len;
                    }
                    let runs = (st / 0.05).ceil().max(1.0);
                    for _ in 0..runs as i32 {
                        run_system(&fx, c.root, &mut c.nodes, i, st / runs, &mut self.dice, &mut self.next);
                    }
                    let s = &c.nodes[i].sys;
                    let live = s.src.iter().any(|q| !q.done) || !s.dots.is_empty() || !s.left.is_empty();
                    // Endless ones don't hold the fight up.
                    if live && p.again {
                        endless = true;
                    } else if live && (x.draw.is_some() || !p.subs.is_empty()) {
                        busy = true;
                    }
                }
                if let Some(r) = &x.ribbon {
                    let s = &mut c.nodes[i];
                    for q in &mut s.tail {
                        q.1 += step;
                    }
                    s.tail.retain(|q| q.1 < r.life);
                    if s.seen && s.tail.last().is_none_or(|q| size_of(sub(q.0, s.wp)) > r.gap) {
                        let p = s.wp;
                        s.tail.push((p, 0.0));
                    }
                }
            }
        }
        if busy {
            self.length = self.t;
        }
        busy || (endless && self.t < (self.length + 0.1).max(1.5))
    }

    /// Colours for someone in the fight; `who` 0 the struck, 3 the one acting.
    pub fn dye(&self, unit: usize) -> Dye {
        self.dyes(|r| self.means(r, unit))
    }
    fn means(&self, r: &React, unit: usize) -> bool {
        (r.who == 0 && self.targets.contains(&unit)) || (r.who == 3 && unit == self.from)
    }
    /// How much of someone is left, and the picture of what goes first.
    pub fn melt(&self, unit: usize) -> Option<(Arc<Tex>, f32)> {
        let r = self.fx.reacts.iter().find(|r| r.melt.is_some() && self.means(r, unit) && self.t >= r.delay && (r.keep || self.t < r.delay + r.time))?;
        let (t, k) = r.melt.as_ref()?;
        Some((t.clone(), on_keys(k, ((self.t - r.delay) / r.time.max(0.01)).min(1.0))))
    }
    /// How far someone is moved from their place, right and up.
    pub fn sway(&self, unit: usize) -> (f32, f32) {
        let Some(r) = self.fx.reacts.iter().find(|r| r.sway.is_some() && self.means(r, unit) && self.t >= r.delay && (r.keep || self.t < r.delay + r.time)) else { return (0.0, 0.0) };
        let (x, y, far) = r.sway.as_ref().unwrap();
        let k = ((self.t - r.delay) / r.time.max(0.01)).min(1.0);
        // Curves shorter than the whole time go round and round.
        let at = |c: &Keys| {
            let end = c.last().map_or(1.0, |e| e[0]);
            on_keys(c, if end > 0.0 && k > end { k % end } else { k })
        };
        (at(x) * far[0], at(y) * far[1])
    }
    pub fn backdrop(&self) -> Dye {
        self.dyes(|r| r.who == 1)
    }
    fn dyes(&self, hit: impl Fn(&React) -> bool) -> Dye {
        let mut d = PLAIN;
        for r in &self.fx.reacts {
            let mut t = self.t - r.delay;
            if r.again {
                t = t.rem_euclid(r.time.max(0.01));
            }
            if t < 0.0 || t >= r.time && !r.keep || !hit(r) {
                continue;
            }
            let k = (t / r.time.max(1e-3)).min(1.0);
            let fade = on_keys(&r.fade, k).clamp(0.0, 1.0);
            let c = r.tint.at(k);
            let w = fade * r.weight;
            match r.kind {
                2 => d.run = ([r.c1[0], r.c1[1], r.c1[2]], [r.c2[0], r.c2[1], r.c2[2]], t * r.cspeed, fade * r.cweight),
                3 => (0..4).for_each(|i| d.mul[i] *= 1.0 + (c[i] - 1.0) * w),
                4 => (0..3).for_each(|i| d.add[i] += c[i] * w),
                5 => {
                    d.invert = fade;
                    (0..3).for_each(|i| d.mul[i] *= 1.0 + (c[i] - 1.0) * w);
                }
                13 | 25 => {
                    d.rim = [c[0], c[1], c[2], w * c[3]];
                    d.hollow = r.kind == 25;
                }
                _ => {}
            }
        }
        d
    }
    /// When whatever is thrown gets there.
    pub fn arrives(&self) -> f32 {
        self.fx.reacts.iter().filter(|r| r.fly.is_some()).map(|r| r.delay + r.time).fold(0.4, f32::max)
    }
    /// Follows someone who moved.
    pub fn move_to(&mut self, s: Spot) {
        let fx = self.fx.clone();
        for c in &mut self.casts {
            let x = &fx.nodes[c.root];
            let at = x.place.as_ref().map_or(5, |p| p.at);
            let z = c.nodes[0].pos[2];
            c.nodes[0].pos = s.at(at, c.reverse);
            if c.reverse {
                c.nodes[0].pos[0] = -c.nodes[0].pos[0];
            }
            c.nodes[0].pos[2] = z;
        }
    }
    /// How far the whole picture is knocked aside right now.
    pub fn shake(&self) -> (i32, i32) {
        for r in &self.fx.reacts {
            let t = self.t - r.delay;
            if r.kind == 0 && t >= 0.0 && t < r.time {
                let fade = on_keys(&r.fade, t / r.time).clamp(0.0, 1.0);
                let step = (t / r.each.max(0.03)) as u32;
                let far = if r.shake >= 5 { 4.0 } else { 2.0 } * fade;
                let (a, b) = (of(step, 7) * 2.0 - 1.0, if step % 2 == 0 { 1.0 } else { -1.0 });
                return ((a * far * 0.5).round() as i32, (b * far).round() as i32);
            }
        }
        (0, 0)
    }
}

impl Source {
    fn new(wait: f32) -> Source {
        Source { t: -1e-4, wait, acc: 0.0, of: None, at: [0.0; 3], vel: [0.0; 3], col: [1.0; 4], size: 1.0, done: false }
    }
}

impl State {
    fn play(&mut self, k: &Track, t: f32) {
        let at = |c: &Vec<[f32; 5]>| -> f32 {
            let i = c.partition_point(|p| p[0] <= t).saturating_sub(1);
            let Some(p) = c.get(i) else { return 0.0 };
            let d = if p[0] < -1e6 { 0.0 } else { t - p[0] };
            ((p[1] * d + p[2]) * d + p[3]) * d + p[4]
        };
        let v: Vec<f32> = k.c.iter().map(at).collect();
        match (k.what.as_str(), v.len()) {
            ("pos", 3) => self.pos = [v[0], v[1], v[2]],
            ("scale", 3) => self.scale = [v[0], v[1], v[2]],
            ("rot", 4) => {
                let l = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
                self.rot = [v[0] / l, v[1] / l, v[2] / l, v[3] / l];
            }
            ("euler", 3) => self.rot = euler(mul([v[0], v[1], v[2]], std::f32::consts::PI / 180.0)),
            ("on", 1) => self.on = v[0] > 0.5,
            ("speed", 1) => self.speed = v[0].max(0.0),
            (w, 1) => match self.over.iter_mut().find(|o| o.0 == w) {
                Some(o) => o.1 = v[0],
                None => self.over.push((w.to_string(), v[0])),
            },
            _ => {}
        }
    }
    fn scale_for(&self, p: &System) -> V3 {
        if p.own_scale { self.scale } else { self.ws }
    }
    fn out(&self, p: &System, v: V3) -> V3 {
        add(self.wp, turn(self.wq, each(self.scale_for(p), v)))
    }
    fn inside(&self, p: &System, v: V3) -> V3 {
        let s = self.scale_for(p);
        let d = turn(back(self.wq), sub(v, self.wp));
        let safe = |a: f32, b: f32| if b.abs() > 1e-6 { a / b } else { 0.0 };
        [safe(d[0], s[0]), safe(d[1], s[1]), safe(d[2], s[2])]
    }
}

/// Where a new dot appears and which way it heads.
fn birth(s: &Shape, d: &mut Dice, part: f32, spread: f32) -> (V3, V3) {
    use std::f32::consts::TAU;
    let hole = 1.0 - s.thick;
    let ang = match s.arc_mode {
        1 => (part * s.arc_speed.at(part, 0.5)).fract() * s.arc,
        2 => {
            let p = (part * s.arc_speed.at(part, 0.5)).rem_euclid(2.0);
            (if p > 1.0 { 2.0 - p } else { p }) * s.arc
        }
        3 => spread * s.arc,
        _ => d.f() * s.arc,
    };
    let ball = |d: &mut Dice| {
        let z = d.f() * 2.0 - 1.0;
        let (sn, cs) = (d.f() * TAU).sin_cos();
        let r = (1.0 - z * z).max(0.0).sqrt();
        [r * cs, r * sn, z]
    };
    let disc = |d: &mut Dice| (hole * hole + (1.0 - hole * hole) * d.f()).sqrt();
    let (mut p, mut w): (V3, V3) = match s.kind {
        0 | 1 | 2 | 3 => {
            let mut v = ball(d);
            if s.arc < TAU - 0.01 {
                let r = (v[0] * v[0] + v[1] * v[1]).sqrt();
                v = [r * ang.cos(), r * ang.sin(), v[2]];
            }
            if s.kind >= 2 {
                v[2] = v[2].abs();
            }
            let h3 = hole * hole * hole;
            let r = (h3 + (1.0 - h3) * d.f()).cbrt();
            (mul(v, r * s.radius), v)
        }
        4 | 7 | 8 | 9 => {
            let r = disc(d);
            let (sn, cs) = ang.sin_cos();
            let k = s.angle.tan() * r;
            let w = unit([cs * k, sn * k, 1.0]);
            let mut p = [cs * r * s.radius, sn * r * s.radius, 0.0];
            if s.kind >= 8 {
                p = add(p, mul(w, d.f() * s.length));
            }
            (p, w)
        }
        5 | 15 | 16 => ([d.f() - 0.5, d.f() - 0.5, d.f() - 0.5], [0.0, 0.0, 1.0]),
        6 => match &s.mesh {
            Some(m) if !m.v.is_empty() => {
                if s.on == 2 && !m.i.is_empty() {
                    let t = m.i[d.next() as usize % m.i.len()];
                    let (mut a, mut b) = (d.f(), d.f());
                    if a + b > 1.0 {
                        (a, b) = (1.0 - a, 1.0 - b);
                    }
                    let [p, q, r] = t.map(|i| m.v[i as usize]);
                    (add(p, add(mul(sub(q, p), a), mul(sub(r, p), b))), m.n[t[0] as usize])
                } else {
                    let k = d.next() as usize % m.v.len();
                    (m.v[k], m.n[k])
                }
            }
            _ => ([0.0; 3], [0.0, 0.0, 1.0]),
        },
        10 | 11 => {
            let r = disc(d) * s.radius;
            let (sn, cs) = ang.sin_cos();
            ([cs * r, sn * r, 0.0], [cs, sn, 0.0])
        }
        12 => ([(d.f() - 0.5) * 2.0 * s.radius, 0.0, 0.0], [0.0, 1.0, 0.0]),
        17 => {
            let (sn, cs) = ang.sin_cos();
            let (sb, cb) = (d.f() * TAU).sin_cos();
            let r = disc(d) * s.donut;
            let w = [cs * cb, sn * cb, sb];
            (add([cs * s.radius, sn * s.radius, 0.0], mul(w, r)), w)
        }
        18 => ([d.f() - 0.5, d.f() - 0.5, 0.0], [0.0, 0.0, 1.0]),
        _ => ([0.0; 3], [0.0, 0.0, 1.0]),
    };
    if s.jitter > 0.0 {
        p = add(p, mul(ball(d), s.jitter * d.f()));
    }
    if s.round > 0.0 {
        let c = unit(p);
        w = unit(add(mul(w, 1.0 - s.round), mul(c, s.round)));
    }
    if s.any > 0.0 {
        w = unit(add(mul(w, 1.0 - s.any), mul(ball(d), s.any)));
    }
    p = add(turn(s.rot, each(p, s.scale)), s.pos);
    let z = each(w, s.scale);
    if size_of(z) > 1e-6 {
        w = z;
    }
    (p, unit(turn(s.rot, w)))
}

/// Smooth noise between -1 and 1.
fn wobble(p: V3, salt: u32) -> f32 {
    let (i, u): ([i32; 3], V3) = (p.map(|v| v.floor() as i32), p.map(|v| v - v.floor()));
    let s = u.map(|t| t * t * (3.0 - 2.0 * t));
    let g = |x: i32, y: i32, z: i32| of((i[0] + x) as u32 ^ ((i[1] + y) as u32).wrapping_mul(0x1f12_3bb5) ^ ((i[2] + z) as u32).wrapping_mul(0x5f35_6495), salt) * 2.0 - 1.0;
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let row = |y: i32, z: i32| l(g(0, y, z), g(1, y, z), s[0]);
    l(l(row(0, 0), row(1, 0), s[1]), l(row(0, 1), row(1, 1), s[1]), s[2])
}

fn run_system(fx: &Effect, root: usize, nodes: &mut [State], me: usize, dt: f32, dice: &mut Dice, next: &mut u32) {
    let x = &fx.nodes[root + me];
    let Some(p) = &x.ps else { return };
    let mut sys = std::mem::take(&mut nodes[me].sys);
    sys.clock += dt;
    let mut born: Vec<(usize, V3, V3, [f32; 4], f32, u32, bool)> = vec![];
    // ---- those already there
    let g = p.grav.at(0.0, 0.5);
    let q = nodes[me].wq;
    let scale = nodes[me].scale_for(p);
    // Gravity pulls in the world's own units: a system that moves its dots in
    // its own (scaled) space feels it divided by that scale, as Unity turns it
    // with the world-to-local matrix.  (FFIV's torch embers, scaled 7 times
    // upwards, so rise about 18 dots, as the original shows, not 120.)
    let pull = if g != 0.0 || !matches!(p.grav, Curve::One(_)) {
        Some(if p.world {
            [0.0, -9.81, 0.0]
        } else {
            let v = turn(back(q), [0.0, -9.81, 0.0]);
            let safe = |a: f32, b: f32| if b.abs() > 1e-6 { a / b } else { 0.0 };
            [safe(v[0], scale[0]), safe(v[1], scale[1]), safe(v[2], scale[2])]
        })
    } else {
        None
    };
    if let Some(m) = &p.noise {
        sys.scroll += m.scroll.at(0.0, 0.5) * dt;
    }
    for o in &mut sys.dots {
        o.age += dt;
        let t = (o.age / o.life).min(1.0);
        if let Some(g) = pull {
            o.vel = add(o.vel, mul(g, p.grav.at(t, of(o.seed, 30)) * dt));
        }
        if p.force.len() == 3 {
            let mut a: V3 = std::array::from_fn(|i| p.force[i].at(t, of(o.seed, 31 + i as u32)));
            if p.force_world && !p.world {
                a = turn(back(q), a);
            } else if !p.force_world && p.world {
                a = turn(q, a);
            }
            o.vel = add(o.vel, mul(a, dt));
        }
        let mut go = o.vel;
        let mut times = 1.0;
        if let Some(m) = &p.moves {
            let mut a: V3 = std::array::from_fn(|i| m.v[i].at(t, of(o.seed, 34 + i as u32)));
            if m.world && !p.world {
                a = turn(back(q), a);
            } else if !m.world && p.world {
                a = turn(q, each(a, scale));
            }
            go = add(go, a);
            times = m.times.at(t, of(o.seed, 37));
        }
        if let Some(m) = &p.limit {
            let to = m.to.at(t, of(o.seed, 38));
            let sp = size_of(go);
            if sp > to && sp > 0.0 {
                let k = 1.0 - (1.0 - m.dampen).powf(dt * 30.0);
                let f = (sp + (to - sp) * k) / sp;
                o.vel = mul(o.vel, f);
                go = mul(go, f);
            }
            let drag = m.drag.at(t, of(o.seed, 39));
            if drag > 0.0 {
                let sp = size_of(o.vel);
                let mut k = drag;
                if m.by_size {
                    let r = o.size[0].max(o.size[1]) * 0.5;
                    k *= std::f32::consts::PI * r * r;
                }
                if m.by_speed {
                    k *= sp * sp;
                }
                if sp > 0.0 {
                    let f = (sp - k * dt).max(0.0) / sp;
                    o.vel = mul(o.vel, f);
                    go = mul(go, f);
                }
            }
        }
        if let Some(m) = &p.noise {
            let mut a = [0.0; 3];
            let (mut f, mut w) = (m.freq, 1.0);
            for k in 0..m.octaves {
                for (i, a) in a.iter_mut().enumerate() {
                    let at = [o.pos[0] * f + 13.7 * i as f32, o.pos[1] * f, o.pos[2] * f + sys.scroll];
                    *a += wobble(at, 50 + i as u32 + k as u32 * 3) * w;
                }
                f *= m.scale;
                w *= m.mul;
            }
            let amount = m.amount.at(t, of(o.seed, 40));
            for i in 0..3 {
                go[i] += a[i] * m.by[i.min(m.by.len() - 1)].at(t, of(o.seed, 41)) * amount;
            }
        }
        go = mul(go, times);
        let was = o.pos;
        o.pos = add(o.pos, mul(go, dt));
        if let Some(m) = p.moves.as_ref().filter(|m| m.spins) {
            // circling and drifting out from a middle point
            let mid: V3 = std::array::from_fn(|i| m.off[i].at(t, 0.5));
            let mid = if p.world { nodes[me].out(p, mid) } else { mid };
            let w: V3 = std::array::from_fn(|i| m.orbit[i].at(t, of(o.seed, 42 + i as u32)));
            let mut d = sub(o.pos, mid);
            let l = size_of(w);
            if l > 1e-5 {
                let mut a = mul(w, 1.0 / l);
                if p.world {
                    a = turn(q, a);
                }
                d = turn(axis(a, l * dt * times), d);
            }
            let r = m.out.at(t, of(o.seed, 45));
            if r != 0.0 && size_of(d) > 1e-6 {
                d = add(d, mul(unit(d), r * dt * times));
            }
            o.pos = add(mid, d);
        }
        if dt > 1e-6 {
            o.went = mul(sub(o.pos, was), 1.0 / dt);
        }
        if !p.rots.is_empty() {
            let r = p.rots[0].at(t, of(o.seed, 46)) * o.way;
            o.rot[2] += r * dt;
            if p.rots.len() == 3 {
                o.rot[0] += p.rots[1].at(t, of(o.seed, 46)) * dt;
                o.rot[1] += p.rots[2].at(t, of(o.seed, 46)) * dt;
            }
        }
        if let Some(m) = &p.trail {
            for q in &mut o.trail {
                q.1 += dt;
            }
            let life = o.trail_life;
            o.trail.retain(|q| q.1 < life);
            if o.trail_life > 0.0 && o.trail.last().is_none_or(|q| size_of(sub(q.0, o.pos)) > m.gap) && o.trail.len() < 64 {
                o.trail.push((o.pos, 0.0));
            }
        }
    }
    // ---- those whose time is up
    let mut i = 0;
    while i < sys.dots.len() {
        if sys.dots[i].age < sys.dots[i].life {
            i += 1;
            continue;
        }
        let o = sys.dots.swap_remove(i);
        for &(node, _, takes, chance) in p.subs.iter().filter(|s| s.1 == 2) {
            if dice.f() <= chance {
                born.push((node, o.pos, o.went, tone(p, &o), takes_size(p, &o, takes), o.id, false));
            }
        }
        if p.trail.as_ref().is_some_and(|m| !m.die && o.trail.len() > 1) {
            let (c, w) = (tone(p, &o), o.size[0]);
            sys.left.push((o.trail, c, w, o.trail_life));
        }
    }
    for l in &mut sys.left {
        let life = l.3;
        l.0.iter_mut().for_each(|q| q.1 += dt);
        l.0.retain(|q| q.1 < life);
    }
    sys.left.retain(|l| l.0.len() > 1);
    // ---- new ones
    let here = nodes[me].wp;
    let moved = sys.last_at.map_or(0.0, |l| size_of(sub(here, l)));
    sys.last_at = Some(here);
    let mut made: Vec<(f32, f32, usize, f32)> = vec![];
    for (si, s) in sys.src.iter_mut().enumerate() {
        if s.done {
            continue;
        }
        let mut dt = dt;
        if s.wait > 0.0 {
            s.wait -= dt;
            if s.wait > 0.0 {
                continue;
            }
            dt = -s.wait;
            s.wait = 0.0;
        }
        if let Some((node, id)) = s.of {
            match nodes[node - root].sys.dots.iter().find(|o| o.id == id) {
                Some(o) => {
                    let from = fx.nodes[node].ps.as_ref().unwrap();
                    s.at = if from.world { o.pos } else { nodes[node - root].out(from, o.pos) };
                }
                None if s.t > 0.0 => {
                    s.done = true;
                    continue;
                }
                None => {}
            }
        }
        let was = s.t;
        s.t += dt;
        let end = s.t >= p.len && !p.again;
        let now = s.t.min(if p.again { f32::MAX } else { p.len });
        let part = (now / p.len).fract();
        let rate = p.rate.at(if end { 1.0 } else { part }, dice.f());
        s.acc += rate * (now - was).max(0.0) + p.dist.at(part, 0.5) * moved;
        let k = s.acc.floor().max(0.0);
        s.acc -= k;
        // Some ask for far more dots than there is room for.
        let k = k.min(p.max.saturating_sub(sys.dots.len()) as f32);
        for j in 0..k as i32 {
            made.push((part, (j as f32 + dice.f()) / k * dt, si, j as f32 / k));
        }
        for b in &p.bursts {
            // every turn of the loop that this step touches
            let turns = if p.again { (was.max(0.0) / p.len) as i32..=(now / p.len) as i32 } else { 0..=0 };
            for turn in turns {
                let many = if b.cycles <= 0 { ((p.len - b.time) / b.gap) as i32 + 1 } else { b.cycles };
                for c in 0..many {
                    let at = turn as f32 * p.len + b.time + c as f32 * b.gap;
                    if at > was && at <= now && dice.f() <= b.chance {
                        let n = b.count.at(part, dice.f()).round() as i32;
                        for j in 0..n {
                            made.push((part, (now - at).max(0.0), si, j as f32 / n.max(1) as f32));
                        }
                    }
                }
            }
        }
        if end {
            s.done = true;
        }
    }
    for (part, late, si, spread) in made {
        if sys.dots.len() >= p.max {
            break;
        }
        let s = &sys.src[si];
        let (mut pos, dir) = match &p.shape {
            Some(k) => birth(k, dice, part, spread),
            None => ([0.0; 3], [0.0, 0.0, 1.0]),
        };
        let about = cross(dir, [0.0, 0.0, 1.0]);
        let about = if size_of(about) > 0.1 { unit(about) } else { [0.0, 1.0, 0.0] };
        let base = p.shape.as_ref().filter(|k| k.align).map(|_| facing(dir));
        let mut vel = mul(dir, p.vel.at(part, dice.f()));
        if s.of.is_some() || s.at != [0.0; 3] {
            // beside the dot it follows
            let mut l = nodes[me].inside(p, s.at);
            if let Some(i) = &p.inherit {
                let v = mul(s.vel, i.at(part, dice.f()));
                let sc = nodes[me].scale_for(p);
                let v = turn(back(q), v);
                vel = add(vel, std::array::from_fn(|i| if sc[i].abs() > 1e-6 { v[i] / sc[i] } else { 0.0 }));
            }
            l[2] = if l[2].is_finite() { l[2] } else { 0.0 };
            pos = add(pos, l);
        }
        if p.world {
            pos = nodes[me].out(p, pos);
            vel = turn(q, each(scale, vel));
        }
        let r = dice.f();
        let sx = p.size.at(part, r);
        let size = if p.size3.len() == 2 { [sx, p.size3[0].at(part, r), p.size3[1].at(part, r)] } else { [sx; 3] };
        let way = if dice.f() < p.turn { -1.0 } else { 1.0 };
        let r = dice.f();
        let rz = p.rot.at(part, r) * way;
        let rot = if p.rot3.len() == 2 { [p.rot3[0].at(part, dice.f()) * way, p.rot3[1].at(part, dice.f()) * way, rz] } else { [0.0, 0.0, rz] };
        let life = p.life.at(part, dice.f()).max(0.001);
        let seed = dice.next();
        *next += 1;
        let trail_life = p.trail.as_ref().filter(|m| of(seed, 47) <= m.ratio).map_or(0.0, |m| m.life.at(part, of(seed, 48)) * life);
        let o = Dot {
            id: *next,
            seed,
            age: late.min(life * 0.99),
            life,
            pos: add(pos, mul(vel, late)),
            vel,
            went: vel,
            size: mul(size, s.size),
            rot,
            way,
            col: times4(p.col.at(part, dice.f()), s.col),
            base,
            spin: about,
            trail: if trail_life > 0.0 { vec![(pos, late)] } else { vec![] },
            trail_life,
        };
        for &(node, _, takes, chance) in p.subs.iter().filter(|s| s.1 == 0) {
            if dice.f() <= chance {
                born.push((node, o.pos, o.vel, if takes & 1 != 0 { o.col } else { [1.0; 4] }, if takes & 2 != 0 { o.size[0] } else { 1.0 }, o.id, true));
            }
        }
        sys.dots.push(o);
    }
    if sys.src.len() > 1 || x.is_sub {
        sys.src.retain(|s| !s.done);
    }
    // ---- hand over to the systems that follow these dots
    for (node, pos, vel, col, size, id, follows) in born {
        let Some(k) = node.checked_sub(root).filter(|k| *k < nodes.len() && *k != me) else { continue };
        let Some(child) = &fx.nodes[node].ps else { continue };
        if !child.emits {
            continue;
        }
        let (at, vel) = if p.world { (pos, vel) } else { (nodes[me].out(p, pos), turn(q, each(scale, vel))) };
        let mut s = Source::new(child.delay.at(0.0, dice.f()));
        s.of = follows.then_some((root + me, id));
        (s.at, s.vel, s.col, s.size) = (at, vel, col, size);
        nodes[k].sys.src.push(s);
    }
    nodes[me].sys = sys;
}
fn takes_size(p: &System, o: &Dot, takes: i32) -> f32 {
    if takes & 2 != 0 { grown(p, o)[0] } else { 1.0 }
}
fn tone(p: &System, o: &Dot) -> [f32; 4] {
    match &p.cols {
        Some(c) => times4(o.col, c.at((o.age / o.life).min(1.0), of(o.seed, 49))),
        None => o.col,
    }
}
fn grown(p: &System, o: &Dot) -> V3 {
    let t = (o.age / o.life).min(1.0);
    match p.sizes.len() {
        0 => o.size,
        3 => std::array::from_fn(|i| o.size[i] * p.sizes[i].at(t, of(o.seed, 29))),
        _ => mul(o.size, p.sizes[0].at(t, of(o.seed, 29))),
    }
}

// ---- drawing -----------------------------------------------------------------
/// A run of triangles that share one look.
pub struct Batch {
    pub look: Look,
    pub tris: std::ops::Range<usize>,
    pub key: (i32, i32, f32, usize),
}
/// Everything of one layer, back to front.
#[derive(Default)]
pub struct Scene {
    /// It is filmed on a sheet of its own, 512 dots each way, not the screen.
    pub sheet: bool,
    pub v: Vec<V>,
    pub tris: Vec<[u32; 3]>,
    pub batches: Vec<Batch>,
}

/// The middle of the original's battle picture on ours.
pub const MIDDLE: (f32, f32) = (160.0, 116.0);

impl Show {
    pub fn has(&self, layer: usize) -> bool {
        self.casts.iter().any(|c| c.on_layer(layer) && c.started)
    }
    pub fn scene(&self, layer: usize, out: &mut Scene) {
        out.v.clear();
        out.tris.clear();
        out.batches.clear();
        let tall = if out.sheet { 512.0 } else if layer == 0 { 216.0 } else { 256.0 };
        for c in self.casts.iter().filter(|c| c.on_layer(layer) && c.started) {
            let (first_v, first_b) = (out.v.len(), out.batches.len());
            for (i, s) in c.nodes.iter().enumerate() {
                let x = &self.fx.nodes[c.root + i];
                let batch = |out: &mut Scene, mat: Option<usize>, order: i32, z: f32, from: usize, thin: bool| {
                    if let Some(l) = mat.and_then(|m| self.fx.looks.get(m)).filter(|_| out.tris.len() > from) {
                        let mut look = l.clone();
                        look.set(&s.over, self.t);
                        if thin {
                            look.both_sides();
                        }
                        let key = (order, l.queue, -z, out.batches.len());
                        out.batches.push(Batch { look, tris: from..out.tris.len(), key });
                    } else {
                        out.tris.truncate(from);
                    }
                };
                if let (Some(d), Some(p)) = (&x.draw, &x.ps) {
                    let (from, first) = (out.tris.len(), out.v.len());
                    // turned over against the effect as a whole
                    let turned = (s.ws[0] < 0.0) != (c.nodes[0].ws[0] < 0.0);
                    let mat = d.mats.first().copied().flatten();
                    let sheet = p.tiles.as_ref();
                    let mut dots: Vec<&Dot> = s.sys.dots.iter().collect();
                    match d.sort {
                        2 => dots.sort_by(|a, b| b.age.total_cmp(&a.age)),
                        3 => dots.sort_by(|a, b| a.age.total_cmp(&b.age)),
                        1 => dots.sort_by(|a, b| b.pos[2].total_cmp(&a.pos[2])),
                        _ => dots.sort_by_key(|a| a.id),
                    }
                    if mat.is_some() && d.mode != 5 {
                        for o in &dots {
                            draw_dot(out, s, d, p, sheet, o, turned, tall);
                        }
                    }
                    // This screen is taller than the original's: what fills
                    // the picture there has to fill it here too.
                    if d.mode == 4 && mat.and_then(|m| self.fx.looks.get(m)).is_some_and(|l| l.solid()) && wide(&out.v[first..]) {
                        for v in &mut out.v[first..] {
                            v.y = MIDDLE.1 + (v.y - MIDDLE.1) * 1.2;
                        }
                    }
                    batch(out, mat, d.order, s.wp[2] + d.fudge, from, false);
                    if let Some(m) = p.trail.as_ref().filter(|m| m.joined && !dots.is_empty()) {
                        let from = out.tris.len();
                        dots.sort_by_key(|a| a.id);
                        let line: Vec<V3> = dots.iter().map(|o| o.pos).collect();
                        let o = dots[0];
                        let mut col = m.cols.at((o.age / o.life).min(1.0), of(o.seed, 28));
                        if m.tint {
                            col = times4(col, tone(p, o));
                        }
                        // As wide as the fountains in the original's pictures.
                        let w = if m.by_size { grown(p, o)[0] * s.scale_for(p)[1].abs() } else { 1.0 };
                        tape(out, &line, |v| if p.world { v } else { s.out(p, v) }, w, col, &m.width, &m.along, of(o.seed, 27));
                        batch(out, d.mats.get(1).copied().flatten().or(mat), d.order, s.wp[2] + d.fudge, from, true);
                    } else if let Some(m) = &p.trail {
                        let from = out.tris.len();
                        for o in &dots {
                            let t = (o.age / o.life).min(1.0);
                            let mut col = m.cols.at(t, of(o.seed, 28));
                            if m.tint {
                                col = times4(col, tone(p, o));
                            }
                            let sc = s.scale_for(p);
                            let w = if m.by_size { grown(p, o)[0] * sc[0].abs() } else { 1.0 };
                            let mut line: Vec<V3> = o.trail.iter().map(|q| q.0).collect();
                            line.push(o.pos);
                            tape(out, &line, |v| if p.world { v } else { s.out(p, v) }, w, col, &m.width, &m.along, of(o.seed, 27));
                        }
                        for (l, col, w, _) in &s.sys.left {
                            let line: Vec<V3> = l.iter().map(|q| q.0).collect();
                            let w = if m.by_size { w * s.scale_for(p)[0].abs() } else { 1.0 };
                            tape(out, &line, |v| if p.world { v } else { s.out(p, v) }, w, *col, &m.width, &m.along, 0.5);
                        }
                        batch(out, d.mats.get(1).copied().flatten().or(mat), d.order, s.wp[2] + d.fudge, from, true);
                    }
                }
                if !s.seen {
                    continue;
                }
                if let Some((m, mat, order)) = &x.solid {
                    let from = out.tris.len();
                    let b = out.v.len() as u32;
                    for (p, uv) in m.v.iter().zip(&m.uv) {
                        let w = add(s.wp, turn(s.wq, each(s.ws, *p)));
                        out.v.push(V { x: MIDDLE.0 + w[0], y: MIDDLE.1 - w[1], u: uv[0], v: uv[1], c: [1.0; 4] });
                    }
                    out.tris.extend(m.i.iter().map(|t| t.map(|k| k + b)));
                    batch(out, Some(*mat), *order, s.wp[2], from, false);
                }
                if let Some(q) = &x.flat {
                    let from = out.tris.len();
                    let b = out.v.len() as u32;
                    let told = |k: &str| s.over.iter().find(|o| o.0 == k).map(|o| o.1);
                    let c = ["col.r", "col.g", "col.b", "col.a"];
                    let c: [f32; 4] = std::array::from_fn(|i| told(c[i]).unwrap_or(q.col[i]).max(0.0));
                    // The field fills the screen; how near it is seen is said
                    // by the share of it that shows.
                    let size = q.size.unwrap_or([self.wide, 240.0]);
                    let part = match (&self.seen, q.size) {
                        (Some((_, all)), None) => [self.wide / all[0], 240.0 / all[1]].map(|k| k * told("_UVScale").unwrap_or(1.0) * 0.5),
                        _ => [0.5; 2],
                    };
                    for (i, j) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        let w = add(s.wp, turn(s.wq, each(s.ws, [size[0] * 0.5 * i, size[1] * 0.5 * j, 0.0])));
                        out.v.push(V { x: MIDDLE.0 + w[0], y: MIDDLE.1 - w[1], u: 0.5 + part[0] * i, v: 0.5 + part[1] * j, c });
                    }
                    if c[3] > 0.0 {
                        out.tris.extend([[b, b + 2, b + 1], [b + 1, b + 2, b + 3]]);
                    }
                    batch(out, Some(q.mat), q.order, s.wp[2], from, true);
                    if let (None, Some((t, _)), Some(l)) = (q.size, &self.seen, out.batches.last_mut().filter(|l| l.tris.start == from)) {
                        l.look.shows(t.clone());
                    }
                }
                if let Some(r) = &x.ribbon {
                    let from = out.tris.len();
                    let mut line: Vec<V3> = s.tail.iter().map(|q| q.0).collect();
                    line.push(s.wp);
                    tape(out, &line, |v| v, 1.0, [1.0; 4], &r.width, &r.cols, 0.5);
                    batch(out, r.mat, r.order, s.wp[2], from, true);
                }
            }
            if c.reverse {
                for v in &mut out.v[first_v..] {
                    v.x = 2.0 * MIDDLE.0 - v.x;
                }
                for b in &mut out.batches[first_b..] {
                    b.look.other_side();
                }
            }
        }
        // An opening is measured from the middle of the whole screen.
        if self.seen.is_some() {
            for v in &mut out.v {
                v.y += 120.0 - MIDDLE.1;
            }
        }
        out.batches.sort_by(|a, b| (a.key.0, a.key.1).cmp(&(b.key.0, b.key.1)).then(a.key.2.total_cmp(&b.key.2)).then(a.key.3.cmp(&b.key.3)));
    }
}

/// Whether these reach from side to side of the screen.
fn wide(v: &[V]) -> bool {
    let (a, b) = v.iter().fold((f32::MAX, f32::MIN), |r, p| (r.0.min(p.x), r.1.max(p.x)));
    b - a > 320.0
}

/// How far past the 4:3 middle a wider screen reaches on each side (854×480).
const SIDE: f32 = 54.0;
fn quad(out: &mut Scene, p: [[f32; 2]; 4], uv: [f32; 4], c: [f32; 4]) {
    // off the picture altogether, even a 16:9 one (54 dots more each side)
    let (x0, x1) = p.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q[0]), a.1.max(q[0])));
    let (y0, y1) = p.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q[1]), a.1.max(q[1])));
    let at = |x: f32, y: f32| (MIDDLE.0 + x, MIDDLE.1 - y);
    let gone = if out.sheet {
        x1 < -256.0 || x0 > 256.0 || y1 < -256.0 || y0 > 256.0
    } else {
        MIDDLE.0 + x1 < -SIDE || MIDDLE.0 + x0 > 320.0 + SIDE || MIDDLE.1 - y1 > 240.0 || MIDDLE.1 - y0 < 0.0
    };
    if !(x1 - x0).is_finite() || gone {
        return;
    }
    let b = out.v.len() as u32;
    for (q, (u, v)) in p.iter().zip([(uv[0], uv[1]), (uv[2], uv[1]), (uv[0], uv[3]), (uv[2], uv[3])]) {
        let (x, y) = at(q[0], q[1]);
        out.v.push(V { x, y, u, v, c });
    }
    out.tris.push([b, b + 2, b + 1]);
    out.tris.push([b + 1, b + 2, b + 3]);
}

#[allow(clippy::too_many_arguments)]
fn draw_dot(out: &mut Scene, s: &State, d: &Draw, p: &System, sheet: Option<&Tiles>, o: &Dot, flip: bool, tall: f32) {
    let t = (o.age / o.life).min(1.0);
    let col = tone(p, o);
    if col[3] <= 0.002 {
        return;
    }
    let sc = s.scale_for(p);
    let mut z = grown(p, o);
    z = [z[0] * sc[0].abs(), z[1] * sc[1].abs(), z[2] * sc[2].abs()];
    if z[0] == 0.0 && z[1] == 0.0 {
        return;
    }
    let at = if p.world { o.pos } else { s.out(p, o.pos) };
    let mut uv = [0.0, 0.0, 1.0, 1.0];
    if let Some(k) = sheet {
        let cells = if k.row { k.x } else { k.x * k.y };
        let run = match k.fps {
            Some(f) => o.age * f / cells as f32,
            None => k.frame.at((t * k.cycles.max(0.001)).fract().max(if t >= 1.0 { 0.999 } else { 0.0 }), of(o.seed, 25)),
        };
        let c = ((k.start.at(0.0, of(o.seed, 26)) + run) * cells as f32 + 1e-3).floor() as i32;
        let c = c.rem_euclid(cells);
        let row = if !k.row { c / k.x } else if k.any { (of(o.seed, 24) * k.y as f32) as i32 } else { k.index };
        let (x, y) = ((c % k.x) as f32, (k.y - 1 - row.clamp(0, k.y - 1)) as f32);
        let (w, h) = (1.0 / k.x as f32, 1.0 / k.y as f32);
        uv = [x * w, y * h, (x + 1.0) * w, (y + 1.0) * h];
    }
    if flip != d.flip[0] && d.mode != 4 {
        uv.swap(0, 2);
    }
    if d.flip[1] && d.mode != 4 {
        uv.swap(1, 3);
    }
    match d.mode {
        4 => {
            let Some(m) = d.meshes.get(((of(o.seed, 23) * d.meshes.len() as f32) as usize).min(d.meshes.len().max(1) - 1)) else { return };
            let mut q = if p.rots.len() == 3 || p.rot3.len() == 2 { euler(o.rot) } else { axis(o.spin, o.rot[2]) };
            if let Some(b) = o.base {
                q = qmul(b, q);
            }
            q = match d.align {
                2 => qmul(s.wq, q),
                4 => {
                    let w = if p.world { o.went } else { turn(s.wq, each(sc, o.went)) };
                    qmul(facing(w), q)
                }
                _ => q,
            };
            let b = out.v.len() as u32;
            let mirror = if flip != d.flip[0] { -1.0 } else { 1.0 };
            for ((v, w), &a) in m.v.iter().zip(&m.uv).zip(&m.a) {
                let v = [v[0] * mirror + d.pivot[0], v[1] + d.pivot[1], v[2] + d.pivot[2]];
                let r = add(at, turn(q, each(v, z)));
                out.v.push(V { x: MIDDLE.0 + r[0], y: MIDDLE.1 - r[1], u: uv[0] + w[0] * (uv[2] - uv[0]), v: uv[1] + w[1] * (uv[3] - uv[1]), c: [col[0], col[1], col[2], col[3] * a] });
            }
            // a mirrored shape still shows the same side
            out.tris.extend(m.i.iter().map(|t| if mirror < 0.0 { [t[0] + b, t[2] + b, t[1] + b] } else { t.map(|k| k + b) }));
        }
        1 => {
            let w = if p.world { o.went } else { turn(s.wq, each(sc, o.went)) };
            let l = (w[0] * w[0] + w[1] * w[1]).sqrt();
            if l < 1e-4 {
                return;
            }
            let long = z[0] * d.lscale.abs() + l * d.vscale;
            let (ux, uy) = (w[0] / l, w[1] / l);
            let half = z[1] * 0.5;
            let (hx, hy) = (at[0] + ux * d.pivot[0] * long, at[1] + uy * d.pivot[0] * long);
            let (tx, ty) = (hx - ux * long, hy - uy * long);
            let (nx, ny) = (-uy * half, ux * half);
            quad(out, [[hx - nx, hy - ny], [tx - nx, ty - ny], [hx + nx, hy + ny], [tx + nx, ty + ny]], uv, col);
        }
        _ => {
            // no larger than a share of the picture's height
            let top = d.max * tall;
            let big = z[0].max(z[1]);
            if big > top && big > 0.0 {
                let k = top / big;
                z = mul(z, k);
            }
            let (px, py) = (d.pivot[0], d.pivot[1]);
            let c = [[-0.5, -0.5], [0.5, -0.5], [-0.5, 0.5], [0.5, 0.5]].map(|k: [f32; 2]| [(k[0] + px) * z[0], (k[1] + py) * z[1], 0.0]);
            let flat = d.align == 0 && o.base.is_none() && o.rot[0] == 0.0 && o.rot[1] == 0.0;
            let r = [o.rot[0], o.rot[1], -o.rot[2]];
            let mut q = if flat { axis([0.0, 0.0, 1.0], r[2]) } else { euler(r) };
            if let Some(b) = o.base {
                q = qmul(b, q);
            }
            // Dots laid along their way also turn with the part they belong to.
            if d.align == 2 || (o.base.is_some() && d.align == 0) {
                q = qmul(s.wq, q);
            }
            let c = c.map(|v| {
                let v = add(at, turn(q, v));
                [v[0], v[1]]
            });
            quad(out, c, uv, col);
        }
    }
}

/// A ribbon through the points, oldest first, always seen flat.
#[allow(clippy::too_many_arguments)]
fn tape(out: &mut Scene, line: &[V3], to: impl Fn(V3) -> V3, w: f32, col: [f32; 4], width: &Curve, along: &Colour, r: f32) {
    let p: Vec<V3> = line.iter().rev().map(|v| to(*v)).collect();
    let mut far = vec![0.0];
    for k in p.windows(2) {
        let d = [k[1][0] - k[0][0], k[1][1] - k[0][1], 0.0];
        far.push(far[far.len() - 1] + size_of(d));
    }
    let all = far[far.len() - 1];
    if p.len() < 2 || all < 0.05 {
        return;
    }
    let b = out.v.len() as u32;
    for i in 0..p.len() {
        let (a, c) = (p[i.saturating_sub(1)], p[(i + 1).min(p.len() - 1)]);
        let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt().max(1e-5);
        let t = far[i] / all;
        let h = width.at(t, r) * w * 0.5;
        let (nx, ny) = (-dy / l * h, dx / l * h);
        let c = times4(col, along.at(t, r));
        out.v.push(V { x: MIDDLE.0 + p[i][0] - nx, y: MIDDLE.1 - (p[i][1] - ny), u: t, v: 0.0, c });
        out.v.push(V { x: MIDDLE.0 + p[i][0] + nx, y: MIDDLE.1 - (p[i][1] + ny), u: t, v: 1.0, c });
        if i > 0 {
            let k = b + i as u32 * 2;
            out.tris.push([k - 2, k - 1, k]);
            out.tris.push([k - 1, k + 1, k]);
        }
    }
}
