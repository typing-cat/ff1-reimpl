//! The running game: picture, input, sound and the small windows every part uses.
use crate::audio::{self, Mixer, Sounds};
use crate::data::{icon_of, Data};
use crate::field::Field;
use crate::gfx::{self, Img, Opt, O};
use crate::map::{Sheet, Sheets};
use crate::platform::{self as pad, Platform};
use crate::rng::Rng;
use crate::rules::{Options, State};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const W: i32 = 640;
pub const H: i32 = 480;

pub struct Dirs {
    pub data: PathBuf,
    pub saves: PathBuf,
    pub music: PathBuf,
}

pub struct Game {
    pub d: Data,
    pub p: Platform,
    pub s: State,
    pub f: Field,
    pub rng: Rng,
    pub sheets: Sheets,
    pub sounds: Sounds,
    /// The battle effects read so far.
    pub fx: crate::fx::Shared,
    pub dirs: Dirs,
    /// The 320x240 playing field, shown at twice its size.
    pub lo: Img,
    /// The finished 640x480 picture.
    pub hi: Img,
    /// Seconds since start, and milliseconds for tile animation.
    pub time: f32,
    pub dt: f32,
    pub icons: Option<Sheet>,
    /// Interface pictures by name and size.
    pub arts: std::collections::HashMap<(String, i32, i32), Option<std::rc::Rc<Img>>>,
    /// The softened map behind the menus, and the frame it was last used.
    pub veil: Img,
    pub veil_at: u64,
    pub auto_battle: bool,
    /// Shops describe gear in words instead of numbers.
    pub show_words: bool,
    pub driver: Option<Box<dyn crate::selftest::Driver>>,
    pub frame: u64,
    pub quit: bool,
    /// Milliseconds spent drawing and thinking in the last frames.
    pub work: Vec<f32>,
    began: Instant,
    pub settings: Options,
    pub menu_mem: std::collections::HashMap<&'static str, usize>,
    /// Which screen is up, for the self-test.
    pub screen: &'static str,
    /// Numbers the menu just showed, for the self-test.
    /// The small map's paper and signs, once they are needed.
    pub paper: Option<(crate::minimap::Paper, crate::minimap::Signs)>,
    pub shown: Vec<(String, i32)>,
    pub probe: std::collections::HashMap<&'static str, i32>,
}

/// Raised (by unwinding) when the window is closed or a test has finished.
pub struct Stop;

impl Game {
    pub fn new(d: Data, p: Platform, dirs: Dirs) -> Game {
        let sheets = Sheets { dir: dirs.data.join("sprite"), ..Sheets::default() };
        let icons = Sheet::load(&dirs.data.join("ui"), "icons");
        let s = State::new(&d, Vec::new());
        let settings = crate::save::load_options(&dirs.saves);
        let mut g = Game {
            d,
            p,
            s,
            f: Field::default(),
            rng: Rng::clock(),
            sheets,
            sounds: Sounds::default(),
            fx: Arc::new(Mutex::new(crate::fx::Store::new(&dirs.data))),
            dirs,
            lo: Img::new(W / 2, H / 2),
            hi: Img::new(W, H),
            time: 0.0,
            dt: 1.0 / 60.0,
            icons,
            arts: Default::default(),
            veil: Img::default(),
            veil_at: 0,
            auto_battle: false,
            show_words: false,
            driver: None,
            frame: 0,
            quit: false,
            work: Vec::new(),
            began: Instant::now(),
            settings,
            menu_mem: Default::default(),
            screen: "start",
            paper: None,
            shown: Vec::new(),
            probe: Default::default(),
        };
        g.volumes();
        g
    }
    pub fn mixer(&self) -> Arc<Mutex<Mixer>> {
        self.p.mixer.clone()
    }
    pub fn volumes(&mut self) {
        let m = self.mixer();
        let mut m = m.lock().unwrap();
        m.vol_bgm = self.settings.bgm as f32 / 10.0;
        m.vol_se = self.settings.se as f32 / 10.0;
    }

