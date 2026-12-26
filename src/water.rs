//! Moving water: the sea and rivers of the world, and the water and lava of
//! towns and caves.  The pictures, colours and speeds are the original's; this
//! file only puts them together dot by dot, the way the original's do.
use crate::gfx::Img;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// Height of things here counts upwards, as in the original's pictures.
fn upright(p: &Path) -> Option<Img> {
    let mut i = Img::load(p)?;
    i.flip_v();
    Some(i)
}
fn ch(p: u32, i: usize) -> f32 {
    (p >> [16, 8, 0, 24][i] & 255) as f32 / 255.0
}
/// Rounds down for places in pictures that repeat every 128 dots.
#[inline(always)]
fn low(v: f32) -> i32 {
    (v + 65536.0) as i32
}
/// Hands strips of a picture `w` dots wide to every core; `job` gets a
/// strip's first row and its dots.
pub fn strips(px: &mut [u32], w: usize, job: impl Fn(i32, &mut [u32]) + Sync) {
    let hands = crate::crew::hands();
    let tall = (px.len() / w).div_ceil(hands * 3);
    let queue = std::sync::Mutex::new(px.chunks_mut(tall * w).enumerate());
    let work = || loop {
        let Some((k, part)) = queue.lock().unwrap().next() else { return };
        job((k * tall) as i32, part);
    };
    crate::crew::all(&work);
}
/// Adds up a slowly growing distance without losing its small part.
fn drift(time: f32, speed: f32, turn: f64) -> f32 {
    (time as f64 * speed as f64).rem_euclid(turn) as f32
}

// ---- the sea --------------------------------------------------------------

/// How the sea looks and moves.
#[derive(Clone)]
struct Mood {
    base: [f32; 3],
    add: [f32; 3],
    shine: f32,
    foam: f32,
    sway: f32,
    glitter: f32,
    /// How far the glitter moves a dot: sideways and upwards.
    push: (f32, f32),
    dir: f32,
    wave: f32,
    pace: f32,
    river: f32,
    /// The bright spot on the screen: where (sideways, upwards) and how wide.
    sun: (f32, f32, f32),
}
const CALM: Mood =
    Mood { base: [0.0314, 0.0510, 0.3490], add: [0.3255, 0.3255, 1.0], shine: 0.74, foam: 0.72, sway: 0.08, glitter: 0.025, push: (4.0, 4.0), dir: 4.0, wave: 0.016, pace: 0.005, river: 1.0, sun: (0.994, 0.672, 1.86) };
const WILD: Mood =
    Mood { base: [0.0431, 0.0510, 0.1333], add: [0.0, 0.0, 1.0], shine: 0.1, foam: 0.6, sway: 0.04, glitter: 0.1, push: (2.0, 6.0), dir: 5.57, wave: 0.05, pace: 0.005, river: 0.0, sun: (0.994, 0.672, 1.86) };

/// The sun's share on the even sea: what it is in the middle of the screen.
const EVEN_SUN: f32 = 0.85;

/// The lightness of the sea is worked out on every eighth dot and spread between.
const STEP: i32 = 8;

