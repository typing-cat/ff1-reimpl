//! The view from the air: the world map seen from a tilted camera, the ground
//! bending away to a horizon under a sky, as in the opening of FINAL FANTASY IV.
//! The original lays the map on a bent mesh and films it in 3D.  Here the same
//! is worked out once for every screen row: a ray from the camera meets a
//! ground that curves down away from the camera's point (a cylinder), which
//! gives the map line and size for that row.  The numbers were fitted to
//! screenshots of the original's opening (reference/screenshots/ff4): the
//! airships' shadows at 0, 1 and 2 tiles behind the camera's point lie on rows
//! 121, 139 and 160 and spread 24 and 49.5 dots, and the sky meets the ground
//! on row 23 (of 240).
use crate::gfx::Img;
use crate::map::Map;
use std::path::Path;
use std::sync::OnceLock;

/// The camera looks down this many degrees at its point, which sits in the
/// middle of the screen, from this far off (map dots); the screen's focal
/// length in rows; how sharply the ground bends away (radius, map dots).
const PITCH: f32 = 51.4;
const DISTANCE: f32 = 176.5;
const FOCAL: f32 = 245.4;
const BEND: f32 = 455.5;
/// Row of the camera's point.
const MIDDLE: f32 = 120.0;
/// Rows above this are sky.
pub const HORIZON: i32 = 23;
/// Flyers (airships of a scene) float this many dots above their shadows and
/// show so large, both times the size of the ground beneath them.
pub const FLIGHT: f32 = 39.0;
pub const FLYER_SIZE: f32 = 0.74;
/// Further than this many dots in a row the ground shows each tile's average.
const COARSE: f32 = 4.0;
/// The cloud strip sits a row above the top, one row per row, and is widened
/// this much; it drifts so many dots a second.
const SKY_TOP: i32 = -1;
const SKY_WIDE: f32 = 1.25;
const SKY_DRIFT: f32 = 3.0;
/// Rows of the sky's haze picture per screen row (it lightens towards the
/// horizon), and of the ground's haze picture.
const SKY_FOG_PACE: i32 = 8;
const FOG_PACE: f32 = 3.5;
/// The same for FFVI's sky: 8 heights of 256 rows over a sheet of 282 dots.
const HAZE_PACE: f32 = 7.26;
/// FFVI's march: camera pitch, distance, point row and first ground row; the
/// skybox picture's row on the horizon and its dots per screen dot.
const MARCH_PITCH: f32 = 50.0;
const MARCH_DISTANCE: f32 = 138.0;
/// The walkers show smaller than the ground beneath them (the original's
/// armors stand 42 dots tall yet two tiles apart lie 60 dots apart).
pub const MARCH_SIZE: f32 = 0.74;
const MARCH_MIDDLE: f32 = 154.0;
/// Its haze thins within a few rows of the horizon.
const MARCH_FOG_PACE: f32 = 14.0;
const MARCH_HORIZON: i32 = 80;
const BACKDROP_ROW: i32 = 192;
const BACKDROP_SCALE: f32 = 1.8;
/// Size of the laid sea patch; the sea's pattern repeats every 128 dots.
const SEA: i32 = 256;

