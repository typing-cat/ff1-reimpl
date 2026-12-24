//! The title screen and making a new party.
use crate::game::{Game, W};
use crate::gfx::{self, CYAN, WHITE, YELLOW};
use crate::platform as pad;
use crate::rules::{Char, State};
use crate::ui::Key;

pub enum Start {
    New(Vec<Char>),
    Load(State),
    /// Back to the screen that chooses between the games.
    OtherGame,
}

/// Longest name, as in the original, and the width the screens keep for it.
const NAME_MAX: usize = 12;
const NAME_W: i32 = 122;

impl Game {
    fn draw_title(&mut self, items: &[(String, bool)], sel: usize, a: f32) {
        self.hi.clear(0xffffffff);
        if let Some(l) = self.logo(764) {
            self.hi.part(&l, 0, 0, l.w, l.h, (W - l.w) / 2, 8, gfx::Opt { alpha: (a * 256.0) as u32, ..gfx::O });
        }
        if a < 1.0 {
            return;
        }
        let y0 = 332 - items.len() as i32 * 14;
        for (k, (s, ok)) in items.iter().enumerate() {
            let y = y0 + k as i32 * 28;
            if k == sel {
                self.hi.text_on(276, y, s, YELLOW, 2, 0xff403000);
            } else {
                self.hi.text_on(276, y, s, if *ok { 0xff303034 } else { 0xffb0b0b4 }, 2, 0xffd4d4d8);
            }
        }
        self.finger(272, y0 + sel as i32 * 28);
        for (k, l) in ["© SQUARE ENIX", "LOGO & IMAGE ILLUSTRATION: © YOSHITAKA AMANO"].iter().enumerate() {
            let w = gfx::text_w(l) / 2;
            self.hi.text_on((W - w) / 2, 440 + k as i32 * 14, l, 0xff202024, 1, 0x01000000);
        }
    }
    /// The game's name at a chosen width.
    pub fn logo(&mut self, w: i32) -> Option<std::rc::Rc<gfx::Img>> {
        let h = gfx::Img::size(&self.dirs.data.join("ui").join("titlelogoimage_en.png")).map(|(a, b)| w * b / a)?;
        self.art("titlelogoimage_en", w, h)
    }
    pub fn title(&mut self) -> Start {
        self.screen = "title";
        self.f = Default::default();
        // FFI's title tune; the other games' title tunes aren't known yet, so
        // they stay quiet rather than play a wrong one.
        if self.d.game == 1 {
            self.music(69);
        }
        let slots: Vec<usize> = (0..=crate::save::SLOTS).chain([crate::save::QUICK]).collect();
        let has_save = slots.iter().any(|&s| crate::save::read(&self.dirs.saves, s).is_some());
        let mut sel = usize::from(!has_save);
        let mut options = false;
        let mut t = 0.0f32;
        loop {
            let items: Vec<(String, bool)> = if options {
                vec![(self.t(47), true), (self.t(2), true)]
            } else {
                vec![(self.t(178), has_save), (self.t(177), true), (self.t(201), true), (self.t(1), true)]
            };
            self.draw_title(&items, sel, (t / 0.8).min(1.0));
            self.end_frame();
            t += self.dt;
            if t < 0.8 {
                if self.hit(pad::OK) {
                    t = 0.8;
                }
                continue;
            }
            let nav = self.nav();
            let n = items.len();
            if nav & pad::UP != 0 {
                sel = (sel + n - 1) % n;
                self.move_sound();
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % n;
                self.move_sound();
            }
            if options && self.hit(pad::BACK) {
                self.back_sound();
                (options, sel) = (false, 2);
                continue;
            }
            if !options && self.other_games && self.hit(pad::BACK) {
                self.back_sound();
                return Start::OtherGame;
            }
            if self.hit(pad::OK) {
                if !items[sel].1 {
                    self.no_sound();
                    continue;
                }
                self.ok_sound();
                match (options, sel) {
                    (true, 0) => {
                        self.config();
                        self.screen = "title";
                    }
                    (true, _) => (options, sel) = (false, 2),
                    (_, 0) => {
                        if let Some(s) = self.save_screen(true) {
                            return Start::Load(s);
                        }
                        self.screen = "title";
                    }
                    (_, 1) if self.d.game != 1 => {
                        // The later games start with their own heroes, named as the game
                        // names them; FFIII's four have no names, so the player gives them.
                        let ideas: Vec<String> = (1..=60).map(|n| self.d.msg(&format!("MSG_NAME_LIST_{n:02}")).to_string()).filter(|s| !s.starts_with("MSG_")).collect();
                        let mut party = vec![];
                        let mut back = false;
                        // FFII and FFIII name their four heroes on one screen, as FFI
                        // does its party; FFIII's start without names.
                        if self.d.game == 2 || self.d.game == 3 {
                            let mut p: Vec<Char> = self
                                .d
                                .init_list("INIT_PARTY_")
                                .into_iter()
                                .map(|cid| {
                                    let n = Char::default_name(&self.d, cid);
                                    let n = if n.starts_with("MSG_") || n == "None" { String::new() } else { n };
                                    Char::from_status(&self.d, cid, &n)
                                })
                                .collect();
                            if self.name_party(&mut p, &ideas) {
                                return Start::New(p);
                            }
                            self.screen = "title";
                            continue;
                        }
                        for (k, cid) in self.d.init_list("INIT_PARTY_").into_iter().enumerate() {
                            let mut name = Char::default_name(&self.d, cid);
                            if name.is_empty() || name.starts_with("MSG_") || name == "None" {
                                let first = ideas.get(k * 5 % ideas.len().max(1)).cloned().unwrap_or_default();
                                self.hi.clear(0xff000000);
                                match self.name_entry(&first, &ideas) {
                                    Some(n) => name = n,
                                    None => {
                                        back = true;
                                        break;
                                    }
                                }
                            }
                            party.push(Char::from_status(&self.d, cid, &name));
                        }
                        if !back {
                            return Start::New(party);
                        }
                        self.screen = "title";
                    }
                    (_, 1) => {
                        if let Some(p) = self.make_party() {
                            return Start::New(p);
                        }
                        self.screen = "title";
                    }
                    (_, 2) => (options, sel) = (true, 0),
                    _ => self.p.quit = true,
                }
            }
        }
    }

