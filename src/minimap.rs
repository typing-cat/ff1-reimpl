//! The paper map of towns and caves: the place itself, shrunk and tinted like
//! an old drawing, on the game's own sheet of paper with its own signs.
use crate::gfx::{Img, Opt, O};
use crate::map::Map;
use std::collections::HashMap;
use std::path::Path;

/// The most dots of a place the small map shows across (MECHANICS.md, "Screen").
const REACH: i32 = 544;
/// Its size on the screen, half of the original's 272.
const SIDE: i32 = 136;
/// The large view: the sheet, and how many dots of it stay free of the map.
const SHEET: (i32, i32) = (600, 400);
const RIM: i32 = 30;
/// How many dots a small place takes to fade out at its edges.
const SOFT: i32 = 10;
/// Ink and paper; paper is brighter than white can show.
const DARK: [f32; 3] = [0.235_294, 0.141_176, 0.098_039];
const PALE: [f32; 3] = [1.311_606, 1.119_329, 0.817_179];

/// The sheet of paper with its frame, and the signs that go on it.
pub struct Paper {
    edge: Img,
    sheet: Img,
    /// Where the map may show (0-255); the paper covers the rest.
    mask: Vec<u8>,
    w: i32,
    h: i32,
}
pub struct Signs(HashMap<&'static str, Img>);

/// A place drawn on paper, `scale` dots for each of its own.
pub struct Chart {
    img: Img,
    scale: f32,
    wrap: bool,
}

const SIGNS: [(&str, i32); 9] = [("map1", 7), ("map2", 8), ("map3", 6), ("map4", 9), ("map5", 10), ("map6", 11), ("exit", 3), ("stairs", 2), ("bar", 4)];
fn file(sign: &str) -> &'static str {
    match sign {
        "map1" => "ui_ff1_minimapicon03",
        "map2" => "ui_ff1_minimapicon04",
        "map3" => "ui_ff1_minimapicon02",
        "map4" => "ui_ff1_minimapicon05",
        "map5" => "ui_ff1_minimapicon06",
        "map6" => "ui_ff1_minimapicon01",
        "exit" => "ui_common_minimapicon02",
        "stairs" => "ui_common_minimapicon03",
        "bar" => "ui_common_minimapicon01",
        _ => "ui_common_worldmapicon01",
    }
}

impl Signs {
    pub fn load(dir: &Path) -> Signs {
        let names = SIGNS.iter().map(|s| s.0).chain(["party"]);
        Signs(names.filter_map(|n| Some((n, Img::load(&dir.join(format!("{}.png", file(n))))?))).collect())
    }
}

impl Paper {
    /// The small sheet in the corner.
    pub fn small(dir: &Path) -> Option<Paper> {
        let get = |n: &str, s: i32| Some(Img::load(&dir.join(format!("ui_common_minimap{n}.png")))?.scaled(s, s));
        let mask = get("mask01", SIDE)?;
        Some(Paper { edge: get("frame02", SIDE + 5)?, sheet: get("frame01", SIDE)?, mask: light(&mask), w: SIDE, h: SIDE })
    }
    /// The large one, made narrower by taking out its middle.
    pub fn large(dir: &Path) -> Option<Paper> {
        let get = |n: &str| {
            let p = Img::load(&dir.join(format!("ui_common_minimap{n}.png")))?;
            let p = p.scaled(p.w / 2, p.h / 2);
            let (w, h) = SHEET;
            let (hw, hh) = (w / 2, h / 2);
            let mut o = Img::new(w, h);
            for (sx, dx) in [(0, 0), (p.w - hw, hw)] {
                for (sy, dy) in [(0, 0), (p.h - hh, hh)] {
                    for y in 0..hh {
                        let (a, b) = (((sy + y) * p.w + sx) as usize, ((dy + y) * w + dx) as usize);
                        o.px[b..b + hw as usize].copy_from_slice(&p.px[a..a + hw as usize]);
                    }
                }
            }
            Some(o)
        };
        Some(Paper { edge: Img::new(0, 0), sheet: get("frame03")?, mask: light(&get("mask02")?), w: SHEET.0, h: SHEET.1 })
    }
}
impl Paper {
    pub fn side(&self) -> i32 {
        self.w
    }
}
fn light(m: &Img) -> Vec<u8> {
    m.px.iter().map(|c| (c >> 16) as u8).collect()
}

