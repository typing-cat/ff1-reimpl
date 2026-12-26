//! Pieces shared by the menus: the hand, the button bar, sliders, party pictures.
use crate::game::{Game, H, W};
use crate::gfx::{self, Img, Opt, CYAN, GREY, O, WHITE, YELLOW};
use crate::map::Sheet;
use crate::platform as pad;
use std::rc::Rc;

/// Buttons as the bar at the bottom names them.
#[derive(Clone, Copy, PartialEq)]
pub enum Key {
    Ok,
    Back,
    Menu,
    X,
    Pages,
    Dirs,
    Pause,
    Mini,
    /// Left and right on the direction pad.
    Sides,
    /// The shoulder buttons that change the party member.
    Members,
}

pub const BAR_Y: i32 = 440;
/// Left edge and width of the right-hand part of the menu.
pub const RX: i32 = 190;
pub const RW: i32 = 442;
/// The width of FFIV's face frames in the party panel.
pub const FRAME_W: i32 = 82;
/// Width of the left column.
pub const LW: i32 = 178;

impl Game {
    /// One of the interface pictures at a chosen size, kept once loaded.
    pub fn art(&mut self, name: &str, w: i32, h: i32) -> Option<Rc<Img>> {
        let key = (name.to_string(), w, h);
        if let Some(i) = self.arts.get(&key) {
            return i.clone();
        }
        let i = Img::load(&self.dirs.data.join("ui").join(format!("{name}.png"))).map(|i| Rc::new(if (i.w, i.h) == (w, h) { i } else { i.scaled(w, h) }));
        self.arts.insert(key, i.clone());
        i
    }
    pub fn put_art(&mut self, name: &str, x: i32, y: i32, w: i32, h: i32) {
        if let Some(i) = self.art(name, w, h) {
            self.hi.blit(&i, x, y);
        }
    }
    /// The pointing hand, its fingertip at `x`, beside a line of text at `y`.
    /// A parked hand marks where the menu before this one stands.
    pub fn hand(&mut self, x: i32, y: i32, parked: bool) {
        // Smaller beside the menus' small letters.
        let s = if gfx::scale() != 2 { 24 } else { 32 };
        if let Some(i) = self.art("cursor_finger", s, s) {
            let tint = if parked { (0xff303030, 150) } else { (0, 0) };
            self.hi.part(&i, 0, 0, s, s, x - s - 1, y + 8 - s / 2 - 1, Opt { tint, ..O });
        } else {
            self.hi.text(x - 14, y, ">", YELLOW);
        }
    }
    pub fn finger(&mut self, x: i32, y: i32) {
        self.hand(x, y, false);
    }

    /// One button picture; returns its width.
    pub fn key_cap(&mut self, k: Key, x: i32, y: i32) -> i32 {
        if self.p.pad_used {
            match k {
                Key::Pages | Key::Members => {
                    for (n, t) in (if k == Key::Pages { ["LT", "RT"] } else { ["LB", "RB"] }).iter().enumerate() {
                        self.cap(x + n as i32 * 26, y, t, true);
                    }
                    50
                }
                Key::Pause | Key::Mini => self.cap(x, y, if k == Key::Pause { "RT" } else { "SELECT" }, true),
                Key::Dirs | Key::Sides => {
                    self.hi.fill(x + 7, y, 7, 20, 0xffc8ccc8);
                    self.hi.fill(x, y + 7, 21, 7, 0xffc8ccc8);
                    21
                }
                _ => {
                    let (t, c) = match k {
                        Key::Ok => ("A", 0xff40d030),
                        Key::Back => ("B", 0xfff04038),
                        Key::Menu => ("Y", 0xffffd828),
                        _ => ("X", 0xff38a0f8),
                    };
                    self.hi.disc(x + 10, y + 10, 10, 0xffa8b0b0);
                    self.hi.disc(x + 10, y + 10, 9, 0xff141818);
                    // The letter in the medium size, its dots centred on the disc.
                    let w = gfx::text_w_k(t, gfx::MEDIUM) - 2;
                    self.hi.text_m_on(x + 10 - w / 2, y + 5, t, c, 0x01000000);
                    21
                }
            }
        } else {
            let t: &[&str] = match k {
                Key::Ok => &["Enter"],
                Key::Back => &["Backspace"],
                Key::Menu => &["Tab"],
                Key::X => &["Q"],
                Key::Pages => &["Z", "X"],
                Key::Members => &["2", "3"],
                Key::Dirs => &["W", "A", "S", "D"],
                Key::Pause => &["X"],
                Key::Mini => &["Space"],
                Key::Sides => &["<>"],
            };
            let mut cx = x;
            for t in t {
                cx += self.cap(cx, y, t, false) + 3;
            }
            cx - x - 3
        }
    }
    fn cap(&mut self, x: i32, y: i32, t: &str, dark: bool) -> i32 {
        let w = (gfx::text_w_k(t, 1) + 10).max(20);
        let (edge, face, ink) = if dark { (0xffa8b0b0, 0xff202828, 0xfff0f4f0) } else { (0xff687068, 0xffdce0dc, 0xff202020) };
        self.hi.fill(x + 1, y, w - 2, 20, edge);
        self.hi.fill(x, y + 1, w, 18, edge);
        self.hi.fill(x + 1, y + 1, w - 2, if dark { 18 } else { 16 }, face);
        self.hi.text_on(x + (w - gfx::text_w_k(t, 1)) / 2 + 1, y + 5, t, ink, 1, 0x01000000);
        w
    }
    /// The bar along the bottom that says what the buttons do here.
    pub fn bar(&mut self, items: &[(Key, String)]) {
        self.hi.window(8, BAR_Y, W - 16, 32);
        let mut x = W - 24;
        for (k, t) in items.iter().rev() {
            x -= gfx::text_w(t);
            self.hi.text(x, BAR_Y + if gfx::scale() == gfx::MEDIUM { 8 } else { 9 }, t, WHITE);
            let w = {
                // Measured by drawing off the screen first.
                self.key_cap(*k, x, -100)
            };
            x -= w + 6;
            self.key_cap(*k, x, BAR_Y + 6);
            x -= 14;
        }
    }
    pub fn t(&self, n: i32) -> String {
        self.d.sys(n).to_string()
    }
    /// Confirm and Back, with others in front of them.
    pub fn bar_ok(&mut self, more: &[(Key, String)]) {
        let mut v = more.to_vec();
        if self.in_menu && !v.iter().any(|x| matches!(x.0, Key::Menu)) {
            v.insert(0, (Key::Menu, self.t(105)));
        }
        v.push((Key::Ok, self.t(184)));
        v.push((Key::Back, self.t(2)));
        self.bar(&v);
    }

