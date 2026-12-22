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
        if let Some(i) = self.art("cursor_finger", 32, 32) {
            let tint = if parked { (0xff303030, 150) } else { (0, 0) };
            self.hi.part(&i, 0, 0, 32, 32, x - 33, y - 7, Opt { tint, ..O });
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
                    let w = gfx::text_w(t);
                    self.hi.text_on(x + 11 - w / 2, y + 4, t, c, 2, 0x01000000);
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
        let w = (gfx::text_w(t) / 2 + 10).max(20);
        let (edge, face, ink) = if dark { (0xffa8b0b0, 0xff202828, 0xfff0f4f0) } else { (0xff687068, 0xffdce0dc, 0xff202020) };
        self.hi.fill(x + 1, y, w - 2, 20, edge);
        self.hi.fill(x, y + 1, w, 18, edge);
        self.hi.fill(x + 1, y + 1, w - 2, if dark { 18 } else { 16 }, face);
        self.hi.text_on(x + (w - gfx::text_w(t) / 2) / 2 + 1, y + 5, t, ink, 1, 0x01000000);
        w
    }
    /// The bar along the bottom that says what the buttons do here.
    pub fn bar(&mut self, items: &[(Key, String)]) {
        self.hi.window(8, BAR_Y, W - 16, 32);
        let mut x = W - 24;
        for (k, t) in items.iter().rev() {
            x -= gfx::text_w(t);
            self.hi.text(x, BAR_Y + 9, t, WHITE);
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
        v.push((Key::Ok, self.t(184)));
        v.push((Key::Back, self.t(2)));
        self.bar(&v);
    }

    /// The battle picture of a class; it is what the menus show.
    pub fn class_sheet(&mut self, job: i32) -> Option<Rc<Sheet>> {
        let t = self.d.t("character_asset");
        let n = t.ids.iter().copied().find(|&i| t.i(i, "job_id") == job && t.i(i, "character_id") == 1).map(|i| t.s(i, "asset_name").to_string())?;
        self.sheets.get(&n)
    }
    /// A class figure at twice its size, its 64x64 cell starting at x, y.
    pub fn figure(&mut self, job: i32, pose: &str, x: i32, y: i32) {
        let Some(s) = self.class_sheet(job) else { return };
        if let Some(&(sx, sy, w, h)) = s.rects.get(pose).or_else(|| s.rects.get("Default_00")) {
            self.hi.stretch(&s.img, sx, sy, w, h, x, y, w * 2, h * 2, O);
        }
    }
    pub fn job_name(&self, job: i32) -> String {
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
        if self.f.map.is_none() {
            self.hi.clear(0xff000000);
            return;
        }
        // The softened picture is made once, when a menu opens.
        if self.veil.w == 0 || self.frame > self.veil_at + 1 {
            self.draw_field();
            let mut v = self.lo.blurred(4, W, H);
            v.fade(0xff000000, 0.6);
            self.veil = v;
        }
        self.veil_at = self.frame;
        self.hi.px.copy_from_slice(&self.veil.px);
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
            self.hi.px.copy_from_slice(&behind.px);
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
    /// A question over what is on the screen, Yes and No side by side.
    pub fn ask_over(&mut self, q: &str, start_yes: bool) -> bool {
        let behind = self.hi.clone();
        let lines = gfx::wrap(q, 440);
        let h = lines.len() as i32 * 24 + 74;
        let y = (H - h) / 2 - 20;
        let mut yes = start_yes;
        loop {
            self.hi.px.copy_from_slice(&behind.px);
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
        let can_save = self.d.i("map", self.s.at.map, "save_availability") != 0 || self.s.at.map == 1;
        [42, 43, 44, 45, 46, 47, 48, 49, 375].iter().map(|&n| (self.t(n), n != 49 || can_save)).collect()
    }
    /// Commands, crystals, time and money.
    pub fn left_column(&mut self, sel: usize, parked: bool) {
        let items = self.menu_words();
        self.hi.window(8, 8, LW, 254);
        for (k, (t, ok)) in items.iter().enumerate() {
            let c = if k == sel { YELLOW } else if *ok { WHITE } else { GREY };
            self.hi.text(32, 22 + k as i32 * 26, t, c);
        }
        self.hand(31, 22 + sel as i32 * 26, parked);
        self.hi.window(8, 266, LW, 48);
        // Fire, earth, wind, water: each shines once its fiend is beaten.
        for (k, (dull, foes)) in [(3, [122, 123]), (1, [120, 121]), (7, [126, 127]), (5, [124, 125])].into_iter().enumerate() {
            let lit = foes.iter().any(|m| self.s.kills.contains_key(m));
            let n = dull + i32::from(lit);
            self.put_art(&format!("ui_ff1_crystal{n:02}"), 49 + k as i32 * 28, 277, 12, 26);
        }
        let t = self.s.secs as i64;
        let (a, b) = (self.t(51), self.t(50));
        self.pair(20, 326, 156, &a, &format!("{:02}:{:02}", t / 3600, t / 60 % 60));
        self.hi.rule(16, 345, 164);
        let gil = self.s.gil;
        self.pair(20, 354, 156, &b, &gil.to_string());
        self.hi.rule(16, 373, 164);
        self.shown.retain(|s| s.0 != "gil");
        self.shown.push(("gil".into(), gil));
    }
    /// The four members: picture, class, name, health, spell charges, level.
    pub fn party_panel(&mut self, hand: Option<(usize, bool)>) {
        self.shown.clear();
        self.hi.window(RX, 8, RW, 400);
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
            self.figure(c.job, if c.hp == 0 { "Down_00" } else if c.hp * 4 <= c.mhp { "Dying_00" } else { "Default_00" }, RX + 17, y + 14);
            let job = self.job_name(c.job);
            self.hi.text(RX + 94, y + 12, &job, 0xffc8ccf0);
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
            for l in 0..8 {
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
        let area = self.area_name(self.s.at.map);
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
        use crate::rules::{KO, POISON, STONE};
        let v: Vec<String> = c.cond.iter().filter_map(|&k| match k {
            KO => Some(self.t(39)),
            STONE => Some(self.t(33)),
            POISON => Some(self.t(34)),
            _ => None,
        }).collect();
        v.join(" ")
    }
}