/// The capital's picture: where it starts and how it moves a second; the
/// same for the searchlights before it (logged in the original).
pub const CAPITAL: (f32, f32) = (-0.1016, -0.01373);
pub const LIGHTS: (f32, f32) = (0.2227, -0.00686);
/// The sky and haze pictures of one world map.
#[derive(Clone)]
pub struct Sky {
    clouds: Img,
    sky_fog: Img,
    fog: Img,
    /// A whole picture behind the ground (FFVI's march on Narshe), not a strip of clouds.
    backdrop: bool,
    /// The clouds are one picture that scrolls up as a flight nears it
    /// (FFVI's imperial capital): how far, in heights of the picture.
    pub risen: Option<f32>,
}
impl Sky {
    /// The lit capital under a black sky.
    pub fn capital(sky: &Path) -> Option<Sky> {
        let get = |n: &str| Img::load(&sky.join(n));
        Some(Sky { clouds: get("castle_town.png")?, sky_fog: get("bird_view_skyfog_black.png")?, fog: get("bird_view_fogtex_black.png")?, backdrop: false, risen: Some(CAPITAL.0) })
    }
    /// The ground's haze at a height of its picture (0 near, 1 far).
    pub fn haze(&self, v: f32) -> u32 {
        let y = (((1.0 - v) * self.fog.h as f32) as i32).clamp(0, self.fog.h - 1);
        self.fog.px[(y * self.fog.w) as usize]
    }
    /// FFVI's sky, so many rows above (negative) the horizon and dots right of
    /// the middle.
    /// The clouds stay put, a dot for a dot, whichever way the ship turns.
    pub fn above(&self, x: f32, row: i32) -> u32 {
        let (cw, ch) = (self.clouds.w, self.clouds.h);
        if let Some(v) = self.risen {
            // A sheet 472 by 266 dots whose top is the picture's top row; the
            // horizon is on row 95 there.
            let u = 0.0104 + 0.9792 * (x / 472.4 + 0.5);
            let v = v + 1.1016 * (1.0 - (row as f32 + 95.5) / 265.7);
            let sx = ((u * cw as f32) as i32).clamp(0, cw - 1);
            let sy = (((1.0 - v) * ch as f32) as i32).clamp(0, ch - 1);
            return self.clouds.px[(sy * cw + sx) as usize] | 0xff000000;
        }
        let sx = ((x + cw as f32 / 2.0).floor() as i32).rem_euclid(cw);
        let sy = (ch - 1 + row).clamp(0, ch - 1);
        let c = self.clouds.px[(sy * cw + sx) as usize];
        let fy = (self.sky_fog.h - 1 + (row as f32 * HAZE_PACE) as i32).clamp(0, self.sky_fog.h - 1);
        let fog = self.sky_fog.px[(fy * self.sky_fog.w) as usize];
        let fa = fog >> 24;
        if fa > 0 { blend(c, fog, fa + (fa >> 7)) } else { c | 0xff000000 }
    }
    /// `sky` is `gamedata/ffN/map/sky`, `map` the map's own name (Map_10010).
    pub fn load(sky: &Path, map: &str, dark: bool) -> Option<Sky> {
        let m = map.to_lowercase();
        let get = |kind: &str| {
            let tone = if dark { "dark" } else { "normal" };
            Img::load(&sky.join(format!("bird_view_{kind}_{m}_{tone}.png"))).or_else(|| Img::load(&sky.join(format!("bird_view_{kind}_{m}_normal.png"))))
        };
        // FFVI's ruined world lies in a golden haze of its own.
        let twilight = if m == "map_10020" { Img::load(&sky.join("bird_view_fogtex_twilight.png")) } else { None };
        Some(Sky { clouds: get("skybox")?, sky_fog: get("skyfog")?, fog: twilight.or_else(|| get("fogtex"))?, backdrop: false, risen: None })
    }
    /// A skybox picture of its own (`nalshe_op`) with its ground haze.
    pub fn backdrop(sky: &Path, name: &str) -> Option<Sky> {
        let fog = Img::load(&sky.join(format!("bird_view_fogtex_{name}.png")))?;
        Some(Sky { clouds: Img::load(&sky.join(format!("{name}.png")))?, sky_fog: Img::load(&sky.join("skyfogtex.png"))?, fog, backdrop: true, risen: None })
    }
}

/// How long the camera takes to tilt between the view from the air and the
/// flat map (ChangeView with its second number 1); seen in the original's
/// landing at Baron, about half a second.
pub const TILT_SECS: f32 = 0.5;

/// The camera, in map dots around its point: forward is up the map.
struct Cam {
    cos: f32,
    sin: f32,
    /// where it stands: forward (behind the point, so negative) and height
    cu: f32,
    cz: f32,
    /// how sharply the ground bends away (1 / radius)
    curve: f32,
    /// row of the camera's point
    mid: f32,
}
/// The camera tilted `tilt` of the way (0 the view from the air, 1 straight
/// down from as far as shows the map dot for dot, as the flat map does).
fn cam(tilt: f32) -> Cam {
    let e = tilt.clamp(0.0, 1.0);
    let e = e * e * (3.0 - 2.0 * e);
    let pitch = PITCH + (90.0 - PITCH) * e;
    let distance = DISTANCE + (FOCAL - DISTANCE) * e;
    let (sin, cos) = pitch.to_radians().sin_cos();
    Cam { cos, sin, cu: -distance * cos, cz: distance * sin, curve: (1.0 - e) / BEND, mid: MIDDLE }
}
/// The ground's height this far forward of the camera's point.
fn ground_z(c: &Cam, u: f32) -> f32 {
    -u * u * c.curve / 2.0
}
type Rows = [Option<(f32, f32)>; 240];
/// For each screen row: how far forward of the camera's point the ground it
/// shows lies, and how many map dots one screen dot spans across; `None` for
/// the sky.
fn rows_for(c: &Cam, far: f32) -> Rows {
    std::array::from_fn(|y| {
        let a = (c.mid - (y as f32 + 0.5)) / FOCAL;
        let (fa, fb) = (c.cos + a * c.sin, -c.sin + a * c.cos);
        // (fa t)^2 k/2 + fb t + cz + cu fa t k + cu^2 k/2 = 0, k the curve
        let qa = fa * fa * c.curve / 2.0;
        let qb = fb + c.cu * fa * c.curve;
        let qc = c.cz + c.cu * c.cu * c.curve / 2.0;
        let t = if qa.abs() < 1e-9 {
            -qc / qb
        } else {
            let d = qb * qb - 4.0 * qa * qc;
            if d < 0.0 {
                return None;
            }
            (-qb - d.sqrt()) / (2.0 * qa)
        };
        let u = c.cu + t * fa;
        // The ground ends where the view from the air shows its horizon.
        (t > 0.0 && u <= far).then(|| (u, t / FOCAL))
    })
}
/// The view from the air as fitted, its rows worked out once.
fn level() -> &'static Rows {
    static ROWS: OnceLock<Rows> = OnceLock::new();
    ROWS.get_or_init(|| {
        let mut r = rows_for(&cam(0.0), f32::MAX);
        for row in r.iter_mut().take(HORIZON as usize) {
            *row = None;
        }
        r
    })
}
/// How far the ground reaches: what the horizon row shows from the air.
fn far() -> f32 {
    level()[HORIZON as usize].map_or(f32::MAX, |r| r.0)
}

