//! Software drawing. Pixels are 0xAARRGGBB.
use std::path::Path;

#[derive(Clone, Default)]
pub struct Img {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    /// Shadow colour of the lettering; 0 stands for the usual dark one.
    shadow: u32,
    /// Where the middle 640x480 (or 320x240) zone starts on a wider screen.
    /// Drawing is placed in that zone; fills and pictures that span the whole
    /// zone reach across the whole screen.
    pub ox: i32,
}

#[derive(Clone, Copy)]
pub struct Opt {
    pub flip: bool,
    /// 0..=256
    pub alpha: u32,
    pub add: bool,
    /// mix towards a colour: (rgb, 0..=256)
    pub tint: (u32, u32),
}
pub const O: Opt = Opt { flip: false, alpha: 256, add: false, tint: (0, 0) };

#[inline]
pub fn mix(d: u32, s: u32, a: u32) -> u32 {
    let ia = 256 - a;
    let rb = ((d & 0xff00ff) * ia + (s & 0xff00ff) * a) >> 8 & 0xff00ff;
    let g = ((d & 0xff00) * ia + (s & 0xff00) * a) >> 8 & 0xff00;
    0xff000000 | rb | g
}
#[inline]
fn add(d: u32, s: u32, a: u32) -> u32 {
    let f = |sh: u32| ((d >> sh & 255) + ((s >> sh & 255) * a >> 8)).min(255) << sh;
    0xff000000 | f(16) | f(8) | f(0)
}

