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

/// Music and sound loudness at level 10, against the files' own.
pub const BGM_FULL: f32 = 0.59;
pub const SE_FULL: f32 = 0.274;
pub const W: i32 = 640;
pub const H: i32 = 480;
/// The message window: place, size, inner margin, lines on a page and how
/// solid it is (of 256). The original's box spans 66% of the width, from 6.4%
/// to 32% of the height, and lets about a tenth of what is behind show.
pub const MSG_X: i32 = 66;
pub const MSG_Y: i32 = 31;
pub const MSG_W: i32 = 506;
pub const MSG_H: i32 = 122;
pub const MSG_PAD: i32 = 23;
pub const MSG_LINES: usize = 4;
pub const MSG_ALPHA: u32 = 230;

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
    /// The playing field (320x240 on a 4:3 screen, wider on wider ones),
    /// shown at twice its size.
    pub lo: Img,
    /// The finished picture, 480 rows high; menus, words and fights keep to
    /// its middle 640 columns (`W`).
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
    /// The script last started and the message last opened, for the frame
    /// log (they line our record up with the original's by story progress).
    pub trace_script: String,
    pub trace_msg: String,
    pub frame: u64,
    pub quit: bool,
    /// Milliseconds spent drawing and thinking in the last frames.
    pub work: Vec<f32>,
    began: Instant,
    pub settings: Options,
    pub menu_mem: std::collections::HashMap<&'static str, usize>,
    /// Which screen is up, for the self-test.
    pub screen: &'static str,
    /// The main menu is open (its screens show "Close Menu").
    pub in_menu: bool,
    /// The menu key was pressed in one of its screens: every screen backs
    /// out until the menu is closed (1), and the sound has played (2).
    pub shut_menu: u8,
    /// Numbers the menu just showed, for the self-test.
    /// The small map's paper and signs, once they are needed.
    pub paper: Option<(crate::minimap::Paper, crate::minimap::Signs)>,
    /// The signs over people and things: talk, get on, get off, "!", the
    /// other get on, "!" switched off.
    pub signs: Vec<Option<crate::gfx::Img>>,
    pub shown: Vec<(String, i32)>,
    pub probe: std::collections::HashMap<&'static str, i32>,
    /// A scene to play at once, for pictures: map, entrance, from the air, script.
    pub jump: Option<(i32, i32, bool, String)>,
    /// A state to go to (a test's `state FILE`).
    pub loading: Option<Box<crate::rules::State>>,
    /// Where a test's new game starts (`--at`), taken once.
    pub begin: Option<(i32, i32)>,
    /// A scene that may be skipped (SetEventSkipMode): the map, entrance
    /// and script to go on with; and whether the player chose to.
    pub skip_to: Option<(i32, i32, String)>,
    pub skipping: bool,
    /// The hero fights by themselves (FFVI's Coliseum).
    pub alone: bool,
    /// The story goes on after a lost fight: no game over.
    pub may_lose: bool,
    /// The last fight was lost: before the title comes what `defeat.rs` does.
    pub lost: bool,
    asking_skip: bool,
    /// Where scene messages go: 0 the top, 1 the middle, 2 the bottom
    /// (the script's Msg second number; FFVI's Narshe guards stand above
    /// Terra, under where the window would be).
    pub msg_at: i32,
    /// How the last fight ended, as FFVI's scripts read it (戦闘結果取得):
    /// 1 won, 2 lost, 3 fled.
    pub battle_result: i32,
    /// A scene to play once the fight is over and the map is back.
    pub after_fight: Option<String>,
    /// When the current tune began, on the game's clock (scenes timed to
    /// the music keep their pace with no sound device).
    pub music_began: f32,
    /// With FF1_TRACE: the script and command being played.
    pub at_op: String,
    /// The question a scene asks: which, how many answers, the one pointed at.
    pub question: Option<(String, usize, usize)>,
    /// The message being said asks for an answer.
    pub answers_next: bool,
    /// Nobody looks (the story robot): maps aren't drawn.
    pub blind: bool,
    /// More than one game is ready, so the title screen can go back to the choice.
    pub other_games: bool,
}

/// Raised (by unwinding) when the window is closed or a test has finished.
pub struct Stop;