    /// The battle picture of a class; it is what the menus show.
    pub fn class_sheet(&mut self, job: i32) -> Option<Rc<Sheet>> {
        self.member_sheet(1, job)
    }
    /// The battle picture of one member in one job (FFV dresses each hero
    /// differently for every job, so who it is matters too).
    pub fn member_sheet(&mut self, cid: i32, job: i32) -> Option<Rc<Sheet>> {
        let n = self.d.char_asset(cid, job).map(|i| self.d.s("character_asset", i, "asset_name").to_string())?;
        self.sheets.get(&n)
    }
    /// A class figure at twice its size, its 64x64 cell starting at x, y.
    pub fn figure(&mut self, job: i32, pose: &str, x: i32, y: i32) {
        self.figure_of((1, job), pose, x, y)
    }
    /// A member's figure: `who` is (character, job).
    pub fn figure_of(&mut self, who: (i32, i32), pose: &str, x: i32, y: i32) {
        let Some(s) = self.member_sheet(who.0, who.1) else { return };
        if let Some(&(sx, sy, w, h)) = s.rects.get(pose).or_else(|| s.rects.get("Default_00")) {
            self.hi.stretch(&s.img, sx, sy, w, h, x, y, w * 2, h * 2, O);
        }
    }
    pub fn job_name(&self, job: i32) -> String {
        let k = self.d.s("job", job, "mes_id_name");
        if !k.is_empty() && k != "None" {
            return crate::data::strip(self.d.msg(k));
        }
        self.d.msg(&format!("MSG_JOB_NAME_{job:02}")).to_string()
    }
    /// What a list row shows: icon, name and selected colour.
    pub fn row_name(&mut self, x: i32, y: i32, content: i32, c: u32) {
        let n = self.d.name(content).to_string();
        self.label(x, y, &n, c);
    }
    /// What gear adds, as a line of numbers; the usual description for the rest.
    pub fn about(&self, content: i32) -> String {
        use crate::data::Kind;
        let v: Vec<(i32, i32)> = match self.d.kind(content) {
            Kind::Weapon(w) => vec![(84, self.d.i("weapon", w, "attack")), (85, self.d.i("weapon", w, "accuracy_rate")), (87, self.d.i("weapon", w, "evasion_rate") - self.d.i("weapon", w, "weight"))],
            Kind::Armor(a) => vec![(86, self.d.i("armor", a, "defense")), (87, self.d.i("armor", a, "evasion_rate") - self.d.i("armor", a, "weight"))],
            _ => return self.d.info(content).to_string(),
        };
        v.into_iter().filter(|p| p.1 != 0).map(|(n, x)| self.t(if x > 0 { 57 } else { 58 }).replace("(STATUS_NAME)", &self.t(n)).replace("(VALUE_NUM)", &x.abs().to_string())).collect::<Vec<_>>().join(" ")
    }
    /// Shortens text with dots so it fits.
    pub fn fit(&self, s: &str, w: i32) -> String {
        if gfx::text_w(s) <= w {
            return s.to_string();
        }
        let mut t: Vec<char> = s.chars().collect();
        while !t.is_empty() && gfx::text_w(&t.iter().collect::<String>()) > w - 12 {
            t.pop();
        }
        t.into_iter().collect::<String>().trim_end().to_string() + ".."
    }
    /// A slider from 0 to `most`.
    pub fn slider(&mut self, x: i32, y: i32, w: i32, v: i32, most: i32) {
        self.hi.fill(x, y, w, 10, 0xffdce8e8);
        self.hi.fill(x + 2, y + 2, w - 4, 6, 0xff181c70);
        let f = (w - 4) * v / most.max(1);
        self.hi.fill(x + 2, y + 2, f, 3, 0xffffe078);
        self.hi.fill(x + 2, y + 5, f, 3, 0xffe8a010);
        self.hi.fill(x + f - 2, y - 4, 8, 18, 0xff384848);
        self.hi.fill(x + f - 1, y - 3, 6, 16, 0xffdceeec);
    }
    /// The scroll bar and the small marks for "more above" and "more below".
    pub fn scroll_marks(&mut self, x: i32, y: i32, w: i32, h: i32, top: usize, per: usize, n: usize) {
        if n <= per {
            return;
        }
        let bx = x + w - 16;
        self.hi.fill(bx, y + 8, 6, h - 16, 0xff101848);
        let hh = (h - 16) * per as i32 / n as i32;
        let yy = y + 8 + (h - 16) * top as i32 / n as i32;
        self.hi.fill(bx, yy, 6, hh, 0xffd8ecec);
        if top > 0 {
            self.hi.tri(x + w / 2, y + 4, 6, 0, WHITE);
        }
        if top + per < n {
            self.hi.tri(x + w / 2, y + h - 5, 6, 2, WHITE);
        }
    }
    /// What stays behind the menus: the map, out of focus and dim.
    pub fn backdrop(&mut self) {
        // Menus use the small letters throughout (owner's wish, 2026-12-22).
        gfx::set_scale(gfx::MEDIUM);
        if self.f.map.is_none() {
            self.hi.clear(0xff000000);
            return;
        }
        // The softened picture is made once, when a menu opens.
        if self.veil.w == 0 || self.frame > self.veil_at + 1 {
            self.draw_field();
            let mut v = self.lo.blurred(4, self.hi.w, self.hi.h);
            v.fade(0xff000000, 0.6);
            self.veil = v;
        }
        self.veil_at = self.frame;
        self.hi.restore(&self.veil);
    }
    /// Darkens everything drawn so far, for a window on top.
    pub fn dim(&mut self) {
        self.hi.fade(0xff000008, 0.5);
    }
    /// A short notice that waits for a button.
    pub fn note(&mut self, text: &str) {
        let behind = self.hi.clone();
        let mut t = 0.0;
        loop {
            self.hi.restore(&behind);
            self.dim();
            let w = gfx::text_w(text).min(560) + 60;
            self.hi.window((W - w) / 2, 200, w, 48);
            self.hi.text_c(W / 2, 217, text, WHITE);
            self.end_frame();
            t += self.dt;
            if t > 0.2 && (self.hit(pad::OK) || self.hit(pad::BACK)) {
                return;
            }
        }
    }
    /// The New Game screens' warning: a large box over the screen (not
    /// dimmed), the words, a rule and a single "Close", as in the original.
    pub fn note_close(&mut self, text: &str) {
        let behind = self.hi.clone();
        // FFI's says "Close", FFIII's "Back" (originals).
        let close = self.t(if self.d.game == 3 { 2 } else { 1 });
        let mut t = 0.0;
        loop {
            self.hi.restore(&behind);
            self.hi.window(121, 75, 398, 283);
            for (k, l) in gfx::wrap(text, 360).iter().enumerate() {
                self.hi.text_c(W / 2, 172 + k as i32 * 24, l, WHITE);
            }
            self.hi.rule(130, 278, 380);
            self.hi.text(W / 2 - 10, 306, &close, YELLOW);
            self.hand(W / 2 - 16, 306, false);
            self.end_frame();
            t += self.dt;
            if t > 0.2 && (self.hit(pad::OK) || self.hit(pad::BACK)) {
                self.ok_sound();
                return;
            }
        }
    }
    /// A question over what is on the screen, Yes and No side by side.
    pub fn ask_over(&mut self, q: &str, start_yes: bool) -> bool {
        let behind = self.hi.clone();
        let lines = gfx::wrap(q, 440);
        let h = lines.len() as i32 * 24 + 74;
        let y = (H - h) / 2 - 20;
        let mut yes = start_yes;
        loop {
            self.hi.restore(&behind);
            self.dim();
            self.hi.window(80, y, 480, h);
            for (k, l) in lines.iter().enumerate() {
                self.hi.text_c(W / 2, y + 18 + k as i32 * 24, l, WHITE);
            }
            self.hi.rule(100, y + h - 48, 440);
            if self.yes_no_row(y + h - 34, &mut yes) {
                return yes;
            }
        }
    }
    /// Draws and runs a Yes / No pair on one line; true once chosen.
    pub fn yes_no_row(&mut self, y: i32, yes: &mut bool) -> bool {
        let (a, b) = (self.t(3), self.t(4));
        self.hi.text(220, y, &a, if *yes { YELLOW } else { WHITE });
        self.hi.text(380, y, &b, if *yes { WHITE } else { YELLOW });
        self.hand(if *yes { 214 } else { 374 }, y, false);
        self.probe.insert("yes", *yes as i32);
        self.end_frame();
        if self.nav() & pad::DIRS != 0 {
            *yes = !*yes;
            self.move_sound();
        }
        if self.hit(pad::BACK) {
            self.back_sound();
            *yes = false;
            return true;
        }
        if self.hit(pad::OK) {
            self.ok_sound();
            return true;
        }
        false
    }