impl Img {
    pub fn new(w: i32, h: i32) -> Img {
        Img { w, h, px: vec![0; (w * h) as usize], shadow: 0, ox: 0 }
    }
    /// Size of a picture file without reading all of it.
    pub fn size(p: &Path) -> Option<(i32, i32)> {
        let r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(crate::games::resolve(p)).ok()?)).read_info().ok()?;
        Some((r.info().width as i32, r.info().height as i32))
    }
    pub fn load(p: &Path) -> Option<Img> {
        let f = std::fs::File::open(crate::games::resolve(p)).ok()?;
        let mut d = png::Decoder::new(std::io::BufReader::new(f));
        d.set_transformations(png::Transformations::normalize_to_color8());
        let mut r = d.read_info().ok()?;
        let mut b = vec![0; r.output_buffer_size()];
        let i = r.next_frame(&mut b).ok()?;
        let n = i.color_type.samples();
        let px = b[..i.buffer_size()]
            .chunks_exact(n)
            .map(|c| {
                let (r, g, b, a) = match n {
                    1 => (c[0], c[0], c[0], 255),
                    2 => (c[0], c[0], c[0], c[1]),
                    3 => (c[0], c[1], c[2], 255),
                    _ => (c[0], c[1], c[2], c[3]),
                };
                (a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32
            })
            .collect();
        Some(Img { w: i.width as i32, h: i.height as i32, px, shadow: 0, ox: 0 })
    }
    /// Turns the picture upside down.
    pub fn flip_v(&mut self) {
        let w = self.w as usize;
        let h = self.h as usize;
        for y in 0..h / 2 {
            let (a, b) = self.px.split_at_mut((h - 1 - y) * w);
            a[y * w..(y + 1) * w].swap_with_slice(&mut b[..w]);
        }
    }
    pub fn clear(&mut self, c: u32) {
        self.px.fill(c);
    }
    /// A picture `w` wide whose middle zone is `zone` wide.
    pub fn zoned(w: i32, h: i32, zone: i32) -> Img {
        Img { ox: (w - zone).max(0) / 2, ..Img::new(w, h) }
    }
    /// The width of the middle zone.
    pub fn zone_w(&self) -> i32 {
        self.w - 2 * self.ox
    }
    /// Puts back a picture saved earlier; one of another size (the screen was
    /// resized meanwhile) is centred on black.
    pub fn restore(&mut self, from: &Img) {
        if from.w == self.w && from.h == self.h {
            self.px.copy_from_slice(&from.px);
        } else {
            self.clear(0xff000000);
            let ox = std::mem::replace(&mut self.ox, 0);
            self.part(from, 0, 0, from.w.min(self.w), from.h.min(self.h), (self.w - from.w).max(0) / 2, 0, O);
            self.ox = ox;
        }
    }
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let (x, w) = if self.ox > 0 && x <= 0 && x + w >= self.zone_w() { (0, self.w) } else { (x + self.ox, w) };
        let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + w).min(self.w), (y + h).min(self.h));
        let a = c >> 24;
        if x0 >= x1 || a == 0 {
            return;
        }
        for yy in y0..y1 {
            let row = &mut self.px[(yy * self.w + x0) as usize..(yy * self.w + x1) as usize];
            if a == 255 {
                row.fill(c);
            } else {
                let a = a + (a >> 7);
                row.iter_mut().for_each(|p| *p = mix(*p, c, a));
            }
        }
    }
    pub fn fade(&mut self, c: u32, a: f32) {
        let a = (a.clamp(0.0, 1.0) * 255.0) as u32;
        let (w, h) = (self.w, self.h);
        self.fill(0, 0, w, h, c & 0xffffff | a << 24);
    }
    /// `fade`, but only where the picture differs from `before` (what was
    /// just drawn over it).
    pub fn fade_changed(&mut self, before: &Img, c: u32, a: f32) {
        let a = (a.clamp(0.0, 1.0) * 255.0) as u32;
        let a = a + (a >> 7);
        for (p, b) in self.px.iter_mut().zip(&before.px) {
            if *p != *b {
                *p = mix(*p, c, a);
            }
        }
    }
    pub fn blit(&mut self, s: &Img, x: i32, y: i32) {
        self.part(s, 0, 0, s.w, s.h, x, y, O);
    }
    pub fn part(&mut self, s: &Img, sx: i32, sy: i32, w: i32, h: i32, x: i32, y: i32, o: Opt) {
        if sx < 0 || sy < 0 || sx + w > s.w || sy + h > s.h || o.alpha == 0 {
            return;
        }
        // A copy of the whole screen (exactly as wide) goes back where it was;
        // anything else, even wider than the screen, is placed in the zone.
        let x = if w == self.w { x } else { x + self.ox };
        let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + w).min(self.w), (y + h).min(self.h));
        if x0 >= x1 {
            return;
        }
        let plain = o.alpha >= 256 && !o.add && o.tint.1 == 0;
        for yy in y0..y1 {
            let d = &mut self.px[(yy * self.w + x0) as usize..(yy * self.w + x1) as usize];
            let r = ((sy + yy - y) * s.w + sx) as usize;
            let src = &s.px[r..r + w as usize];
            let off = (x0 - x) as usize;
            for (i, p) in d.iter_mut().enumerate() {
                let c = if o.flip { src[w as usize - 1 - off - i] } else { src[off + i] };
                let a = c >> 24;
                if a == 0 {
                    continue;
                }
                if plain && a == 255 {
                    *p = c;
                    continue;
                }
                let c = if o.tint.1 > 0 { mix(c, o.tint.0, o.tint.1) } else { c };
                let a = (a + (a >> 7)) * o.alpha >> 8;
                *p = if o.add { add(*p, c, a) } else { mix(*p, c, a) };
            }
        }
    }
    /// A piece cut out, coloured by an effect.
    pub fn dyed(&self, x: i32, y: i32, w: i32, h: i32, d: &crate::fx::Dye) -> Img {
        let mut o = Img::new(w, h);
        for k in 0..h {
            let a = ((y + k) * self.w + x) as usize;
            o.px[(k * w) as usize..((k + 1) * w) as usize].copy_from_slice(&self.px[a..a + w as usize]);
        }
        crate::fx_paint::dye(&mut o.px, d);
        o
    }
    /// Any size, nearest pixel.
    pub fn stretch(&mut self, s: &Img, sx: i32, sy: i32, sw: i32, sh: i32, x: i32, y: i32, w: i32, h: i32, o: Opt) {
        if w <= 0 || h <= 0 || sw <= 0 || sh <= 0 || sx < 0 || sy < 0 || sx + sw > s.w || sy + sh > s.h {
            return;
        }
        if w == sw && h == sh {
            return self.part(s, sx, sy, sw, sh, x, y, o);
        }
        let x = if w == self.w { x } else { x + self.ox };
        let (dx, dy) = ((sw << 16) / w, (sh << 16) / h);
        for yy in y.max(0)..(y + h).min(self.h) {
            let r = (sy + ((yy - y) * dy >> 16)) * s.w + sx;
            for xx in x.max(0)..(x + w).min(self.w) {
                let k = (xx - x) * dx >> 16;
                let c = s.px[(r + if o.flip { sw - 1 - k } else { k }) as usize];
                let a = c >> 24;
                if a == 0 {
                    continue;
                }
                let c = if o.tint.1 > 0 { mix(c, o.tint.0, o.tint.1) } else { c };
                let a = (a + (a >> 7)) * o.alpha >> 8;
                let p = &mut self.px[(yy * self.w + xx) as usize];
                *p = if a >= 256 && !o.add { c } else if o.add { add(*p, c, a) } else { mix(*p, c, a) };
            }
        }
    }
    pub fn double_to(&self, d: &mut Img) {
        let w = self.w as usize;
        for (y, row) in self.px.chunks_exact(w).enumerate() {
            let o = y * 2 * w * 2;
            let (a, b) = d.px[o..o + w * 4].split_at_mut(w * 2);
            for (q, p) in a.chunks_exact_mut(2).zip(row) {
                q[0] = *p;
                q[1] = *p;
            }
            b.copy_from_slice(a);
        }
    }
    pub fn scaled(&self, w: i32, h: i32) -> Img {
        // box average, for shrinking large pictures once at load time
        let mut o = Img::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let (x0, x1) = (x * self.w / w, ((x + 1) * self.w / w).max(x * self.w / w + 1));
                let (y0, y1) = (y * self.h / h, ((y + 1) * self.h / h).max(y * self.h / h + 1));
                let (mut r, mut g, mut b, mut a, mut n) = (0u32, 0u32, 0u32, 0u32, 0u32);
                for yy in y0..y1.min(self.h) {
                    for xx in x0..x1.min(self.w) {
                        let c = self.px[(yy * self.w + xx) as usize];
                        let q = c >> 24;
                        r += (c >> 16 & 255) * q;
                        g += (c >> 8 & 255) * q;
                        b += (c & 255) * q;
                        a += q;
                        n += 1;
                    }
                }
                if a > 0 {
                    o.px[(y * w + x) as usize] = (a / n) << 24 | (r / a) << 16 | (g / a) << 8 | b / a;
                }
            }
        }
        o
    }

    // ---- lettering (drawn for this project, 5x7 dots shown at double size;
    // the menus show them dot for dot, centred on the same line)
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        match scale() {
            MEDIUM => self.text_m(x, y + 3, s, c),
            k => self.text_s(x, y + (2 - k) * 4, s, c, k),
        }
    }
    /// The medium letters: each glyph's dots, half as far apart again, joined
    /// by one-dot strokes (about 10 dots tall for capitals).
    pub fn text_m(&mut self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            let (g, acc) = glyph(ch);
            let m = medium(&g);
            for (r, row) in m.rows.iter().enumerate() {
                for i in 0..16 {
                    if row >> i & 1 == 1 {
                        self.dot(cx + i, y + r as i32 - 1, 1, c);
                    }
                }
            }
            let up = if ch.is_uppercase() { -2 } else { 0 };
            for &(ax, ay) in accent(acc) {
                let (px, py) = (half_up(ax + (g.w as i32 - 5) / 2), half_up(ay + up));
                self.dot(cx + px, y + py, 1, c);
            }
            cx += m.w + 2;
        }
        cx - x
    }
    pub fn text_s(&mut self, x: i32, y: i32, s: &str, c: u32, k: i32) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            let (g, acc) = glyph(ch);
            for (i, col) in g.cols.iter().enumerate().take(g.w) {
                for r in 0..8 {
                    if col >> r & 1 == 1 {
                        self.dot(cx + i as i32 * k, y + r * k, k, c);
                    }
                }
            }
            let up = if ch.is_uppercase() { -2 } else { 0 };
            for &(ax, ay) in accent(acc) {
                self.dot(cx + (ax + (g.w as i32 - 5) / 2) * k, y + (ay + up) * k, k, c);
            }
            cx += (g.w as i32 + 1) * k;
        }
        cx - x
    }
    fn dot(&mut self, x: i32, y: i32, k: i32, c: u32) {
        let s = if self.shadow == 0 { 0xff101018 & (c | 0xffffff) } else { self.shadow };
        if s >> 24 != 1 {
            self.fill(x + (k + 1) / 2, y + (k + 1) / 2, k, k, s);
        }
        self.fill(x, y, k, k, c);
    }
    pub fn text_r(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.text(x - text_w(s), y, s, c);
    }
    pub fn text_c(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.text(x - text_w(s) / 2, y, s, c);
    }
    /// Medium lettering with a chosen shadow colour.
    pub fn text_m_on(&mut self, x: i32, y: i32, s: &str, c: u32, shadow: u32) -> i32 {
        let was = std::mem::replace(&mut self.shadow, shadow);
        let w = self.text_m(x, y, s, c);
        self.shadow = was;
        w
    }
    /// Lettering with a chosen shadow colour.
    pub fn text_on(&mut self, x: i32, y: i32, s: &str, c: u32, k: i32, shadow: u32) -> i32 {
        let was = std::mem::replace(&mut self.shadow, shadow);
        let w = self.text_s(x, y, s, c, k);
        self.shadow = was;
        w
    }
    /// The menu window: blue, lighter at the top, in a rounded silver frame.
    /// The colours were measured on the reference pictures.
    pub fn window(&mut self, x: i32, y: i32, w: i32, h: i32) {
        const RINGS: [u32; 5] = [0xff829191, 0xffe4efef, 0xff97a8a8, 0xff405454, 0xff202c5c];
        for i in 5..h - 5 {
            let t = (i - 5) * 256 / (h - 10).max(1);
            let c = 0xff000000 | ((64 - 58 * t / 256) as u32) << 16 | ((66 - 60 * t / 256) as u32) << 8 | (196 - 90 * t / 256) as u32;
            self.fill(x + 5, y + i, w - 10, 1, c);
        }
        for (i, c) in RINGS.into_iter().enumerate() {
            let i = i as i32;
            let q = [2, 1, 0, 0, 0][i as usize];
            self.fill(x + i + q, y + i, w - 2 * i - 2 * q, 1, c);
            self.fill(x + i + q, y + h - 1 - i, w - 2 * i - 2 * q, 1, c);
            self.fill(x + i, y + i + q, 1, h - 2 * i - 2 * q, c);
            self.fill(x + w - 1 - i, y + i + q, 1, h - 2 * i - 2 * q, c);
        }
    }
    /// The menu window with its inside partly see-through (`alpha` of 256).
    pub fn window_a(&mut self, x: i32, y: i32, w: i32, h: i32, alpha: u32) {
        const RINGS: [u32; 5] = [0xff829191, 0xffe4efef, 0xff97a8a8, 0xff405454, 0xff202c5c];
        let a = alpha.min(255) << 24;
        for i in 5..h - 5 {
            let t = (i - 5) * 256 / (h - 10).max(1);
            let c = a | ((64 - 58 * t / 256) as u32) << 16 | ((66 - 60 * t / 256) as u32) << 8 | (196 - 90 * t / 256) as u32;
            self.fill(x + 5, y + i, w - 10, 1, c);
        }
        for (i, c) in RINGS.into_iter().enumerate() {
            let i = i as i32;
            let q = [2, 1, 0, 0, 0][i as usize];
            self.fill(x + i + q, y + i, w - 2 * i - 2 * q, 1, c);
            self.fill(x + i + q, y + h - 1 - i, w - 2 * i - 2 * q, 1, c);
            self.fill(x + i, y + i + q, 1, h - 2 * i - 2 * q, c);
            self.fill(x + w - 1 - i, y + i + q, 1, h - 2 * i - 2 * q, c);
        }
    }
    /// The speaker's tab: a dark-edged blue plate with cut corners, lighter
    /// across the middle (colours from FFIV's screenshots).
    pub fn name_tab(&mut self, x: i32, y: i32, w: i32, h: i32) {
        const EDGE: u32 = 0xff0a133c;
        for r in 0..h {
            let cut = [2, 1].get(r as usize).or_else(|| [2, 1].get((h - 1 - r) as usize)).copied().unwrap_or(0);
            self.fill(x + cut, y + r, w - 2 * cut, 1, EDGE);
            if r == 0 || r == h - 1 {
                continue;
            }
            let k = r * 256 / h;
            let c = if (96..176).contains(&k) { 0xff3342b5 } else if k < 96 { 0xff1e34ab } else { 0xff2030a2 };
            let cut = cut.max(1) + 1;
            self.fill(x + cut, y + r, w - 2 * cut, 1, c);
        }
    }
    /// A thin light line with a shadow below it.
    pub fn rule(&mut self, x: i32, y: i32, w: i32) {
        self.fill(x, y, w, 1, 0xffd8dcf0);
        self.fill(x, y + 1, w, 1, 0x80000020);
    }
    /// A box to write a value in.
    pub fn slot(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.fill(x, y, w, h, 0x60000030);
        for (a, b, c, d) in [(x, y, w, 1), (x, y + h - 1, w, 1), (x, y, 1, h), (x + w - 1, y, 1, h)] {
            self.fill(a, b, c, d, 0xff5a6cc8);
        }
    }
    /// Filled triangles pointing 0 up, 1 right, 2 down, 3 left.
    pub fn tri(&mut self, cx: i32, cy: i32, r: i32, dir: u8, c: u32) {
        for i in 0..r {
            let half = i;
            match dir {
                0 => self.fill(cx - half, cy - r / 2 + i, half * 2 + 1, 1, c),
                2 => self.fill(cx - half, cy + r / 2 - i, half * 2 + 1, 1, c),
                1 => self.fill(cx + r / 2 - i, cy - half, 1, half * 2 + 1, c),
                _ => self.fill(cx - r / 2 + i, cy - half, 1, half * 2 + 1, c),
            }
        }
    }
    /// A slanting arrow, up for better and down for worse.
    pub fn slant(&mut self, x: i32, y: i32, up: bool, c: u32) {
        let at = |v: i32| if up { y + 12 - v } else { y + v };
        for i in 0..6 {
            self.fill(x + i * 2, at(i * 2), 3, 3, c);
        }
        self.fill(x + 5, at(11), 9, 3, c);
        self.fill(x + 11, if up { y + 1 } else { y + 5 }, 3, 9, c);
    }
    pub fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        for y in -r..=r {
            let w = ((r * r + r - y * y) as f32).sqrt() as i32;
            self.fill(cx - w, cy + y, w * 2 + 1, 1, c);
        }
    }
    /// A softened copy: averaged over `n` dots, then stretched smoothly.
    pub fn blurred(&self, n: i32, w: i32, h: i32) -> Img {
        let s = self.scaled(self.w / n, self.h / n);
        let mut o = Img::new(w, h);
        for y in 0..h {
            let fy = ((y * 2 + 1) * s.h * 128 / h - 128).clamp(0, (s.h - 1) * 256);
            let (y0, ty) = (fy >> 8, (fy & 255) as u32);
            let y1 = (y0 + 1).min(s.h - 1);
            for x in 0..w {
                let fx = ((x * 2 + 1) * s.w * 128 / w - 128).clamp(0, (s.w - 1) * 256);
                let (x0, tx) = (fx >> 8, (fx & 255) as u32);
                let x1 = (x0 + 1).min(s.w - 1);
                let g = |x: i32, y: i32| s.px[(y * s.w + x) as usize];
                o.px[(y * w + x) as usize] = mix(mix(g(x0, y0), g(x1, y0), tx), mix(g(x0, y1), g(x1, y1), tx), ty);
            }
        }
        o
    }
}