    // ---- making the party -------------------------------------------------
    fn party_frame(&mut self, head: &str, help: &str) {
        self.hi.clear(0xff000000);
        self.hi.window(8, 8, 164, 36);
        let t = self.t(177);
        self.hi.text_c(90, 19, &t, WHITE);
        self.hi.window(176, 8, 456, 36);
        self.hi.text(188, 19, head, WHITE);
        // Without a help line the main window runs down to the key bar (FFII's naming).
        if help.is_empty() && self.d.game != 1 {
            self.hi.window(8, 48, 624, 388);
            return;
        }
        self.hi.window(8, 48, 624, 344);
        self.hi.window(8, 396, 624, 40);
        self.hi.text(24, 409, help, WHITE);
    }
    fn draw_party(&mut self, jobs: &[i32], names: &[String], sel: usize) {
        let (head, help) = (self.t(183), self.t(if sel < 8 && sel % 2 == 1 { 198 } else { 199 }));
        self.party_frame(&head, if sel == 8 { "" } else { &help });
        let (nl, cl) = (self.t(110), self.t(197));
        for k in 0..4 {
            let (x, y) = (20 + (k as i32 % 2) * 308, 58 + (k as i32 / 2) * 146);
            self.figure(jobs[k], "Default_00", x + 24, y + 36);
            self.hi.text(x + 134, y + 4, &nl, CYAN);
            self.hi.slot(x + 134, y + 22, 154, 30);
            self.hi.text(x + 146, y + 30, &names[k], if sel == k * 2 { YELLOW } else { WHITE });
            self.hi.text(x + 134, y + 64, &cl, CYAN);
            self.hi.slot(x + 134, y + 82, 154, 30);
            let j = self.job_name(jobs[k]);
            self.hi.text(x + 146, y + 90, &j, if sel == k * 2 + 1 { YELLOW } else { WHITE });
        }
        let t = self.t(185);
        self.hi.text_c(W / 2, 360, &t, if sel == 8 { YELLOW } else { WHITE });
        if sel == 8 {
            self.finger(W / 2 - gfx::text_w(&t) / 2 - 4, 360);
        } else {
            let (k, c) = (sel as i32 / 2, sel as i32 % 2);
            self.finger(20 + (k % 2) * 308 + 132, 58 + (k / 2) * 146 + 30 + c * 60);
        }
        let mut b = Vec::new();
        if sel < 8 && sel % 2 == 0 {
            b.push((Key::X, self.t(193)));
        }
        if sel != 8 {
            b.push((Key::Menu, self.t(185)));
        }
        self.bar_ok(&b);
    }
    fn make_party(&mut self) -> Option<Vec<Char>> {
        let t = self.d.t("initialize_data");
        let mut jobs: Vec<i32> = (1..=4).map(|k| t.i(k, "value1").max(1)).collect();
        let ideas: Vec<String> = (1..=60).map(|n| self.d.msg(&format!("MSG_NAME_LIST_{n:02}")).to_string()).filter(|s| !s.starts_with("MSG_")).collect();
        let mut names: Vec<String> = vec![String::new(); 4];
        // Stops: name and class of each member in reading order, then Done.
        let mut sel = 0usize;
        loop {
            self.screen = "party";
            self.probe.insert("party_sel", sel as i32);
            self.probe.insert("party_next", names.iter().position(|n| n.is_empty()).map_or(-1, |k| k as i32 * 2));
            self.draw_party(&jobs, &names, sel);
            self.end_frame();
            let nav = self.nav();
            let was = sel;
            if nav & pad::UP != 0 {
                sel = match sel {
                    8 => 5,
                    0 | 2 => 8,
                    s if s % 2 == 1 => s - 1,
                    s => s - 3,
                };
            }
            if nav & pad::DOWN != 0 {
                sel = match sel {
                    8 => 0,
                    5 | 7 => 8,
                    s if s % 2 == 0 => s + 1,
                    s => s + 3,
                };
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 && sel < 8 {
                sel = [2, 3, 0, 1, 6, 7, 4, 5][sel];
            }
            if was != sel {
                self.move_sound();
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return None;
            }
            // Done (the menu key) checks the party at once, as in the original.
            let done = self.hit(pad::MENU) || sel == 8 && self.hit(pad::OK);
            if self.hit(pad::AUTO) && sel < 8 && sel % 2 == 0 && !ideas.is_empty() {
                // Another name from the game's own list, never one already taken.
                self.ok_sound();
                for _ in 0..20 {
                    let n = &ideas[self.rng.range(0, ideas.len() as i32 - 1) as usize];
                    if !names.contains(n) {
                        names[sel / 2] = n.clone();
                        break;
                    }
                }
            }
            if done || self.hit(pad::OK) {
                if done {
                    if let Some(k) = names.iter().position(|n| n.is_empty()) {
                        self.no_sound();
                        let t = self.t(187);
                        self.note_close(&t);
                        sel = k * 2;
                        continue;
                    }
                    self.ok_sound();
                    if self.confirm_party(&jobs, &names) {
                        return Some((0..4).map(|k| Char::new(&self.d, jobs[k], &names[k])).collect());
                    }
                } else if sel % 2 == 1 {
                    self.ok_sound();
                    if let Some(j) = self.pick_class(jobs[sel / 2]) {
                        jobs[sel / 2] = j;
                    }
                } else {
                    self.ok_sound();
                    if let Some(n) = self.name_entry(&names[sel / 2], &ideas) {
                        names[sel / 2] = n;
                    }
                }
            }
        }
    }
    /// Naming heroes who come with their own names (FFII): each in a frame
    /// with their figure, then Done and the same Yes / No as FFI's party.
    fn name_party(&mut self, party: &mut [Char], ideas: &[String]) -> bool {
        let n = party.len().min(4);
        // Stops: each name in reading order, then Done.
        let mut sel = 0usize;
        loop {
            self.screen = "party";
            let head = self.t(191);
            self.party_frame(&head, "");
            let nl = self.t(110);
            for (k, c) in party.iter().take(n).enumerate() {
                let (x, y) = (20 + (k as i32 % 2) * 308, 58 + (k as i32 / 2) * 146);
                self.figure_of((c.cid, c.job), "Default_00", x + 24, y + 36);
                self.hi.text(x + 134, y + 34, &nl, CYAN);
                self.hi.slot(x + 134, y + 52, 154, 30);
                self.hi.text(x + 146, y + 60, &c.name, if sel == k { YELLOW } else { WHITE });
            }
            let t = self.t(185);
            self.hi.text_c(W / 2, 360, &t, if sel == n { YELLOW } else { WHITE });
            if sel == n {
                self.finger(W / 2 - gfx::text_w(&t) / 2 - 4, 360);
            } else {
                self.finger(20 + (sel as i32 % 2) * 308 + 132, 58 + (sel as i32 / 2) * 146 + 60);
            }
            // FFIII offers names from its list; FFII's heroes have their own.
            let suggest = self.d.game == 3 && !ideas.is_empty();
            let mut b = vec![];
            if suggest && sel < n {
                b.push((Key::X, self.t(193)));
            }
            if sel != n {
                b.push((Key::Menu, self.t(185)));
            }
            self.bar_ok(&b);
            self.end_frame();
            let nav = self.nav();
            let was = sel;
            if nav & pad::UP != 0 {
                sel = if sel == n { n.saturating_sub(1) } else if sel < 2 { n } else { sel - 2 };
            }
            if nav & pad::DOWN != 0 {
                sel = if sel == n { 0 } else if sel + 2 < n { sel + 2 } else { n };
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 && sel < n {
                sel = (sel ^ 1).min(n - 1);
            }
            if was != sel {
                self.move_sound();
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return false;
            }
            // Done (Y) asks at once, as Done itself does in FFII and FFIII.
            let done = self.hit(pad::MENU);
            if done {
                sel = n;
            }
            if suggest && sel < n && self.hit(pad::AUTO) {
                // Another name from the game's own list, never one already taken.
                self.ok_sound();
                for _ in 0..20 {
                    let nm = &ideas[self.rng.range(0, ideas.len() as i32 - 1) as usize];
                    if !party.iter().any(|c| &c.name == nm) {
                        party[sel].name = nm.clone();
                        break;
                    }
                }
            }
            if done || self.hit(pad::OK) {
                if sel == n {
                    if let Some(k) = party.iter().position(|c| c.name.is_empty()) {
                        self.no_sound();
                        let t = self.t(187);
                        self.note_close(&t);
                        sel = k;
                        continue;
                    }
                }
                self.ok_sound();
                if sel == n {
                    let who: Vec<(i32, i32)> = party.iter().map(|c| (c.cid, c.job)).collect();
                    let names: Vec<String> = party.iter().map(|c| c.name.clone()).collect();
                    if self.confirm_names(&who, None, &names) {
                        return true;
                    }
                } else if let Some(nm) = self.name_entry(&party[sel].name, ideas) {
                    party[sel].name = nm;
                }
            }
        }
    }
    /// The last look at the party: names and classes, Yes or No.
    fn confirm_party(&mut self, jobs: &[i32], names: &[String]) -> bool {
        let who: Vec<(i32, i32)> = jobs.iter().map(|&j| (1, j)).collect();
        self.confirm_names(&who, Some(jobs), names)
    }
    /// Figures and names (and classes, when they were chosen), Yes or No.
    fn confirm_names(&mut self, who: &[(i32, i32)], jobs: Option<&[i32]>, names: &[String]) -> bool {
        self.screen = "confirm";
        let behind = self.hi.clone();
        let mut yes = false;
        loop {
            self.hi.restore(&behind);
            self.dim();
            self.hi.window(94, 76, 452, 292);
            for k in 0..who.len().min(4) {
                let (x, y) = (112 + (k as i32 % 2) * 212, 88 + (k as i32 / 2) * 78);
                self.figure_of(who[k], "Default_00", x, y);
                if let Some(jobs) = jobs {
                    self.hi.text(x + 74, y + 14, &names[k], WHITE);
                    let j = self.job_name(jobs[k]);
                    self.hi.text(x + 74, y + 38, &j, WHITE);
                } else {
                    self.hi.text(x + 74, y + 26, &names[k], WHITE);
                }
            }
            let q = self.t(if jobs.is_some() { 188 } else { 384 });
            self.hi.text_c(W / 2, 266, &q, WHITE);
            self.hi.rule(112, 292, 416);
            self.bar_ok(&[]);
            if self.yes_no_row(322, &mut yes) {
                return yes;
            }
        }
    }
    fn pick_class(&mut self, now: i32) -> Option<i32> {
        self.screen = "class";
        let mut sel = (now - 1).clamp(0, 5);
        loop {
            let (head, help) = (self.t(190), self.d.msg(&format!("MSG_JOB_INF_{:02}", sel + 1)).to_string());
            self.party_frame(&head, &help.replace('\n', " "));
            self.figure(now, "Default_00", 200, 56);
            let c = self.t(197);
            self.hi.text(276, 62, &c, CYAN);
            self.hi.slot(276, 80, 154, 30);
            let n = self.job_name(now);
            self.hi.text(288, 88, &n, YELLOW);
            self.hi.rule(22, 124, 596);
            for j in 0..6 {
                let (x, y) = (120 + j % 3 * 200, 138 + j / 3 * 122);
                let n = self.job_name(j + 1);
                self.hi.text_c(x, y, &n, if j == sel { YELLOW } else { WHITE });
                self.figure(j + 1, "Default_00", x - 32, y + 22);
            }
            self.finger(120 + sel % 3 * 200 - 32, 138 + sel / 3 * 122 + 48);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            if nav & (pad::UP | pad::DOWN) != 0 {
                sel = (sel + 3) % 6;
            }
            if nav & pad::LEFT != 0 {
                sel = (sel + 5) % 6;
            }
            if nav & pad::RIGHT != 0 {
                sel = (sel + 1) % 6;
            }
            if nav & pad::DIRS != 0 {
                self.move_sound();
            }
            if self.hit(pad::OK) {
                self.ok_sound();
                return Some(sel + 1);
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return None;
            }
        }
    }
    /// Typing a name with the buttons, in a window over the dimmed party.
    pub fn name_entry(&mut self, now: &str, ideas: &[String]) -> Option<String> {
        let keys: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-'. ".chars().collect();
        let cols = 13usize;
        let rows = keys.len().div_ceil(cols) + 1;
        let mut name: Vec<char> = now.chars().collect();
        let (mut cx, mut cy) = (0usize, 0usize);
        let mut idea = self.rng.range(0, 40) as usize;
        self.screen = "name";
        let behind = self.hi.clone();
        loop {
            self.hi.restore(&behind);
            self.dim();
            self.hi.window(30, 70, 580, 324);
            let t = self.t(191);
            self.hi.text(54, 86, &t, WHITE);
            self.hi.slot(54, 108, 180, 30);
            let shown: String = name.iter().collect();
            self.hi.text(66, 116, &format!("{shown}_"), YELLOW);
            for (k, c) in keys.iter().enumerate() {
                let (x, y) = (76 + (k % cols) as i32 * 40, 162 + (k / cols) as i32 * 34);
                let on = cy * cols + cx == k;
                self.hi.text(x, y, &(if *c == ' ' { '_' } else { *c }).to_string(), if on { YELLOW } else { WHITE });
            }
            let y = 162 + (rows - 1) as i32 * 34;
            let opts = [self.t(193), "<-".to_string(), self.t(185)];
            const OX: [i32; 3] = [76, 340, 470];
            for (k, o) in opts.iter().enumerate() {
                self.hi.text(OX[k], y, o, if cy == rows - 1 && cx == k { YELLOW } else { CYAN });
            }
            if cy == rows - 1 {
                self.finger(OX[cx.min(2)] - 2, y);
            } else {
                self.finger(74 + cx as i32 * 40, 162 + cy as i32 * 34);
            }
            let b = [(Key::X, self.t(193)), (Key::Menu, self.t(185))];
            self.bar_ok(&b);
            self.end_frame();
            let nav = self.nav();
            let width = |r: usize| if r == rows - 1 { 3 } else { cols };
            if nav & (pad::UP | pad::DOWN) != 0 {
                let from = cy;
                cy = if nav & pad::UP != 0 { (cy + rows - 1) % rows } else { (cy + 1) % rows };
                // Between the letters and the three words below, keep roughly the same place.
                if cy == rows - 1 {
                    cx = if cx < 6 { 0 } else if cx < 9 { 1 } else { 2 };
                } else if from == rows - 1 {
                    cx = [0, 7, 10][cx.min(2)];
                }
            }
            if nav & pad::LEFT != 0 {
                cx = (cx + width(cy) - 1) % width(cy);
            }
            if nav & pad::RIGHT != 0 {
                cx = (cx + 1) % width(cy);
            }
            if nav & pad::DIRS != 0 {
                self.move_sound();
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                if name.pop().is_none() {
                    return None;
                }
            }
            let ok = self.hit(pad::OK);
            let on = if cy == rows - 1 { cx as i32 } else { -1 };
            if self.hit(pad::AUTO) || ok && on == 0 {
                self.ok_sound();
                name = ideas.get(idea % ideas.len().max(1)).map_or(vec![], |s| s.chars().collect());
                idea += 7;
            } else if self.hit(pad::MENU) || ok && on == 2 {
                if name.iter().all(|c| c.is_whitespace()) {
                    self.no_sound();
                } else {
                    self.ok_sound();
                    return Some(name.iter().collect::<String>().trim().to_string());
                }
            } else if ok && on == 1 {
                self.ok_sound();
                name.pop();
            } else if ok {
                if let Some(&c) = keys.get(cy * cols + cx) {
                    name.push(c);
                    if name.len() > NAME_MAX || gfx::text_w(&name.iter().collect::<String>()) > NAME_W {
                        name.pop();
                        self.no_sound();
                    } else {
                        self.ok_sound();
                    }
                }
            }
        }
    }
}