/// The camera of one picture, level or tilting.
pub struct View {
    cam: Cam,
    rows: Rows,
    /// first row of ground
    horizon: i32,
    tilt: f32,
    /// The ground repeats past the map's edges.
    pub repeat: bool,
    /// rows of the ground's haze picture per screen row
    fog_pace: f32,
}
impl View {
    pub fn new(tilt: f32) -> View {
        let c = cam(tilt);
        let rows = if tilt <= 0.0 { *level() } else { rows_for(&c, far()) };
        let horizon = rows.iter().position(|r| r.is_some()).unwrap_or(240) as i32;
        View { cam: c, rows, horizon, tilt: tilt.clamp(0.0, 1.0), repeat: false, fog_pace: FOG_PACE }
    }
    /// FFVI's march on Narshe: a lower camera behind the walkers over a
    /// flat snowfield that goes on, the skybox picture from the horizon up.
    /// Fitted by eye to the original's shots (driver, 2026-12-23): the
    /// horizon on row 50 of its 180 (80 of our 240), the camera's point on
    /// row 107 (138), the walkers about 1.3 times their size.
    pub fn march() -> View {
        let (sin, cos) = MARCH_PITCH.to_radians().sin_cos();
        let c = Cam { cos, sin, cu: -MARCH_DISTANCE * cos, cz: MARCH_DISTANCE * sin, curve: 1.0 / BEND, mid: MARCH_MIDDLE };
        let mut rows = rows_for(&c, f32::MAX);
        for row in rows.iter_mut().take(MARCH_HORIZON as usize) {
            *row = None;
        }
        View { cam: c, rows, horizon: MARCH_HORIZON, tilt: 0.0, repeat: true, fog_pace: MARCH_FOG_PACE }
    }
    /// 0 seen from the air, 1 flat.
    pub fn tilt(&self) -> f32 {
        self.tilt
    }
    /// Where a place lies on the screen, given its offset from the camera's
    /// point in map dots: screen x, y and how large the ground shows there
    /// (map dots to screen dots).  Nothing for places beyond the horizon.
    pub fn project(&self, dx: f32, dy: f32, w: i32) -> Option<(f32, f32, f32)> {
        let c = &self.cam;
        let u = -dy;
        let (ru, rz) = (u - c.cu, ground_z(c, u) - c.cz);
        let depth = ru * c.cos - rz * c.sin;
        if depth < 1.0 {
            return None;
        }
        let up = ru * c.sin + rz * c.cos;
        let y = c.mid - FOCAL * up / depth;
        // Hidden behind the bend when the row shows ground nearer than this place.
        if (0.0..240.0).contains(&y) {
            let row = self.rows[y.floor() as usize]?;
            if row.0 < u - 24.0 {
                return None;
            }
        } else if self.tilt <= 0.0 {
            return None;
        }
        let s = FOCAL / depth;
        Some((w as f32 / 2.0 + dx * s, y, s))
    }
}

#[inline]
pub fn blend(d: u32, s: u32, a: u32) -> u32 {
    let ia = 256 - a;
    let c = |k: u32| ((d >> k & 255) * ia + (s >> k & 255) * a) >> 8;
    0xff000000 | c(16) << 16 | c(8) << 8 | c(0)
}

