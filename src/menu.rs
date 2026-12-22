//! The main menu and everything opened from it, the pause menu and the map view.
use crate::data::Kind;
use crate::game::{Game, W};
use crate::gfx::{self, CYAN, GREEN, GREY, RED, WHITE, YELLOW};
use crate::platform as pad;
use crate::rules::*;
use crate::script::Flow;
use crate::ui::{Key, LW, RW, RX};

/// Where each command stands in the left column.
const ITEMS: usize = 0;
const MAGIC: usize = 1;
const EQUIP: usize = 2;
const STATUS: usize = 3;
const ORDER: usize = 4;
/// The words for the five places gear goes, in the game's own numbers.
const SLOT_WORDS: [i32; 5] = [71, 72, 74, 73, 75];

impl Game {
    // ---- main menu --------------------------------------------------------
    pub fn main_menu(&mut self) -> Flow {
        let mut sel = 0usize;
        loop {
            self.screen = "menu";
            let items = self.menu_words();
            self.backdrop();
            self.party_panel(None);
            self.left_column(sel, false);
            let b = [(Key::Menu, self.t(105)), (Key::Dirs, self.t(46)), (Key::Ok, self.t(184)), (Key::Back, self.t(2))];
            self.bar(&b);
            self.end_frame();
            let nav = self.nav();
            if nav & pad::UP != 0 {
                sel = (sel + items.len() - 1) % items.len();
                self.move_sound();
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % items.len();
                self.move_sound();
            }
            if self.hit(pad::BACK) || self.hit(pad::MENU) {
                self.back_sound();
                self.screen = "field";
                return Flow::Go;
            }
            // Sideways goes straight to changing places.
            let side = nav & (pad::LEFT | pad::RIGHT) != 0;
            if side || self.hit(pad::OK) {
                if side {
                    sel = ORDER;
                }
                if !items[sel].1 {
                    self.no_sound();
                    continue;
                }
                self.ok_sound();
                let mut r = Flow::Go;
                match sel {
                    ITEMS => r = self.items_menu(),
                    MAGIC => r = self.magic_menu(),
                    EQUIP => {
                        if let Some(w) = self.pick_member(sel, None) {
                            self.equip_menu(w);
                        }
                    }
                    STATUS => {
                        if let Some(w) = self.pick_member(sel, None) {
                            self.status(w);
                        }
                    }
                    ORDER => self.order(),
                    5 => {
                        if self.config() {
                            r = Flow::Title;
                        }
                    }
                    6 => {
                        let q = self.t(217);
                        if self.ask_over(&q, true) {
                            self.store(crate::save::QUICK);
                        }
                    }
                    7 => {
                        self.save_screen(false);
                    }
                    _ => {
                        if let Some(s) = self.save_screen(true) {
                            self.s = s;
                            r = Flow::Reload;
                        }
                    }
                }
                if !matches!(r, Flow::Go) {
                    return r;
                }
            }
        }
    }
    /// The hand moves over the party while command `cmd` waits.
    pub fn pick_member(&mut self, cmd: usize, start: Option<usize>) -> Option<usize> {
        let mut sel = start.unwrap_or(0);
        loop {
            self.backdrop();
            self.party_panel(Some((sel, false)));
            self.left_column(cmd, true);
            if let Some(a) = start.filter(|&a| cmd == ORDER && a != sel) {
                self.hand(RX + 91, 48 + a as i32 * 97, true);
            }
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            let n = self.s.party.len();
            if nav & pad::UP != 0 {
                sel = (sel + n - 1) % n;
                self.move_sound();
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % n;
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
    fn order(&mut self) {
        let mut at = None;
        while let Some(a) = self.pick_member(ORDER, at) {
            if let Some(b) = self.pick_member(ORDER, Some(a)) {
                self.s.party.swap(a, b);
                self.rebuild_men();
                at = Some(b);
            } else {
                at = Some(a);
            }
        }
    }

    /// A scrolling list of things with counts beside the commands; returns the index picked.
    fn list(&mut self, cmd: usize, title: &str, rows: &[(String, String, u32)], sel: &mut usize, info: &dyn Fn(&Game, usize) -> String) -> Option<usize> {
        const PER: usize = 11;
        let n = rows.len();
        *sel = (*sel).min(n.saturating_sub(1));
        let mut top = 0usize;
        loop {
            top = top.min(*sel).max((*sel + 1).saturating_sub(PER));
            self.backdrop();
            self.left_column(cmd, true);
            self.hi.window(RX, 8, RW, 36);
            self.hi.text(RX + 16, 19, title, WHITE);
            self.hi.window(RX, 48, RW, 308);
            if n == 0 {
                let t = self.t(if cmd == MAGIC { 65 } else { 60 });
                self.hi.text(RX + 44, 62, &t, GREY);
            }
            for (k, r) in rows.iter().enumerate().skip(top).take(PER) {
                let y = 62 + (k - top) as i32 * 26;
                let c = if k == *sel { YELLOW } else { r.2 };
                self.label(RX + 44, y, &r.0, c);
                self.hi.text_r(RX + RW - 32, y, &r.1, c);
            }
            self.scroll_marks(RX, 48, RW, 308, top, PER, n);
            if n > 0 {
                self.hand(RX + 40, 62 + (*sel - top) as i32 * 26, false);
            }
            let t = if n > 0 { info(self, *sel) } else { String::new() };
            self.info_box(&t);
            let pages = (Key::Pages, self.t(104));
            if n > PER {
                self.bar_ok(&[pages]);
            } else {
                self.bar_ok(&[]);
            }
            self.end_frame();
            let nav = self.nav();
            if n > 0 {
                let was = *sel;
                if nav & pad::UP != 0 {
                    *sel = (*sel + n - 1) % n;
                }
                if nav & pad::DOWN != 0 {
                    *sel = (*sel + 1) % n;
                }
                if nav & pad::LEFT != 0 || self.hit(pad::PGUP) {
                    *sel = sel.saturating_sub(PER);
                }
                if nav & pad::RIGHT != 0 || self.hit(pad::PGDN) {
                    *sel = (*sel + PER).min(n - 1);
                }
                if was != *sel {
                    self.move_sound();
                }
                if self.hit(pad::OK) {
                    self.ok_sound();
                    return Some(*sel);
                }
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return None;
            }
        }
    }
    /// The description box at the foot of the right-hand side.
    pub fn info_box(&mut self, t: &str) {
        self.hi.window(RX, 360, RW, 76);
        for (k, l) in gfx::wrap(&t.replace('\n', " "), RW - 32).iter().take(2).enumerate() {
            self.hi.text(RX + 16, 374 + k as i32 * 26, l, WHITE);
        }
    }

    fn items_menu(&mut self) -> Flow {
        let mut sel = 0;
        loop {
            self.screen = "items";
            let items: Vec<(i32, i32)> = self.s.items.clone();
            let rows: Vec<(String, String, u32)> = items
                .iter()
                .map(|&(c, n)| {
                    let usable = matches!(self.d.kind(c), Kind::Item(v) if self.d.i("item", v, "menu_function_group_id") > 0);
                    (self.d.name(c).to_string(), if self.d.is_key_item(c) { String::new() } else { n.to_string() }, if usable { WHITE } else { GREY })
                })
                .collect();
            let title = self.t(42);
            let Some(k) = self.list(ITEMS, &title, &rows, &mut sel, &|g, i| g.d.info(items.get(i).map_or(0, |x| x.0)).to_string()) else { return Flow::Go };
            let c = items[k].0;
            let Kind::Item(v) = self.d.kind(c) else { continue };
            let fg = self.d.i("item", v, "menu_function_group_id");
            if fg == 0 {
                self.no_sound();
                continue;
            }
            let f = self.d.functions(fg);
            if f.first().is_some_and(|f| f[0] == 28) {
                // Tents and the like: only where saving is allowed.
                let ok = self.s.at.map == 1 || self.d.i("map", self.s.at.map, "save_availability") != 0;
                if !ok || self.s.ride != 1 {
                    self.no_sound();
                    continue;
                }
                self.s.take(c, 1);
                let n = self.d.s("script", f[0][1], "script_name").to_string();
                let name = if n.is_empty() || n == "None" { format!("sc_itm_{}", 16 + f[0][1] - 800) } else { n };
                self.screen = "field";
                let map = self.s.at.map;
                let heal = [30, 60, 999][(f[0][1] - 800).clamp(0, 2) as usize];
                for ch in self.s.party.iter_mut().filter(|c| c.alive()) {
                    ch.hp = (ch.hp + if heal == 999 { ch.mhp } else { heal }).min(ch.mhp);
                    if heal >= 60 {
                        let l = if heal == 999 { 8 } else { 4 };
                        for i in 0..l {
                            ch.charges[i] = ch.max_charges[i];
                        }
                    }
                }
                return self.run_script(&name, map);
            }
            let power = self.d.i("item", v, "standard_value");
            let range = self.d.i("item", v, "menu_renge_id");
            if let Some(w) = if range == 2 { Some(9) } else { self.pick_member(ITEMS, None) } {
                if self.field_effect(fg, power, 0, w) {
                    self.s.take(c, 1);
                    self.se(self.d.i("item", v, "menu_se_asset_id"));
                } else {
                    self.no_sound();
                }
            }
        }
    }
    /// Healing outside of battle.  `who` 9 means everyone.
    fn field_effect(&mut self, fg: i32, power: i32, caster: usize, who: usize) -> bool {
        let targets: Vec<usize> = if who == 9 { (0..self.s.party.len()).collect() } else { vec![who] };
        let int = self.s.party.get(caster).map_or(0, |c| c.int);
        let mut any = false;
        for t in targets {
            for f in self.d.functions(fg) {
                let c = &mut self.s.party[t];
                match f[0] {
                    1 if f[2] == 20 => {
                        for l in 0..8 {
                            if c.charges[l] < c.max_charges[l] {
                                c.charges[l] = (c.charges[l] + power).min(c.max_charges[l]);
                                any = true;
                            }
                        }
                    }
                    1 => {
                        if c.hp > 0 && !c.cond.contains(&STONE) && c.hp < c.mhp {
                            let n = if f[1] == 1 { power } else { crate::battle::heal_amount(&mut self.rng, int, power, f[3], c.luck) };
                            c.hp = (c.hp + n).min(c.mhp);
                            any = true;
                        }
                    }
                    11 => {
                        if c.cond.remove(&f[1]) {
                            if f[1] == KO {
                                c.hp = 1;
                            }
                            any = true;
                        } else if f[1] == KO {
                            break;
                        }
                    }
                    12 => {
                        let l = self.d.cond_group(f[1]);
                        let before = c.cond.len();
                        c.cond.retain(|k| !l.contains(k));
                        any |= before != c.cond.len();
                    }
                    _ => {}
                }
            }
        }
        any
    }
    fn magic_menu(&mut self) -> Flow {
        let Some(mut w) = self.pick_member(MAGIC, None) else { return Flow::Go };
        let mut sel = 0;
        loop {
            self.screen = "magic";
            let c = self.s.party[w].clone();
            // Eight levels, each with its charges and three places.
            let mut top = 0usize;
            let pick = loop {
                let row = sel / 3;
                top = top.min(row).max((row + 1).saturating_sub(4));
                self.backdrop();
                self.left_column(MAGIC, true);
                self.member_head(w);
                self.hi.window(RX, 48, RW, 308);
                for l in top..(top + 4).min(8) {
                    let y = 58 + (l - top) as i32 * 73;
                    if l > top {
                        self.hi.rule(RX + 12, y - 4, RW - 34);
                    }
                    let t = format!("{}{}", self.t(52), l + 1);
                    self.hi.text(RX + 16, y + 6, &t, CYAN);
                    self.hi.text(RX + 80, y + 6, &format!("{}/{}", c.charges[l], c.max_charges[l]), WHITE);
                    for k in 0..3usize {
                        let (x, yy) = (RX + 44 + k as i32 * 136, y + 36);
                        let s = c.spells[l][k];
                        let on = sel == l * 3 + k;
                        if s == 0 {
                            self.hi.text(x, yy, "-", if on { YELLOW } else { GREY });
                        } else {
                            let ok = self.d.i("ability", s, "menu_function_group_id") > 0 && c.charges[l] > 0;
                            let content = self.d.content_of_ability(s);
                            self.row_name(x, yy, content, if on { YELLOW } else if ok { WHITE } else { GREY });
                        }
                        if on {
                            self.hand(x - 4, yy, false);
                        }
                    }
                }
                self.scroll_marks(RX, 48, RW, 308, top, 4, 8);
                let s = c.spells[sel / 3][sel % 3];
                let t = if s == 0 { String::new() } else { self.d.info(self.d.content_of_ability(s)).to_string() };
                self.info_box(&t);
                self.bar_ok(&[]);
                self.end_frame();
                let nav = self.nav();
                if nav & pad::DIRS != 0 {
                    self.move_sound();
                }
                if nav & pad::UP != 0 {
                    sel = (sel + 21) % 24;
                }
                if nav & pad::DOWN != 0 {
                    sel = (sel + 3) % 24;
                }
                if nav & pad::LEFT != 0 {
                    sel = sel / 3 * 3 + (sel + 2) % 3;
                }
                if nav & pad::RIGHT != 0 {
                    sel = sel / 3 * 3 + (sel + 1) % 3;
                }
                if let Some(n) = self.turn_member(w) {
                    w = n;
                    break None;
                }
                if self.hit(pad::BACK) {
                    self.back_sound();
                    return Flow::Go;
                }
                if self.hit(pad::OK) {
                    if s == 0 {
                        self.no_sound();
                        continue;
                    }
                    self.ok_sound();
                    break Some((s, sel / 3));
                }
            };
            let Some((s, l)) = pick else { continue };
            let fg = self.d.i("ability", s, "menu_function_group_id");
            if fg == 0 || c.charges[l] == 0 || c.cond.contains(&SILENCE) {
                // Unused spells can be forgotten to make room.
                let q = self.d.sys(64).to_string();
                if fg == 0 && self.ask_over(&q, false) {
                    for x in self.s.party[w].spells[l].iter_mut() {
                        if *x == s {
                            *x = 0;
                        }
                    }
                }
                continue;
            }
            let f = self.d.functions(fg);
            if let Some(f) = f.first().filter(|f| f[0] == 28) {
                // Teleport and Exit, inside dungeons only.
                let inside = self.s.at.map != 1 && !self.s.telepo.is_empty();
                if !inside {
                    self.no_sound();
                    continue;
                }
                self.s.party[w].charges[l] -= 1;
                let name = if f[1] == 850 { "sc_tp_42" } else { "sc_dtp_47" };
                self.screen = "field";
                let map = self.s.at.map;
                return self.run_script(name, map);
            }
            let range = self.d.i("ability", s, "menu_renge_id");
            let power = self.d.i("ability", s, "standard_value");
            let t = if range == 2 { Some(9) } else { self.pick_member(MAGIC, Some(w)) };
            if let Some(t) = t {
                if self.field_effect(fg, power, w, t) {
                    self.s.party[w].charges[l] -= 1;
                    self.se(self.d.i("ability", s, "menu_se_asset_id").max(932));
                } else {
                    self.no_sound();
                }
            }
        }
    }
    /// The name bar with the marks for changing to the next member.
    fn member_head(&mut self, w: usize) {
        self.hi.window(RX, 8, RW, 36);
        self.member_line(w, 19);
    }
    fn member_line(&mut self, w: usize, y: i32) {
        let c = &self.s.party[w];
        let t = format!("{}  {}", c.name, self.job_name(c.job));
        self.hi.text_c(RX + RW / 2, y, &t, WHITE);
        let (l, r) = if self.p.pad_used { ("LB", "RB") } else { ("2", "3") };
        self.hi.tri(RX + 22, y + 7, 6, 3, WHITE);
        self.hi.text(RX + 34, y, l, CYAN);
        self.hi.text_r(RX + RW - 34, y, r, CYAN);
        self.hi.tri(RX + RW - 22, y + 7, 6, 1, WHITE);
    }
    /// The next or previous member when a page button was pressed.
    fn turn_member(&mut self, w: usize) -> Option<usize> {
        let n = self.s.party.len();
        let to = if self.hit(pad::PGUP) {
            (w + n - 1) % n
        } else if self.hit(pad::PGDN) {
            (w + 1) % n
        } else {
            return None;
        };
        self.move_sound();
        Some(to)
    }

    // ---- equipment ----------------------------------------------------------
    /// Attack, accuracy, defence and evasion; with `new`, how each would change.
    fn stat_box(&mut self, now: &Stats, new: Option<&Stats>) {
        self.hi.window(RX, 268, RW, 88);
        let n = new.unwrap_or(now);
        let v = [(84, now.atk, n.atk, ""), (85, percent(now.acc), percent(n.acc), " %"), (86, now.def, n.def, ""), (87, percent(now.eva), percent(n.eva), " %")];
        self.hi.fill(RX + RW / 2, 280, 1, 64, 0xffd8dcf0);
        for (k, (t, a, b, unit)) in v.into_iter().enumerate() {
            let (x, y) = (RX + 16 + (k as i32 / 2) * 220, 284 + (k as i32 % 2) * 32);
            let t = self.t(t);
            self.hi.text(x, y, &t, CYAN);
            if new.is_none() {
                self.hi.text_r(x + 196, y, &format!("{a}{unit}"), WHITE);
                continue;
            }
            self.hi.text_r(x + 132, y, &a.to_string(), WHITE);
            let c = if b > a { GREEN } else if b < a { RED } else { WHITE };
            if b != a {
                self.hi.slant(x + 136, y - 1, b > a, c);
            }
            self.hi.text_r(x + 196, y, &format!("{b}{unit}"), c);
        }
    }
    pub fn equip_menu(&mut self, start: usize) {
        let mut w = start;
        let mut mode = 0usize;
        // `None` while choosing between Equip, Optimal and Remove All.
        let mut slot: Option<usize> = None;
        loop {
            self.screen = "equip";
            let c = self.s.party[w].clone();
            self.backdrop();
            self.left_column(EQUIP, true);
            self.hi.window(RX, 8, RW, 36);
            for (k, n) in [44, 66, 68].into_iter().enumerate() {
                let x = RX + 48 + k as i32 * 140;
                let t = self.t(n);
                self.hi.text(x, 19, &t, if k == mode { YELLOW } else { WHITE });
                if k == mode {
                    self.hand(x - 4, 19, slot.is_some());
                }
            }
            self.hi.window(RX, 48, RW, 216);
            self.member_line(w, 60);
            self.hi.rule(RX + 14, 82, RW - 28);
            for s in 0..5usize {
                let (x, y) = slot_place(s);
                let t = self.t(SLOT_WORDS[s]);
                self.hi.text(x, y, &t, CYAN);
                self.hi.fill(x, y + 40, 172, 1, 0xff7888d8);
                let on = slot == Some(s);
                self.gear_name(x + 8, y + 22, c.gear[s], if on { YELLOW } else { WHITE });
                if on {
                    self.hand(x + 4, y + 22, false);
                }
            }
            self.figure(c.job, "Default_00", RX + RW / 2 - 32, 136);
            let st = c.stats(&self.d);
            self.stat_box(&st, None);
            let t = slot.map(|s| c.gear[s]).filter(|&x| x != 0).map_or(String::new(), |x| self.about(x));
            self.info_box(&t);
            self.bar_ok(&[]);
            self.end_frame();
            if let Some(n) = self.turn_member(w) {
                w = n;
                continue;
            }
            let nav = self.nav();
            if nav & pad::DIRS != 0 {
                self.move_sound();
            }
            match slot {
                None => {
                    if nav & pad::LEFT != 0 {
                        mode = (mode + 2) % 3;
                    }
                    if nav & pad::RIGHT != 0 {
                        mode = (mode + 1) % 3;
                    }
                    if self.hit(pad::BACK) {
                        self.back_sound();
                        return;
                    }
                    if self.hit(pad::OK) || mode == 0 && nav & pad::DOWN != 0 {
                        match mode {
                            0 => {
                                self.ok_sound();
                                slot = Some(0);
                            }
                            1 => {
                                self.se(903);
                                self.s.equip_best(&self.d, w);
                            }
                            _ => {
                                self.se(903);
                                for s in 0..5 {
                                    self.s.equip(w, s, 0);
                                }
                            }
                        }
                    }
                }
                Some(s) => {
                    // Weapon, shield and arms on the left; head and body on the right.
                    let mut to = s;
                    if nav & pad::DOWN != 0 {
                        to = [1, 4, 3, 2, 0][s];
                    }
                    if nav & pad::UP != 0 {
                        to = [4, 0, 3, 2, 1][s];
                    }
                    if nav & (pad::LEFT | pad::RIGHT) != 0 {
                        to = [3, 2, 1, 0, 2][s];
                    }
                    slot = Some(to);
                    if self.hit(pad::BACK) {
                        self.back_sound();
                        slot = None;
                    } else if self.hit(pad::OK) {
                        self.ok_sound();
                        self.pick_gear(w, to);
                    }
                }
            }
        }
    }
    fn gear_name(&mut self, x: i32, y: i32, content: i32, c: u32) {
        if content == 0 {
            let t = self.t(70);
            self.hi.text(x, y, &t, c);
        } else {
            self.row_name(x, y, content, c);
        }
    }
    fn pick_gear(&mut self, w: usize, slot: usize) {
        const PER: usize = 7;
        let c = self.s.party[w].clone();
        let now = c.stats(&self.d);
        let mut opts: Vec<(i32, i32)> = vec![(0, 0)];
        opts.extend(self.s.items.iter().copied().filter(|&(x, _)| slot_of(&self.d, x) == Some(slot) && c.can_equip(&self.d, x)));
        let n = opts.len();
        let mut sel = usize::from(n > 1);
        let mut top = 0usize;
        loop {
            top = top.min(sel).max((sel + 1).saturating_sub(PER));
            self.backdrop();
            self.left_column(EQUIP, true);
            self.hi.window(RX, 8, RW, 36);
            let t = self.t(101);
            self.hi.text(RX + 16, 19, &t, WHITE);
            self.hi.window(RX, 48, 244, 216);
            for (k, &(x, m)) in opts.iter().enumerate().skip(top).take(PER) {
                let y = 64 + (k - top) as i32 * 27;
                let col = if k == sel { YELLOW } else { WHITE };
                if x == 0 {
                    let t = self.t(67);
                    self.hi.text(RX + 40, y, &t, col);
                } else {
                    self.row_name(RX + 40, y, x, col);
                    self.hi.text_r(RX + 228, y, &m.to_string(), col);
                }
            }
            self.scroll_marks(RX, 48, 244, 216, top, PER, n);
            self.hand(RX + 36, 64 + (sel - top) as i32 * 27, false);
            // The member, the place being changed in full, the rest small.
            let bx = RX + 248;
            self.hi.window(bx, 48, RW - 248, 216);
            self.hi.text_c(bx + (RW - 248) / 2, 60, &c.name, WHITE);
            self.hi.rule(bx + 12, 80, RW - 272);
            let t = self.t(SLOT_WORDS[slot]);
            self.hi.text(bx + 14, 90, &t, CYAN);
            self.gear_name(bx + 18, 112, c.gear[slot], WHITE);
            self.figure(c.job, "Default_00", bx + 10, 160);
            for (k, s) in (0..5).filter(|&s| s != slot).enumerate() {
                let t = if c.gear[s] == 0 { self.t(70) } else { crate::data::icon_of(self.d.name(c.gear[s])).1.to_string() };
                self.hi.text_s(bx + 84, 150 + k as i32 * 24, &t, 0xffc8ccf0, 1);
            }
            let mut t = c.clone();
            t.gear[slot] = opts[sel].0;
            let after = t.stats(&self.d);
            self.stat_box(&now, Some(&after));
            let t = if opts[sel].0 == 0 { String::new() } else { self.about(opts[sel].0) };
            self.info_box(&t);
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
            if self.hit(pad::BACK) {
                self.back_sound();
                return;
            }
            if self.hit(pad::OK) {
                self.se(903);
                self.s.equip(w, slot, opts[sel].0);
                return;
            }
        }
    }
    fn status(&mut self, start: usize) {
        let mut w = start;
        self.screen = "status";
        loop {
            self.backdrop();
            self.left_column(STATUS, true);
            let c = self.s.party[w].clone();
            let st = c.stats(&self.d);
            self.member_head(w);
            self.hi.window(RX, 48, RW, 388);
            self.figure(c.job, if c.hp == 0 { "Down_00" } else { "Default_00" }, RX + 24, 62);
            let ail = self.ailments(&c);
            self.hi.text(RX + 24, 134, &ail, RED);
            let (l, h, m) = (self.t(52), self.t(53), self.t(283));
            self.pair(RX + 120, 64, 110, &l, &c.lv.to_string());
            self.pair(RX + 246, 64, 180, &h, &format!("{} / {}", c.hp, c.mhp));
            self.hi.text(RX + 120, 90, &m, CYAN);
            for l in 0..8 {
                self.hi.text_r(RX + 208 + (l % 4) * 73, 90 + l / 4 * 24, &format!("{}/{}", c.charges[l as usize], c.max_charges[l as usize]), WHITE);
            }
            let rows = [(77, c.exp), (78, c.next_exp(&self.d))];
            for (k, (t, n)) in rows.into_iter().enumerate() {
                let t = self.t(t);
                self.pair(RX + 120, 144 + k as i32 * 24, 306, &t, &n.to_string());
            }
            self.hi.rule(RX + 14, 194, RW - 28);
            let left = [(79, c.str_), (80, c.agi), (81, c.int), (82, c.vit), (83, c.luck)];
            let right = [(84, st.atk, ""), (85, percent(st.acc), " %"), (86, st.def, ""), (87, percent(st.eva), " %"), (235, st.meva, "")];
            self.hi.fill(RX + RW / 2, 204, 1, 118, 0xffd8dcf0);
            for k in 0..5usize {
                let y = 206 + k as i32 * 24;
                let (a, b) = (self.t(left[k].0), self.t(right[k].0));
                self.pair(RX + 20, y, 184, &a, &left[k].1.to_string());
                self.pair(RX + 236, y, 190, &b, &format!("{}{}", right[k].1, right[k].2));
            }
            self.hi.rule(RX + 14, 328, RW - 28);
            for s in 0..5usize {
                let (x, y) = (RX + 20 + (s as i32 % 2) * 222, 340 + (s as i32 / 2) * 30);
                self.gear_name(x, y, c.gear[s], WHITE);
            }
            self.bar_ok(&[]);
            self.end_frame();
            if let Some(n) = self.turn_member(w) {
                w = n;
                continue;
            }
            if self.hit(pad::OK) || self.hit(pad::BACK) {
                self.back_sound();
                return;
            }
        }
    }

    // ---- settings ---------------------------------------------------------
    /// The settings; true when the player wants the title screen.
    pub fn config(&mut self) -> bool {
        self.screen = "config";
        let playing = self.f.map.is_some();
        let mut sel = 0usize;
        let mut top = 0usize;
        const PER: usize = 9;
        loop {
            self.backdrop();
            let o = self.settings.clone();
            let cs = |g: &Game, n: i32| g.d.msg(&format!("MSG_SYSTEM_CS_0_{n:03}")).to_string();
            let cf = |g: &Game, n: i32| g.d.msg(&format!("MSG_CFG_INF_{n:02}")).to_string();
            let on = |g: &Game, b: bool| cf(g, if b { 43 } else { 44 });
            let boost = |g: &Game, k: i32| cs(g, 10 + k.clamp(0, 4));
            let speed = format!("{} Speed", self.t(379));
            // Name, value, slider position, what it does.
            let mut rows: Vec<(String, String, Option<i32>, String)> = vec![
                (cf(self, 14), o.bgm.to_string(), Some(o.bgm), cf(self, 101)),
                (cf(self, 15), o.se.to_string(), Some(o.se), cf(self, 102)),
                (cs(self, 25), cs(self, if o.run { 28 } else { 27 }), None, cs(self, 26)),
                ("Walking Speed".into(), cf(self, if o.fast { 51 } else { 50 }), None, "How fast the party walks. Fast is twice as quick.".into()),
                (cs(self, 7), on(self, o.encounters), None, cs(self, 15)),
                (cs(self, 8), boost(self, o.exp), None, cs(self, 16)),
                (cs(self, 9), boost(self, o.gil), None, cs(self, 17)),
                (cf(self, 115).split(" On").next().unwrap_or("").to_string(), on(self, o.minimap), None, String::new()),
                (speed, cf(self, [49, 50, 51][o.battle_speed.clamp(0, 2) as usize]), None, String::new()),
            ];
            if playing {
                rows.push((cf(self, 6), String::new(), None, cf(self, 106)));
            }
            top = top.min(sel).max((sel + 1).saturating_sub(PER));
            self.hi.window(8, 8, LW, 36);
            let t = self.t(47);
            self.hi.text_c(8 + LW / 2, 19, &t, WHITE);
            self.hi.window(RX, 8, RW, 348);
            for (k, (a, b, slide, _)) in rows.iter().enumerate().skip(top).take(PER) {
                let y = 24 + (k - top) as i32 * 36;
                self.hi.text(RX + 44, y, a, if k == sel { YELLOW } else { WHITE });
                if let Some(v) = slide {
                    self.slider(RX + 262, y + 2, 130, *v, 10);
                    self.hi.text_r(RX + RW - 20, y, b, WHITE);
                } else if !b.is_empty() {
                    let mid = RX + 339;
                    self.hi.text_c(mid, y, b, WHITE);
                    self.hi.tri(RX + 262, y + 7, 7, 3, WHITE);
                    self.hi.tri(RX + RW - 26, y + 7, 7, 1, WHITE);
                }
            }
            self.hand(RX + 40, 24 + (sel - top) as i32 * 36, false);
            let t = rows[sel].3.clone();
            self.info_box(&t);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            let n = rows.len();
            if nav & pad::UP != 0 {
                sel = (sel + n - 1) % n;
                self.move_sound();
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % n;
                self.move_sound();
            }
            if sel == 9 {
                if self.hit(pad::OK) {
                    self.ok_sound();
                    if self.ask_title() {
                        crate::save::save_options(&self.dirs.saves, &self.settings);
                        return true;
                    }
                }
            } else {
                let step = if nav & pad::RIGHT != 0 { 1 } else if nav & pad::LEFT != 0 { -1 } else { 0 };
                if step != 0 || self.hit(pad::OK) && sel > 1 {
                    let step = if step == 0 { 1 } else { step };
                    let o = &mut self.settings;
                    match sel {
                        0 => o.bgm = (o.bgm + step).clamp(0, 10),
                        1 => o.se = (o.se + step).clamp(0, 10),
                        2 => o.run = !o.run,
                        3 => o.fast = !o.fast,
                        4 => o.encounters = !o.encounters,
                        5 => o.exp = (o.exp + step).rem_euclid(5),
                        6 => o.gil = (o.gil + step).rem_euclid(5),
                        7 => o.minimap = !o.minimap,
                        _ => o.battle_speed = (o.battle_speed + step).rem_euclid(3),
                    }
                    self.volumes();
                    self.move_sound();
                }
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                crate::save::save_options(&self.dirs.saves, &self.settings);
                return false;
            }
        }
    }
    fn ask_title(&mut self) -> bool {
        let q = self.d.msg("MSG_CFG_INF_106").to_string();
        let q = format!("{q} {}", self.d.msg("MSG_CFG_INF_132"));
        self.ask_over(&q, false)
    }
    /// The small menu on the pause button.
    pub fn pause_menu(&mut self) -> Flow {
        self.screen = "pause";
        let mut sel = 0usize;
        loop {
            self.backdrop();
            let head = self.d.msg("MSG_SYSTEM_CS_0_037").to_string();
            let items = [self.d.msg("MSG_SYSTEM_CS_0_038").to_string(), self.t(47), self.d.msg("MSG_CFG_INF_06").to_string()];
            self.hi.window(170, 130, 300, 36);
            self.hi.text_c(W / 2, 141, &head, WHITE);
            self.hi.window(170, 170, 300, 120);
            for (k, t) in items.iter().enumerate() {
                let y = 190 + k as i32 * 32;
                self.hi.text(214, y, t, if k == sel { YELLOW } else { WHITE });
            }
            self.hand(210, 190 + sel as i32 * 32, false);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            if nav & pad::UP != 0 {
                sel = (sel + 2) % 3;
                self.move_sound();
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % 3;
                self.move_sound();
            }
            if self.hit(pad::BACK) || self.hit(pad::PAUSE) || self.hit(pad::OK) && sel == 0 {
                self.back_sound();
                self.screen = "field";
                return Flow::Go;
            }
            if self.hit(pad::OK) {
                self.ok_sound();
                if if sel == 1 { self.config() } else { self.ask_title() } {
                    return Flow::Title;
                }
                self.screen = "pause";
            }
        }
    }
    /// The guide to the buttons, shown once when a new game begins.
    pub fn controls_help(&mut self) {
        self.screen = "help";
        let cs = |g: &Game, n: i32| g.d.msg(&format!("MSG_SYSTEM_CS_0_{n:03}")).to_string();
        let cf = |g: &Game, n: i32| g.d.msg(&format!("MSG_CFG_INF_{n:02}")).to_string();
        let rows: Vec<(Key, Vec<String>)> = vec![
            (Key::Ok, vec![cf(self, 19)]),
            (Key::Back, vec![self.t(2), cf(self, 110)]),
            (Key::Menu, vec![cf(self, 21)]),
            (Key::X, vec![cf(self, 114), cf(self, 113)]),
            (Key::Dirs, vec![self.t(287)]),
            (Key::Members, vec![cf(self, 25), cf(self, 26)]),
            (Key::Pause, vec![cs(self, 36)]),
            (Key::Mini, vec![cf(self, 115)]),
        ];
        loop {
            self.backdrop();
            self.hi.window(90, 16, 460, 392);
            let mut y = 30;
            for (i, (k, words)) in rows.iter().enumerate() {
                if i > 0 {
                    self.hi.rule(104, y - 9, 432);
                }
                let h = words.len() as i32 * 24;
                self.key_cap(*k, 112, y + h / 2 - 13);
                for (j, w) in words.iter().enumerate() {
                    self.hi.text(232, y + j as i32 * 24, w, WHITE);
                }
                y += h + 14;
            }
            let t = self.t(1);
            self.bar(&[(Key::Ok, t)]);
            self.end_frame();
            if self.hit(pad::OK) || self.hit(pad::BACK) || self.hit(pad::PAUSE) {
                self.ok_sound();
                self.screen = "field";
                return;
            }
        }
    }
    pub fn save_point(&mut self) {
        self.save_screen(false);
        self.screen = "field";
    }

    /// The map of a town or cave on a large sheet of paper.
    fn paper_view(&mut self, m: &crate::map::Map) {
        use crate::minimap::{Chart, Paper, Signs};
        let d = self.dirs.data.join("effect");
        let (Some(paper), signs) = (Paper::large(&d), Signs::load(&d)) else { return };
        let chart = Chart::whole(m);
        let Some((at, dir)) = self.f.men.first().map(|e| ((e.x * 16.0 + 8.0, e.y * 16.0 + 8.0), e.dir)) else { return };
        self.hi.clear(0xff000000);
        chart.show(&mut self.hi, &paper, &signs, m, ((W - 600) / 2, (crate::game::H - 400) / 2), at, Some(dir));
        loop {
            self.end_frame();
            if self.hit(pad::BACK) || self.hit(pad::MAP) || self.hit(pad::OK) {
                self.screen = "field";
                return;
            }
        }
    }
    /// The whole world at a glance, with the party's place.
    pub fn world_view(&mut self) {
        let Some(m) = self.f.map.clone() else { return };
        self.screen = "worldmap";
        if m.id != 1 {
            return self.paper_view(&m);
        }
        // A picture drawn from the map's own ground types, one dot per tile.
        let small = m.small(224);
        let img = {
            let mut img = gfx::Img::new(256, 256);
            for y in 0..256 {
                for x in 0..256 {
                    let c = match m.terrain_at(x, y) {
                        16 | 18 => 0xff2848a0,
                        10..=12 => 0xff4878d0,
                        7 => 0xff206028,
                        5 | 6 => 0xff806040,
                        8 | 9 | 19 => 0xff9a9a9a,
                        13..=15 => 0xffd8c070,
                        1 | 20 | 21 | 2 | 3 => 0xffe0d8c0,
                        _ => 0xff40a040,
                    };
                    img.px[(y * 256 + x) as usize] = c;
                }
            }
            img
        };
        let k = 448;
        let long = img.w.max(img.h);
        let (vw, vh) = (img.w * k / long, img.h * k / long);
        let (vx, vy) = ((W - vw) / 2, (crate::game::H - vh) / 2);
        let dir = self.f.men.first().map_or(2, |e| e.dir);
        loop {
            self.hi.clear(0xff000000);
            self.hi.stretch(&img, 0, 0, img.w, img.h, vx, vy, vw, vh, gfx::O);
            if (self.time * 4.0) as i32 % 3 != 0 {
                let (x, y) = small.spot(self.s.at.x, self.s.at.y, vw, vh);
                let (x, y) = (vx + x, vy + y);
                self.hi.tri(x, y, 9, dir, 0xff400808);
                self.hi.tri(x, y, 7, dir, 0xffff3030);
            }
            self.end_frame();
            if self.hit(pad::BACK) || self.hit(pad::MAP) || self.hit(pad::OK) {
                self.screen = "field";
                return;
            }
        }
    }
}
/// Rates are kept out of 255 and shown as a percentage.
fn percent(v: i32) -> i32 {
    v * 100 / 255
}
/// Where each gear slot is drawn.
fn slot_place(s: usize) -> (i32, i32) {
    match s {
        0 => (RX + 18, 92),
        1 => (RX + 18, 148),
        4 => (RX + 18, 204),
        3 => (RX + 256, 92),
        _ => (RX + 256, 148),
    }
}
