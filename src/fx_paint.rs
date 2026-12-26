//! Paints the triangles of the battle effects, each dot shaded the way the
//! original's one effect material does it.
use crate::fx::{Dye, Scene, PLAIN};
use crate::gfx::Img;
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct V {
    pub x: f32,
    pub y: f32,
    pub u: f32,
    pub v: f32,
    pub c: [f32; 4],
}

/// A picture with smaller copies of itself, bottom row first.
pub struct Tex {
    levels: Vec<(i32, i32, Vec<u32>)>,
    smooth: bool,
    /// 0 repeats, 1 stops at the edge, 2 mirrors.
    wrap: [u8; 2],
}

impl Tex {
    /// How bright it is at a place, from the left and from the top.
    pub fn grey(&self, x: f32, y: f32) -> f32 {
        let (w, h, px) = &self.levels[0];
        let (x, y) = (((x * *w as f32) as i32).clamp(0, w - 1), (((1.0 - y) * *h as f32) as i32).clamp(0, h - 1));
        (px[(y * w + x) as usize] >> 8 & 255) as f32 / 255.0
    }
    pub fn load(p: &Path, smooth: bool, wrap: [u8; 2], bake: &dyn Fn([u8; 4]) -> [u8; 4]) -> Option<Tex> {
        let mut im = Img::load(p)?;
        im.flip_v();
        // Nothing on this screen needs more than this.
        while im.w > 512 || im.h > 512 {
            im = im.scaled(im.w / 2, im.h / 2);
        }
        let first: Vec<u32> = im
            .px
            .iter()
            .map(|c| {
                let [r, g, b, a] = bake([(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8]);
                (a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32
            })
            .collect();
        let mut levels = vec![(im.w, im.h, first)];
        while let Some((w, h, px)) = levels.last().filter(|l| l.0 >= 8 && l.1 >= 8) {
            let (w2, h2) = (w / 2, h / 2);
            let mut o = Vec::with_capacity((w2 * h2) as usize);
            for y in 0..h2 {
                for x in 0..w2 {
                    let at = |i: i32, j: i32| px[((y * 2 + j) * w + x * 2 + i) as usize];
                    let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                    let s = |sh: u32| (four.iter().map(|c| c >> sh & 255).sum::<u32>() + 2) / 4 << sh;
                    o.push(s(24) | s(16) | s(8) | s(0));
                }
            }
            levels.push((w2, h2, o));
        }
        Some(Tex { levels, smooth, wrap })
    }
    /// A picture just made, sharp and without smaller copies.
    pub fn of(im: &Img) -> Tex {
        let mut im = im.clone();
        im.flip_v();
        Tex { levels: vec![(im.w, im.h, im.px)], smooth: false, wrap: [1, 1] }
    }
    #[inline(always)]
    fn place(i: i32, n: i32, wrap: u8) -> i32 {
        if i >= 0 && i < n {
            return i;
        }
        match wrap {
            0 => i.rem_euclid(n),
            1 => i.clamp(0, n - 1),
            _ => {
                let k = i.rem_euclid(n * 2);
                if k < n { k } else { n * 2 - 1 - k }
            }
        }
    }
    #[inline(always)]
    fn at(&self, level: usize, u: f32, v: f32) -> u32 {
        let (w, h, px) = &self.levels[level];
        let (w, h) = (*w, *h);
        if !self.smooth {
            let x = Self::place((u * w as f32).floor() as i32, w, self.wrap[0]);
            let y = Self::place((v * h as f32).floor() as i32, h, self.wrap[1]);
            return px[(y * w + x) as usize];
        }
        // 24.8 fixed point; the largest picture is 512 dots wide
        let (fx, fy) = ((u * (w * 256) as f32) as i32 - 128 - (u < 0.0) as i32, (v * (h * 256) as f32) as i32 - 128 - (v < 0.0) as i32);
        let (tx, ty) = ((fx & 255) as u32, (fy & 255) as u32);
        let (x, y) = (fx >> 8, fy >> 8);
        let (x0, x1) = (Self::place(x, w, self.wrap[0]), Self::place(x + 1, w, self.wrap[0]));
        let (y0, y1) = (Self::place(y, h, self.wrap[1]) * w, Self::place(y + 1, h, self.wrap[1]) * w);
        let (a, b, c, d) = (px[(y0 + x0) as usize], px[(y0 + x1) as usize], px[(y1 + x0) as usize], px[(y1 + x1) as usize]);
        if a == b && c == d && a == c {
            return a;
        }
        lerp(lerp(a, b, tx), lerp(c, d, tx), ty)
    }
}
#[inline(always)]
fn lerp(a: u32, b: u32, t: u32) -> u32 {
    let i = 256 - t;
    let lo = ((a & 0xff00ff) * i + (b & 0xff00ff) * t) >> 8 & 0xff00ff;
    let hi = ((a >> 8 & 0xff00ff) * i + (b >> 8 & 0xff00ff) * t) & 0xff00ff00;
    lo | hi
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blend {
    /// alpha, one
    Glow,
    /// one, one minus alpha
    Over,
    /// alpha, one minus alpha
    Mix,
    Any(u8, u8),
}
#[derive(Clone, Copy, PartialEq)]
enum Fade {
    Times,
    Dissolve,
    Subtract,
}

/// One material with all of its settings.
#[derive(Clone)]
pub struct Look {
    tex: Option<Arc<Tex>>,
    mask: Option<Arc<Tex>>,
    noise: Option<Arc<Tex>>,
    pub queue: i32,
    blend: Blend,
    keeps_alpha: bool,
    fade: Fade,
    pixel: f32,
    noise_scale: f32,
    noise_off: [f32; 2],
    noise_tile: [f32; 2],
    noise_run: [f32; 2],
    by_alpha: bool,
    scroll: bool,
    run: [f32; 2],
    off: [f32; 2],
    tile: [f32; 2],
    mask_scrolls: bool,
    mask_run: [f32; 2],
    mask_off: [f32; 2],
    mask_tile: [f32; 2],
    glow: f32,
    alpha: f32,
    edge: f32,
    keep: f32,
    rim: Option<(f32, f32, [f32; 3])>,
    cut: f32,
    steps: f32,
    alpha_steps: f32,
    premul: bool,
    /// Nothing shows where the cover is zero.
    needs_cover: bool,
    clock: Option<f32>,
    cull: i32,
    rush: Option<Rush>,
}

/// The field rushing towards one point, whiter and clearer as it goes.
#[derive(Clone, Copy)]
struct Rush {
    to: [f32; 2],
    far: f32,
    white: f32,
    cover: f32,
}

type Load<'a> = dyn FnMut(&str, Option<&dyn Fn([u8; 4]) -> [u8; 4]>) -> Option<Arc<Tex>> + 'a;

impl Look {
    pub fn read(m: &Value, load: &mut Load) -> Look {
        let f = |k: &str, d: f32| m[k].as_f64().map_or(d, |v| v as f32);
        let two = |k: &str, d: f32| [f(&format!("{k}X"), d), f(&format!("{k}Y"), d)];
        let has = |k: &str| m["keys"].as_array().is_some_and(|a| a.iter().any(|v| v == k));
        let c = |k: &str| [0, 1, 2].map(|i| m[k][i].as_f64().unwrap_or(1.0) as f32);
        let (flat, grad) = (has("BASE_TO_ALPHA"), has("GRDIENT"));
        let (black, white) = (c("_GradientBlackColor"), c("_GradientWhiteColor"));
        // What only depends on the picture is worked out once.
        let bake = move |p: [u8; 4]| {
            let a = if flat { ((p[0] as u32 + p[1] as u32 + p[2] as u32) / 3) as u8 } else { p[3] };
            if grad {
                let t = p[0] as f32 / 255.0;
                let q = |i: usize| ((black[i] + (white[i] - black[i]) * t).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                [q(0), q(1), q(2), a]
            } else {
                [p[0], p[1], p[2], a]
            }
        };
        let blend = match (f("_Src", 5.0) as u8, f("_Dst", 10.0) as u8) {
            (5, 1) => Blend::Glow,
            (1, 10) => Blend::Over,
            (5, 10) => Blend::Mix,
            (a, b) => Blend::Any(a, b),
        };
        let mut pic = |k: &str, b: Option<&dyn Fn([u8; 4]) -> [u8; 4]>| m[k][0].as_str().and_then(|n| load(n, b));
        let queue = m["queue"].as_i64().unwrap_or(-1) as i32;
        Look {
            tex: pic("tex", Some(&bake)),
            mask: if has("MASK") { pic("mask", None) } else { None },
            noise: if has("NOISE") { pic("noise", None) } else { None },
            queue: if queue < 0 { 3000 } else { queue },
            blend,
            keeps_alpha: f("_AlphaMask", 15.0) == 14.0,
            fade: if has("DISSOLVE") { Fade::Dissolve } else if has("SUBTRACT") { Fade::Subtract } else { Fade::Times },
            pixel: if has("PIXELATE") { f("_PixelScale", 32.0) } else { 0.0 },
            noise_scale: f("_NoiseScale", 0.0),
            noise_off: two("_NOffset", 0.0),
            noise_tile: two("_NTile", 1.0),
            noise_run: two("_NoiseScroll", 0.0),
            by_alpha: has("SCALE_WITH_ALPHA"),
            scroll: has("SCROLL"),
            run: two("_BaseScroll", 0.0),
            off: two("_BaseOffset", 0.0),
            tile: two("_Tile", 1.0),
            mask_scrolls: has("MASK_SCROLL"),
            mask_run: two("_MaskScroll", 0.0),
            mask_off: two("_MOffset", 0.0),
            mask_tile: two("_MTile", 1.0),
            glow: 1.0 + f("_Emission", 0.0),
            alpha: 1.0 + f("_AEmission", 0.0),
            edge: f("_Edge", 1.0).max(1e-3),
            keep: f("_DissolveOffset", 1.0),
            rim: has("ALPHA_EDGE").then(|| (f("_AlphaEdgeMin", 0.0), f("_AlphaEdgeMax", 1.0), c("_AlphaEdgeColor"))),
            cut: if has("CUTOFF") { f("_CutOffThreshold", 0.0) } else { -1.0 },
            steps: if has("COLOR_REDUCTION") { f("_ColorReductionLevel", 8.0) } else { 0.0 },
            alpha_steps: if has("ALPHA_REDUCTION") { f("_AlphaReductionLevel", 8.0) } else { 0.0 },
            premul: has("PREMULTIPLYALPHA"),
            needs_cover: has("PREMULTIPLYALPHA") || matches!(blend, Blend::Glow | Blend::Mix),
            clock: (f("_BuiltInTime", 1.0) < 0.5).then(|| f("_ElapsedSec", 0.0)),
            cull: f("_Cull", 0.0) as i32,
            rush: m["own"].as_str().is_some_and(|k| k.ends_with("EffectBlur")).then(|| Rush { to: [f("_CenterX", 0.5), f("_CenterY", 0.5)], far: f("_EffectAmount", 0.0), white: f("_Whiteness", 0.0), cover: f("_Transparency", 1.0) }),
        }
    }
    /// Hides everything behind it.
    pub fn solid(&self) -> bool {
        matches!(self.blend, Blend::Any(_, 0))
    }
    /// Shows this picture instead of its own.
    pub fn shows(&mut self, t: Arc<Tex>) {
        self.tex = Some(t);
    }
    pub fn other_side(&mut self) {
        self.cull = [0, 2, 1][self.cull.clamp(0, 2) as usize];
    }
    pub fn both_sides(&mut self) {
        self.cull = 0;
    }
    /// Settings changed by a clip, and where the running pictures are by now.
    pub fn set(&mut self, over: &[(String, f32)], t: f32) {
        for (k, v) in over {
            if let Some(r) = &mut self.rush {
                match k.as_str() {
                    "_CenterX" => r.to[0] = *v,
                    "_CenterY" => r.to[1] = *v,
                    "_EffectAmount" => r.far = *v,
                    "_Whiteness" => r.white = v.clamp(0.0, 1.0),
                    "_Transparency" => r.cover = v.clamp(0.0, 1.0),
                    _ => {}
                }
            }
            match k.as_str() {
                "_BaseOffsetX" => self.off[0] = *v,
                "_BaseOffsetY" => self.off[1] = *v,
                "_TileX" => self.tile[0] = *v,
                "_TileY" => self.tile[1] = *v,
                "_MOffsetX" => self.mask_off[0] = *v,
                "_MOffsetY" => self.mask_off[1] = *v,
                "_MTileX" => self.mask_tile[0] = *v,
                "_MTileY" => self.mask_tile[1] = *v,
                "_DissolveOffset" => self.keep = *v,
                "_Emission" => self.glow = 1.0 + *v,
                "_AEmission" => self.alpha = 1.0 + *v,
                "_CutOffThreshold" if self.cut >= 0.0 => self.cut = *v,
                "_NoiseScale" => self.noise_scale = *v,
                _ => {}
            }
        }
        let t = self.clock.unwrap_or(t);
        for r in [&mut self.run, &mut self.mask_run, &mut self.noise_run] {
            *r = r.map(|v| (v * t).rem_euclid(1.0));
        }
        if !self.scroll {
            self.run = [0.0; 2];
        }
        if !self.mask_scrolls {
            self.mask_run = [0.0; 2];
        }
    }

    /// Colour and cover of one dot, or nothing.
    #[inline(always)]
    fn shade<const PLAIN: bool>(&self, tex: &Tex, level: usize, mut u: f32, mut v: f32, c: &[f32; 4]) -> Option<[f32; 4]> {
        let mut veil = 1.0;
        if !PLAIN {
            if self.pixel > 0.0 {
                u = (u * self.pixel).floor() / self.pixel;
                v = (v * self.pixel).floor() / self.pixel;
            }
            if let Some(n) = &self.noise {
                let s = n.at(0, (u + self.noise_off[0]) * self.noise_tile[0] + self.noise_run[0], (v + self.noise_off[1]) * self.noise_tile[1] + self.noise_run[1]);
                let k = self.noise_scale * if self.by_alpha { 1.0 - c[3] } else { 1.0 };
                u += ((s >> 16 & 255) as f32 / 255.0 - 0.5) * k;
                v += ((s >> 8 & 255) as f32 / 255.0 - 0.5) * k;
            }
            if let Some(m) = &self.mask {
                let s = m.at(0, (u + self.mask_run[0] + self.mask_off[0]) * self.mask_tile[0], (v + self.mask_run[1] + self.mask_off[1]) * self.mask_tile[1]);
                veil = (s >> 16 & 255) as f32 / 255.0;
                if veil == 0.0 && self.needs_cover {
                    return None;
                }
            }
        }
        let s = tex.at(level, (u + self.run[0] + self.off[0]) * self.tile[0], (v + self.run[1] + self.off[1]) * self.tile[1]);
        const K: f32 = 1.0 / 255.0;
        let mut a = (s >> 24) as f32 * K * veil * self.alpha;
        let mut rgb = [(s >> 16 & 255) as f32 * K, (s >> 8 & 255) as f32 * K, (s & 255) as f32 * K];
        if let Some((lo, hi, e)) = self.rim {
            let t = ((a - lo) / (hi - lo).max(1e-4)).clamp(0.0, 1.0);
            let k = t * t * (3.0 - 2.0 * t);
            rgb = std::array::from_fn(|i| e[i] + (rgb[i] - e[i]) * k);
        }
        a = match self.fade {
            Fade::Times => a * c[3],
            Fade::Subtract => (a - (1.0 - c[3])).clamp(0.0, 1.0),
            Fade::Dissolve => {
                let t = ((a - (1.0 - c[3])) / (c[3] * self.edge).max(1e-4)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t) * self.keep
            }
        };
        if a < self.cut || (a <= 0.002 && self.needs_cover) {
            return None;
        }
        for i in 0..3 {
            rgb[i] *= c[i] * self.glow;
        }
        if self.steps > 0.0 {
            rgb = rgb.map(|v| (v * self.steps).floor() / self.steps);
        }
        if self.alpha_steps > 0.0 {
            a = (a * self.alpha_steps).floor() / self.alpha_steps;
        }
        if self.premul {
            rgb = rgb.map(|v| v * a);
        }
        Some([rgb[0], rgb[1], rgb[2], a])
    }
}

/// Lays one shaded dot over what is there. Alpha is kept for the layers.
#[inline(always)]
fn put(d: &mut u32, s: [f32; 4], b: Blend, keeps: bool) {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    let (r, g, bl, a) = (q(s[0]), q(s[1]), q(s[2]), q(s[3]));
    let o = *d;
    let (dr, dg, db, da) = (o >> 16 & 255, o >> 8 & 255, o & 255, o >> 24);
    let m = |x: u32, y: u32| (x * y + 127) / 255;
    let (nr, ng, nb, na) = match b {
        Blend::Glow => (m(r, a) + dr, m(g, a) + dg, m(bl, a) + db, m(a, a) + da),
        Blend::Over => {
            let i = 255 - a;
            (r + m(dr, i), g + m(dg, i), bl + m(db, i), a + m(da, i))
        }
        Blend::Mix => {
            let i = 255 - a;
            (m(r, a) + m(dr, i), m(g, a) + m(dg, i), m(bl, a) + m(db, i), m(a, a) + m(da, i))
        }
        Blend::Any(x, y) => {
            let k = |f: u8, s: u32, d: u32| match f {
                0 => 0,
                1 => 255,
                2 => d,
                3 => s,
                4 => 255 - d,
                5 | 9 => a,
                6 => 255 - s,
                7 => da,
                8 => 255 - da,
                _ => 255 - a,
            };
            let f = |s: u32, d: u32| m(s, k(x, s, d)) + m(d, k(y, s, d));
            (f(r, dr), f(g, dg), f(bl, db), f(a, da))
        }
    };
    let na = if keeps { da } else { na.min(255) };
    *d = na << 24 | nr.min(255) << 16 | ng.min(255) << 8 | nb.min(255);
}

/// Paints the rows `y0..` of a picture `w` dots wide that `dst` holds.
fn rows(scene: &Scene, dst: &mut [u32], w: usize, y0: i32, ox: f32) {
    let y1 = y0 + (dst.len() / w) as i32;
    for b in &scene.batches {
        let Some(tex) = b.look.tex.clone() else { continue };
        if let Some(r) = &b.look.rush {
            rush(r, &tex, dst, w, y0, y1);
            continue;
        }
        let plain = b.look.pixel <= 0.0 && b.look.noise.is_none() && b.look.mask.is_none();
        for t in &scene.tris[b.tris.clone()] {
            let p = t.map(|i| {
                let mut v = scene.v[i as usize];
                v.x += ox;
                v
            });
            if plain {
                tri::<true>(&b.look, &tex, p, dst, w, y0, y1);
            } else {
                tri::<false>(&b.look, &tex, p, dst, w, y0, y1);
            }
        }
    }
}

/// Eight copies of the field, each a little nearer to the point it rushes to,
/// laid together over the whole screen.
fn rush(r: &Rush, tex: &Tex, dst: &mut [u32], w: usize, y0: i32, y1: i32) {
    let cover = (r.cover * 256.0) as u32;
    if cover == 0 {
        return;
    }
    let (tw, th, px) = &tex.levels[0];
    let near: [f32; 8] = std::array::from_fn(|i| 1.0 - r.far * (i + 1) as f32 / 8.0);
    let at = |k: usize, i: f32, all: f32, n: i32, to: f32| ((((i + 0.5) / all - to) * near[k] + to) * n as f32).clamp(0.0, n as f32 - 1.0) as usize;
    let cols: [Vec<u32>; 8] = std::array::from_fn(|k| (0..w).map(|x| at(k, x as f32, w as f32, *tw, r.to[0]) as u32).collect());
    let white = (r.white * 256.0) as u32;
    // The screen is as tall as a whole number of these rows.
    let all = w as f32 * 0.75;
    for y in y0..y1 {
        let line = &mut dst[(y - y0) as usize * w..][..w];
        let rows: [&[u32]; 8] = std::array::from_fn(|k| {
            let v = at(k, all - 1.0 - y as f32, all, *th, r.to[1]);
            &px[v * *tw as usize..][..*tw as usize]
        });
        for (x, d) in line.iter_mut().enumerate() {
            let (mut rb, mut g) = (0, 0);
            for k in 0..8 {
                let c = rows[k][cols[k][x] as usize];
                rb += c & 0xff00ff;
                g += c >> 8 & 0xff;
            }
            let c = (rb >> 3 & 0xff00ff) | (g >> 3) << 8;
            *d = 0xff000000 | lerp(*d, lerp(c, 0xffffff, white), cover) & 0xffffff;
        }
    }
}

fn tri<const PLAIN: bool>(l: &Look, tex: &Tex, mut p: [V; 3], dst: &mut [u32], w: usize, y0: i32, y1: i32) {
    let det = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
    if det.abs() < 1e-3 || !det.is_finite() || (l.cull == 2 && det < 0.0) || (l.cull == 1 && det > 0.0) {
        return;
    }
    let top = p[0].y.min(p[1].y).min(p[2].y);
    let low = p[0].y.max(p[1].y).max(p[2].y);
    let (ya, yb) = (((top - 0.5).ceil() as i32).max(y0), ((low - 0.5).ceil() as i32).min(y1));
    if ya >= yb {
        return;
    }
    // how every value changes along x and y
    let k = 1.0 / det;
    let slope = |a: f32, b: f32, c: f32| {
        let (b, c) = (b - a, c - a);
        ((b * (p[2].y - p[0].y) - c * (p[1].y - p[0].y)) * k, (c * (p[1].x - p[0].x) - b * (p[2].x - p[0].x)) * k)
    };
    let (ux, uy) = slope(p[0].u, p[1].u, p[2].u);
    let (vx, vy) = slope(p[0].v, p[1].v, p[2].v);
    let same = p[0].c == p[1].c && p[0].c == p[2].c;
    let cs: [(f32, f32); 4] = if same { [(0.0, 0.0); 4] } else { std::array::from_fn(|i| slope(p[0].c[i], p[1].c[i], p[2].c[i])) };
    let (tw, th, _) = &tex.levels[0];
    let texels = ((ux * vy - uy * vx) * l.tile[0] * l.tile[1]).abs() * (*tw * *th) as f32;
    // Pictures shown in coarse squares keep their full contrast.
    let level = if l.pixel > 0.0 { 0 } else { ((texels.max(1.0).log2() * 0.5 + 0.2) as usize).min(tex.levels.len() - 1) };
    let o = p[0];
    p.sort_by(|a, b| a.y.total_cmp(&b.y));
    let edge = |a: &V, b: &V, y: f32| a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y));
    for y in ya..yb {
        let yc = y as f32 + 0.5;
        let a = edge(&p[0], &p[2], yc);
        let b = if yc < p[1].y { edge(&p[0], &p[1], yc) } else { edge(&p[1], &p[2], yc) };
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        let (xa, xb) = (((a - 0.5).ceil() as i32).max(0), ((b - 0.5).ceil() as i32).min(w as i32));
        if xa >= xb {
            continue;
        }
        let (dx, dy) = (xa as f32 + 0.5 - o.x, yc - o.y);
        let (mut u, mut v) = (o.u + ux * dx + uy * dy, o.v + vx * dx + vy * dy);
        let mut c: [f32; 4] = std::array::from_fn(|i| o.c[i] + cs[i].0 * dx + cs[i].1 * dy);
        let at = (y - y0) as usize * w;
        for d in &mut dst[at + xa as usize..at + xb as usize] {
            if let Some(s) = l.shade::<PLAIN>(tex, level, u, v, &c) {
                put(d, s, l.blend, l.keeps_alpha);
            }
            u += ux;
            v += vx;
            if !same {
                for i in 0..4 {
                    c[i] += cs[i].0;
                }
            }
        }
    }
}

/// How many dots a scene touches, roughly.
fn load(s: &Scene) -> f32 {
    s.tris
        .iter()
        .map(|t| {
            let p = t.map(|i| s.v[i as usize]);
            (((p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y)) * 0.5).abs().min(76800.0)
        })
        .sum()
}

/// Paints a scene onto the picture; `apart` first gathers it on a sheet of its
/// own, which is then laid over the picture as the original does.
pub fn paint(scene: &Scene, dst: &mut Img, apart: Option<&mut Vec<u32>>) {
    if scene.batches.is_empty() {
        return;
    }
    let (w, h) = (dst.w as usize, dst.h as usize);
    // Effects are placed in the middle zone of a wider picture.
    let ox = dst.ox as f32;
    let hands = if load(scene) > 6000.0 { crate::crew::hands() } else { 1 };
    // Several strips per helper, handed out in turn, keep them all busy.
    let strips = if hands == 1 { 1 } else { hands * 3 };
    let tall = h.div_ceil(strips);
    let done = |d: &mut [u32], sheet: Option<&mut [u32]>, y: usize| match sheet {
        None => rows(scene, d, w, y as i32, ox),
        Some(s) => {
            s.fill(0);
            rows(scene, s, w, y as i32, ox);
            for (d, s) in d.iter_mut().zip(s.iter()) {
                if *s != 0 {
                    put_sheet(d, *s);
                }
            }
        }
    };
    let mut parts: Vec<(usize, &mut [u32], Option<&mut [u32]>)> = vec![];
    match apart {
        None => parts.extend(dst.px.chunks_mut(tall * w).enumerate().map(|(i, d)| (i * tall, d, None))),
        Some(s) => {
            s.resize(w * h, 0);
            parts.extend(dst.px.chunks_mut(tall * w).zip(s.chunks_mut(tall * w)).enumerate().map(|(i, (d, s))| (i * tall, d, Some(s))));
        }
    }
    if hands == 1 {
        for (y, d, s) in parts {
            done(d, s, y);
        }
        return;
    }
    let work = std::sync::Mutex::new(parts);
    let run = || loop {
        let Some((y, d, s)) = work.lock().unwrap().pop() else { break };
        done(d, s, y);
    };
    crate::crew::all(&run);
}
/// Paints a scene in which some pieces are veils larger than the view, hardly
/// there and without any edge (FFVI's falling snow: 250 of them): those are
/// painted at a quarter of the size and enlarged smoothly.
pub fn paint_veiled(scene: &Scene, dst: &mut Img) {
    let broad = |t: &[u32; 3]| {
        let p = t.map(|i| scene.v[i as usize]);
        ((p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y)).abs() > 20_000.0
    };
    let mut parts = [Scene::default(), Scene::default()];
    for (k, part) in parts.iter_mut().enumerate() {
        let size = if k == 0 { 0.25 } else { 1.0 };
        part.v = scene.v.iter().map(|v| V { x: v.x * size, y: v.y * size, ..*v }).collect();
        for b in &scene.batches {
            let from = part.tris.len();
            part.tris.extend(scene.tris[b.tris.clone()].iter().filter(|t| broad(t) == (k == 0)));
            if part.tris.len() > from {
                part.batches.push(crate::fx::Batch { look: b.look.clone(), tris: from..part.tris.len(), key: b.key });
            }
        }
    }
    let [far, near] = parts;
    if !far.batches.is_empty() {
        let (w, h) = (dst.w as usize, dst.h as usize);
        let (sw, sh) = (w / 4 + 2, h / 4 + 2);
        let mut small = vec![0u32; sw * sh];
        rows(&far, &mut small, sw, 0, dst.ox as f32 / 4.0);
        crate::water::strips(&mut dst.px, w, |y0, part| {
            for (j, row) in part.chunks_mut(w).enumerate() {
                // Dot middles: a small dot's lies in the middle of its four.
                let fy = ((y0 as usize + j) as f32 - 1.5).max(0.0) / 4.0;
                let (y, ky) = (fy as usize, (fy.fract() * 16.0) as u32);
                for (x, d) in row.iter_mut().enumerate() {
                    let fx = (x as f32 - 1.5).max(0.0) / 4.0;
                    let (x, kx) = (fx as usize, (fx.fract() * 16.0) as u32);
                    let at = |i: usize, j: usize| small[(y + j) * sw + x + i];
                    let four = [(at(0, 0), (16 - kx) * (16 - ky)), (at(1, 0), kx * (16 - ky)), (at(0, 1), (16 - kx) * ky), (at(1, 1), kx * ky)];
                    if four.iter().all(|c| c.0 == 0) {
                        continue;
                    }
                    let one = |sh: u32| (four.iter().map(|(c, k)| (c >> sh & 255) * k).sum::<u32>() + 128) / 256 << sh;
                    put_sheet(d, one(24) | one(16) | one(8) | one(0));
                }
            }
        });
    }
    paint(&near, dst, Some(&mut Vec::new()));
}
#[inline(always)]
pub fn put_sheet(d: &mut u32, s: u32) {
    let i = 256 - ((s >> 24) + (s >> 31));
    let o = *d;
    let rb = ((o & 0xff00ff) * i >> 8) & 0xff00ff;
    let g = ((o & 0xff00) * i >> 8) & 0xff00;
    let add = |sh: u32| (((rb | g) >> sh & 255) + (s >> sh & 255)).min(255) << sh;
    *d = 0xff000000 | add(16) | add(8) | add(0);
}

/// Colours every dot of a picture that isn't clear.
pub fn dye(px: &mut [u32], k: &Dye) {
    if *k == PLAIN {
        return;
    }
    // After the first step each colour only depends on its own value.
    let t: [[u32; 256]; 3] = std::array::from_fn(|i| {
        std::array::from_fn(|v| {
            let c = (v as f32 / 255.0 - k.invert).abs() * k.mul[i] + k.add[i];
            (c.clamp(0.0, 1.0) * 255.0) as u32
        })
    });
    let run: Option<Vec<[f32; 3]>> = (k.run.3 > 0.0).then(|| {
        (0..256)
            .map(|v| {
                let f = (v as f32 / 255.0 + k.run.2).rem_euclid(1.0);
                std::array::from_fn(|i| (k.run.0[i] + (k.run.1[i] - k.run.0[i]) * f) * 255.0)
            })
            .collect()
    });
    let alpha = (k.mul[3].clamp(0.0, 1.0) * 256.0) as u32;
    let rim = [0, 1, 2].map(|i| (k.rim[i].clamp(0.0, 1.0) * 255.0) as u32);
    let rim_by = (k.rim[3].clamp(0.0, 1.0) * 255.0) as u32;
    for p in px {
        let c = *p;
        let a = c >> 24;
        if a == 0 {
            continue;
        }
        let mut q = [c >> 16 & 255, c >> 8 & 255, c & 255];
        // the original draws every outline in this one dark grey
        if q.iter().all(|v| v.abs_diff(24) < 3) {
            if rim_by > 0 {
                q = [0, 1, 2].map(|i| (q[i] * (255 - rim_by) + rim[i] * rim_by) / 255);
            }
        } else if k.hollow {
            *p = 0;
            continue;
        }
        if let Some(r) = &run {
            let to = r[((q[0] * 56 + q[1] * 181 + q[2] * 18) >> 8).min(255) as usize];
            q = [0, 1, 2].map(|i| (q[i] as f32 + (to[i] - q[i] as f32) * k.run.3).clamp(0.0, 255.0) as u32);
        }
        *p = (a * alpha >> 8) << 24 | t[0][q[0] as usize] << 16 | t[1][q[1] as usize] << 8 | t[2][q[2] as usize];
    }
}
/// Takes away the dots a picture is brightest at first (`Dissolve`).
pub fn melt(im: &mut Img, by: &Tex, left: f32) {
    let (w, h) = (im.w, im.h);
    for (i, p) in im.px.iter_mut().enumerate() {
        let (x, y) = (i as i32 % w, i as i32 / w);
        if by.grey((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32) > left {
            *p = 0;
        }
    }
}
/// Takes away more and more dots, scattered all over.
pub fn crumble(im: &mut Img, left: f32) {
    let keep = (left.clamp(0.0, 1.0) * 256.0) as u32;
    for (i, p) in im.px.iter_mut().enumerate() {
        let h = (i as u32 ^ 0x5bd1).wrapping_mul(0x9e37_79b1);
        if (h ^ h >> 15).wrapping_mul(0x85eb_ca6b) >> 24 >= keep {
            *p = 0;
        }
    }
}