pub const WHITE: u32 = 0xfff0f4f8;
pub const GREY: u32 = 0xff8488ac;
pub const YELLOW: u32 = 0xffffdc28;
pub const CYAN: u32 = 0xff48dcf0;
pub const RED: u32 = 0xffff5a50;
pub const GREEN: u32 = 0xff30f040;

struct Glyph {
    cols: [u8; 5],
    w: usize,
}

pub fn text_w(s: &str) -> i32 {
    text_w_k(s, scale())
}
/// The width of lettering drawn `k` times its size (`MEDIUM`: the medium letters).
pub fn text_w_k(s: &str, k: i32) -> i32 {
    if k == MEDIUM {
        return s.chars().map(|c| medium(&glyph(c).0).w + 2).sum();
    }
    s.chars().map(|c| (glyph(c).0.w as i32 + 1) * k).sum()
}

/// The medium letters' size number.
pub const MEDIUM: i32 = 3;

/// One and a half times, rounded the way the medium letters place dots.
fn half_up(v: i32) -> i32 {
    (v * 3 + if v >= 0 { 1 } else { -1 }) / 2
}

/// A glyph of the medium letters: rows of dots (lowest bit at the left), from
/// one row above the 5x7 glyph's top.
struct Med {
    w: i32,
    rows: [u16; 14],
}

