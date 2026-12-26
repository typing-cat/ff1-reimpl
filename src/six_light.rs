//! The light on FFVI's opera stage: the original's three shaders, read from
//! its code (`LastOperaCastleStageSetFrontNew`, `...BackNew`, `LastOperaChara`).
//! All sums on the plain bytes over 255. The place on the screen counts from
//! the bottom left, 0 to 1 each way.
use crate::gfx::Img;
use serde_json::Value;

/// The materials' numbers, in the order they are kept.
pub const NAMES: [&str; 21] = [
    "_AmbientIntensity",
    "_DiffuseIntensity",
    "_SpecularIntensity",
    "_RimLightRate",
    "_OcclusionInfluence",
    "_OcclusionIntensity",
    "_OcclusionFluctuationMin",
    "_OcclusionFluctuationMax",
    "_OcclusionFluctuationSpeed",
    "_LightSrcX",
    "_LightSrcY",
    "_LightDstX",
    "_LightDstY",
    "_LightRadius",
    "_LightDistance",
    "_LightSrc2X",
    "_LightSrc2Y",
    "_LightDst2X",
    "_LightDst2Y",
    "_LightRadius2",
    "_LightDistance2",
];
const AMBIENT: usize = 0;
const DIFFUSE: usize = 1;
const SPECULAR: usize = 2;
const RIM: usize = 3;
const SHADE: usize = 4;
const SHADE_BY: usize = 5;
const FLICKER: usize = 6;
const SOURCE: [usize; 2] = [9, 15];

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Kind {
    /// Its own colour times the sprite's.
    #[default]
    Plain,
    Front,
    Back,
    Figure,
}
#[derive(Clone, Default)]
pub struct Matter {
    pub kind: Kind,
    /// Up to 2500 it is drawn before all others, nearest first.
    pub queue: i32,
    /// Its marked dots take the light from behind.
    pub rim: bool,
    pub v: [f32; NAMES.len()],
    /// The picture with its slopes (red, green, blue) and shade (alpha).
    pub relief: Option<String>,
}
impl Matter {
    pub fn read(v: &Value) -> Matter {
        let kind = match v["kind"].as_str() {
            Some("front") => Kind::Front,
            Some("back") => Kind::Back,
            Some("figure") => Kind::Figure,
            _ => Kind::Plain,
        };
        Matter {
            kind,
            queue: v["queue"].as_i64().unwrap_or(3000) as i32,
            rim: v["rim"].as_bool().unwrap_or(false),
            v: std::array::from_fn(|k| v["v"][NAMES[k]].as_f64().unwrap_or(0.0) as f32),
            relief: v["relief"].as_str().map(|s| s.to_string()),
        }
    }
    /// These write how near they are; everything is held against that.
    pub fn solid(&self) -> bool {
        matches!(self.kind, Kind::Front | Kind::Back)
    }
}
/// The colour that stands for "lit from behind" in the audience's pictures.
pub fn marked(c: u32) -> bool {
    let d = |s: u32, w: i32| ((c >> s & 255) as i32 - w).abs();
    c >> 24 > 0 && d(16, 251) + d(8, 41) + d(0, 255) <= 1
}
fn unit(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 0.0 { v.map(|x| x / l) } else { [0.0; 3] }
}
struct Lamp {
    at: [f32; 2],
    /// One over the square of how far it reaches.
    fall: f32,
    way: [f32; 3],
}
/// A material at one moment, ready for its dots.
pub struct Shader<'a> {
    m: &'a Matter,
    lamps: Vec<Lamp>,
    flicker: f32,
}
/// What a dot is made of: colour, light from behind, slopes and shade.
pub struct Dot {
    pub c: u32,
    pub rim: u32,
    pub relief: u32,
}
/// Flat, facing us, unshaded.
pub const PLAIN_RELIEF: u32 = 0xff80_80ff;
impl<'a> Shader<'a> {
    pub fn new(m: &'a Matter, clock: f32) -> Shader<'a> {
        let v = &m.v;
        let mut lamps = Vec::new();
        for s in SOURCE {
            let r = v[s + 4] * if m.kind == Kind::Figure { 1.0 } else { 48.0 / 35.0 };
            if r.abs() > 1e-4 && (s == SOURCE[0] || m.kind == Kind::Front) {
                lamps.push(Lamp { at: [v[s + 2], v[s + 3]], fall: 1.0 / (r * r), way: unit([v[s] - v[s + 2], v[s + 1] - v[s + 3], v[s + 5]]) });
            }
        }
        let w = 0.5 + 0.5 * (3.0 * clock * v[FLICKER + 2]).sin();
        Shader { m, lamps, flicker: (v[FLICKER] + (v[FLICKER + 1] - v[FLICKER]) * w) * v[SHADE_BY] }
    }
    /// Red, green, blue and how solid, 0 to 1 (brighter is cut off later).
    #[inline(always)]
    pub fn dot(&self, d: &Dot, px: f32, py: f32) -> [f32; 4] {
        let v = &self.m.v;
        let part = |c: u32, s: u32| (c >> s & 255) as f32 / 255.0;
        let mut c = [part(d.c, 16), part(d.c, 8), part(d.c, 0), part(d.c, 24)];
        let shade = part(d.relief, 24);
        let slopes = || [part(d.relief, 16), part(d.relief, 8), part(d.relief, 0)];
        match self.m.kind {
            Kind::Plain => c,
            Kind::Front => {
                if self.m.rim {
                    let r = v[RIM];
                    (0..3).for_each(|k| c[k] = c[k] * (1.0 - r) + part(d.rim, 0) * r);
                }
                let mut best = if self.lamps.len() < 2 { v[AMBIENT] } else { 0.0 };
                for l in &self.lamps {
                    let q = 1.0 - ((px - l.at[0]).powi(2) + (py - l.at[1]).powi(2)) * l.fall;
                    let b = 1.0 + 0.5 * q.clamp(-2.0, 0.0);
                    let mut e = v[AMBIENT] + (v[AMBIENT] * v[DIFFUSE] * b - v[AMBIENT]) * b;
                    if q > 0.0 {
                        let s = slopes();
                        let n = unit([2.0 * s[0] - 1.0, 1.0 - 2.0 * s[1], -s[2]]);
                        e += (2.0 * v[SPECULAR] * q * (n[0] * l.way[0] + n[1] * l.way[1] + n[2] * l.way[2])).max(0.0) * q;
                    }
                    best = best.max(e);
                }
                let k = best * (1.0 + v[SHADE] * (shade - 1.0));
                [c[0] * k, c[1] * k, c[2] * k, c[3]]
            }
            Kind::Back => {
                let w = (self.flicker * shade).clamp(0.0, 1.0);
                let h = (1.0 - v[SHADE]).max(if d.relief >> 24 == 255 { 1.0 } else { 0.0 });
                c.map(|x| x * (w + h * (1.0 - w)))
            }
            Kind::Figure => {
                let mut k = v[AMBIENT];
                if let Some(l) = self.lamps.first() {
                    let a = 1.0 - ((px - l.at[0]).powi(2) + (py - l.at[1]).powi(2)) * l.fall;
                    if a > 0.0 {
                        let s = slopes();
                        k += a * ((s[0] - 0.5) * l.way[0] + (s[1] - 0.5) * l.way[1] + s[2] * l.way[2]).clamp(0.0, 1.0);
                    }
                }
                let q = [c[0] * k, c[1] * k, c[2] * k];
                let s = (q[0].max(q[1]).max(q[2]) - 0.6).ceil() * v[SPECULAR] * 0.01;
                [q[0] + s, q[1] + s, q[2] + s, c[3]]
            }
        }
    }
}
/// Where a picture lies on the screen: its box, and how near its top left
/// corner, one step across and one step down are.
pub struct Place {
    pub x: (i32, i32),
    pub y: (i32, i32),
    pub near: [f32; 3],
}
/// Paints a picture with its light over `dst`, where nothing nearer stands.
/// `at` gives the dot of the picture at a dot of the screen, if there is one.
pub fn paint(dst: &mut Img, depth: &mut [f32], place: &Place, m: &Matter, col: [f32; 4], clock: f32, at: impl Fn(i32, i32) -> Option<Dot> + Sync) {
    let shader = Shader::new(m, clock);
    let (w, h) = (dst.w, dst.h);
    let (x0, x1, y0, y1) = (place.x.0.max(0), place.x.1.min(w), place.y.0.max(0), place.y.1.min(h));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let (from, to) = ((y0 * w) as usize, (y1 * w) as usize);
    let threads = if (x1 - x0) * (y1 - y0) > 20_000 { 4 } else { 1 };
    let part = ((y1 - y0) as usize).div_ceil(threads) * w as usize;
    let row = |k: usize, line: &mut [u32], deep: &mut [f32]| {
        let y = y0 + k as i32;
        let py = 1.0 - (y as f32 + 0.5) / h as f32;
        for x in x0..x1 {
            let near = place.near[0] + place.near[1] * (x - place.x.0) as f32 + place.near[2] * (y - place.y.0) as f32;
            if near > deep[x as usize] + 1e-3 {
                continue;
            }
            let Some(d) = at(x, y).filter(|d| d.c >> 24 > 0) else { continue };
            let mut c = shader.dot(&d, (x as f32 + 0.5) / w as f32, py);
            if m.kind == Kind::Plain {
                (0..4).for_each(|k| c[k] *= col[k]);
            }
            if m.solid() {
                deep[x as usize] = near;
            }
            let a = c[3].clamp(0.0, 1.0);
            let o = &mut line[x as usize];
            let mix = |s: u32, v: f32| ((v.clamp(0.0, 1.0) * 255.0 * a + (*o >> s & 255) as f32 * (1.0 - a) + 0.5) as u32) << s;
            *o = 0xff00_0000 | mix(16, c[0]) | mix(8, c[1]) | mix(0, c[2]);
        }
    };
    std::thread::scope(|s| {
        for (n, (a, b)) in dst.px[from..to].chunks_mut(part).zip(depth[from..to].chunks_mut(part)).enumerate() {
            let row = &row;
            let mut work = move || a.chunks_mut(w as usize).zip(b.chunks_mut(w as usize)).enumerate().for_each(|(k, (a, b))| row(n * part / w as usize + k, a, b));
            if threads > 1 {
                s.spawn(work);
            } else {
                work();
            }
        }
    });
}