impl Game {
    pub fn new(d: Data, p: Platform, dirs: Dirs) -> Game {
        let sheets = Sheets { dir: dirs.data.join("sprite"), ..Sheets::default() };
        let icons = Sheet::load(&dirs.data.join("ui"), "icons");
        let s = State::new(&d, Vec::new());
        let settings = crate::save::load_options(&dirs.saves);
        let wide = p.width();
        let shared = dirs.data.with_file_name("shared").join("effect");
        let signs = ["talk", "get_on", "get_off", "exclamation_mark", "get_on_02", "exclamation_mark_off"].iter().map(|n| Img::load(&shared.join(format!("icon_{n}.png")))).collect();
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
            lo: Img::new(wide / 2, H / 2),
            hi: Img::zoned(wide, H, W),
            time: 0.0,
            dt: 1.0 / 60.0,
            icons,
            arts: Default::default(),
            veil: Img::default(),
            veil_at: 0,
            auto_battle: false,
            show_words: false,
            driver: None,
            trace_script: String::new(),
            trace_msg: String::new(),
            frame: 0,
            quit: false,
            work: Vec::new(),
            began: Instant::now(),
            settings,
            menu_mem: Default::default(),
            screen: "start",
            in_menu: false,
            shut_menu: 0,
            paper: None,
            signs,
            shown: Vec::new(),
            probe: Default::default(),
            jump: None,
            loading: None,
            begin: None,
            skip_to: None,
            skipping: false,
            alone: false,
            may_lose: false,
            lost: false,
            asking_skip: false,
            msg_at: 0,
            battle_result: 0,
            after_fight: None,
            music_began: 0.0,
            at_op: String::new(),
            question: None,
            answers_next: false,
            blind: false,
            other_games: false,
        };
        g.volumes();
        g
    }
    /// Gives the window back when the player leaves this game.
    pub fn into_platform(self) -> Platform {
        self.p
    }
    pub fn mixer(&self) -> Arc<Mutex<Mixer>> {
        self.p.mixer.clone()
    }
    pub fn volumes(&mut self) {
        let m = self.mixer();
        let mut m = m.lock().unwrap();
        // Measured against FFI's original at its defaults (Master 100, BGM 5,
        // SFX 5): its field music plays at 0.59 x level/10 of the files'
        // own loudness, and its cursor sound at 0.274 x level/10 (after each
        // sound's own volume from its bank).
        m.vol_bgm = self.settings.bgm as f32 / 10.0 * BGM_FULL;
        m.vol_se = self.settings.se as f32 / 10.0 * SE_FULL;
    }

    // ---- frames -----------------------------------------------------
    /// Shows `hi`, waits for the next frame and reads the buttons.
    pub fn end_frame(&mut self) {
        self.work.push(self.began.elapsed().as_secs_f32() * 1000.0);
        if self.work.len() > 600 {
            self.work.drain(..300);
        }
        self.p.present(&self.hi.px);
        gfx::set_scale(2);
        if self.p.width() != self.hi.w {
            self.fit_screen();
        }
        self.began = Instant::now();
        self.frame += 1;
        for c in &mut self.s.party {
            c.fit_worn(&self.d);
        }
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
        if self.in_menu && self.screen != "menu" && self.p.hit & pad::MENU != 0 && self.shut_menu == 0 {
            self.shut_menu = 1;
        }
    }
    /// Makes the pictures as wide as the screen setting, after it changed.
    pub fn fit_screen(&mut self) {
        let w = self.p.width();
        let old = std::mem::replace(&mut self.hi, Img::zoned(w, H, W));
        self.hi.restore(&old);
        self.lo = Img::new(w / 2, H / 2);
        self.veil = Img::default();
    }
    pub fn hit(&self, b: u32) -> bool {
        self.p.hit & b != 0 || b & pad::BACK != 0 && self.shut_menu > 0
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
        while t < secs && !self.skipping {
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
        let file = self.d.se_file(id);
        if std::env::var_os("FF1_TRACE_SE").is_some() {
            eprintln!("sound {id} {} at {:.2}", file.display(), self.time);
        }
        if let Some(c) = self.sounds.get(&file, id) {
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
        // Closing the whole menu at once sounds once.
        if self.shut_menu == 2 {
            return;
        }
        if self.shut_menu == 1 {
            self.shut_menu = 2;
        }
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
        // FFVI's 68 leads into Kefka's own (its script waits for the end).
        let looped = !matches!(bgm, 80 | 13 | 84) && !(self.d.game == 6 && bgm == 68);
        let track = self.d.track(bgm);
        let rate = self.mixer().lock().unwrap().rate;
        let src = audio::own_file(&self.dirs.music, track).and_then(|p| audio::open_file(&p, rate, looped))
            .or_else(|| audio::game_track(&self.dirs.data, &self.d.track_name(bgm), rate, looped))
            .or_else(|| audio::tune(track, rate, looped));
        m.lock().unwrap().start_music(src, bgm, fade);
        self.music_began = self.time;
    }

    // ---- text and windows ---------------------------------------------
    /// Text with a leading weapon/spell icon.
    pub fn label(&mut self, x: i32, y: i32, s: &str, c: u32) {
        let (tag, rest) = icon_of(s);
        let mut x = x;
        if let Some(t) = tag {
            let ic = self.d.t("icon").ids.iter().copied().find(|&i| self.d.s("icon", i, "tag_name") == t).unwrap_or(0);
            // Half size beside the menus' small letters.
            if gfx::scale() != 2 {
                self.icon_s(&format!("UI_Common_Icon{ic:02}"), x, y + 2, 12);
                x += 15;
            } else {
                self.icon(&format!("UI_Common_Icon{ic:02}"), x, y - 5);
                x += 28;
            }
        }
        self.hi.text(x, y, rest, c);
    }
    pub fn icon(&mut self, name: &str, x: i32, y: i32) {
        self.icon_s(name, x, y, 24);
    }
    pub fn icon_s(&mut self, name: &str, x: i32, y: i32, size: i32) {
        if let Some(s) = &self.icons {
            if let Some(&(sx, sy, w, h)) = s.rects.get(name) {
                self.hi.stretch(&s.img, sx, sy, w, h, x, y, size, size, O);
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
        let mut t = s.replace("(KINGAKU)", &v.gil.to_string()).replace("(SITAI)", &v.who).replace("(ITEM_N)", &v.item).replace("(NUM)", &v.num.to_string());
        t = t.replace("(HALF_COLON)", ":").replace("(FULL_SPACE)", " ");
        // Character names, as the player named them.
        if t.contains('(') {
            for (tag, &cid) in &self.d.name_tags {
                if t.contains(tag.as_str()) {
                    t = t.replace(tag.as_str(), &self.s.name_of(&self.d, cid));
                }
            }
        }
        // Colour, pause and page marks the rebuild doesn't draw.
        while let Some(a) = t.find('<') {
            let Some(b) = t[a..].find('>') else { break };
            let tag = &t[a + 1..a + b];
            let drop = tag.starts_with('C') && tag[1..].chars().all(|c| c.is_ascii_digit()) && tag.len() > 1
                || tag.starts_with("WAIT") || tag == "AUTO_P";
            if drop {
                t.replace_range(a..a + b + 1, "");
            } else if tag == "CT" {
                t.replace_range(a..a + b + 1, "\u{1}");
            } else if tag == "PRESS" {
                // FFVI: wait for the button, then go on in the same window.
                t.replace_range(a..a + b + 1, "\u{3}");
            } else {
                // Keep it (icons, page breaks) and look past it.
                let rest = t[a + b + 1..].to_string();
                let head = t[..a + b + 1].replace('<', "\u{2}");
                t = head + &rest;
            }
        }
        t.replace('\u{2}', "<")
    }
    /// Splits a message into pages of up to four lines.
    pub fn pages(&self, text: &str) -> Vec<Vec<String>> {
        self.pages_stops(text).into_iter().map(|p| p.0).collect()
    }
    /// The same, with where on each page the text waits for the button
    /// before going on (FFVI's <PRESS>), counted in letters from its start.
    pub fn pages_stops(&self, text: &str) -> Vec<(Vec<String>, Vec<usize>)> {
        let t = self.fill_text(text);
        let mut out = Vec::new();
        for page in t.split("<P>") {
            // Each line wrapped, and the places of its marks among the
            // wrapped lines (line, letter).
            let mut lines: Vec<String> = Vec::new();
            let mut marks: Vec<(usize, usize)> = Vec::new();
            for raw in page.trim_matches('\n').split('\n') {
                let mut at = Vec::new();
                let mut n = 0;
                for (k, part) in raw.split('\u{3}').enumerate() {
                    if k > 0 {
                        at.push(n);
                    }
                    n += part.chars().count();
                }
                let first = lines.len();
                let wrapped = gfx::wrap(&raw.replace('\u{3}', ""), MSG_W - 2 * MSG_PAD);
                for m in at {
                    let (mut line, mut left) = (first, m);
                    for w in &wrapped {
                        let c = w.chars().count();
                        if left <= c {
                            break;
                        }
                        left -= c;
                        line += 1;
                    }
                    marks.push((line.min(first + wrapped.len().saturating_sub(1)), left));
                }
                lines.extend(wrapped);
            }
            for (k, c) in lines.chunks(MSG_LINES).enumerate() {
                let base = k * MSG_LINES;
                let stops = marks
                    .iter()
                    .filter(|m| m.0 >= base && m.0 < base + c.len())
                    .map(|m| c[..m.0 - base].iter().map(|l| l.chars().count()).sum::<usize>() + m.1)
                    .collect();
                out.push((c.to_vec(), stops));
            }
        }
        out.retain(|p| p.0.iter().any(|l| !l.trim().is_empty()));
        out
    }
    /// The message window as the games lay it out (measured on FFIV's
    /// screenshots): a slightly see-through box across the top middle, the
    /// speaker's name on a small tab over its top left corner.
    pub fn draw_message(&mut self, who: Option<&str>, lines: &[String], shown: usize) {
        self.draw_message_as(who, lines, shown, false);
    }
    /// A message in its window, or bare (FFVI's narration, style 3): the same
    /// place, no window, each line centred, white on a dark edge.
    /// The top of the message window for the place asked.
    pub fn msg_y(&self) -> i32 {
        match self.msg_at {
            1 => (H - MSG_H) / 2,
            2 => H - MSG_Y - MSG_H - 18,
            _ => MSG_Y,
        }
    }
    /// Where a list of choices goes: under a window at the top, over one
    /// lower down.
    pub fn choice_y(&self, n: usize) -> i32 {
        if self.msg_at == 0 {
            MSG_Y + MSG_H + 6
        } else {
            self.msg_y() - 6 - (n as i32 * 26 + 24)
        }
    }
    pub fn draw_message_as(&mut self, who: Option<&str>, lines: &[String], shown: usize, bare: bool) {
        let my = self.msg_y();
        if bare {
            let mut y = my + 19;
            let mut left = shown;
            for l in lines {
                let l = l.trim_start_matches('\u{1}');
                let part: String = l.chars().take(left).collect();
                let x = MSG_X + (MSG_W - gfx::text_w(l)) / 2;
                for (dx, dy) in [(1, 1), (2, 2)] {
                    self.hi.text_on(x + dx, y + dy, &part, 0xff181820, 2, 0x01000000);
                }
                self.hi.text_on(x, y, &part, gfx::WHITE, 2, 0x01000000);
                left = left.saturating_sub(l.chars().count());
                y += 24;
            }
            return;
        }
        self.hi.window_a(MSG_X, my, MSG_W, MSG_H, MSG_ALPHA);
        let mut y = my + 19;
        let mut left = shown;
        for l in lines {
            let centred = l.starts_with('\u{1}');
            let l = l.trim_start_matches('\u{1}');
            let n = l.chars().count();
            let part: String = l.chars().take(left).collect();
            if centred {
                let x = MSG_X + (MSG_W - gfx::text_w(l)) / 2;
                self.hi.text(x, y, &part, gfx::WHITE);
            } else {
                self.hi.text(MSG_X + MSG_PAD, y, &part, gfx::WHITE);
            }
            left = left.saturating_sub(n);
            y += 24;
        }
        // The name as the player named the character, not its tag.
        if let Some(w) = who.map(|w| self.fill_text(w)).filter(|w| !w.trim().is_empty()) {
            let w = w.trim_matches(|c| c == '(' || c == ')' || c == '<' || c == '>');
            let tw = gfx::text_w(w) + 24;
            self.hi.name_tab(MSG_X + 10, my - 8, tw, 22);
            self.hi.text(MSG_X + 22, my - 5, w, gfx::WHITE);
        }
    }
    /// Shows a message and waits for the button on every page.
    pub fn say(&mut self, text: &str, who: Option<&str>) {
        self.say_as(text, who, false);
    }
    /// The same, bare (no window) when asked.
    pub fn say_as(&mut self, text: &str, who: Option<&str>, bare: bool) {
        let pages = self.pages_stops(text);
        let last = pages.len().saturating_sub(1);
        for (k, (p, stops)) in pages.into_iter().enumerate() {
            let total: usize = p.iter().map(|l| l.chars().count()).sum();
            let mut shown = 0.0f32;
            // The text runs on to the next <PRESS> mark, then waits.
            let mut stop = stops.iter().copied();
            let mut wait_at = stop.next().unwrap_or(total);
            loop {
                self.field_frame();
                self.draw_message_as(who, &p, shown as usize, bare);
                if !bare && shown as usize >= wait_at && (self.time * 3.0) as i32 % 2 == 0 {
                    self.hi.text(MSG_X + MSG_W - 26, self.msg_y() + MSG_H - 26, "v", gfx::WHITE);
                }
                self.end_frame();
                if self.skipping {
                    return;
                }
                shown = (shown + if self.held(pad::BACK) { 4.0 } else { 1.5 }).min(wait_at as f32);
                if self.hit(pad::OK) {
                    if (shown as usize) < wait_at {
                        shown = wait_at as f32;
                    } else if wait_at < total {
                        wait_at = stop.next().unwrap_or(total);
                    } else {
                        break;
                    }
                }
                if self.hit(pad::BACK) && shown as usize >= total {
                    break;
                }
                // The answers come by themselves once the last words stand.
                if self.answers_next && k == last && shown as usize >= total {
                    break;
                }
            }
            self.f.last_page = Some((who.map(|s| s.to_string()), p));
        }
    }
    /// While a scene may be skipped: the "Skip" sign at the bottom right,
    /// and on the pause button the original's "Skip the scene?" question.
    pub fn skip_sign(&mut self) {
        if self.skip_to.is_none() || self.skipping || self.asking_skip || !self.f.event {
            return;
        }
        let n = match self.d.game { 1 => 377, 2 => 346, 3 => 542, 4 => 444, 5 => 436, _ => 475 };
        let t = self.d.msg(&format!("MSG_SYSTEM_{n}")).to_string();
        let x = crate::field::gw() - 20 - gfx::text_w(&t);
        self.hi.text(x, 444, &t, gfx::WHITE);
        self.key_cap(crate::ui::Key::Pause, x - 34, 441);
        if !(self.hit(pad::PAUSE) || self.hit(pad::MENU)) {
            return;
        }
        self.asking_skip = true;
        let at = std::mem::take(&mut self.msg_at);
        let q = self.d.msg(&format!("MSG_SYSTEM_{}", n + 1)).to_string();
        let items = vec![self.d.sys(3).to_string(), self.d.sys(4).to_string()];
        self.end_frame();
        let pick = self.choose(MSG_X + MSG_W - 130, MSG_Y + MSG_H + 6, 130, &items, 1, &mut |g| {
            g.draw_field();
            g.draw_message(None, &[q.clone()], usize::MAX);
        });
        self.asking_skip = false;
        self.msg_at = at;
        if pick == Some(0) {
            self.skipping = true;
        }
    }
    pub fn say_key(&mut self, key: &str) {
        // Words a game doesn't have (FFIV says nothing at an empty box).
        if !self.d.has_msg(key) && key.starts_with("MSG_OTHER_") {
            return;
        }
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
            if let Some(q) = self.question.as_mut() {
                q.2 = sel;
            }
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
        self.pick_answer(&[], 0) == 0
    }
    /// One of these answers, or with none given yes or no, below the message
    /// that asked. Yes and no stand in a small window at its corner (measured
    /// in FFV, Tule's piano) and Back means no; a list of answers has a window
    /// as wide as the message at the foot of the screen, and Back does nothing
    /// there (FFVI, Nikeah's harbour and Zozo's clock).
    pub fn pick_answer(&mut self, words: &[String], start: usize) -> usize {
        let page = self.f.last_page.take();
        let list = !words.is_empty();
        let words = if list { words.to_vec() } else { vec![self.d.sys(3).to_string(), self.d.sys(4).to_string()] };
        let n = words.len() as i32;
        let (w, h, top, pitch) = if list { (MSG_W, 26 + 28 * n, 21, 28.4) } else { (170, 24 + 27 * n, 17, 27.0) };
        let y = if list { H - 26 - h } else if self.msg_at == 0 { MSG_Y + MSG_H + 2 } else { self.msg_y() - 2 - h };
        let x = MSG_X + MSG_W - w;
        let line = |i: usize| y + top + (i as f32 * pitch).round() as i32;
        let mut sel = start.min(words.len() - 1);
        loop {
            self.field_frame();
            if let Some((who, l)) = &page {
                self.draw_message(who.as_deref(), l, 999);
            }
            self.hi.window(x, y, w, h);
            for (i, t) in words.iter().enumerate() {
                self.label(x + 52, line(i), t, if i == sel { gfx::YELLOW } else { gfx::WHITE });
            }
            self.finger(x + 46, line(sel));
            if let Some(q) = self.question.as_mut() {
                q.2 = sel;
            }
            self.end_frame();
            let dirs = self.nav();
            if dirs & (pad::UP | pad::DOWN) != 0 {
                sel = (sel + if dirs & pad::UP != 0 { words.len() - 1 } else { 1 }) % words.len();
                self.move_sound();
            }
            if self.hit(pad::OK) {
                self.ok_sound();
                return sel;
            }
            if !list && self.hit(pad::BACK) {
                self.back_sound();
                return 1;
            }
        }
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
