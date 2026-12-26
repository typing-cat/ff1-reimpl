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
const SLOT_WORDS: [i32; 6] = [71, 72, 74, 73, 75, 75];

impl Game {
    // ---- main menu --------------------------------------------------------
    pub fn main_menu(&mut self) -> Flow {
        self.in_menu = true;
        let r = self.main_menu_in();
        (self.in_menu, self.shut_menu) = (false, 0);
        r
    }
    fn main_menu_in(&mut self) -> Flow {
        let mut sel = 0usize;
        loop {
            self.screen = "menu";
            let items = self.menu_words();
            self.backdrop();
            self.party_panel(None);
            self.left_column_row(sel, false);
            // The arrows' word is the menu's own name for the order entry.
            let order = items[self.menu_row(4)].0.clone();
            let b = [(Key::Menu, self.t(105)), (Key::Dirs, order), (Key::Ok, self.t(184)), (Key::Back, self.t(2))];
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
                    sel = self.menu_row(ORDER);
                }
                if !items[sel].1 {
                    self.no_sound();
                    continue;
                }
                self.ok_sound();
                let mut r = Flow::Go;
                // FFII's Key Terms and FFIII's Jobs are rows of their own;
                // FFV's Jobs and Abilities are rows 3 and 4.
                if self.d.game == 5 && matches!(sel, 3 | 4) {
                    if sel == 3 {
                        self.jobs_menu(sel);
                    } else {
                        self.abilities_menu(sel);
                    }
                    if self.shut_menu > 0 {
                        return Flow::Go;
                    }
                    continue;
                }
                let Some(pick) = self.menu_cmd(sel) else { continue };
                match pick {
                    ITEMS => r = self.items_menu(),
                    MAGIC => r = self.magic_menu(),
                    EQUIP => {
                        if let Some(w) = self.pick_member(pick, None) {
                            self.equip_menu(w);
                        }
                    }
                    STATUS => {
                        if let Some(w) = self.pick_member(pick, None) {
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
                if !matches!(r, Flow::Go) || self.shut_menu > 0 {
                    return r;
                }
            }
        }
    }
    /// FFVI's party forming ("Please form one party."): everyone with the
    /// party or waiting (not those who have gone their own way) is listed;
    /// OK takes or puts back a hero, up to four, and Menu is done once
    /// someone is chosen.  The chosen walk on in the order they were taken.
    /// `fixed` are in it whatever the player does (Celes and Locke for the opera).
    pub fn party_select(&mut self, fixed: &[i32]) {
        self.party_select_in("MSG_SYSTEM_326", &[], fixed, 0);
    }
    /// FFVI's two and three parties ("Please form two parties."): each is
    /// chosen in turn from those not yet in one, and kept in its slot; the
    /// first is then played.
    pub fn form_parties(&mut self, n: usize) {
        self.s.store_slot();
        let key = format!("MSG_SYSTEM_{}", 325 + n.clamp(1, 3));
        let mut slots: Vec<(Vec<i32>, Option<crate::rules::Place>)> = Vec::new();
        let mut taken: Vec<i32> = Vec::new();
        for k in 0..n {
            self.party_select_in(&key, &taken, &[], n - 1 - k);
            let cids: Vec<i32> = self.s.party.iter().map(|c| c.cid).collect();
            taken.extend(&cids);
            slots.push((cids, None));
        }
        self.s.slots = slots;
        self.s.slot = 1;
        let first = self.s.slots[0].0.clone();
        let (s, d) = (&mut self.s, &self.d);
        s.take_party(d, &first);
    }
    /// `later`: parties still to be formed after this one; someone stays for each.
    fn party_select_in(&mut self, key: &str, taken: &[i32], fixed: &[i32], later: usize) {
        let keep = self.screen;
        self.screen = "formation";
        let mut away = self.s.away.clone();
        away.extend(taken.iter().copied());
        let mut all: Vec<crate::rules::Char> = std::mem::take(&mut self.s.party);
        all.append(&mut self.s.reserve);
        let (mut here, gone): (Vec<_>, Vec<_>) = all.into_iter().partition(|c| !away.contains(&c.cid));
        here.sort_by_key(|c| c.cid);
        if here.is_empty() {
            self.s.reserve = gone;
            self.s.party = self.s.reserve.drain(..1.min(self.s.reserve.len())).collect();
            self.screen = keep;
            return;
        }
        let mut chosen: Vec<usize> = fixed.iter().filter_map(|f| here.iter().position(|c| c.cid == *f)).collect();
        let kept = chosen.len();
        let mut sel = 0usize;
        let title = crate::data::strip(self.d.msg(key));
        loop {
            self.backdrop();
            self.hi.window(8, 8, W - 16, 40);
            self.hi.text(24, 18, &title, WHITE);
            self.hi.window(8, 56, W - 16, 376);
            for (k, c) in here.iter().enumerate() {
                let (x, y) = (40 + (k % 2) as i32 * 296, 68 + (k / 2) as i32 * 52);
                let n = chosen.iter().position(|&j| j == k);
                if !self.face(c.cid, x, y, 44) {
                    self.hi.fill(x, y, 44, 44, 0xff202040);
                }
                let col = if n.is_some() { YELLOW } else { WHITE };
                self.hi.text(x + 54, y + 4, &c.name, col);
                self.hi.text(x + 54, y + 24, &format!("Lv{}  {}/{}", c.lv, c.hp, c.mhp), if n.is_some() { YELLOW } else { GREY });
                if let Some(n) = n {
                    self.hi.text(x + 240, y + 12, &(n + 1).to_string(), YELLOW);
                }
            }
            let (x, y) = (40 + (sel % 2) as i32 * 296, 68 + (sel / 2) as i32 * 52);
            self.hand(x - 6, y + 22, false);
            let mut b = vec![(Key::Ok, self.t(184)), (Key::Back, self.t(2))];
            if !chosen.is_empty() {
                b.insert(0, (Key::Menu, self.t(185)));
            }
            self.bar(&b);
            self.end_frame();
            let n = here.len().max(1);
            let nav = self.nav();
            let moved = if nav & pad::UP != 0 {
                (sel + 2 * n - 2) % n
            } else if nav & pad::DOWN != 0 {
                (sel + 2) % n
            } else if nav & (pad::LEFT | pad::RIGHT) != 0 {
                (sel ^ 1).min(n - 1)
            } else {
                sel
            };
            if moved != sel {
                sel = moved;
                self.move_sound();
            }
            if self.hit(pad::OK) {
                if let Some(p) = chosen.iter().position(|&j| j == sel) {
                    if p >= kept {
                        chosen.remove(p);
                    }
                    self.back_sound();
                } else if chosen.len() < 4 && chosen.len() + 1 + later <= here.len() {
                    chosen.push(sel);
                    self.ok_sound();
                }
            }
            if self.hit(pad::BACK) && chosen.len() > kept {
                chosen.pop();
                self.back_sound();
            }
            if self.hit(pad::MENU) && !chosen.is_empty() {
                self.ok_sound();
                break;
            }
        }
        let mut rest: Vec<Option<crate::rules::Char>> = here.into_iter().map(Some).collect();
        self.s.party = chosen.iter().filter_map(|&k| rest[k].take()).collect();
        self.s.reserve = rest.into_iter().flatten().chain(gone).collect();
        self.screen = keep;
    }
    /// FFVI's magicite: every esper owned, who holds it, what it teaches
    /// (with this member's progress) and its level-up bonus.  OK gives it to
    /// the member (taking it from whoever held it) or takes it back.
    fn magicite(&mut self, w: usize) {
        let keep = self.screen;
        self.screen = "magicite";
        let list: Vec<i32> = self.s.espers.iter().copied().collect();
        let mut sel = list.iter().position(|&e| e == self.s.party[w].esper).unwrap_or(0);
        let mut top = 0usize;
        const PER: usize = 10;
        let bonus_msg = |b: crate::rules::Bonus| -> i32 {
            use crate::rules::Bonus::*;
            match b {
                Hp(10) => 138,
                Hp(30) => 139,
                Hp(_) => 140,
                Mp(10) => 141,
                Mp(30) => 142,
                Mp(_) => 143,
                Str(1) => 144,
                Str(_) => 145,
                Spd(1) => 146,
                Spd(_) => 166,
                Sta(1) => 147,
                Sta(_) => 148,
                Mag(1) => 149,
                Mag(_) => 150,
            }
        };
        loop {
            self.backdrop();
            self.left_column(MAGIC, true);
            self.member_head(w);
            self.hi.window(RX, 48, RW, 308);
            let n = list.len();
            if n == 0 {
                self.hi.text_c(RX + RW / 2, 190, self.d.sys(60), GREY);
            }
            sel = sel.min(n.saturating_sub(1));
            top = top.min(sel).max((sel + 1).saturating_sub(PER));
            for (k, &e) in list.iter().enumerate().skip(top).take(PER) {
                let y = 60 + (k - top) as i32 * 29;
                let holder = self.s.party.iter().chain(&self.s.reserve).find(|c| c.esper == e).map(|c| c.name.clone());
                let mine = self.s.party[w].esper == e;
                let col = if k == sel { YELLOW } else if holder.is_some() && !mine { GREY } else { WHITE };
                let name = self.d.plain_name(crate::rules::esper_content(&self.d, e));
                self.hi.text(RX + 40, y, &name, col);
                if let Some(h) = holder {
                    self.hi.text_r(RX + RW - 24, y, &h, if mine { CYAN } else { GREY });
                }
                if k == sel {
                    self.hand(RX + 36, y, false);
                }
            }
            self.scroll_marks(RX, 48, RW, 308, top, PER, n);
            // What it teaches, with this member's progress, then its bonus.
            let mut t = String::new();
            if let Some(&e) = list.get(sel) {
                let stone = crate::rules::esper_content(&self.d, e);
                let lt = self.d.t("learning");
                let c = &self.s.party[w];
                let mut parts = vec![];
                for r in lt.ids.iter().copied().filter(|&r| lt.i(r, "type_id") == 2 && lt.i(r, "value1") == stone) {
                    let ab = self.d.i("content", lt.i(r, "content_id"), "type_value");
                    let p = if c.known.contains(&ab) { 100 } else { c.learning.get(&ab).copied().unwrap_or(0) };
                    parts.push(format!("{} ×{} {}%", self.d.plain_name(lt.i(r, "content_id")), lt.i(r, "value2"), p));
                }
                t = parts.join("  ");
                if let Some(b) = crate::rules::esper_bonus(e) {
                    t = format!("{t}\n{}: {}", crate::data::strip(self.d.msg("MSG_SYSTEM_443")), crate::data::strip(self.d.msg(&format!("MSG_MAG_INF_{}", bonus_msg(b)))));
                }
            }
            self.info_box(&t);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            if n > 0 && nav & (pad::UP | pad::DOWN) != 0 {
                self.move_sound();
                sel = if nav & pad::UP != 0 { (sel + n - 1) % n } else { (sel + 1) % n };
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                break;
            }
            if self.hit(pad::OK) {
                let Some(&e) = list.get(sel) else {
                    self.no_sound();
                    continue;
                };
                self.ok_sound();
                if self.s.party[w].esper == e {
                    self.s.party[w].esper = 0;
                } else {
                    for c in self.s.party.iter_mut().chain(self.s.reserve.iter_mut()).filter(|c| c.esper == e) {
                        c.esper = 0;
                    }
                    self.s.party[w].esper = e;
                }
            }
        }
        self.screen = keep;
    }
    /// The hand moves over the party while command `cmd` waits.
    pub fn pick_member(&mut self, cmd: usize, start: Option<usize>) -> Option<usize> {
        let mut sel = start.unwrap_or(0);
        loop {
            self.backdrop();
            self.party_panel(Some((sel, false)));
            self.left_column(cmd, true);
            if let Some(a) = start.filter(|&a| cmd == ORDER && a != sel) {
                let (x, y) = self.row_hand(a);
                self.hand(x, y, true);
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
    /// FFIV's Order: the hand goes over all five places, empty ones too;
    /// choosing two swaps whoever stands there, and left or right changes
    /// the formation (every place's front and back swap, as
    /// `CorpsId GetChangeCorpsId(CorpsId)` does in the original).
    fn order4(&mut self) {
        let places = self.places();
        let mut sel = places.first().copied().unwrap_or(2);
        let mut picked: Option<usize> = None;
        loop {
            self.screen = "order";
            self.backdrop();
            self.party_panel(None);
            self.left_column(ORDER, true);
            let places = self.places();
            let row = |s: usize| 14 + s as i32 * 78;
            // The chosen member's frame shows where changing the formation
            // would move their face.
            if let Some(_k) = places.iter().position(|&p| p == sel) {
                let y = row(sel) + 4;
                let (ax, dir) = if self.front(sel) { (RX + 20, 3) } else { (RX + 12 + crate::ui::FRAME_W - 8, 1) };
                self.hi.tri(ax, y + 33, 6, dir, 0xffc8d8ff);
            }
            if let Some(p) = picked {
                self.hand(RX + 12, row(p) + 30, true);
            }
            self.hand(RX + 12, row(sel) + 30, false);
            let b = [(Key::Menu, self.t(105)), (Key::Sides, self.own(333)), (Key::Ok, self.t(184)), (Key::Back, self.t(2))];
            self.bar(&b);
            self.end_frame();
            let nav = self.nav();
            if nav & pad::UP != 0 {
                sel = (sel + 4) % 5;
                self.move_sound();
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % 5;
                self.move_sound();
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 {
                let now: Vec<i32> = (0..5).map(|s| if self.front(s) { 2 } else { 1 }).collect();
                self.s.corps = now;
                self.se(903);
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                if picked.take().is_none() {
                    return;
                }
                continue;
            }
            if self.hit(pad::OK) {
                match picked {
                    None if places.contains(&sel) => {
                        self.ok_sound();
                        picked = Some(sel);
                    }
                    None => self.no_sound(),
                    Some(p) => {
                        self.ok_sound();
                        // Everyone keeps their place from now on.
                        for (k, &pl) in places.iter().enumerate() {
                            let to = if pl == p { sel } else if pl == sel { p } else { pl };
                            self.s.party[k].slot = Some(to as u8);
                        }
                        // The one standing highest leads on the map.
                        self.s.party.sort_by_key(|c| c.slot.unwrap_or(9));
                        self.rebuild_men();
                        picked = None;
                    }
                }
            }
        }
    }
    fn order(&mut self) {
        if self.d.game == 4 {
            return self.order4();
        }
        let mut at = None;
        while let Some(a) = self.pick_member(ORDER, at) {
            if let Some(b) = self.pick_member(ORDER, Some(a)) {
                // FFVI: the same member twice changes their row.
                if a == b && self.d.game == 6 {
                    self.s.party[a].back = !self.s.party[a].back;
                    self.se(903);
                }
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

    /// FFIV's items: Use, Key Items and Sort along the top, the bag in two
    /// columns with "name : count" (owner's screenshot 20261222-204549).
    /// Returns the item chosen to use.
    fn items4(&mut self, tab: &mut usize, sel: &mut usize) -> Option<i32> {
        const PER: usize = 12;
        let mut inside = false;
        loop {
            self.screen = "items";
            let key = *tab == 1;
            let items: Vec<(i32, i32)> = self.s.items.iter().copied().filter(|&(c, _)| self.d.is_key_item(c) == key).collect();
            let n = items.len();
            *sel = (*sel).min(n.saturating_sub(1));
            let top = (*sel / 2).saturating_sub(PER - 1);
            self.backdrop();
            self.left_column(ITEMS, true);
            self.hi.window(RX, 8, RW - 100, 36);
            let words = self.item_words();
            for (k, w) in [words[0], words[1]].into_iter().enumerate() {
                let x = RX + 70 + k as i32 * 160;
                let t = self.own(w);
                self.hi.text(x, 19, &t, if k == *tab { YELLOW } else { WHITE });
            }
            self.hi.window(RX + RW - 96, 8, 96, 36);
            let t = self.own(words[2]);
            self.hi.text_c(RX + RW - 48, 19, &t, if *tab == 2 { YELLOW } else if n == 0 { GREY } else { WHITE });
            let hx = if *tab == 2 { RX + RW - 78 } else { RX + 66 + *tab as i32 * 160 };
            self.hand(hx, 19, inside);
            self.hi.window(RX, 48, RW, 308);
            if n == 0 {
                let t = self.own(if key { words[4] } else { words[3] });
                // The originals write it in white.
                self.hi.text_c(RX + RW / 2, 194, &t, WHITE);
            }
            for (k, &(c, m)) in items.iter().enumerate().skip(top * 2).take(PER * 2) {
                let (x, y) = (RX + 40 + (k % 2) as i32 * 200, 62 + (k / 2 - top) as i32 * 24);
                let usable = matches!(self.d.kind(c), Kind::Item(v) if self.d.i("item", v, "menu_function_group_id") > 0);
                let col = if inside && k == *sel { YELLOW } else if usable { WHITE } else { GREY };
                self.row_name(x, y, c, col);
                if !key {
                    self.hi.text(x + 150, y, ":", col);
                    self.hi.text_r(x + 172, y, &m.to_string(), col);
                }
                if inside && k == *sel {
                    self.hand(x - 4, y, false);
                }
            }
            self.scroll_marks(RX, 48, RW, 308, top, PER, n.div_ceil(2));
            let t = if inside { items.get(*sel).map_or(String::new(), |x| self.d.info(x.0).to_string()) } else { String::new() };
            self.info_box(&t);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            if !inside {
                if nav & (pad::LEFT | pad::RIGHT) != 0 {
                    self.move_sound();
                    *tab = if nav & pad::LEFT != 0 { (*tab + 2) % 3 } else { (*tab + 1) % 3 };
                    *sel = 0;
                }
                if self.hit(pad::BACK) {
                    self.back_sound();
                    return None;
                }
                if self.hit(pad::OK) || nav & pad::DOWN != 0 && *tab < 2 && n > 0 {
                    if *tab == 2 {
                        // Sort: the bag in the game's own order.
                        self.se(903);
                        let d = &self.d;
                        let order = |c: i32| match d.kind(c) {
                            Kind::Item(v) => (0, d.i("item", v, "sort_id"), c),
                            Kind::Weapon(v) => (1, d.i("weapon", v, "sort_id"), c),
                            Kind::Armor(v) => (2, d.i("armor", v, "sort_id"), c),
                            _ => (3, 0, c),
                        };
                        self.s.items.sort_by_key(|x| order(x.0));
                    } else if n > 0 {
                        self.ok_sound();
                        inside = true;
                    } else {
                        self.no_sound();
                    }
                }
                continue;
            }
            if nav & pad::DIRS != 0 && n > 0 {
                self.move_sound();
                let rows = n.div_ceil(2) * 2;
                if nav & pad::UP != 0 {
                    if *sel < 2 {
                        inside = false;
                        continue;
                    }
                    *sel -= 2;
                }
                if nav & pad::DOWN != 0 {
                    *sel = (*sel + 2) % rows;
                }
                if nav & (pad::LEFT | pad::RIGHT) != 0 {
                    *sel ^= 1;
                }
                *sel = (*sel).min(n - 1);
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                inside = false;
                continue;
            }
            if self.hit(pad::OK) {
                if key {
                    self.no_sound();
                    continue;
                }
                self.ok_sound();
                return items.get(*sel).map(|x| x.0);
            }
        }
    }

    fn items_menu(&mut self) -> Flow {
        let mut sel = 0;
        let mut tab = 0;
        loop {
            self.screen = "items";
            let Some(c) = self.items4(&mut tab, &mut sel) else { return Flow::Go };
            if let Some(f) = self.use_item(c) {
                return f;
            }
        }
    }
    /// Uses an item from the menu; a flow when it leaves the menu (tents).
    fn use_item(&mut self, c: i32) -> Option<Flow> {
        {
            let Kind::Item(v) = self.d.kind(c) else { return None };
            let fg = self.d.i("item", v, "menu_function_group_id");
            if fg == 0 {
                self.no_sound();
                return None;
            }
            let f = self.d.functions(fg);
            // Things that play a script of their own (FFVI's Rename Card).
            if let Some(f) = f.first().filter(|f| f[0] == 76) {
                let name = self.d.s("script", f[1], "script_name").to_string();
                if name == "sc_rnc" {
                    if self.rename_someone() {
                        self.s.take(c, 1);
                    }
                    return None;
                }
                let map = self.s.at.map;
                return Some(self.run_script(&name, map));
            }
            if f.first().is_some_and(|f| f[0] == 28) {
                // Tents and the like: only where saving is allowed.
                let ok = self.d.is_world(self.s.at.map) || self.d.i("map", self.s.at.map, "save_availability") != 0;
                if !ok || self.s.ride != 1 {
                    self.no_sound();
                    return None;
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
                return Some(self.run_script(&name, map));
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
            None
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
                        if c.hp > 0 && !c.cond.contains(&STONE()) && c.hp < c.mhp {
                            let n = if f[1] == 1 { power } else { crate::battle::heal_amount(&mut self.rng, int, power, f[3], c.luck) };
                            c.hp = (c.hp + n).min(c.mhp);
                            any = true;
                        }
                    }
                    11 => {
                        if c.cond.remove(&f[1]) {
                            if f[1] == KO() {
                                c.hp = 1;
                            }
                            any = true;
                        } else if f[1] == KO() {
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
        if self.mp_game() {
            return self.magic_mp();
        }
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
            if fg == 0 || c.charges[l] == 0 || c.cond.contains(&SILENCE()) {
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
                let inside = !self.d.is_world(self.s.at.map) && !self.s.telepo.is_empty();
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
        let (name, job) = (c.name.clone(), self.job_name(c.job));
        if self.d.game == 4 {
            let x = RX + RW / 2 - gfx::text_w(&name) / 2 - 30;
            self.hi.text(x, y, &name, WHITE);
            self.hi.text_s(x + gfx::text_w(&name) + 8, y + 5, &job, 0xffc8ccf0, 1);
        } else {
            self.hi.text_c(RX + RW / 2, y, &format!("{name}  {job}"), WHITE);
        }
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
            for s in 0..crate::rules::gear_slots(&self.d) {
                let (x, y) = self.slot_place(s);
                let t = self.slot_word(w, s);
                self.label_word(x, y, &t);
                self.hi.fill(x, y + 40, 172, 1, 0xff7888d8);
                let on = slot == Some(s);
                self.gear_name(x + 8, y + 22, c.gear[s], if on { YELLOW } else { WHITE });
                if on {
                    self.hand(x + 4, y + 22, false);
                }
            }
            self.figure_of((c.cid, c.job), "Default_00", RX + RW / 2 - 32, 136);
            if self.d.game == 4 {
                let st = c.stats4(&self.d);
                self.stat_box4(&st, None);
            } else {
                let st = c.stats(&self.d);
                self.stat_box(&st, None);
            }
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
                                for s in 0..crate::rules::gear_slots(&self.d) {
                                    self.s.equip(w, s, 0);
                                }
                            }
                        }
                    }
                }
                Some(s) => {
                    // Weapon, shield and arms on the left; head and body on the right.
                    // FFVI's second relic sits under the body, on the right.
                    let six = self.d.game == 6;
                    let mut to = s;
                    if nav & pad::DOWN != 0 {
                        to = if six { [1, 4, 5, 2, 0, 3][s] } else { [1, 4, 3, 2, 0][s] };
                    }
                    if nav & pad::UP != 0 {
                        to = if six { [4, 0, 3, 5, 1, 2][s] } else { [4, 0, 3, 2, 1][s] };
                    }
                    if nav & (pad::LEFT | pad::RIGHT) != 0 {
                        to = if six { [3, 2, 1, 0, 5, 4][s] } else { [3, 2, 1, 0, 2][s] };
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
        // FFVI's Genji Glove: a weapon in the left hand too.
        let genji = slot == 1 && c.relic_fn(&self.d, crate::rules::relic::GENJI_GLOVE);
        opts.extend(self.s.items.iter().copied().filter(|&(x, _)| (fits(&self.d, slot, x) || genji && matches!(self.d.kind(x), crate::data::Kind::Weapon(_))) && c.can_equip(&self.d, x)));
        let n = opts.len();
        let mut sel = usize::from(n > 1);
        let mut top = 0usize;
        loop {
            top = top.min(sel).max((sel + 1).saturating_sub(PER));
            self.backdrop();
            self.left_column(EQUIP, true);
            self.hi.window(RX, 8, RW, 36);
            if self.d.game == 4 {
                for (k, n) in [44, 66, 68].into_iter().enumerate() {
                    let x = RX + 48 + k as i32 * 140;
                    let t = self.t(n);
                    self.hi.text(x, 19, &t, if k == 0 { YELLOW } else { WHITE });
                }
                self.hand(RX + 44, 19, true);
            } else {
                let t = self.t(101);
                self.hi.text(RX + 16, 19, &t, WHITE);
            }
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
            let t = self.slot_word(w, slot);
            self.label_word(bx + 14, 90, &t);
            self.gear_name(bx + 18, 112, c.gear[slot], WHITE);
            self.figure_of((c.cid, c.job), "Default_00", bx + 10, 160);
            for (k, s) in (0..crate::rules::gear_slots(&self.d)).filter(|&s| s != slot).enumerate() {
                let t = if c.gear[s] == 0 { self.t(70) } else { crate::data::icon_of(self.d.name(c.gear[s])).1.to_string() };
                self.hi.text_s(bx + 84, 150 + k as i32 * 24, &t, 0xffc8ccf0, 1);
            }
            let mut t = c.clone();
            t.gear[slot] = opts[sel].0;
            if self.d.game == 4 {
                let (a, b) = (c.stats4(&self.d), t.stats4(&self.d));
                self.stat_box4(&a, Some(&b));
            } else {
                let after = t.stats(&self.d);
                self.stat_box(&now, Some(&after));
            }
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
        if self.d.game == 4 {
            return self.status4(start);
        }
        let mut w = start;
        self.screen = "status";
        loop {
            self.backdrop();
            self.left_column(STATUS, true);
            let c = self.s.party[w].clone();
            let st = c.stats(&self.d);
            self.member_head(w);
            self.hi.window(RX, 48, RW, 388);
            self.figure_of((c.cid, c.job), if c.hp == 0 { "Down_00" } else { "Default_00" }, RX + 24, 62);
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
            for s in 0..crate::rules::gear_slots(&self.d) {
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

    /// The Magic screen's words in this game's numbering: the command,
    /// "MP", "Cannot use magic." and FFII's "Forget" (0: none).
    fn magic_words(&self) -> [i32; 4] {
        match self.d.game {
            2 => [60, 58, 14, 69],
            5 => [132, 143, 154, 0],
            6 => [172, 148, 178, 0],
            _ => [136, 147, 160, 0],
        }
    }
    /// The Items screen's words in this game's numbering: Use, Key Items,
    /// Sort, "No items." and "No key items.".
    fn item_words(&self) -> [i32; 5] {
        match self.d.game {
            1 => [56, 54, 55, 60, 61],
            2 => [60, 59, 61, 65, 66],
            3 => [264, 263, 265, 269, 270],
            5 => [146, 145, 147, 151, 152],
            6 => [149, 151, 150, 155, 156],
            _ => [149, 148, 150, 154, 155],
        }
    }
    /// One of this game's own numbered words (FFII to FFVI number theirs
    /// differently from FFI).
    fn own(&self, n: i32) -> String {
        crate::data::strip(self.d.msg(&format!("MSG_SYSTEM_{n:03}"))).replace("(HALF_SPACE)", " ")
    }
    /// A small cyan heading in FFIV, a full-size one elsewhere.
    fn label_word(&mut self, x: i32, y: i32, t: &str) {
        if self.d.game == 4 {
            self.hi.text_s(x, y + 8, t, CYAN, 1);
        } else {
            self.hi.text(x, y, t, CYAN);
        }
    }
    fn slot_place(&self, s: usize) -> (i32, i32) {
        slot_place(s)
    }
    /// The name of a place for gear; FFIV marks the favoured hand.
    fn slot_word(&self, w: usize, s: usize) -> String {
        // FFVI's own words: R. Hand, L. Hand, Body, Head, then Relics twice.
        if self.d.game == 6 {
            let n = [189, 190, 192, 191, 136, 136][s.min(5)];
            return crate::data::strip(self.d.msg(&format!("MSG_SYSTEM_{n:03}")));
        }
        if self.d.game != 4 {
            return self.t(SLOT_WORDS[s]);
        }
        // Right hand, left hand, body, head, arms.
        let t = self.own([168, 169, 171, 170, 172][s]);
        let hand = self.s.party[w].hand(&self.d);
        if s < 2 && (hand == 3 || hand as usize == s + 1) {
            return format!("{t}{}", self.own(189));
        }
        t
    }
    /// FFIV's numbers under the equipment: attack, defence and magic
    /// defence, then accuracy, evasion and magic evasion.
    fn stat_box4(&mut self, now: &Stats4, new: Option<&Stats4>) {
        self.hi.window(RX, 266, RW, 92);
        let n = new.unwrap_or(now);
        let v = [(180, now.atk, n.atk, ""), (182, now.def, n.def, ""), (184, now.mdef, n.mdef, ""), (181, now.acc, n.acc, " %"), (183, now.eva, n.eva, " %"), (185, now.meva, n.meva, " %")];
        self.hi.fill(RX + RW / 2, 278, 1, 68, 0xffd8dcf0);
        for (k, (t, a, b, unit)) in v.into_iter().enumerate() {
            let (x, y) = (RX + 16 + (k as i32 / 3) * 220, 276 + (k as i32 % 3) * 26);
            let t = self.own(t);
            if new.is_none() {
                self.hi.text(x, y, &t, CYAN);
                self.hi.text_r(x + 196, y, &format!("{a}{unit}"), WHITE);
                continue;
            }
            self.hi.text(x, y, &t, CYAN);
            self.hi.text_r(x + 132, y, &a.to_string(), WHITE);
            let c = if b > a { GREEN } else if b < a { RED } else { WHITE };
            if b != a {
                self.hi.slant(x + 136, y - 1, b > a, c);
            }
            self.hi.text_r(x + 196, y, &format!("{b}{unit}"), c);
        }
    }
    /// FFIV's status page: the face, level and points, the five numbers and
    /// what they make, the commands, and the experience.
    fn status4(&mut self, start: usize) {
        let mut w = start;
        self.screen = "status";
        loop {
            self.backdrop();
            self.left_column(STATUS, true);
            let c = self.s.party[w].clone();
            let st = c.stats4(&self.d);
            self.member_head(w);
            self.hi.window(RX, 48, RW, 388);
            if !self.face(c.cid, RX + 120, 56, 64) {
                self.figure_of((c.cid, c.job), "Default_00", RX + 136, 56);
            }
            let ail = self.ailments(&c);
            self.hi.text(RX + 20, 64, &ail, RED);
            let lv = self.own(145);
            self.hi.text(RX + 98, 124, &lv, CYAN);
            self.hi.text_r(RX + 206, 124, &c.lv.to_string(), WHITE);
            let x = RX + 230;
            for (k, (t, a, b)) in [(146, c.hp, c.mhp), (147, c.mp, c.mmp)].into_iter().enumerate() {
                let (y, t) = (64 + k as i32 * 26, self.own(t));
                self.hi.text(x, y, &t, CYAN);
                self.hi.text_r(x + 120, y, &a.to_string(), WHITE);
                self.hi.text(x + 124, y, "/", WHITE);
                self.hi.text_r(x + 190, y, &b.to_string(), WHITE);
            }
            let hand = self.own(185 + c.hand(&self.d).clamp(1, 3));
            self.hi.text(x, 124, &hand, CYAN);
            self.hi.rule(RX + 14, 150, RW - 28);
            // The five numbers and what they make.
            let rows: [(i32, Option<i32>, i32, bool); 11] = [
                (175, None, st.str_, false),
                (176, None, st.agi, false),
                (177, None, st.vit, false),
                (178, None, st.int, false),
                (179, None, st.spi, false),
                (180, Some(st.atk_x), st.atk, false),
                (181, None, st.acc, true),
                (182, Some(st.def_x), st.def, false),
                (183, None, st.eva, true),
                (184, Some(st.mdef_x), st.mdef, false),
                (185, None, st.meva, true),
            ];
            for (k, (t, times, v, pc)) in rows.into_iter().enumerate() {
                let y = 158 + k as i32 * 24;
                let t = self.own(t);
                self.hi.text(RX + 16, y, &t, CYAN);
                if let Some(n) = times {
                    self.hi.text_r(RX + 186, y, &n.to_string(), WHITE);
                    self.hi.text_s(RX + 190, y + 5, "x", WHITE, 1);
                }
                self.hi.text_r(RX + 232, y, &v.to_string(), WHITE);
                if pc {
                    self.hi.text_s(RX + 236, y + 5, "%", WHITE, 1);
                }
            }
            self.hi.fill(RX + 250, 158, 1, 266, 0xffd8dcf0);
            // The commands this member has in battle.
            let t = self.own(190);
            self.hi.text(RX + 260, 158, &t, CYAN);
            let mut y = 182;
            for k in 1..=6 {
                let cmd = self.d.i("character_status", c.cid, &format!("command_id{k}"));
                if cmd <= 0 {
                    continue;
                }
                let t = crate::data::strip(self.d.msg(self.d.s("command", cmd, "mes_id_name")));
                self.hi.text(RX + 276, y, &t, WHITE);
                y += 24;
            }
            self.hi.rule(RX + 260, 318, RW - 274);
            let (e, n) = (self.own(173), self.own(174));
            self.pair(RX + 260, 328, RW - 274, &e, &c.exp.to_string());
            self.pair(RX + 260, 352, RW - 274, &n, &c.next_exp(&self.d).to_string());
            self.bar(&[(Key::Menu, self.t(105)), (Key::Back, self.t(2))]);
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
    /// Magic paid for with MP (FFII to FFVI): the member's spells with what
    /// each costs, or "Cannot use magic." for those who have none.
    fn magic_mp(&mut self) -> Flow {
        let Some(mut w) = self.pick_member(MAGIC, None) else { return Flow::Go };
        const COLS: usize = 2;
        const PER: usize = 9;
        let mut sel = 0usize;
        loop {
            self.screen = "magic";
            let c = self.s.party[w].clone();
            // FFV: the spells the member's job and set abilities let them
            // cast (White Magic Lv. 2 shows white spells to level 2 …).
            let spells: Vec<i32> = if self.d.game == 5 { c.known.iter().copied().filter(|&a| crate::jobs::can_cast(&self.d, &c, a)).collect() } else { c.known.clone() };
            let n = spells.len();
            sel = sel.min(n.saturating_sub(1));
            let row = sel / COLS;
            let top = row.saturating_sub(PER - 1);
            self.backdrop();
            self.left_column(MAGIC, true);
            // The kind of magic, and the member with their points.
            let words = self.magic_words();
            self.hi.window(RX, 8, 150, 72);
            let t = self.own(words[0]);
            if words[3] > 0 {
                // FFII: Use and Forget, one under the other.
                self.hi.text(RX + 40, 20, &t, if n == 0 { GREY } else { WHITE });
                let f = self.own(words[3]);
                self.hi.text(RX + 40, 44, &f, if n == 0 { GREY } else { WHITE });
                self.hand(RX + 36, 20, n > 0);
            } else {
                self.hi.text(RX + 40, 34, &t, if n == 0 { GREY } else { WHITE });
                self.hand(RX + 36, 34, n > 0);
            }
            let bx = RX + 154;
            self.hi.window(bx, 8, RW - 154, 72);
            let (name, job) = (c.name.clone(), self.job_name(c.job));
            let mid = bx + (RW - 154) / 2;
            self.hi.text(mid - gfx::text_w(&name) / 2 - 30, 18, &name, WHITE);
            if self.d.game != 2 {
                self.hi.text_s(mid - gfx::text_w(&name) / 2 - 22 + gfx::text_w(&name), 23, &job, 0xffc8ccf0, 1);
            }
            self.hi.tri(bx + 14, 25, 6, 3, WHITE);
            self.hi.tri(bx + RW - 154 - 14, 25, 6, 1, WHITE);
            let mp = self.own(words[1]);
            self.hi.text(bx + 60, 48, &mp, CYAN);
            self.hi.text_r(bx + 180, 48, &c.mp.to_string(), WHITE);
            self.hi.text(bx + 184, 48, "/", WHITE);
            self.hi.text_r(bx + 250, 48, &c.mmp.to_string(), WHITE);
            self.hi.window(RX, 84, RW, 272);
            if n == 0 {
                let t = self.own(words[2]);
                self.hi.text_c(RX + RW / 2, 210, &t, WHITE);
            }
            for (k, &a) in spells.iter().enumerate().skip(top * COLS).take(PER * COLS) {
                let (x, y) = (RX + 36 + (k % COLS) as i32 * 210, 98 + (k / COLS - top) as i32 * 28);
                let cost = c.mp_cost(&self.d, self.d.i("ability", a, "use_value"));
                let ok = self.d.i("ability", a, "menu_function_group_id") > 0 && c.mp >= cost;
                let col = if k == sel { YELLOW } else if ok { WHITE } else { GREY };
                let content = self.d.content_of_ability(a);
                self.row_name(x, y, content, col);
                self.hi.text_r(x + 186, y, &cost.to_string(), col);
                if k == sel {
                    self.hand(x - 4, y, false);
                }
            }
            self.scroll_marks(RX, 84, RW, 272, top, PER, n.div_ceil(COLS));
            let t = spells.get(sel).map_or(String::new(), |&a| self.d.info(self.d.content_of_ability(a)).to_string());
            self.info_box(&t);
            // FFVI: the magicite this member holds, and the key to change it.
            let six = self.d.game == 6;
            if six {
                let held = if c.esper > 0 { self.d.plain_name(crate::rules::esper_content(&self.d, c.esper)) } else { "-".to_string() };
                let label = crate::data::strip(self.d.msg("MSG_SYSTEM_207"));
                self.hi.text(bx + 60, 66, &label, CYAN);
                self.hi.text(bx + 150, 66, &held, WHITE);
                self.bar_ok(&[(Key::X, label)]);
            } else {
                self.bar_ok(&[]);
            }
            self.end_frame();
            if let Some(m) = self.turn_member(w) {
                w = m;
                continue;
            }
            if six && self.hit(pad::AUTO) {
                self.ok_sound();
                self.magicite(w);
                continue;
            }
            let nav = self.nav();
            if n > 0 && nav & pad::DIRS != 0 {
                self.move_sound();
                if nav & pad::UP != 0 {
                    sel = (sel + n.div_ceil(COLS) * COLS - COLS) % (n.div_ceil(COLS) * COLS);
                }
                if nav & pad::DOWN != 0 {
                    sel = (sel + COLS) % (n.div_ceil(COLS) * COLS);
                }
                if nav & (pad::LEFT | pad::RIGHT) != 0 {
                    sel ^= 1;
                }
                sel = sel.min(n - 1);
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return Flow::Go;
            }
            if self.hit(pad::OK) {
                let Some(&a) = spells.get(sel) else {
                    self.no_sound();
                    continue;
                };
                let fg = self.d.i("ability", a, "menu_function_group_id");
                let cost = c.mp_cost(&self.d, self.d.i("ability", a, "use_value"));
                if fg == 0 || c.mp < cost || c.cond.contains(&SILENCE()) {
                    self.no_sound();
                    continue;
                }
                self.ok_sound();
                let range = self.d.i("ability", a, "menu_renge_id");
                let power = self.d.i("ability", a, "standard_value");
                let t = if range == 2 { Some(9) } else { self.pick_member(MAGIC, Some(w)) };
                if let Some(t) = t {
                    if self.field_effect(fg, power, w, t) {
                        self.s.party[w].mp -= cost;
                        self.se(self.d.i("ability", a, "menu_se_asset_id").max(932));
                    } else {
                        self.no_sound();
                    }
                }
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
            // FFV and FFVI set their gauges, and whether time waits.
            let gauges = matches!(self.d.game, 5 | 6);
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
                if gauges {
                    (cf(self, 136), cf(self, 48 + o.atb_speed.clamp(0, 4)), None, String::new())
                } else {
                    (speed, cf(self, [49, 50, 51][o.battle_speed.clamp(0, 2) as usize]), None, String::new())
                },
            ];
            if gauges {
                let active = o.atb_active;
                rows.push((cf(self, 135), cf(self, if active { 139 } else { 138 }), None, format!("{} {}", cf(self, 140), cf(self, if active { 142 } else { 141 }))));
            }
            let disp = self.p.display;
            let shape = ["4:3", "3:2", "16:9"][(disp.size as usize).min(2)];
            let size = format!("{}x480", disp.width());
            rows.push((cf(self, 94), size, None, format!("The screen's shape, now {shape}. Menus and battles stay in the middle.")));
            // "Borderless Windowed" is too long for the space; its first word does.
            let mut kind = cf(self, [67, 68, 66][(disp.window as usize).min(2)]);
            if gfx::text_w(&kind) > 150 {
                kind = kind.split_whitespace().next().unwrap_or("").to_string();
            }
            rows.push((cf(self, 93), kind, None, "Double-click a borderless window to fill the screen.".into()));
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
            // The rows by number: 12 is the battle mode only FFV and FFVI have.
            let row = match sel {
                9 if gauges => 12,
                k if gauges && k > 9 => k - 1,
                k => k,
            };
            if row == 11 {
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
                    if matches!(row, 9 | 10) {
                        let mut d = self.p.display;
                        if row == 9 {
                            d.size = (d.size as i32 + step).rem_euclid(3) as u8;
                        } else {
                            d.window = (d.window as i32 + step).rem_euclid(3) as u8;
                        }
                        self.p.set_display(d);
                        self.move_sound();
                        continue;
                    }
                    let o = &mut self.settings;
                    match row {
                        12 => o.atb_active = !o.atb_active,
                        0 => o.bgm = (o.bgm + step).clamp(0, 10),
                        1 => o.se = (o.se + step).clamp(0, 10),
                        2 => o.run = !o.run,
                        3 => o.fast = !o.fast,
                        4 => o.encounters = !o.encounters,
                        5 => o.exp = (o.exp + step).rem_euclid(5),
                        6 => o.gil = (o.gil + step).rem_euclid(5),
                        7 => o.minimap = !o.minimap,
                        _ if gauges => o.atb_speed = (o.atb_speed + step).rem_euclid(5),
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
        if !m.world {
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
        5 => (RX + 256, 204),
        _ => (RX + 256, 148),
    }
}