fn medium(g: &Glyph) -> Med {
    let on = |x: i32, y: i32| x >= 0 && (x as usize) < g.w && (0..8).contains(&y) && g.cols[x as usize] >> y & 1 == 1;
    let mut rows = [0u16; 14];
    let mut put = |x: i32, y: i32| {
        if (0..16).contains(&x) && (-1..13).contains(&y) {
            rows[(y + 1) as usize] |= 1 << x;
        }
    };
    let line = |a: (i32, i32), b: (i32, i32), put: &mut dyn FnMut(i32, i32)| {
        let (a, b) = ((half_up(a.0), half_up(a.1)), (half_up(b.0), half_up(b.1)));
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            put((a.0 as f32 + (b.0 - a.0) as f32 * t).round() as i32, (a.1 as f32 + (b.1 - a.1) as f32 * t).round() as i32);
        }
    };
    for x in 0..g.w as i32 {
        for y in 0..8 {
            if !on(x, y) {
                continue;
            }
            put(half_up(x), half_up(y));
            for (dx, dy) in [(1, 0), (0, 1)] {
                if on(x + dx, y + dy) {
                    line((x, y), (x + dx, y + dy), &mut put);
                }
            }
            for (dx, dy) in [(1, 1), (1, -1)] {
                if on(x + dx, y + dy) && !on(x + dx, y) && !on(x, y + dy) {
                    line((x, y), (x + dx, y + dy), &mut put);
                }
            }
        }
    }
    Med { w: half_up(g.w as i32 - 1) + 1, rows }
}

