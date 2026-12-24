//! Saved games and settings, as small JSON files in `saves/`.
use crate::game::Game;
use crate::rules::{Options, State};
use std::path::{Path, PathBuf};

pub const SLOTS: usize = 10;
/// The quick save has a file of its own.
pub const QUICK: usize = 99;

pub fn load_options(dir: &Path) -> Options {
    let mut o: Options = std::fs::read(dir.join("options.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    if o.levels < 1 {
        // Volumes saved on the old scale start again at the original's.
        (o.bgm, o.se, o.levels) = (5, 5, 1);
    }
    o
}
pub fn save_options(dir: &Path, o: &Options) {
    let _ = std::fs::create_dir_all(dir);
    if let Ok(t) = serde_json::to_vec_pretty(o) {
        let _ = std::fs::write(dir.join("options.json"), t);
    }
}
/// 0 is the autosave, 1.. the player's own slots.
pub fn slot_path(dir: &Path, slot: usize) -> PathBuf {
    if slot == 0 {
        dir.join("autosave.json")
    } else if slot == QUICK {
        dir.join("quicksave.json")
    } else {
        dir.join(format!("save{slot:02}.json"))
    }
}
pub fn read(dir: &Path, slot: usize) -> Option<State> {
    serde_json::from_slice(&std::fs::read(slot_path(dir, slot)).ok()?).ok()
}
pub fn write(dir: &Path, slot: usize, s: &State) -> bool {
    let _ = std::fs::create_dir_all(dir);
    let Ok(t) = serde_json::to_vec(s) else { return false };
    let p = slot_path(dir, slot);
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, t).is_ok() && std::fs::rename(&tmp, &p).is_ok()
}

impl Game {
    pub fn autosave(&mut self) {
        if self.s.party.is_empty() || self.driver_blocks_saves() {
            return;
        }
        write(&self.dirs.saves.clone(), 0, &self.s);
    }
    fn driver_blocks_saves(&self) -> bool {
        self.driver.as_ref().is_some_and(|d| d.no_saves())
    }
    pub fn area_name(&self, map: i32) -> String {
        let a = self.d.i("map", map, "area_id");
        let k = self.d.s("area", a, "area_name").to_string();
        if k.is_empty() || k == "None" {
            String::new()
        } else {
            self.fill_text(self.d.msg(&k))
        }
    }
    /// The list of saves.  Saving returns `None`; loading returns the state picked.
    pub fn save_screen(&mut self, loading: bool) -> Option<State> {
        use crate::gfx::{GREY, WHITE, YELLOW};
        use crate::platform as pad;
        self.screen = if loading { "load" } else { "save" };
        let mut slots: Vec<usize> = (1..=SLOTS).collect();
        if loading {
            slots.splice(0..0, [0, QUICK]);
        }
        let n = slots.len();
        let mut saves: Vec<Option<State>> = slots.iter().map(|&s| read(&self.dirs.saves, s)).collect();
        let mut sel = saves.iter().position(|s| s.is_some()).filter(|_| loading).unwrap_or(0);
        const PER: usize = 5;
        let mut top = 0usize;
        loop {
            top = top.min(sel).max((sel + 1).saturating_sub(PER));
            self.backdrop();
            self.hi.window(8, 8, 164, 36);
            let t = self.t(if loading { 375 } else { 49 });
            self.hi.text_c(90, 19, &t, WHITE);
            self.hi.window(176, 8, 456, 36);
            let t = self.t(if loading { 383 } else { 217 });
            self.hi.text(192, 19, &t, WHITE);
            self.hi.window(8, 48, 624, 388);
            for (k, s) in saves.iter().enumerate().skip(top).take(PER) {
                let y = 54 + (k - top) as i32 * 75;
                if k > top {
                    self.hi.rule(22, y, 584);
                }
                let c = if k == sel { YELLOW } else if s.is_some() || !loading { WHITE } else { GREY };
                let name = match slots[k] {
                    0 => self.t(215),
                    QUICK => self.t(216),
                    n => format!("{} {n}", self.t(89)),
                };
                self.hi.text(48, y + 16, &name, c);
                let Some(s) = s else {
                    let t = self.t(91);
                    self.hi.text(210, y + 32, &t, GREY);
                    continue;
                };
                for (j, c) in s.party.iter().enumerate() {
                    self.figure_of((c.cid, c.job), "Default_00", 196 + j as i32 * 46, y + 7);
                }
                if let Some(l) = s.party.first() {
                    let t = format!("{} {}", self.t(52), l.lv);
                    self.hi.text(48, y + 44, &t, WHITE);
                }
                let area = self.area_name(s.at.map);
                self.hi.text_r(602, y + 16, &area, WHITE);
                let t = s.secs as i64;
                self.hi.text_r(602, y + 44, &format!("{:02}:{:02}", t / 3600, t / 60 % 60), WHITE);
            }
            self.scroll_marks(8, 48, 624, 388, top, PER, n);
            self.hand(44, 70 + (sel - top) as i32 * 75, false);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            if nav & pad::UP != 0 {
                sel = (sel + n - 1) % n;
                self.move_sound();
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % n;
                self.move_sound();
            }
            if self.hit(pad::PGUP) {
                sel = sel.saturating_sub(PER);
            }
            if self.hit(pad::PGDN) {
                sel = (sel + PER).min(n - 1);
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return None;
            }
            if self.hit(pad::OK) {
                if loading {
                    if saves[sel].is_none() {
                        self.no_sound();
                        continue;
                    }
                    self.ok_sound();
                    let q = self.t(219);
                    if self.ask_over(&q, true) {
                        return saves[sel].take();
                    }
                } else {
                    if saves[sel].is_some() {
                        let q = self.t(213);
                        if !self.ask_over(&q, true) {
                            continue;
                        }
                    }
                    self.store(slots[sel]);
                    return None;
                }
            }
        }
    }
    /// Writes a save and says how it went.
    pub fn store(&mut self, slot: usize) {
        let ok = self.driver_blocks_saves() || write(&self.dirs.saves.clone(), slot, &self.s);
        self.se(if ok { 905 } else { 4 });
        let t = self.t(match (ok, slot == QUICK) {
            (true, true) => 218,
            (true, false) => 212,
            (false, true) => 292,
            (false, false) => 290,
        });
        self.note(&t);
    }
}