impl Chart {
    /// For the corner: at most `REACH` dots across, less in small places.
    pub fn small(m: &Map) -> Chart {
        let side = (m.range.2.max(m.range.3) * 16).clamp(SIDE * 2, REACH);
        Chart::new(m, SIDE as f32 / side as f32)
    }
    /// For the large view: all of the place.
    pub fn whole(m: &Map) -> Chart {
        let (w, h) = ((m.range.2 * 16) as f32, (m.range.3 * 16) as f32);
        Chart::new(m, ((SHEET.0 - 2 * RIM) as f32 / w).min((SHEET.1 - 2 * RIM) as f32 / h).min(1.0))
    }
    fn new(m: &Map, scale: f32) -> Chart {
        let (left, up, mw, mh) = (m.range.0 * 16, m.range.1 * 16, m.range.2 * 16, m.range.3 * 16);
        let (w, h) = (((mw as f32 * scale) as i32).max(1), ((mh as f32 * scale) as i32).max(1));
        let cut = |k: i32, all: i32, n: i32| (k as i64 * all as i64 / n as i64) as i32;
        let mut o = Img::new(w, h);
        // A few rows at a time, so that no picture of the whole place is needed.
        const ROWS: i32 = 16;
        for top in (0..h).step_by(ROWS as usize) {
            let end = (top + ROWS).min(h);
            let y0 = cut(top, mh, h);
            let mut band = Img::new(mw, cut(end, mh, h) - y0);
            band.clear(0xff000000);
            for l in 0..4 {
                m.draw_layer(&mut band, l, left, up + y0, 0, &|_, _| -1);
            }
            for y in top..end {
                let (a, b) = (cut(y, mh, h) - y0, cut(y + 1, mh, h) - y0);
                for x in 0..w {
                    let (l, r) = (cut(x, mw, w), cut(x + 1, mw, w));
                    let mut sum = 0u32;
                    for yy in a..b {
                        let row = (yy * mw) as usize;
                        for c in &band.px[row + l as usize..row + r as usize] {
                            sum += (c >> 16 & 255) * 299 + (c >> 8 & 255) * 587 + (c & 255) * 114;
                        }
                    }
                    let k = sum as f32 / (((b - a) * (r - l)).max(1) as f32 * 255_000.0);
                    o.px[(y * w + x) as usize] = ink(k);
                }
            }
        }
        Chart { img: o, scale, wrap: m.wrap }
    }
    /// The part of the chart left and above of the sheet's corner when `at`
    /// (in dots of the place) is in the middle; it stops at the edges.
    fn corner(&self, p: &Paper, at: (f32, f32)) -> (i32, i32) {
        let f = |at: f32, len: i32, view: i32| {
            let c = (at * self.scale).round() as i32 - view / 2;
            if self.wrap {
                c
            } else if len <= view {
                (len - view) / 2
            } else {
                c.clamp(0, len - view)
            }
        };
        (f(at.0, self.img.w, p.w), f(at.1, self.img.h, p.h))
    }
    /// Puts paper, chart, signs and the party on the screen at `x`, `y`.
    pub fn show(&self, d: &mut Img, p: &Paper, signs: &Signs, m: &Map, (x, y): (i32, i32), at: (f32, f32), dir: Option<u8>) {
        // Places on the chart count from the corner of the map's own part.
        let (left, up) = ((m.range.0 * 16) as f32, (m.range.1 * 16) as f32);
        let at = (at.0 - left, at.1 - up);
        let (cx, cy) = self.corner(p, at);
        d.blit(&p.edge, x - (p.edge.w - p.w) / 2, y - (p.edge.h - p.h) / 2);
        d.blit(&p.sheet, x, y);
        let mut veil = p.sheet.clone();
        for sy in 0..p.h {
            for sx in 0..p.w {
                let i = (sy * p.w + sx) as usize;
                let mut a = p.mask[i] as u32;
                // The paper once more, only where the map ends.
                let q = &mut veil.px[i];
                *q = *q & 0xffffff | ((*q >> 24) * (255 - a) / 255) << 24;
                let (mut u, mut v) = (cx + sx, cy + sy);
                if self.wrap {
                    (u, v) = (u.rem_euclid(self.img.w), v.rem_euclid(self.img.h));
                } else {
                    // A place smaller than the sheet fades into the paper.
                    let f = |u: i32, len: i32, view: i32| if len < view { (u + 1).min(len - u).clamp(0, SOFT) as u32 } else { SOFT as u32 };
                    a = a * f(u, self.img.w, p.w) * f(v, self.img.h, p.h) / (SOFT * SOFT) as u32;
                }
                let (px, py) = (x + sx + d.ox, y + sy);
                if a == 0 || px < 0 || py < 0 || px >= d.w || py >= d.h {
                    continue;
                }
                let c = self.img.px[(v * self.img.w + u) as usize];
                let t = &mut d.px[(py * d.w + px) as usize];
                let f = |s: u32| ((*t >> s & 255) * (255 - a) + (c >> s & 255) * a) / 255 << s;
                *t = 0xff000000 | f(16) | f(8) | f(0);
            }
        }
        let place = |wx: f32, wy: f32| {
            let f = |w: f32, c: i32, len: i32, view: i32| {
                let k = (w * self.scale).round() as i32 - c;
                if self.wrap { (k + (len - view) / 2).rem_euclid(len) - (len - view) / 2 } else { k }
            };
            (f(wx, cx, self.img.w, p.w), f(wy, cy, self.img.h, p.h))
        };
        let mut put = |i: &Img, (kx, ky): (i32, i32)| {
            if (0..p.w).contains(&kx) && (0..p.h).contains(&ky) {
                // Signs near the rim are cut off with the map.
                let (l, t) = ((kx - i.w / 2).max(0), (ky - i.h / 2).max(0));
                let (r, b) = ((kx - i.w / 2 + i.w).min(p.w), (ky - i.h / 2 + i.h).min(p.h));
                d.part(i, l - (kx - i.w / 2), t - (ky - i.h / 2), r - l, b - t, x + l, y + t, O);
            }
        };
        for o in m.objs.iter().filter(|o| o.kind() == 18) {
            let kind = o.i("minimap_icon_type");
            if let Some(i) = SIGNS.iter().find(|s| s.1 == kind).and_then(|s| signs.0.get(s.0)) {
                put(i, place((o.x * 16 + 8) as f32 - left, (o.y * 16 + 8) as f32 - up));
            }
        }
        if let (Some(i), Some(dir)) = (signs.0.get("party"), dir) {
            put(&turned(i, dir), place(at.0, at.1));
        }
        d.part(&veil, 0, 0, p.w, p.h, x, y, Opt { ..O });
    }
}
fn ink(k: f32) -> u32 {
    let f = |i: usize| ((DARK[i] + (PALE[i] - DARK[i]) * k).min(1.0) * 255.0 + 0.5) as u32;
    0xff000000 | f(0) << 16 | f(1) << 8 | f(2)
}
/// The arrow points down in its picture; 0 up, 1 right, 2 down, 3 left.
fn turned(s: &Img, dir: u8) -> Img {
    let mut o = s.clone();
    let n = s.w;
    for y in 0..n {
        for x in 0..n {
            let (u, v) = match dir {
                0 => (n - 1 - x, n - 1 - y),
                1 => (n - 1 - y, x),
                3 => (y, n - 1 - x),
                _ => (x, y),
            };
            o.px[(y * n + x) as usize] = s.px[(v * n + u) as usize];
        }
    }
    o
}