    // ---- frames -----------------------------------------------------
    /// Shows `hi`, waits for the next frame and reads the buttons.
    pub fn end_frame(&mut self) {
        self.work.push(self.began.elapsed().as_secs_f32() * 1000.0);
        if self.work.len() > 600 {
            self.work.drain(..300);
        }
        self.p.present(&self.hi.px);
        self.began = Instant::now();
        self.frame += 1;
        self.time += self.dt;
        self.s.secs += self.dt as f64;
        if let Some(mut dr) = self.driver.take() {
            let go_on = dr.frame(self);
            self.driver = Some(dr);
            if !go_on {
                std::panic::resume_unwind(Box::new(Stop));
            }
        }
        if self.p.quit {
            std::panic::resume_unwind(Box::new(Stop));
        }
    }
    pub fn hit(&self, b: u32) -> bool {
        self.p.hit & b != 0
    }
    pub fn held(&self, b: u32) -> bool {
        self.p.held & b != 0
    }
    /// Buttons with auto-repeat, for lists.
    pub fn nav(&mut self) -> u32 {
        self.p.menu_hits()
    }
    /// Plays the world for some time (people keep moving).
    pub fn wait(&mut self, secs: f32) {
        let mut t = 0.0;
        while t < secs {
            self.field_frame();
            self.end_frame();
            t += self.dt;
        }
    }

    // ---- sound ------------------------------------------------------
    pub fn se(&mut self, id: i32) {
        self.se_tag(id, 0, false);
    }
    pub fn se_tag(&mut self, id: i32, tag: i32, looped: bool) {
        if id <= 0 {
            return;
        }
        if let Some(c) = self.sounds.get(&self.dirs.data, id) {
            self.mixer().lock().unwrap().play(c, id, tag, looped);
        }
    }
    /// Confirming plays the menu's "choice" sound: the original's list of
    /// system sounds (Last.Defaine.Audio.SystemSeDefine: ChoiceId, BeepId,
    /// CancelId, CommandInputStartId, ShopAccounting, Word, SaveComplete) has
    /// no separate one for confirming, so the long "decision" chime (3) is not
    /// the menu's.
    pub fn ok_sound(&mut self) {
        self.se(2);
    }
    pub fn no_sound(&mut self) {
        self.se(4);
    }
    pub fn back_sound(&mut self) {
        self.se(902);
    }
    pub fn move_sound(&mut self) {
        self.se(2);
    }
    /// Starts a piece unless it is already playing.
    pub fn music(&mut self, bgm: i32) {
        self.music_with(bgm, 0.0);
    }
    pub fn music_with(&mut self, bgm: i32, fade: f32) {
        let m = self.mixer();
        if bgm <= 0 || m.lock().unwrap().music_id == bgm {
            return;
        }
        let looped = !matches!(bgm, 80 | 13 | 84);
        let track = self.d.track(bgm);
        let rate = self.mixer().lock().unwrap().rate;
        let src = audio::own_file(&self.dirs.music, track).and_then(|p| audio::open_file(&p, rate, looped))
            .or_else(|| audio::game_track(&self.dirs.data, track, rate, looped))
            .or_else(|| audio::tune(track, rate, looped));
        m.lock().unwrap().start_music(src, bgm, fade);
    }

    // ---- text and windows ---------------------------------------------
    /// Text with a leading weapon/spell icon.
    pub fn label(&mut self, x: i32, y: i32, s: &str, c: u32) {
        let (tag, rest) = icon_of(s);
        let mut x = x;
        if let Some(t) = tag {
            let ic = self.d.t("icon").ids.iter().copied().find(|&i| self.d.s("icon", i, "tag_name") == t).unwrap_or(0);
            self.icon(&format!("UI_Common_Icon{ic:02}"), x, y - 5);
            x += 28;
        }
        self.hi.text(x, y, rest, c);
    }
    pub fn icon(&mut self, name: &str, x: i32, y: i32) {
        if let Some(s) = &self.icons {
            if let Some(&(sx, sy, w, h)) = s.rects.get(name) {
                self.hi.stretch(&s.img, sx, sy, w, h, x, y, 24, 24, O);
            }
        }
    }
    /// A titled number, right-aligned.
    pub fn pair(&mut self, x: i32, y: i32, w: i32, label: &str, value: &str) {
        self.hi.text(x, y, label, gfx::CYAN);
        self.hi.text_r(x + w, y, value, gfx::WHITE);
    }

