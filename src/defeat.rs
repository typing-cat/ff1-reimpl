//! What follows a lost fight, as in the originals: the message stays until a
//! key is pressed, the picture fades, and the last save is offered (FFVI
//! first shows its leader alone in the dark, `sc_e_0258_1`; MECHANICS.md,
//! "Defeat").
use crate::gfx::{self, WHITE, YELLOW};
use crate::game::{Game, H, W};
use crate::platform as pad;
use crate::rules::State;
use crate::script::Flow;

impl Game {
    /// From the lost fight to a game to go on with, or to the title.
    pub fn after_defeat(&mut self) -> Flow {
        if self.d.game == 6 {
            for c in &mut self.s.party {
                c.cond.clear();
                c.hp = c.hp.max(1);
            }
            self.f.fade = (0xff000000, 1.0);
            self.enter_map(584, 1);
            self.f.title = None;
            // The scene asks to go on by itself ("コンティニュー表示").
            return self.run_script("sc_e_0258_1", 584);
        }
        match self.offer_last_save() {
            Some(s) => {
                self.s = s;
                Flow::Reload
            }
            None => Flow::Title,
        }
    }
    /// The save written last, whichever kind it is.
    fn last_save(&self) -> Option<(usize, State)> {
        let slots = [0, crate::save::QUICK].into_iter().chain(1..=crate::save::SLOTS);
        let when = |&s: &usize| std::fs::metadata(crate::save::slot_path(&self.dirs.saves, s)).and_then(|m| m.modified()).ok();
        let slot = slots.filter(|s| when(s).is_some()).max_by_key(|s| when(s))?;
        Some((slot, crate::save::read(&self.dirs.saves, slot)?))
    }
    /// "Start from recent save data?"; after a No, the list of saves or the
    /// title.  Nothing saved yet: the title.
    pub fn offer_last_save(&mut self) -> Option<State> {
        let (slot, s) = self.last_save()?;
        let screen = std::mem::replace(&mut self.screen, "continue");
        let mut yes = true;
        let picked = loop {
            self.hi.clear(0xff000000);
            let (x, y, w) = (112, 118, W - 224);
            self.hi.window(x, y, w, 36);
            let t = self.t(375);
            self.hi.text(x + 16, y + 11, &t, WHITE);
            self.hi.window(x, y + 40, w, 196);
            let name = match slot {
                0 => self.t(215),
                crate::save::QUICK => self.t(216),
                n => format!("{} {n}", self.t(89)),
            };
            self.hi.text(x + 20, y + 54, &name, YELLOW);
            let area = self.area_name(s.at.map);
            self.hi.text_r(x + w - 20, y + 54, &area, WHITE);
            let secs = s.secs as i64;
            self.hi.text_r(x + w - 20, y + 80, &format!("{:02}:{:02}", secs / 3600, secs / 60 % 60), WHITE);
            for (j, c) in s.party.iter().take(5).enumerate() {
                self.figure_of((c.cid, c.job), "Default_00", x + 130 + j as i32 * 44, y + 78);
            }
            if let Some(l) = s.party.first() {
                self.hi.text(x + 20, y + 92, &l.name, WHITE);
                let t = format!("{} {}", self.t(52), l.lv);
                self.hi.text(x + 20, y + 116, &t, WHITE);
            }
            let q = self.t(335);
            self.hi.text_c(W / 2, y + 156, &q, WHITE);
            self.hi.rule(x + 14, y + 182, w - 28);
            if self.yes_no_row(y + 198, &mut yes) {
                break yes;
            }
        };
        let out = if picked { Some(s) } else { self.other_ways() };
        self.screen = screen;
        out
    }
    fn other_ways(&mut self) -> Option<State> {
        let items = vec![self.t(375), self.d.msg("MSG_CFG_INF_06").to_string()];
        let w = items.iter().map(|t| gfx::text_w(t)).max().unwrap_or(0) + 80;
        loop {
            match self.choose((W - w) / 2, H / 2 - 40, w, &items, 0, &mut |g| g.hi.clear(0xff000000)) {
                Some(0) => {
                    if let Some(s) = self.save_screen(true) {
                        return Some(s);
                    }
                }
                Some(_) => return None,
                None => {}
            }
        }
    }
}

/// The message of a lost fight stays until a key; then a second to black.
pub fn told(g: &mut Game, draw: &mut dyn FnMut(&mut Game)) {
    let mut k = 0.0f32;
    // The original takes keys after 0.4 s.
    while k < 0.4 || !g.hit(pad::OK) {
        draw(g);
        g.end_frame();
        k += g.dt;
    }
    let mut k = 0.0f32;
    while k < 1.0 {
        draw(g);
        g.hi.fade(0xff000000, k);
        g.end_frame();
        k += g.dt;
    }
    g.hi.clear(0xff000000);
}