/// The size `text` draws at: 2 (double) normally, `MEDIUM` in the menus.
static SCALE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(2);
pub fn scale() -> i32 {
    SCALE.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn set_scale(k: i32) {
    SCALE.store(k, std::sync::atomic::Ordering::Relaxed);
}

fn glyph(c: char) -> (Glyph, u8) {
    if c == '©' {
        return (Glyph { cols: [0x3E, 0x5D, 0x55, 0x55, 0x3E], w: 5 }, 0);
    }
    // Signs the letters lack: the Blitz hint's arrows, a song's note.
    if let Some(k) = "←→↑↓♪".chars().position(|x| x == c) {
        let cols = [[0x08, 0x1C, 0x2A, 0x08, 0x08], [0x08, 0x08, 0x2A, 0x1C, 0x08], [0x04, 0x02, 0x7F, 0x02, 0x04], [0x10, 0x20, 0x7F, 0x20, 0x10], [0x60, 0x60, 0x3F, 0x02, 0x04]][k];
        return (Glyph { cols, w: 5 }, 0);
    }
    // Full-width letters are the plain ones.
    let c = if ('！'..='～').contains(&c) { char::from_u32(c as u32 - 0xFEE0).unwrap_or(c) } else { c };
    let (b, a) = plain(c);
    let i = (b as usize).wrapping_sub(32);
    let g = FONT.get(i).copied().unwrap_or(FONT[31]);
    if b == ' ' {
        return (Glyph { cols: [0; 5], w: 3 }, 0);
    }
    if b.is_ascii_digit() {
        return (Glyph { cols: g, w: 5 }, 0);
    }
    let s = g.iter().position(|v| *v != 0).unwrap_or(0);
    let e = g.iter().rposition(|v| *v != 0).unwrap_or(0);
    let mut cols = [0; 5];
    cols[..=e - s].copy_from_slice(&g[s..=e]);
    (Glyph { cols, w: e - s + 1 }, a)
}

fn plain(c: char) -> (char, u8) {
    const M: [(&str, &str, u8); 7] = [
        ("àèìòùÀÈÌÒÙ", "aeiouAEIOU", 1),
        ("áéíóúÁÉÍÓÚ", "aeiouAEIOU", 2),
        ("âêîôûÂÊÎÔÛ", "aeiouAEIOU", 3),
        ("ãñõÃÑÕ", "anoANO", 4),
        ("äëïöüÄËÏÖÜ", "aeiouAEIOU", 5),
        ("çÇ", "cC", 6),
        ("–—’‘“”…«»×", "--''\"\".<>x", 0),
    ];
    if c.is_ascii() {
        return (c, 0);
    }
    for (f, t, a) in M {
        if let Some(i) = f.chars().position(|x| x == c) {
            return (t.chars().nth(i).unwrap_or('?'), a);
        }
    }
    match c {
        'ß' => ('B', 0),
        '¡' => ('!', 0),
        '¿' => ('?', 0),
        _ => ('?', 0),
    }
}

fn accent(a: u8) -> &'static [(i32, i32)] {
    match a {
        1 => &[(1, -1), (2, 0)],
        2 => &[(3, -1), (2, 0)],
        3 => &[(2, -1), (1, 0), (3, 0)],
        4 => &[(1, 0), (2, -1), (3, 0), (4, -1)],
        5 => &[(1, 0), (3, 0)],
        6 => &[(2, 7), (1, 8)],
        _ => &[],
    }
}