    // ---- the left column of the menu ------------------------------------
    pub fn menu_words(&self) -> Vec<(String, bool)> {
        let can_save = self.d.i("map", self.s.at.map, "save_availability") != 0 || self.d.is_world(self.s.at.map);
        let w = |n: i32| crate::data::strip(self.d.msg(&format!("MSG_SYSTEM_{n:03}")));
        if self.d.game == 2 {
            // FFII's own list, with Key Terms after Formation (greyed while
            // there is nothing to look up, as in the original at Altair).
            return [44, 45, 46, 47, 48, 49, 50, 51, 52, 344].iter().map(|&n| (w(n), n != 49 && (n != 52 || can_save))).collect();
        }
        if self.d.game == 3 {
            // FFIII's: Jobs after Equip, greyed until a crystal gives jobs
            // (original, Altar Cave).
            return [248, 249, 250, 247, 251, 256, 252, 255, 253, 540].iter().map(|&n| (w(n), n != 247 && (n != 253 || can_save))).collect();
        }
        if self.d.game == 5 {
            // FFV's: Jobs and Abilities after Equip, greyed until the first
            // crystal (original, on the world map at the start).
            let jobs = !self.s.jobs.is_empty();
            return [131, 132, 133, 129, 130, 134, 135, 136, 137, 138, 434].iter().map(|&n| (w(n), (jobs || (n != 129 && n != 130)) && (n != 138 || can_save))).collect();
        }
        if self.d.game == 6 {
            // FFVI's: Abilities for Magic, Formation for Order (original,
            // Narshe; Relics are kept in Equip there).
            return [133, 134, 135, 137, 138, 140, 141, 142, 473].iter().map(|&n| (w(n), n != 142 || can_save)).collect();
        }
        [42, 43, 44, 45, 46, 47, 48, 49, 375].iter().map(|&n| (self.t(n), n != 49 || can_save)).collect()
    }
    /// The rows of the menu that FFI's list doesn't have: FFII's Key Terms,
    /// FFIII's Jobs, FFV's Jobs and Abilities.
    fn extra_rows(&self) -> &'static [usize] {
        match self.d.game {
            2 => &[5],
            3 => &[3],
            5 => &[3, 4],
            _ => &[],
        }
    }
    /// The row of the menu that holds an entry of FFI's list.
    pub fn menu_row(&self, cmd: usize) -> usize {
        let mut row = cmd;
        for &e in self.extra_rows() {
            if e <= row {
                row += 1;
            }
        }
        row
    }
    /// FFI's entry a row of the menu stands for (none: an extra row).
    pub fn menu_cmd(&self, row: usize) -> Option<usize> {
        let extra = self.extra_rows();
        if extra.contains(&row) {
            return None;
        }
        Some(row - extra.iter().filter(|&&e| e < row).count())
    }
    /// Commands, crystals, time and money, the hand on entry `cmd`.
    pub fn left_column(&mut self, cmd: usize, parked: bool) {
        let row = self.menu_row(cmd);
        self.left_column_row(row, parked)
    }
    pub fn left_column_row(&mut self, sel: usize, parked: bool) {
        let items = self.menu_words();
        let four = self.d.game != 1;
        // FFIV's menu: the commands alone in their window, time and money
        // below it on the dark (owner's screenshots, 2026-12-22).
        // FFIV's rows sit closer, as in the owner's screenshots.
        let step = if four { 24 } else { 26 };
        self.hi.window(8, 8, LW, if four { step * items.len() as i32 + 24 } else { 254 });
        for (k, (t, ok)) in items.iter().enumerate() {
            let c = if k == sel { YELLOW } else if *ok { WHITE } else { GREY };
            self.hi.text(32, 22 - (26 - step) + k as i32 * step, t, c);
        }
        self.hand(31, 22 - (26 - step) + sel as i32 * step, parked);
        if !four {
            self.hi.window(8, 266, LW, 48);
            // Fire, earth, wind, water: each shines once its fiend is beaten.
            for (k, (dull, foes)) in [(3, [122, 123]), (1, [120, 121]), (7, [126, 127]), (5, [124, 125])].into_iter().enumerate() {
                let lit = foes.iter().any(|m| self.s.kills.contains_key(m));
                let n = dull + i32::from(lit);
                self.put_art(&format!("ui_ff1_crystal{n:02}"), 49 + k as i32 * 28, 277, 12, 26);
            }
        }
        let t = self.s.secs as i64;
        let (a, b) = (self.t(51), self.t(50));
        let y = if self.d.game == 6 { 328 } else if four { 352 } else { 326 };
        self.pair(20, y, 156, &a, &format!("{:02}:{:02}", t / 3600, t / 60 % 60));
        self.hi.rule(16, y + 19, 164);
        let gil = self.s.gil;
        let y = if self.d.game == 6 {
            // FFVI counts steps between the time and the money.
            let st = crate::data::strip(self.d.msg("MSG_SYSTEM_145"));
            self.pair(20, y + 28, 156, &st, &self.s.steps.to_string());
            self.hi.rule(16, y + 47, 164);
            y + 28
        } else {
            y
        };
        self.pair(20, y + 28, 156, &b, &gil.to_string());
        if !four {
            self.hi.rule(16, y + 47, 164);
        }
        self.shown.retain(|s| s.0 != "gil");
        self.shown.push(("gil".into(), gil));
    }
    /// Whether the game counts magic in MP (FFI and FFIII count charges).
    pub fn mp_game(&self) -> bool {
        !matches!(self.d.game, 1 | 3)
    }
    /// Places for members in the menu: FFIV's party has five.
    pub fn slots(&self) -> usize {
        if self.d.game == 4 { 5 } else { 4 }
    }
    fn row_h(&self) -> i32 {
        if self.slots() == 5 { 78 } else { 97 }
    }
    /// The place member `k` takes: FFIV's party stands in the middle of its
    /// five places (a lone Cecil in the third, as `INIT_PARTY_3` says).
    pub fn slot_of(&self, k: usize) -> usize {
        if self.slots() != 5 {
            return k;
        }
        self.places()[k.min(self.s.party.len().saturating_sub(1))]
    }
    /// Each member's place: the one the player gave them, else the free
    /// places from the middle out, in party order.
    pub fn places(&self) -> Vec<usize> {
        let mut taken = [false; 5];
        let mut out = vec![9; self.s.party.len()];
        for (k, c) in self.s.party.iter().enumerate() {
            if let Some(s) = c.slot.map(usize::from).filter(|&s| s < 5 && !taken[s]) {
                taken[s] = true;
                out[k] = s;
            }
        }
        let n = self.s.party.len().min(5);
        let free: Vec<usize> = (0..5).filter(|&s| !taken[s]).collect();
        // A lone member stands in the middle, two in the second and third...
        let start = (5 - n) / 2;
        let mut pref: Vec<usize> = free.iter().copied().filter(|&s| s >= start).chain(free.iter().copied().filter(|&s| s < start)).collect();
        for o in out.iter_mut().filter(|o| **o == 9) {
            *o = if pref.is_empty() { 0 } else { pref.remove(0) };
        }
        out
    }
    /// Whether place `s` (0-4) is in the front row (FFIV).
    pub fn front(&self, s: usize) -> bool {
        let v = if self.s.corps.len() == 5 { self.s.corps[s] } else { self.d.init_list("INIT_CORPS_").get(s).copied().unwrap_or(1) };
        v == 1
    }
    /// The top of member `k`'s row in the party panel.
    pub fn row_y(&self, k: usize) -> i32 {
        14 + self.slot_of(k) as i32 * self.row_h()
    }
    /// Where the hand points at member `k`.
    pub fn row_hand(&self, k: usize) -> (i32, i32) {
        if self.slots() == 5 { (RX + 12, self.row_y(k) + 30) } else { (RX + 91, 48 + k as i32 * 97) }
    }
    /// A member's face (FFIV), `size` dots square; false when the game has none.
    pub fn face(&mut self, cid: i32, x: i32, y: i32, size: i32) -> bool {
        let name = format!("face/fa_ff{}_p{cid:03}_default_00", self.d.game);
        match self.art(&name, size, size) {
            Some(i) => {
                self.hi.blit(&i, x, y);
                true
            }
            None => false,
        }
    }
    /// The four members: picture, class, name, health, spell charges, level.
    pub fn party_panel(&mut self, hand: Option<(usize, bool)>) {
        self.shown.clear();
        self.hi.window(RX, 8, RW, 400);
        if self.slots() == 5 {
            self.party_panel5(hand);
            return self.location_line();
        }
        if matches!(self.d.game, 2 | 5 | 6) {
            self.party_panel2(hand);
            return self.location_line();
        }
        let words: Vec<String> = [53, 283, 52, 78].iter().map(|&n| self.t(n)).collect();
        for k in 0..self.s.party.len() {
            let c = self.s.party[k].clone();
            let y = 14 + k as i32 * 97;
            if k > 0 {
                self.hi.rule(RX + 12, y, RW - 24);
            }
            let edge = if hand.is_some_and(|h| h.0 == k) || (hand.is_none() && k == 0) { 0xfff0f4ff } else { 0xff20247c };
            for (a, b, w, h) in [(0, 0, 70, 2), (0, 68, 70, 2), (0, 0, 2, 70), (68, 0, 2, 70)] {
                self.hi.fill(RX + 14 + a, y + 13 + b, w, h, edge);
            }
            self.figure_of((c.cid, c.job), if c.hp == 0 { "Down_00" } else if c.hp * 4 <= c.mhp { "Dying_00" } else { "Default_00" }, RX + 17, y + 14);
            let job = self.job_name(c.job);
            if self.d.game == 3 {
                // FFIII writes the class small, and its job level at the right.
                self.hi.text_s(RX + 94, y + 14, &job, 0xffc8ccf0, 1);
                // (Job levels are not counted yet: every job stays at 1.)
                if c.cond.is_empty() {
                    let jl = crate::data::strip(self.d.msg("MSG_SYSTEM_304"));
                    self.hi.text_s(RX + 94, y + 60, &jl, CYAN, 1);
                    self.hi.text_r(RX + 200, y + 56, "1", WHITE);
                }
            } else {
                self.hi.text(RX + 94, y + 12, &job, 0xffc8ccf0);
            }
            self.hi.text(RX + 94, y + 34, &c.name, if hand.is_some_and(|h| h.0 == k) { YELLOW } else { WHITE });
            self.hi.text(RX + 94, y + 78, &words[2], CYAN);
            self.hi.text_r(RX + 170, y + 78, &c.lv.to_string(), WHITE);
            let col = if c.hp == 0 { gfx::RED } else if c.hp * 4 <= c.mhp { YELLOW } else { WHITE };
            let x = RX + 218;
            self.hi.text(x, y + 12, &words[0], CYAN);
            self.hi.text_r(x + 100, y + 12, &c.hp.to_string(), col);
            self.hi.text(x + 104, y + 12, "/", WHITE);
            self.hi.text_r(x + 164, y + 12, &c.mhp.to_string(), WHITE);
            self.shown.push((format!("hp{k}"), c.hp));
            self.hi.text(x, y + 34, &words[1], CYAN);
            if self.mp_game() {
                self.hi.text_r(x + 100, y + 34, &c.mp.to_string(), WHITE);
                self.hi.text(x + 104, y + 34, "/", WHITE);
                self.hi.text_r(x + 164, y + 34, &c.mmp.to_string(), WHITE);
            }
            let charges = !self.mp_game();
            for l in (0..8).filter(|_| charges) {
                let (a, b) = (x + 64 + (l % 4) * 40, y + 34 + l / 4 * 21);
                self.hi.text_r(a, b, &c.charges[l as usize].to_string(), WHITE);
                if l % 4 < 3 {
                    self.hi.text(a + 6, b, "/", WHITE);
                }
            }
            self.hi.text(x, y + 78, &words[3], CYAN);
            self.hi.text_r(RX + RW - 14, y + 78, &c.next_exp(&self.d).to_string(), WHITE);
            let st = self.ailments(&c);
            if !st.is_empty() {
                self.hi.text(RX + 94, y + 56, &st, gfx::RED);
            }
        }
        if let Some((k, parked)) = hand {
            self.hand(RX + 91, 48 + k as i32 * 97, parked);
        }
        self.location_line();
    }
    /// FFIV's five places: a face in a frame, class and name, HP and MP,
    /// level and the experience still needed (owner's screenshots).
    fn party_panel5(&mut self, hand: Option<(usize, bool)>) {
        let h = self.row_h();
        let words: Vec<String> = [53, 283, 52, 78].iter().map(|&n| self.t(n)).collect();
        let who: Vec<Option<usize>> = (0..5).map(|s| (0..self.s.party.len()).find(|&k| self.slot_of(k) == s)).collect();
        for (s, k) in who.into_iter().enumerate() {
            let y = 14 + s as i32 * h;
            if s > 0 {
                self.hi.rule(RX + 12, y - 2, RW - 24);
            }
            let on = k.is_some_and(|k| hand.is_some_and(|h| h.0 == k));
            let edge = if on { 0xfff0f4ff } else { 0xff4050c0 };
            // The frame is wider than the face: the front row's face stands
            // at its right, the back row's at its left (owner's screenshots;
            // Cecil, in front, stands right).
            for (a, b, w, hh) in [(0, 0, FRAME_W, 2), (0, 64, FRAME_W, 2), (0, 0, 2, 66), (FRAME_W - 2, 0, 2, 66)] {
                self.hi.fill(RX + 12 + a, y + 4 + b, w, hh, edge);
            }
            let Some(k) = k else { continue };
            let c = self.s.party[k].clone();
            let fx = RX + 13 + if self.front(s) { FRAME_W - 66 } else { 0 };
            if !self.face(c.cid, fx, y + 5, 64) {
                self.figure_of((c.cid, c.job), "Default_00", fx, y + 3);
            }
            let job = self.job_name(c.job);
            self.hi.text_s(RX + 104, y + 6, &job, 0xffc8ccf0, 1);
            self.hi.text(RX + 104, y + 22, &c.name, if on { YELLOW } else { WHITE });
            let st = self.ailments(&c);
            if !st.is_empty() {
                self.hi.text(RX + 104, y + 44, &st, gfx::RED);
            }
            let x = RX + 196;
            let col = if c.hp == 0 { gfx::RED } else if c.hp * 4 <= c.mhp { YELLOW } else { WHITE };
            self.hi.text(x, y + 6, &words[0], CYAN);
            self.hi.text_r(x + 110, y + 6, &c.hp.to_string(), col);
            self.hi.text(x + 114, y + 6, "/", WHITE);
            self.hi.text_r(x + 180, y + 6, &c.mhp.to_string(), WHITE);
            self.shown.push((format!("hp{k}"), c.hp));
            self.hi.text(x, y + 28, &words[1], CYAN);
            self.hi.text_r(x + 110, y + 28, &c.mp.to_string(), WHITE);
            self.hi.text(x + 114, y + 28, "/", WHITE);
            self.hi.text_r(x + 180, y + 28, &c.mmp.to_string(), WHITE);
            // Our letters are wider than the original's, so the level sits
            // under the name and the experience still needed after it.
            self.hi.text(RX + 104, y + 50, &words[2], CYAN);
            self.hi.text_r(RX + 186, y + 50, &c.lv.to_string(), WHITE);
            self.hi.text(RX + RW - 14 - 50 - gfx::text_w(&words[3]), y + 50, &words[3], CYAN);
            self.hi.text_r(RX + RW - 14, y + 50, &c.next_exp(&self.d).to_string(), WHITE);
        }
        if let Some((k, parked)) = hand {
            let (x, y) = self.row_hand(k);
            self.hand(x, y, parked);
        }
    }
    /// FFII's four rows: a face in a frame, the name, HP and MP (no
    /// classes or levels in FFII), as in the original's menu. FFVI's add
    /// the class, the level and the experience still needed.
    fn party_panel2(&mut self, hand: Option<(usize, bool)>) {
        let words: Vec<String> = [53, 283].iter().map(|&n| self.t(n)).collect();
        for k in 0..4 {
            let y = 14 + k as i32 * 97;
            if k > 0 {
                self.hi.rule(RX + 12, y - 6, RW - 24);
            }
            let on = hand.is_some_and(|h| h.0 == k) || (hand.is_none() && k == 0 && k < self.s.party.len());
            let edge = if on { 0xfff0f4ff } else { 0xff4050c0 };
            // FFVI: the back row's face stands further right.
            let rx = RX + if self.d.game == 6 && self.s.party.get(k).is_some_and(|c| c.back) { 12 } else { 0 };
            for (a, b, w, h) in [(0, 0, 66, 2), (0, 78, 66, 2), (0, 0, 2, 80), (64, 0, 2, 80)] {
                self.hi.fill(rx + 12 + a, y + 2 + b, w, h, edge);
            }
            if self.d.game == 5 {
                // The class band runs across empty places too.
                self.hi.fill(RX + 96, y + 3, RW - 104, 18, 0x50000020);
            }
            let Some(c) = self.s.party.get(k).cloned() else { continue };
            let six = self.d.game == 6;
            // FFV: the member's battle figure in the frame, the class on a
            // darker band, level and "Next" (original, world map).
            let five = self.d.game == 5;
            let pic = if five {
                None
            } else if six {
                // FFVI's faces go by the member's look (the soldiers share
                // one): bc_ff6_p019 has face fa_ff6_p019.
                let a = self.d.char_asset(c.cid, c.job).map(|i| self.d.s("character_asset", i, "asset_name").to_string()).unwrap_or_default();
                a.strip_prefix("bc_ff6_p").and_then(|n| self.art(&format!("face/fa_ff6_p{n}_default_00"), 60, 60)).map(|i| (i, rx + 15, y + 12))
            } else {
                self.art(&format!("face/fa_ff2_p{:03}_default_00", c.cid), 56, 72).map(|i| (i, RX + 17, y + 6))
            };
            match pic {
                Some((i, px, py)) => self.hi.blit(&i, px, py),
                None if five => self.figure_of((c.cid, c.job), if c.hp == 0 { "Down_00" } else if c.hp * 4 <= c.mhp { "Dying_00" } else { "Default_00" }, RX + 23, y + 18),
                None => self.figure_of((c.cid, c.job), "Default_00", RX + 13, y + 10),
            }
            let ny = if five {
                let job = self.job_name(c.job);
                self.hi.text_s(RX + 100, y + 6, &job, 0xffc8ccf0, 1);
                y + 26
            } else if six {
                // FFVI writes the class small over the name.
                let job = self.job_name(c.job);
                self.hi.text_s(RX + 100, y + 6, &job, 0xffc8ccf0, 1);
                y + 22
            } else {
                y + 10
            };
            self.hi.text(RX + 100, ny, &c.name, if hand.is_some_and(|h| h.0 == k) { YELLOW } else { WHITE });
            let st = self.ailments(&c);
            if !st.is_empty() {
                self.hi.text(RX + 100, ny + 24, &st, gfx::RED);
            }
            let x = RX + 196;
            // FFV's numbers start under the class band.
            let hy = if five { y + 26 } else { y + 10 };
            let col = if c.hp == 0 { gfx::RED } else if c.hp * 4 <= c.mhp { YELLOW } else { WHITE };
            self.hi.text(x, hy, &words[0], CYAN);
            self.hi.text_r(x + 110, hy, &c.hp.to_string(), col);
            self.hi.text(x + 114, hy, "/", WHITE);
            self.hi.text_r(x + 180, hy, &c.mhp.to_string(), WHITE);
            self.shown.push((format!("hp{k}"), c.hp));
            // FFVI leaves MP out for members without any (Wedge, Biggs).
            if !six || c.mmp > 0 {
                self.hi.text(x, hy + 22, &words[1], CYAN);
                self.hi.text_r(x + 110, hy + 22, &c.mp.to_string(), WHITE);
                self.hi.text(x + 114, hy + 22, "/", WHITE);
                self.hi.text_r(x + 180, hy + 22, &c.mmp.to_string(), WHITE);
            }
            if six || five {
                // Level, and the experience still needed at the right.
                let next = if five { crate::data::strip(self.d.msg("MSG_SYSTEM_111")) } else { self.t(78) };
                let lv = self.t(52);
                self.hi.text(x, hy + 52, &lv, CYAN);
                self.hi.text_r(x + 60, hy + 52, &c.lv.to_string(), WHITE);
                self.hi.text(RX + RW - 14 - 50 - gfx::text_w(&next), hy + 52, &next, CYAN);
                self.hi.text_r(RX + RW - 14, hy + 52, &c.next_exp(&self.d).to_string(), WHITE);
            }
        }
        if let Some((k, parked)) = hand {
            self.hand(RX + 12, 48 + k as i32 * 97, parked);
        }
    }
    /// "Current Location: …" under the party.
    fn location_line(&mut self) {
        let mut area = self.area_name(self.s.at.map);
        // The place's own part follows: "Altar Cave – B3" (originals).
        let k = self.d.s("map", self.s.at.map, "map_title").to_string();
        if !area.is_empty() && !k.is_empty() && k != "None" {
            let part = crate::data::strip(&self.fill_text(self.d.msg(&k)));
            if !part.is_empty() && !part.starts_with("MSG_") && part != area {
                area = format!("{area} – {part}");
            }
        }
        if !area.is_empty() {
            let a = self.t(228);
            let w = gfx::text_w(&a) + gfx::text_w(&area) + 24;
            let x = RX + (RW - w) / 2;
            self.hi.text(x, 417, &a, CYAN);
            self.hi.text(x + gfx::text_w(&a) + 6, 417, ":", WHITE);
            self.hi.text(x + gfx::text_w(&a) + 24, 417, &area, WHITE);
        }
    }
    pub fn ailments(&self, c: &crate::rules::Char) -> String {
        use crate::rules::{cond_kind, Cond};
        let v: Vec<String> = c.cond.iter().filter_map(|&k| match cond_kind(k)? {
            Cond::Ko => Some(self.t(39)),
            Cond::Stone => Some(self.t(33)),
            Cond::Poison => Some(self.t(34)),
            _ => None,
        }).collect();
        v.join(" ")
    }
}