pub struct Sea {
    noise: Vec<f32>,
    /// The same, 0 to 255.
    grain: Vec<i32>,
    /// For each dot of the wave pattern, how much every colour gains from light
    /// (calm and wild), in 1/256 of a colour step.
    gain: [Vec<[i32; 3]>; 2],
    river: Vec<f32>,
    guide: Img,
    moods: [Mood; 2],
}
impl Sea {
    /// `guide` is the map's own light map; `props` may change the colours
    /// (FFVI's two worlds, FFIV's underworld lava).
    pub fn load(far: &Path, guide: &str, props: &Value) -> Option<Sea> {
        let own = |k: &str| props.as_array().into_iter().flatten().find(|q| q["name"] == k).map(|q| &q["value"]);
        let num = |k: &str, or: f32| own(k).and_then(|v| v.as_f64()).map_or(or, |v| v as f32);
        let colour = |k: &str, or: [f32; 3]| own(k).and_then(|v| u32::from_str_radix(v.as_str()?.trim_start_matches('#'), 16).ok()).map_or(or, |c| [ch(c, 0), ch(c, 1), ch(c, 2)]);
        let moods = [CALM, WILD].map(|m| Mood {
            base: colour("ocean_surface_base_color", m.base),
            add: colour("ocean_surface_add_color", m.add),
            foam: num("ocean_whitecap_intensity", m.foam),
            sun: (num("ocean_subsolar_point_x", m.sun.0), num("ocean_subsolar_point_y", m.sun.1), num("ocean_subsolar_radius", m.sun.2)),
            ..m
        });
        let get = |n: &str, side: i32| upright(&far.join(n)).filter(|i| i.w == side && i.h == side);
        let waves = get("bg_far_sea_tex.png", 128)?;
        let gain = [&moods[0], &moods[1]].map(|m| {
            let dot = |p: &u32| std::array::from_fn(|i| ((m.add[i] * m.shine + ch(*p, i) * ch(*p, 3) * m.foam) * 255.0 * 256.0) as i32);
            waves.px.iter().map(dot).collect()
        });
        let noise = get("ef_noise07_sa.png", 128)?;
        Some(Sea {
            noise: noise.px.iter().map(|p| ch(*p, 0)).collect(),
            grain: noise.px.iter().map(|p| (p >> 16 & 255) as i32).collect(),
            gain,
            river: get("bg_far_river_tex.png", 128)?.px.iter().map(|p| ch(*p, 0) + ch(*p, 1) + ch(*p, 2)).collect(),
            guide: get(&guide.rsplit('/').next().unwrap_or("").to_lowercase(), 512)?,
            moods,
        })
    }
    /// Noise between its dots; `x`, `y` in dots.
    fn soft(&self, x: f32, y: f32) -> f32 {
        // Counted from far below, so that cutting off is rounding down.
        let (x, y) = (x + 65535.5, y + 65535.5);
        let (xi, yi) = (x as i32, y as i32);
        let (fx, fy) = (x - xi as f32, y - yi as f32);
        let n = |a: i32, b: i32| self.noise[(((yi + b) & 127) * 128 + ((xi + a) & 127)) as usize];
        (n(0, 0) * (1.0 - fx) + n(1, 0) * fx) * (1.0 - fy) + (n(0, 1) * (1.0 - fx) + n(1, 1) * fx) * fy
    }
    /// `land` tells which tiles hide the sea altogether, by their place on the
    /// screen's own net of tiles.
    pub fn draw(&self, dst: &mut Img, camx: i32, camy: i32, time: f32, rough: bool, land: &(dyn Fn(i32, i32) -> bool + Sync)) {
        self.paint(dst, camx, camy, time, rough, land, false);
    }
    /// The sea alone, even all over, for a patch that is laid again and again
    /// (the view from the air): no sun, no swell and no rivers, which would
    /// show where the patches meet.  Its pattern repeats every 128 dots.
    pub fn draw_even(&self, dst: &mut Img, camx: i32, camy: i32, time: f32, rough: bool) {
        self.paint(dst, camx, camy, time, rough, &|_, _| false, true);
    }
    #[allow(clippy::too_many_arguments)]
    fn paint(&self, dst: &mut Img, camx: i32, camy: i32, time: f32, rough: bool, land: &(dyn Fn(i32, i32) -> bool + Sync), even: bool) {
        let m = &self.moods[usize::from(rough)];
        let gain = &self.gain[usize::from(rough)];
        let (w, h) = (dst.w, dst.h);
        // The picture's top row in the sea's own upward count, which starts
        // six dots away from the land's.
        let top = 6 - camy - 1;
        // ---- light, on a coarse net that lies on the guide's dots
        let gx = (camx - 12).div_euclid(STEP);
        let gy = (top - h - 12).div_euclid(STEP);
        let (gw, gh) = ((w / STEP + 3) as usize, (h / STEP + 4) as usize);
        let turn = std::f64::consts::TAU;
        let phase = drift(time, m.pace / m.wave, turn);
        let (c, s) = (m.dir.cos(), m.dir.sin());
        let base = m.base.map(|v| (v * 255.0 * 256.0) as i32);
        let slow = drift(time, 1.0 / 20.0, 1024.0);
        let mut net = vec![(0.0f32, 0.0f32); gw * gh];
        let mut any = false;
        for j in 0..gh {
            for i in 0..gw {
                let (kx, ky) = (gx + i as i32, gy + j as i32);
                let k = self.guide.px[((ky + 2 & 511) * 512 + (kx & 511)) as usize];
                let (x, y) = ((kx * STEP + 4) as f32 / 4096.0, (ky * STEP + 20) as f32 / 4096.0);
                let wave = 0.5 + 0.5 * ((x * c + y * s) / m.wave + phase).sin();
                let river = ch(k, 1) * ch(k, 3) * m.river;
                any |= river > 0.0 && !even;
                net[j * gw + i] = if even { (0.5, 0.0) } else { (wave * (1.0 - (ch(k, 3) - 0.2) * 1.25), river) };
            }
        }
        // ---- the pattern, in strips so that every core can help
        let sway = 16.0 * drift(time, m.sway, turn).sin();
        let shift = drift(time, m.glitter * 128.0, 128.0);
        let row = |y: i32, row: &mut [u32], line: &mut [i32]| {
            let up = (top - y) as f32 + 0.5;
            // This row of noise, blended from the four dots around each place.
            let (u, v) = (camx as f32 + sway + shift, up + sway + shift - 0.5);
            let (ui, vi) = (u.floor() as i32, v.floor() as i32);
            let (uf, vf) = (((u - u.floor()) * 256.0) as i32, ((v - v.floor()) * 256.0) as i32);
            let (r0, r1) = (((vi & 127) * 128) as usize, ((vi + 1 & 127) * 128) as usize);
            for (x, l) in line.iter_mut().enumerate() {
                let k = (ui + x as i32 & 127) as usize;
                *l = self.grain[r0 + k] * (256 - vf) + self.grain[r1 + k] * vf;
            }
            let gv = (up - (gy * STEP + 12) as f32) / STEP as f32;
            let (gj, gf) = (gv as usize, gv.fract());
            let (n0, n1) = (&net[gj * gw..(gj + 1) * gw], &net[(gj + 1) * gw..(gj + 2) * gw]);
            let at = |i: usize| (n0[i].0 * (1.0 - gf) + n1[i].0 * gf, n0[i].1 * (1.0 - gf) + n1[i].1 * gf);
            let sy = 1.0 - (y as f32 + 0.5) / h as f32 - m.sun.1;
            let far = 1.0 - sy * sy / m.sun.2;
            // Places in the pattern count in 1/65536 of a dot.
            let whole = |v: f32| (v.rem_euclid(128.0) * 65536.0) as i32;
            let (su, sv) = (whole(camx as f32 + sway + 0.5), whole(up + sway));
            let (hu, hv) = ((m.push.0 * 257.0) as i32, (m.push.1 * 257.0) as i32);
            // One cell of the net after the other.
            let mut x0 = 0;
            while x0 < w {
                let i = (camx + x0 - 12).div_euclid(STEP);
                let x1 = ((i + 1) * STEP + 12 - camx).min(w);
                if land((camx + x0).div_euclid(16), (camy + y).div_euclid(16)) && land((camx + x1 - 1).div_euclid(16), (camy + y).div_euclid(16)) {
                    x0 = x1;
                    continue;
                }
                let cell = (i - gx) as usize;
                let (a, b) = (at(cell), at(cell + 1));
                for x in x0..x1 {
                    let part = ((camx + x - 12 - i * STEP) as f32 + 0.5) / STEP as f32;
                    let sx = (x as f32 + 0.5) / w as f32 - m.sun.0;
                    let sun = if even { EVEN_SUN } else { far - sx * sx / m.sun.2 };
                    let n = (line[x as usize] * (256 - uf) + line[x as usize + 1] * uf >> 8) - 32640;
                    let tx = su.wrapping_add(x << 16).wrapping_sub(n * hu >> 8) >> 16 & 127;
                    let ty = sv.wrapping_sub(n * hv >> 8) >> 16 & 127;
                    let g = &gain[(ty << 7 | tx) as usize];
                    // Never darker than the sea's own ground colour (the
                    // ruined world's far corners).
                    let lum = ((a.0 + (b.0 - a.0) * part + sun).max(0.0) * 256.0) as i32;
                    let mut o = [0, 1, 2].map(|i| (base[i] + (g[i] * lum >> 8) >> 8).clamp(0, 255));
                    if any && (a.1 > 0.0 || b.1 > 0.0) {
                        // Rivers have a pattern and a glitter of their own.
                        let wet = a.1 + (b.1 - a.1) * part;
                        let (px, py) = ((camx + x) as f32 + 0.5, up);
                        let n1 = self.soft(0.25 * (px - 256.0 * slow), 0.25 * (py + 256.0 * slow));
                        let n2 = self.soft(2.0 * (px + 32.0 * slow), 2.0 * (py - 32.0 * slow));
                        let g = (n1 * n2 - 0.25).max(0.0) * 4.0;
                        let sum = self.river[((top - y & 127) * 128 + (camx + x & 127)) as usize];
                        let foam = g * (sum / 3.0 * g - sum / 6.0) + sum / 6.0;
                        let lit = 4.0 * sun;
                        let c = [0.2266 * 0.19 * lit, 0.2266 * 0.19 * lit + 0.147, 0.582 * 0.19 * lit + 0.392];
                        for i in 0..3 {
                            let r = ((c[i] + foam * lit).clamp(0.0, 1.0) * 255.0) as i32;
                            o[i] += ((r - o[i]) as f32 * wet) as i32;
                        }
                    }
                    row[x as usize] = 0xff000000 | (o[0] as u32) << 16 | (o[1] as u32) << 8 | o[2] as u32;
                }
                x0 = x1;
            }
        };
        strips(&mut dst.px, w as usize, |y0, part| {
            let mut line = vec![0i32; w as usize + 1];
            for (j, r) in part.chunks_mut(w as usize).enumerate() {
                row(y0 + j as i32, r, &mut line);
            }
        });
    }
}