/// One byte per column, lowest bit at the top.
#[rustfmt::skip]
const FONT: [[u8; 5]; 95] = [
    [0,0,0,0,0],[0,0,0x5F,0,0],[0,7,0,7,0],[0x14,0x7F,0x14,0x7F,0x14],[0x24,0x2A,0x7F,0x2A,0x12],[0x23,0x13,8,0x64,0x62],[0x36,0x49,0x56,0x20,0x50],[0,0,7,0,0],
    [0,0x1C,0x22,0x41,0],[0,0x41,0x22,0x1C,0],[0x2A,0x1C,0x7F,0x1C,0x2A],[8,8,0x3E,8,8],[0,0x80,0x60,0,0],[8,8,8,8,0],[0,0x60,0x60,0,0],[0x20,0x10,8,4,2],
    [0x3E,0x51,0x49,0x45,0x3E],[0,0x42,0x7F,0x40,0],[0x62,0x51,0x49,0x49,0x46],[0x22,0x41,0x49,0x49,0x36],[0x18,0x14,0x12,0x7F,0x10],[0x27,0x45,0x45,0x45,0x39],[0x3C,0x4A,0x49,0x49,0x30],[1,0x71,9,5,3],
    [0x36,0x49,0x49,0x49,0x36],[6,0x49,0x49,0x29,0x1E],[0,0,0x14,0,0],[0,0x80,0x64,0,0],[8,0x14,0x22,0x41,0],[0x14,0x14,0x14,0x14,0x14],[0,0x41,0x22,0x14,8],[2,1,0x59,9,6],
    [0x3E,0x41,0x5D,0x55,0x1E],[0x7C,0x12,0x11,0x12,0x7C],[0x7F,0x49,0x49,0x49,0x36],[0x3E,0x41,0x41,0x41,0x22],[0x7F,0x41,0x41,0x22,0x1C],[0x7F,0x49,0x49,0x49,0x41],[0x7F,9,9,9,1],[0x3E,0x41,0x49,0x49,0x7A],
    [0x7F,8,8,8,0x7F],[0,0x41,0x7F,0x41,0],[0x20,0x40,0x41,0x3F,1],[0x7F,8,0x14,0x22,0x41],[0x7F,0x40,0x40,0x40,0x40],[0x7F,2,0xC,2,0x7F],[0x7F,4,8,0x10,0x7F],[0x3E,0x41,0x41,0x41,0x3E],
    [0x7F,9,9,9,6],[0x3E,0x41,0x51,0x21,0x5E],[0x7F,9,0x19,0x29,0x46],[0x46,0x49,0x49,0x49,0x31],[1,1,0x7F,1,1],[0x3F,0x40,0x40,0x40,0x3F],[0x1F,0x20,0x40,0x20,0x1F],[0x3F,0x40,0x38,0x40,0x3F],
    [0x63,0x14,8,0x14,0x63],[7,8,0x70,8,7],[0x61,0x51,0x49,0x45,0x43],[0,0x7F,0x41,0x41,0],[2,4,8,0x10,0x20],[0,0x41,0x41,0x7F,0],[4,2,1,2,4],[0x40,0x40,0x40,0x40,0x40],
    [0,1,2,4,0],[0x20,0x54,0x54,0x54,0x78],[0x7F,0x48,0x44,0x44,0x38],[0x38,0x44,0x44,0x44,0x20],[0x38,0x44,0x44,0x48,0x7F],[0x38,0x54,0x54,0x54,0x18],[8,0x7E,9,1,2],[0x18,0xA4,0xA4,0xA4,0x7C],
    [0x7F,8,4,4,0x78],[0,0x44,0x7D,0x40,0],[0x40,0x80,0x84,0x7D,0],[0x7F,0x10,0x28,0x44,0],[0,0x41,0x7F,0x40,0],[0x7C,4,0x18,4,0x78],[0x7C,8,4,4,0x78],[0x38,0x44,0x44,0x44,0x38],
    [0xFC,0x24,0x24,0x24,0x18],[0x18,0x24,0x24,0x18,0xFC],[0x7C,8,4,4,8],[0x48,0x54,0x54,0x54,0x20],[4,0x3F,0x44,0x40,0x20],[0x3C,0x40,0x40,0x20,0x7C],[0x1C,0x20,0x40,0x20,0x1C],[0x3C,0x40,0x30,0x40,0x3C],
    [0x44,0x28,0x10,0x28,0x44],[0x1C,0xA0,0xA0,0xA0,0x7C],[0x44,0x64,0x54,0x4C,0x44],[0,8,0x36,0x41,0],[0,0,0x7F,0,0],[0,0x41,0x36,8,0],[2,1,2,4,2],
];