    /// Fills in the blanks in a message.
    pub fn fill_text(&self, s: &str) -> String {
        let v = &self.f.blanks;
        s.replace("(KINGAKU)", &v.gil.to_string()).replace("(SITAI)", &v.who).replace("(ITEM_N)", &v.item).replace("(NUM)", &v.num.to_string())
    }
    /// Splits a message into pages of three lines.
    pub fn pages(&self, text: &str) -> Vec<Vec<String>> {
        let t = self.fill_text(text);
        let mut out = Vec::new();
        for page in t.split("<P>") {
            let lines: Vec<String> = page.trim_matches('\n').split('\n').flat_map(|l| gfx::wrap(l, W - 72)).collect();
            for c in lines.chunks(3) {
                out.push(c.to_vec());
            }
        }
        out.retain(|p| p.iter().any(|l| !l.trim().is_empty()));
        out
    }
    pub fn draw_message(&mut self, who: Option<&str>, lines: &[String], shown: usize) {
        self.hi.window(12, 12, W - 24, 96);
        let mut y = 26;
        let mut left = shown;
        for l in lines {
            let n = l.chars().count();
            let part: String = l.chars().take(left).collect();
            self.hi.text(34, y, &part, gfx::WHITE);
            left = left.saturating_sub(n);
            y += 26;
        }
        if let Some(w) = who {
            let ww = gfx::text_w(w) + 32;
            self.hi.window(20, 104, ww, 32);
            self.hi.text(36, 113, w, gfx::YELLOW);
        }
    }
    /// Shows a message and waits for the button on every page.
    pub fn say(&mut self, text: &str, who: Option<&str>) {
        for p in self.pages(text) {
            let total: usize = p.iter().map(|l| l.chars().count()).sum();
            let mut shown = 0.0f32;
            loop {
                self.field_frame();
                self.draw_message(who, &p, shown as usize);
                if shown as usize >= total && (self.time * 3.0) as i32 % 2 == 0 {
                    self.hi.text(W - 44, 90, "v", gfx::WHITE);
                }
                self.end_frame();
                shown += if self.held(pad::BACK) { 4.0 } else { 1.5 };
                if self.hit(pad::OK) {
                    if (shown as usize) < total {
                        shown = total as f32;
                    } else {
                        break;
                    }
                }
                if self.hit(pad::BACK) && shown as usize >= total {
                    break;
                }
            }
            self.f.last_page = Some((who.map(|s| s.to_string()), p));
        }
    }
    pub fn say_key(&mut self, key: &str) {
        let t = self.d.msg(key).to_string();
        let w = self.d.speaker(key).map(|s| s.to_string());
        self.say(&t, w.as_deref());
        self.f.last_page = None;
    }
    /// A small list in a window; returns the choice, or `None` when left.
    pub fn choose(&mut self, x: i32, y: i32, w: i32, items: &[String], start: usize, back: &mut dyn FnMut(&mut Game)) -> Option<usize> {
        let mut sel = start.min(items.len().saturating_sub(1));
        loop {
            back(self);
            self.hi.window(x, y, w, items.len() as i32 * 26 + 24);
            for (i, t) in items.iter().enumerate() {
                self.label(x + 40, y + 18 + i as i32 * 26, t, if i == sel { gfx::YELLOW } else { gfx::WHITE });
            }
            self.finger(x + 36, y + 18 + sel as i32 * 26);
            self.end_frame();
            let n = self.nav();
            if n & pad::UP != 0 {
                sel = (sel + items.len() - 1) % items.len();
                self.move_sound();
            }
            if n & pad::DOWN != 0 {
                sel = (sel + 1) % items.len();
                self.move_sound();
            }
            if self.hit(pad::OK) {
                self.ok_sound();
                return Some(sel);
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return None;
            }
        }
    }
    /// Yes or no, below the message that asked; true for yes.
    pub fn yes_no(&mut self) -> bool {
        let items = vec![self.d.sys(3).to_string(), self.d.sys(4).to_string()];
        let page = self.f.last_page.take();
        let r = self.choose(W - 150, 112, 130, &items, 0, &mut |g| {
            g.field_frame();
            if let Some((w, l)) = &page {
                g.draw_message(w.as_deref(), l, 999);
            }
        });
        r == Some(0)
    }
    pub fn ask(&mut self, text: &str) -> bool {
        self.say(text, None);
        self.yes_no()
    }
    /// Draws a sprite-sheet animation on the big picture at twice its size.
    pub fn sprite_hi(&mut self, sheet: &Sheet, rect: &str, x: i32, y: i32, o: Opt) {
        if let Some(&(sx, sy, w, h)) = sheet.rects.get(rect) {
            self.hi.stretch(&sheet.img, sx, sy, w, h, x, y, w * 2, h * 2, o);
        }
    }
}