// ---- towns and caves ------------------------------------------------------

/// How one map's water looks; the map's own file changes some of these.
#[derive(Clone)]
pub struct Look {
    speed: f32,
    aspect: f32,
    bend: f32,
    scroll: (f32, f32),
    scale: f32,
    cut: f32,
    glint: f32,
    mirror: f32,
    /// The water's own colour in place of the pattern's.
    own: Option<[f32; 3]>,
    /// How much of the water shows at all (`_WaterColor`'s alpha).
    part: f32,
    /// What is left of the ground's colour and light under water.
    colour: f32,
    light: f32,
    /// Falling water: how fast and far the ground trembles, how fast its
    /// streaks run and how long they are.
    fall: [f32; 4],
    blend: f32,
    pat_speed: f32,
    pat_scale: f32,
    pat: f32,
    pat_colour: [f32; 3],
}
impl Look {
    /// Reads the settings of a map's water; the lowest layer can have its own.
    pub fn read(props: &Value, bottom: bool, game: u8) -> Look {
        let all: HashMap<&str, &Value> = props.as_array().into_iter().flatten().filter_map(|q| Some((q["name"].as_str()?, &q["value"]))).collect();
        let f = |k: &str, or: f32| all.get(k).and_then(|v| v.as_f64()).map_or(or, |v| v as f32);
        let colour = |k: &str| {
            let low = format!("bottom_{k}");
            let v = all.get(low.as_str()).filter(|_| bottom).or(all.get(k))?.as_str()?;
            let n = u32::from_str_radix(v.trim_start_matches('#'), 16).ok()?;
            Some([ch(n, 0), ch(n, 1), ch(n, 2)])
        };
        // The later shader darkens the ground first; its defaults per game
        // are those of MapWaterLayerProperty's constructor. I, II and IV
        // have the older shader without this step.
        let (grey, dim) = if matches!(game, 3 | 6) { (0.78, 0.45) } else { (1.0, 1.0) };
        let own = all.get("use_custom_water_color").and_then(|v| v.as_bool()).unwrap_or(false);
        Look {
            speed: f("noise_speed", 0.05),
            aspect: f("noise_aspect_ratio", 0.1),
            bend: f("noise_magnification", 1.0),
            scroll: (f("normal_map_scroll_speed_x", -0.01), f("normal_map_scroll_speed_y", 0.01)),
            scale: f("normal_map_speed_scale", 2.0),
            cut: f("highlight_cutoff_threshold", 1.235),
            glint: f("highlight_intensity", 25.0),
            mirror: f("reflection_intensity", 0.25),
            own: own.then(|| colour("custom_water_color").unwrap_or([0.01, 0.02, 0.2])),
            part: 1.0,
            colour: f("base_color_saturation", grey),
            light: f("base_color_brightness", dim),
            fall: [f("falling_fluctuation_speed", 0.4), f("falling_fluctuation_height", 4.0), f("falling_speed", 0.04), f("falling_splash_length", 0.16)],
            blend: f("water_blend_ratio", 0.2),
            pat_speed: f("condensing_pattern_speed", 1.0),
            pat_scale: f("condensing_pattern_scale", 4.0),
            pat: f("condensing_pattern_intensity", 0.05),
            pat_colour: colour("condensing_pattern_color").unwrap_or([1.0; 3]),
        }
    }
}