/// Breaks text into lines that fit a width.
pub fn wrap(s: &str, w: i32) -> Vec<String> {
    let mut out = vec![];
    for para in s.split('\n') {
        let mut l = String::new();
        for word in para.split(' ') {
            let t = if l.is_empty() { word.to_string() } else { format!("{l} {word}") };
            if text_w(&t) > w && !l.is_empty() {
                out.push(std::mem::replace(&mut l, word.to_string()));
            } else {
                l = t;
            }
        }
        out.push(l);
    }
    out
}

/// Grey by brightness (FFVI's monochrome filter, モノクロフィルター).
/// Rows slid sideways along a slow wave: FFVI's dizzy spell in the sepia
/// memory (セピア中めまい).  Amount and pace are estimated.
pub fn sway(img: &mut Img, time: f32) {
    let w = img.w as usize;
    let mut row = vec![0u32; w];
    for y in 0..img.h as usize {
        let dx = ((y as f32 * 0.09 + time * 3.0).sin() * 4.0) as i32;
        if dx == 0 {
            continue;
        }
        let line = &mut img.px[y * w..(y + 1) * w];
        row.copy_from_slice(line);
        for (x, p) in line.iter_mut().enumerate() {
            *p = row[(x as i32 - dx).clamp(0, w as i32 - 1) as usize];
        }
    }
}

