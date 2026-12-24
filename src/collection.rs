//! The opening screen: every Pixel Remaster game found on this computer, side
//! by side, each shown with its own title logo. The player picks one to play.
use crate::audio::Clip;
use crate::games;
use crate::gfx::{Img, O};
use crate::platform::{self as pad, Platform};
use std::path::Path;
use std::sync::Arc;

/// The chosen logo's size (all six share one lettering size in their
/// pictures, so one scale keeps FINAL FANTASY the same) and the row its
/// underline stands on, the same for every game so that each takes the same
/// place when chosen; the art above it varies. 0.452 is 85 % of the 0.532
/// before (owner's wishes, 2026-12-22 and 23).
const LOGO_SCALE: f32 = 0.452;
/// The page holds nothing but the logos, so the chosen one stands in the
/// middle of it (a usual logo's middle near row 240).
const LINE_Y: i32 = 320;
/// Where the name stands when a game has no logo.
const MID_Y: i32 = 236;
/// How far apart neighbouring logos stand, and their size beside the middle.
const SPREAD: f32 = 370.0;
const SIDE: f32 = 0.4;
/// The page, a name shown where a logo is missing, and a faded one.
const BACK: u32 = 0xffffffff;
const INK: u32 = 0xff202430;
const FAINT: u32 = 0xffa8acb8;
/// The logo's sizes made ahead (the nearest bigger one is shrunk while drawing).
const LEVELS: [f32; 5] = [1.0, 0.8, 0.62, 0.48, 0.38];

/// One installed game whose files the extractor has fully copied.
struct Card {
    n: u8,
    logos: Vec<Img>,
    /// The underline's height in the logo, as a part of the logo's height.
    line: f32,
}

/// A system sound of a ready game, by its id in that game's table.
fn sound(gamedata: &Path, n: u8, id: i32) -> Option<Arc<Clip>> {
    let own = games::own_dir(gamedata, n);
    let t = std::fs::read_to_string(own.join("master/se_asset.csv")).ok()?;
    let row = crate::extract::csv(&t).into_iter().find(|r| r.get("id").is_some_and(|v| v == &id.to_string()))?;
    let name = crate::extract::se_stem(row.get("asset_name")?);
    Clip::load(&games::shared_dir(gamedata).join(format!("se/{name}.wav"))).map(Arc::new)
}

/// Where card `k` stands from the middle when the carousel shows `pos`,
/// taking the short way round.
fn offset(k: usize, pos: f32, n: usize) -> f32 {
    let n = n as f32;
    let d = (k as f32 - pos).rem_euclid(n);
    if d > n / 2.0 { d - n } else { d }
}

fn draw(img: &mut Img, cards: &[Card], pos: f32) {
    // Plain white, edge to edge, with only the logos standing on it
    // (no heading, name, dots or arrows: owner's wish, 2026-12-23).
    img.clear(BACK);
    if cards.is_empty() {
        img.text_c(320, MID_Y - 8, "No games found", FAINT);
        return;
    }
    let n = cards.len();
    // Farthest first, so the middle logo lies on top.
    let mut order: Vec<(usize, f32)> = (0..n).map(|k| (k, if n == 1 { 0.0 } else { offset(k, pos, n) })).filter(|&(_, d)| d.abs() < 2.4).collect();
    order.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    for (k, d) in order {
        let near = (1.0 - d.abs()).max(0.0);
        let size = SIDE + (1.0 - SIDE) * near - if d.abs() > 1.0 { (d.abs() - 1.0) * 0.12 } else { 0.0 };
        let cx = 320.0 + d * SPREAD * (1.0 - 0.12 * (d.abs() - 1.0).max(0.0));
        let c = &cards[k];
        let level = LEVELS.iter().rposition(|&l| l >= size - 0.001);
        // The logos beside the middle fade into the white.
        let fade = (d.abs() * 0.5).min(0.8);
        match level.and_then(|i| c.logos.get(i)) {
            Some(l) => {
                let s = size / LEVELS[level.unwrap_or(0)];
                let (lw, lh) = ((l.w as f32 * s) as i32, (l.h as f32 * s) as i32);
                let (lx, ly) = (cx as i32 - lw / 2, LINE_Y - (c.line * lh as f32) as i32);
                img.stretch(l, 0, 0, l.w, l.h, lx, ly, lw, lh, O);
                if fade > 0.0 {
                    img.fill(lx, ly, lw, lh, (((fade * 255.0) as u32) << 24) | (BACK & 0xffffff));
                }
            }
            None => img.text_c(cx as i32, MID_Y - 8, games::edition(c.n).name, if fade > 0.3 { FAINT } else { INK }),
        }
    }
}