impl Look {
    /// One of the settings the command Water names (colours 0 to 255).
    pub fn set(&mut self, name: &str, v: f32) {
        let mut colour = |i: usize| self.own.get_or_insert([0.0; 3])[i] = v / 255.0;
        match name {
            "_WaterColor:R" => colour(0),
            "_WaterColor:G" => colour(1),
            "_WaterColor:B" => colour(2),
            "_WaterColor:A" => self.part = v / 255.0,
            "_HighlightIntensity" => self.glint = v,
            "_FluctuationMagnification" => self.bend = v,
            "_CondensingPatternIntensity" => self.pat = v,
            _ => {}
        }
    }
}

/// The four pictures the water of towns and caves is made from.
pub struct Pool {
    noise: Vec<f32>,
    /// Light of the small and large ripples; the large ones' green on its own.
    small: Vec<f32>,
    large: Vec<(f32, f32)>,
    pattern: Vec<[f32; 4]>,
}
/// One tile with water on it: the water's tile and the ground's.
pub struct Wet {
    pub x: i32,
    pub y: i32,
    pub mask: (i32, i32),
    pub ground: (i32, i32),
}
impl Pool {
    pub fn load(dir: &Path) -> Option<Pool> {
        let get = |n: &str| upright(&dir.join(n)).filter(|i| i.w == 128 && i.h == 128);
        let light = |p: &u32| (ch(*p, 0) + ch(*p, 1) + ch(*p, 2)) * 0.19245;
        Some(Pool {
            noise: get("water_fluctuation_noise.png")?.px.iter().map(|p| ch(*p, 0) - 0.5).collect(),
            small: get("water_normal_small.png")?.px.iter().map(light).collect(),
            large: get("water_normal_large.png")?.px.iter().map(|p| (light(p), ch(*p, 1))).collect(),
            pattern: get("water_condensing_pattern.png")?.px.iter().map(|p| std::array::from_fn(|i| ch(*p, i))).collect(),
        })
    }
    /// Draws the water of one layer.  `wet` lists its tiles in view.
    pub fn draw(&self, dst: &mut Img, sheet: &Img, l: &Look, wet: &[Wet], apart: Option<&[(i32, i32, (i32, i32))]>, cam: (i32, i32), time: f32) {
        let (w, h) = (dst.w, dst.h);
        // What the water's tiles say about every dot: whether there is water
        // (alpha), how open to the sky it is (blue), where it falls (green)
        // and where there is none after all (red).
        let mut mask = vec![0u32; (w * h) as usize];
        let mut dry = false;
        let span = |at: i32, max: i32| (at.max(0)..(at + 16).min(max)).map(move |v| (v, v - at));
        // The water's tiles stand on their ground's, unless told apart.
        let own: Vec<(i32, i32, (i32, i32))>;
        let masks = match apart {
            Some(m) => m,
            None => {
                own = wet.iter().map(|t| (t.x, t.y, t.mask)).collect();
                &own
            }
        };
        for &(tx, ty, at) in masks {
            for (y, sy) in span(ty, h) {
                for (x, sx) in span(tx, w) {
                    let p = sheet.px[((at.1 + sy) * sheet.w + at.0 + sx) as usize];
                    if p >> 24 > 0 {
                        mask[(y * w + x) as usize] = p;
                        dry |= p >> 16 & 255 > 0;
                    }
                }
            }
        }
        let sky = |x: f32, y: f32| {
            let (x, y) = ((low(x) - 65536).clamp(0, w - 1), (low(y) - 65536).clamp(0, h - 1));
            ch(mask[(y * w + x) as usize], 2)
        };
        // Red, smoothed between dots: the water's edge beside it is soft.
        let red = |x: f32, y: f32| {
            let (x, y) = (x - 0.5, y - 0.5);
            let (x0, y0) = (x.floor(), y.floor());
            let (fx, fy) = (x - x0, y - y0);
            let at = |i: i32, j: i32| ch(mask[((y0 as i32 + j).clamp(0, h - 1) * w + (x0 as i32 + i).clamp(0, w - 1)) as usize], 0);
            (at(0, 0) * (1.0 - fx) + at(1, 0) * fx) * (1.0 - fy) + (at(0, 1) * (1.0 - fx) + at(1, 1) * fx) * fy
        };
        let t3 = time * 3.0;
        // Whole-picture shifts of the noise this frame.
        let by = |v: f32| drift(t3, v * 128.0, 1024.0).floor() as i32;
        let (kx, ky) = (by(l.speed * l.aspect), by(l.speed));
        let noise = |x: i32, y: i32| self.noise[((y & 127) * 128 + (x & 127)) as usize];
        let (rx, ry) = (drift(t3, l.scroll.0 * 128.0, 1024.0), drift(t3, l.scroll.1 * 128.0, 1024.0));
        let (qx, qy) = (drift(t3, l.scroll.0 * l.scale * 128.0, 1024.0), drift(t3, l.scroll.1 * l.scale * 128.0, 1024.0));
        let pick = |x: f32, y: f32| ((low(y) & 127) * 128 + (low(x) & 127)) as usize;
        let (tiny_x, tiny_y) = (128.0 / sheet.w as f32, 128.0 / sheet.h as f32);
        let (view_x, view_y) = (w as f32 / sheet.w as f32, h as f32 / sheet.h as f32);
        let lead = l.bend * l.pat_speed;
        let (fall, sway, run) = (drift(t3, l.fall[0] * 128.0 * 32.0, 1024.0), drift(t3, l.fall[0] * 128.0, 1024.0), drift(t3, l.fall[2] * 128.0 * 8.0, 1024.0));
        let few = wet.len() < 24;
        let job = |y0: i32, part: &mut [u32]| {
            let y1 = y0 + part.len() as i32 / w;
            for (t, y, sy) in wet.iter().flat_map(|t| span(t.y, h).map(move |(y, sy)| (t, y, sy))).filter(|r| r.1 >= y0 && r.1 < y1) {
                let wy = -(y + cam.1) - 1;
                for (x, sx) in span(t.x, w) {
                    let sign = mask[(y * w + x) as usize];
                    let bed = sheet.px[((t.ground.1 + sy) * sheet.w + t.ground.0 + sx) as usize];
                    if sign >> 24 == 0 || sign >> 16 & 255 > 0 || bed >> 24 < 255 {
                        continue;
                    }
                    let wx = x + cam.0;
                    let dy = noise(wx - kx, wy - ky) * l.bend;
                    let dx = noise(wx + kx, wy + ky) * l.bend;
                    // The ground, bent by the water but never beyond its own tile.
                    let gx = (sx as f32 + 0.5 + 3.0 * dx).clamp(0.0, 15.0);
                    let gy = (15.5 - sy as f32 + dy).clamp(0.0, 15.0);
                    let (ix, iy) = ((gx + 0.5) as i32, (gy + 0.5) as i32);
                    let (fx, fy) = (gx - ix as f32 + 0.5, gy - iy as f32 + 0.5);
                    let g = |a: i32, b: i32| sheet.px[((t.ground.1 + 15 - b.clamp(0, 15)) * sheet.w + t.ground.0 + a.clamp(0, 15)) as usize];
                    let four = [(g(ix - 1, iy - 1), (1.0 - fx) * (1.0 - fy)), (g(ix, iy - 1), fx * (1.0 - fy)), (g(ix - 1, iy), (1.0 - fx) * fy), (g(ix, iy), fx * fy)];
                    let mut c = [0.0f32; 3];
                    for (p, k) in four {
                        for (i, c) in c.iter_mut().enumerate() {
                            *c += (p >> (16 - 8 * i) & 255) as f32 * k / 255.0;
                        }
                    }
                    let mean = (c[0] + c[1] + c[2]) / 3.0;
                    let c = c.map(|v| (mean + (v - mean) * l.colour) * l.light);
                    let (px, py) = (wx as f32 + 0.5, wy as f32 + 0.5);
                    // Colour of the water and its web of light.
                    let pat = &self.pattern[pick((px + dx * tiny_x * lead) * l.pat_scale, (py + dy * tiny_y * lead) * l.pat_scale)];
                    let tone = l.own.unwrap_or([pat[0], pat[1], pat[2]]);
                    let k = ch(sign, 3) * l.blend;
                    let web = noise(wx, wy).max(0.0) * 2.0 * pat[3] * l.pat;
                    // Ripples: the sky mirrored in them and bright glints.
                    let (qpx, qpy) = (px + dx * tiny_x, py + dy * tiny_y);
                    let big = self.large[pick(2.0 * (qpx - qx), 2.0 * (qpy - qy))];
                    let open = (sky(x as f32 + 0.5 + 1.5 * dx * view_x, y as f32 + 0.5 - (3.0 * dy * view_y).max(0.0)) - 0.75).max(0.0) * 4.0 * l.mirror;
                    let (hx, hy) = (qpx + rx, qpy + ry);
                    let mut more = 0.8 * open * big.1;
                    if l.glint > 0.0 {
                        let sum = big.0 + self.small[pick(8.0 * hx, 8.0 * hy)] + self.large[pick((hx + 64.0) * 0.5, (hy + 64.0) * 0.5)].0;
                        let hit = (sum - l.cut).clamp(0.0, 1.0);
                        if hit > 0.0 {
                            more += hit * l.glint * sky(x as f32 + 0.5, y as f32 + 0.5 - 3.0 * dy * view_y);
                        }
                    }
                    let mut o: [f32; 3] = std::array::from_fn(|i| c[i] + (tone[i] - c[i]) * k + l.pat_colour[i] * web + more);
                    // Falling water: the ground trembles up and down in its
                    // tile and streaks of light run down it.
                    let green = ch(sign, 1);
                    if green > 0.0 {
                        let a = noise(low(px * 32.0) - 65536, low(py * 32.0 + fall) - 65536);
                        let b = noise(low(px + sway) - 65536, wy);
                        let up = (15.5 - sy as f32 + 2.0 * a * l.fall[1]).clamp(0.0, 15.0) as i32;
                        let (gx, gy) = (t.ground.0 + sx, t.ground.1 + 15 - up);
                        let bed = sheet.px[(gy * sheet.w + gx) as usize];
                        let n = noise(low((px + 2.0 * b * tiny_x) * 8.0) - 65536, low(run + py * l.fall[3] * 8.0) - 65536) + 0.5;
                        let pat = &self.pattern[pick((gx as f32 + 0.5) * tiny_x, (sheet.h as f32 - gy as f32 - 0.5) * tiny_y)];
                        let tone = l.own.unwrap_or([pat[0], pat[1], pat[2]]);
                        let k = if l.own.is_some() { l.blend } else { l.blend * noise(wx, wy).max(0.0) * 2.0 * pat[3] * l.pat };
                        let f = (n - 0.6).max(0.0);
                        for i in 0..3 {
                            let bed = ch(bed, i);
                            let base = bed + (tone[i] - bed) * k;
                            let v = if l.own.is_some() { base + (f * l.pat_colour[i] * k * 8.0 + n - 0.6).max(0.0) } else { base + (tone[i] - base) * 0.2 + f * 2.0 };
                            o[i] += (v - o[i]) * green;
                        }
                    }
                    let much = if dry { l.part * (1.0 - red(x as f32 + 0.5, y as f32 + 0.5 - 3.0 * dy * view_y)) } else { l.part };
                    let o: [u32; 3] = std::array::from_fn(|i| {
                        let bed = ch(bed, i);
                        ((bed + (o[i].clamp(0.0, 1.0) - bed) * much) * 255.0) as u32
                    });
                    part[((y - y0) * w + x) as usize] = 0xff000000 | o[0] << 16 | o[1] << 8 | o[2];
                }
            }
        };
        if few {
            job(0, &mut dst.px);
        } else {
            strips(&mut dst.px, w as usize, &job);
        }
    }
}