/// The picture scaled by (sx, sy) about a point given as fractions of its
/// size, black where nothing falls (ChangeMapRenderArea).
pub fn stretch(img: &mut Img, sx: f32, sy: f32, at: (f32, f32)) {
    if (sx - 1.0).abs() < 0.001 && (sy - 1.0).abs() < 0.001 {
        return;
    }
    let src = img.px.clone();
    let (w, h) = (img.w, img.h);
    let (mx, my) = (w as f32 * at.0, h as f32 * at.1);
    for y in 0..h {
        let v = my + (y as f32 + 0.5 - my) / sy.max(0.001);
        for x in 0..w {
            let u = mx + (x as f32 + 0.5 - mx) / sx.max(0.001);
            img.px[(y * w + x) as usize] = if u >= 0.0 && v >= 0.0 && (u as i32) < w && (v as i32) < h {
                src[(v as i32 * w + u as i32) as usize]
            } else {
                0xff000000
            };
        }
    }
}

pub fn grey(img: &mut Img) {
    for p in img.px.iter_mut() {
        let l = ((*p >> 16 & 255) * 77 + (*p >> 8 & 255) * 150 + (*p & 255) * 29) >> 8;
        *p = (*p & 0xff000000) | l << 16 | l << 8 | l;
    }
}

/// ScreenEffect 3 at strength `k` (0 to 1): the rows swing sideways along a
/// wave that runs down the picture, and the green light alone is blurred.
/// Measured on the original (sc_e_0017_1, 2026-12-25): 0.2333 a row, 3 dots
/// each way, two waves a second.
pub fn ripple(img: &mut Img, time: f32, k: f32) {
    let (w, h) = (img.w as usize, img.h as usize);
    let mut row = vec![0u32; w];
    let phase = std::f32::consts::TAU * (time * 2.0).fract();
    for (y, line) in img.px.chunks_mut(w).enumerate() {
        let dx = ((y as f32 * 0.2333 - phase).sin() * 3.0 * k).round() as i32;
        if dx != 0 {
            row.copy_from_slice(line);
            for (x, p) in line.iter_mut().enumerate() {
                *p = row[(x as i32 - dx).clamp(0, w as i32 - 1) as usize];
            }
        }
    }
    let part = (k.clamp(0.0, 1.0) * 256.0) as u32;
    if part == 0 {
        return;
    }
    // Five dots across, then five down.
    let near = |i: usize, d: usize, max: usize| (i + d).saturating_sub(2).min(max - 1);
    let g = |p: u32| p >> 8 & 255;
    let mut across = vec![0u16; w * h];
    for (line, out) in img.px.chunks(w).zip(across.chunks_mut(w)) {
        for (x, o) in out.iter_mut().enumerate() {
            *o = (0..5).map(|d| g(line[near(x, d, w)])).sum::<u32>() as u16;
        }
    }
    for y in 0..h {
        for x in 0..w {
            let soft = (0..5).map(|d| across[near(y, d, h) * w + x] as u32).sum::<u32>() / 25;
            let p = &mut img.px[y * w + x];
            let v = (g(*p) * (256 - part) + soft * part) >> 8;
            *p = *p & 0xffff00ff | v << 8;
        }
    }
}

/// Mixes another picture of the same size in, `k` 0 to 1.
pub fn mix_in(img: &mut Img, with: &[u32], k: f32) {
    let k = (k.clamp(0.0, 1.0) * 255.0) as u32;
    for (p, q) in img.px.iter_mut().zip(with) {
        *p = mix(*p, *q, k);
    }
}

/// Sepia as FFIV's memory scenes show it (ScreenEffect 1), read off the
/// original's screenshots: a colour's brightness L (0-255) becomes
/// 0.795 L + 45.3, which then takes the tint the original shows at that
/// brightness (dark brown through tan to pale yellow).
pub fn sepia(img: &mut Img) {
    static LUT: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let lut = LUT.get_or_init(|| {
        // brightness after toning, and the colour shown there
        const TONE: [(f32, [f32; 3]); 7] = [
            (45.3, [62.0, 39.0, 27.0]),
            (58.0, [77.0, 52.0, 37.0]),
            (93.0, [117.0, 87.0, 63.0]),
            (135.0, [162.0, 129.0, 93.0]),
            (169.0, [200.0, 163.0, 118.0]),
            (218.0, [254.0, 212.0, 155.0]),
            (248.0, [255.0, 255.0, 195.0]),
        ];
        std::array::from_fn(|l| {
            let t = 0.795 * l as f32 + 45.3;
            let k = TONE.iter().rposition(|p| p.0 <= t).unwrap_or(0).min(TONE.len() - 2);
            let (a, b) = (TONE[k], TONE[k + 1]);
            let f = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
            let c = |i: usize| (a.1[i] + (b.1[i] - a.1[i]) * f).round().clamp(0.0, 255.0) as u32;
            0xff000000 | c(0) << 16 | c(1) << 8 | c(2)
        })
    });
    for p in img.px.iter_mut() {
        let l = ((*p >> 16 & 255) * 77 + (*p >> 8 & 255) * 150 + (*p & 255) * 29) >> 8;
        *p = lut[l as usize];
    }
}