/// The logo without the empty margin its picture has around it (1728×530
/// pictures with the lettering in about 980×380 of the middle).
fn trim(l: &Img) -> Img {
    let seen = |x: i32, y: i32| l.px[(y * l.w + x) as usize] >> 24 > 8;
    let rows: Vec<i32> = (0..l.h).filter(|&y| (0..l.w).any(|x| seen(x, y))).collect();
    let cols: Vec<i32> = (0..l.w).filter(|&x| (0..l.h).any(|y| seen(x, y))).collect();
    let (Some(&y0), Some(&y1), Some(&x0), Some(&x1)) = (rows.first(), rows.last(), cols.first(), cols.last()) else { return l.clone() };
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut o = Img::new(w, h);
    for y in 0..h {
        let a = ((y + y0) * l.w + x0) as usize;
        o.px[(y * w) as usize..((y + 1) * w) as usize].copy_from_slice(&l.px[a..a + w as usize]);
    }
    o
}

/// The underline: the row with the most of the logo on it (it runs under
/// all the lettering), and how long it runs.
fn underline(l: &Img) -> (i32, i32) {
    let mut best = (0, 0, 0);
    for y in 0..l.h {
        let row = &l.px[(y * l.w) as usize..((y + 1) * l.w) as usize];
        let n = row.iter().filter(|p| *p >> 24 > 128).count() as i32;
        if n > best.1 {
            let a = row.iter().position(|p| p >> 24 > 128).unwrap_or(0) as i32;
            let b = row.iter().rposition(|p| p >> 24 > 128).unwrap_or(0) as i32;
            best = (y, n, b - a + 1);
        }
    }
    (best.0, best.2)
}

fn cards(gamedata: &Path) -> Vec<Card> {
    games::ready(gamedata)
        .into_iter()
        .map(|n| {
            let logo = Img::load(&games::own_dir(gamedata, n).join("ui/titlelogoimage_en.png")).map(|l| trim(&l));
            let (mut logos, mut line) = (vec![], 0.8);
            if let Some(l) = logo {
                let (row, len) = underline(&l);
                line = row as f32 / l.h as f32;
                let s = LOGO_SCALE;
                if std::env::var_os("FF1_TRACE").is_some() {
                    eprintln!("logo {n}: {}x{}, underline at row {row}, {len} long", l.w, l.h);
                }
                logos = LEVELS.iter().map(|k| l.scaled((l.w as f32 * s * k) as i32, (l.h as f32 * s * k) as i32)).collect();
            }
            Card { n, logos, line }
        })
        .collect()
}

/// A picture of the choosing screen, for checking it without a window.
pub fn snapshot(gamedata: &Path, out: &Path) {
    let wide = std::env::var("FF1_SIZE").ok().and_then(|v| v.parse::<usize>().ok()).map_or(640, |k| crate::platform::WIDTHS[k.min(2)]);
    let mut img = Img::zoned(wide, 480, 640);
    // FF1_CHOOSER_POS shows the carousel turned part way (e.g. 1.4).
    let cards = cards(gamedata);
    let pos: f32 = std::env::var("FF1_CHOOSER_POS").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    draw(&mut img, &cards, pos);
    let _ = crate::selftest::save_png(out, &img.px, img.w as u32, 480);
}

/// Shows the games one at a time, left and right turning the carousel, and
/// returns the one chosen (a game number), or `None` when the window is
/// closed. Only games the extractor has fully copied are shown. `last` is the
/// game played before, shown first.
pub fn choose(p: &mut Platform, gamedata: &Path, last: Option<u8>) -> Option<u8> {
    let cards = cards(gamedata);
    let first = cards.first()?.n;
    let (choice, back) = (sound(gamedata, first, 2), sound(gamedata, first, 4));
    let n = cards.len();
    let mut sel = cards.iter().position(|c| Some(c.n) == last).unwrap_or(0);
    // Where the carousel is turned to; it eases toward `sel`, going round.
    let mut pos = sel as f32;
    let beep = |p: &mut Platform, c: &Option<Arc<Clip>>| {
        if let Some(c) = c {
            p.mixer.lock().unwrap().play(c.clone(), 0, 0, false);
        }
    };
    let mut img = Img::zoned(p.width(), 480, 640);
    loop {
        let gap = -offset(sel, pos, n);
        pos = (pos - gap * (1.0 - (-14.0f32 / 60.0).exp())).rem_euclid(n as f32);
        if gap.abs() < 0.002 {
            pos = sel as f32;
        }
        draw(&mut img, &cards, pos);
        p.present(&img.px);
        if p.quit {
            return None;
        }
        let nav = p.menu_hits();
        if n > 1 && nav & pad::LEFT != 0 {
            sel = (sel + n - 1) % n;
            beep(p, &choice);
        }
        if n > 1 && nav & pad::RIGHT != 0 {
            sel = (sel + 1) % n;
            beep(p, &choice);
        }
        if p.hit & pad::OK != 0 {
            beep(p, &choice);
            return Some(cards[sel].n);
        }
        if p.hit & pad::BACK != 0 {
            beep(p, &back);
        }
    }
}