/// Paints the whole view: sky, then the ground with its haze.  `at` is the
/// camera's point on the map in dots.
/// `open` tells which changing grounds are open, as for the flat map.
#[allow(clippy::too_many_arguments)]
pub fn paint(dst: &mut Img, v: &View, m: &Map, sky: Option<&Sky>, at: (f32, f32), ms: u32, time: f32, rough: bool, open: &(dyn Fn(i32, i32) -> i32 + Sync)) {
    let (w, h) = (dst.w, dst.h);
    // The sky goes up out of sight as the camera tilts down, and the haze thins.
    let top = v.horizon;
    let thin = 1.0 - v.tilt;
    // ---- sky
    if let Some(sk) = sky.filter(|s| s.backdrop) {
        let (cw, ch) = (sk.clouds.w, sk.clouds.h);
        let shift = time * SKY_DRIFT;
        for y in 0..top.min(h) {
            let sy = (BACKDROP_ROW - ((top - y) as f32 * BACKDROP_SCALE) as i32).clamp(0, ch - 1);
            let row = &mut dst.px[(y * w) as usize..((y + 1) * w) as usize];
            for (x, p) in row.iter_mut().enumerate() {
                let sx = ((x as f32 * BACKDROP_SCALE + shift) as i32).rem_euclid(cw);
                *p = sk.clouds.px[(sy * cw + sx) as usize] | 0xff000000;
            }
        }
    } else if let Some(sk) = sky {
        let (cw, ch) = (sk.clouds.w, sk.clouds.h);
        let shift = at.0 * 0.25 + time * SKY_DRIFT;
        for y in 0..top.min(h) {
            let sy = (y + HORIZON - top - SKY_TOP).clamp(0, ch - 1);
            // The haze lightens the sky towards the horizon.
            let fy = (sk.sky_fog.h - 1 - (top - 1 - y) * SKY_FOG_PACE).clamp(0, sk.sky_fog.h - 1);
            let fog = sk.sky_fog.px[(fy * sk.sky_fog.w) as usize];
            let fa = fog >> 24;
            let row = &mut dst.px[(y * w) as usize..((y + 1) * w) as usize];
            for (x, p) in row.iter_mut().enumerate() {
                let sx = (((x as f32 + shift) / SKY_WIDE) as i32).rem_euclid(cw);
                let c = sk.clouds.px[(sy * cw + sx) as usize];
                *p = if fa > 0 { blend(c, fog, fa + (fa >> 7)) } else { c | 0xff000000 };
            }
        }
    } else {
        dst.fill(0, 0, w, top, 0xff0070c0);
    }
    // ---- ground
    let sea = m.sea_patch(SEA, time, rough);
    let sea_mean = sea.as_ref().map_or(0xff102060, |s| {
        let mut t = [0u64; 3];
        for p in s.px.iter().step_by(7) {
            for (k, v) in t.iter_mut().enumerate() {
                *v += (p >> (16 - 8 * k) & 255) as u64;
            }
        }
        let n = s.px.len().div_ceil(7) as u64;
        0xff000000 | ((t[0] / n) as u32) << 16 | ((t[1] / n) as u32) << 8 | (t[2] / n) as u32
    });
    let table = &v.rows;
    let fog_pace = v.fog_pace;
    let (repeat, mw, mh) = (v.repeat, (m.w * 16).max(16), (m.h * 16).max(16));
    let ground = (top.clamp(0, h) * w) as usize;
    let sea = sea.as_ref();
    let line = |y: i32, row: &mut [u32]| {
        let Some((u, k)) = table.get(y as usize).copied().flatten() else {
            row.fill(sky.map_or(0xffc8e8ff, |sk| sk.fog.px[0] | 0xff000000));
            return;
        };
        // k: dots of map per screen dot in this row
        let mut wy = (at.1 - u).floor() as i32;
        if repeat {
            wy = wy.rem_euclid(mh);
        }
        let coarse = k > COARSE;
        let fog = sky.map_or(0, |sk| {
            let fy = (((y - top) as f32 * fog_pace) as i32).min(sk.fog.h - 1);
            sk.fog.px[(fy * sk.fog.w) as usize]
        });
        let fa = ((fog >> 24) as f32 * thin) as u32;
        let x0 = at.0 - k * w as f32 / 2.0;
        // Neighbouring dots mostly fall on the same tile.
        let mut last = (i32::MIN, [u16::MAX; 3]);
        for (x, p) in row.iter_mut().enumerate() {
            let mut wx = (x0 + k * (x as f32 + 0.5)).floor() as i32;
            if repeat {
                wx = wx.rem_euclid(mw);
            }
            let tx = wx >> 4;
            if tx != last.0 {
                last = (tx, m.stack(tx, wy >> 4, ms, open));
            }
            let c = match m.dot(&last.1, wx, wy, coarse) {
                Some(c) => c,
                None if coarse => sea_mean,
                None => sea.map_or(sea_mean, |s| s.px[(wy.rem_euclid(SEA) * SEA + wx.rem_euclid(SEA)) as usize]),
            };
            *p = if fa > 0 { blend(c, fog, fa + (fa >> 7)) } else { c };
        }
    };
    // In strips, so that every core can help.
    crate::water::strips(&mut dst.px[ground..], w as usize, |y0, part| {
        for (j, row) in part.chunks_mut(w as usize).enumerate() {
            line(top + y0 + j as i32, row);
        }
    });
}
