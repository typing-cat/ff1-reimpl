//! Shops: buying, selling and learning spells.
use crate::data::{strip, Kind};
use crate::game::Game;
use crate::gfx::{self, CYAN, GREY, WHITE, YELLOW};
use crate::platform as pad;
use crate::rules::slot_of;
use crate::ui::{Key, LW, RW, RX};

const PER: usize = 7;
const PER_SELL: usize = 10;

/// What the shop screen shows right now.
struct Shop {
    title: String,
    spells: bool,
    cmds: Vec<(Cmd, String)>,
    cmd: usize,
    /// Goods with their price; selling lists what the party owns.
    rows: Vec<(i32, i32)>,
    selling: bool,
    /// The row under the hand, and whether the hand waits there.
    at: Option<usize>,
    parked: bool,
    top: usize,
    /// How many of a thing may be bought at one go (`purchase_limit`:
    /// FFV's cut-price Karnak stock sells one at a time).
    limit: Vec<(i32, i32)>,
}
#[derive(Clone, Copy, PartialEq)]
enum Cmd {
    Buy,
    Sell,
    Equip,
    Exit,
}

impl Game {
    pub fn shop(&mut self, group: i32, hello: &str, bye: &str) {
        self.screen = "shop";
        let t = self.d.t("product");
        // Each with its price: the thing's own plus the shop's change to it
        // (FFVI's Figaro sells at half price while Edgar leads).
        let goods: Vec<(i32, i32)> = t.ids.iter().filter(|&&i| t.i(i, "group_id") == group).map(|&i| (t.i(i, "content_id"), t.i(i, "coefficient"))).collect();
        let goods: Vec<(i32, i32)> = goods.into_iter().map(|(c, k)| (c, (self.d.price(c) + k).max(1))).collect();
        let limit: Vec<(i32, i32)> = t.ids.iter().filter(|&&i| t.i(i, "group_id") == group && t.i(i, "purchase_limit") > 0).map(|&i| (t.i(i, "content_id"), t.i(i, "purchase_limit"))).collect();
        let title = strip(self.d.msg(self.d.s("product_group", group, "mes_id_name")));
        let spells = goods.iter().any(|&(c, _)| matches!(self.d.kind(c), Kind::Ability(_)));
        if !hello.is_empty() && hello != "None" {
            self.say_key(hello);
        }
        let mut cmds = vec![(Cmd::Buy, self.t(171))];
        if !spells {
            cmds.push((Cmd::Sell, self.t(172)));
            cmds.push((Cmd::Equip, self.t(31)));
        }
        cmds.push((Cmd::Exit, self.t(173)));
        let mut v = Shop { title, spells, cmds, cmd: 0, rows: Vec::new(), selling: false, at: None, parked: false, top: 0, limit };
        self.screen = "shop";
        loop {
            // The list already shows what the command under the hand is about.
            v.selling = v.cmds[v.cmd].0 == Cmd::Sell;
            v.rows = if v.selling { self.own_things() } else { goods.clone() };
            (v.at, v.top) = (None, 0);
            self.draw_shop(&v, false, false);
            self.bar_ok(&[]);
            self.end_frame();
            let n = v.cmds.len();
            let nav = self.nav();
            if nav & pad::UP != 0 {
                v.cmd = (v.cmd + n - 1) % n;
                self.move_sound();
            }
            if nav & pad::DOWN != 0 {
                v.cmd = (v.cmd + 1) % n;
                self.move_sound();
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                break;
            }
            if self.hit(pad::OK) {
                self.ok_sound();
                match v.cmds[v.cmd].0 {
                    Cmd::Exit => break,
                    Cmd::Equip => {
                        if let Some(w) = self.pick_member(2, None) {
                            self.equip_menu(w);
                        }
                        self.screen = "shop";
                    }
                    _ => self.shop_list(&mut v),
                }
            }
        }
        if !bye.is_empty() && bye != "None" {
            self.say_key(bye);
        }
        self.screen = "field";
    }
    /// Everything that could be sold, worn things included, with its price.
    fn own_things(&self) -> Vec<(i32, i32)> {
        let mut v: Vec<i32> = self.s.items.iter().map(|i| i.0).collect();
        for c in &self.s.party {
            for g in c.gear {
                if g != 0 && !v.contains(&g) {
                    v.push(g);
                }
            }
        }
        v.into_iter().filter_map(|c| self.d.sell_price(c).map(|p| (c, p))).collect()
    }
    fn worn(&self, c: i32) -> i32 {
        self.s.party.iter().flat_map(|p| p.gear).filter(|&g| g == c).count() as i32
    }
    /// How each member would do with a piece of gear: better, worse, or nothing to say.
    fn suits(&self, c: i32) -> [i32; 4] {
        let mut o = [0; 4];
        let Some(slot) = slot_of(&self.d, c) else { return o };
        for (k, p) in self.s.party.iter().enumerate().take(4) {
            if p.can_equip(&self.d, c) && p.gear[slot] != c {
                let mut t = p.clone();
                t.gear[slot] = c;
                let (a, b) = (p.stats(&self.d), t.stats(&self.d));
                o[k] = if slot == 0 { b.atk - a.atk } else { b.def - a.def }.signum();
            }
        }
        o
    }

    /// `asking` dims all but the money, the party and the description.
    fn draw_shop(&mut self, v: &Shop, asking: bool, learn: bool) {
        self.backdrop();
        // The parts that can go dim.
        self.hi.window(8, 8, LW, 36);
        let t = self.fit(&v.title, 158);
        self.hi.text_c(8 + LW / 2, 19, &t, WHITE);
        self.hi.window(8, 88, LW, v.cmds.len() as i32 * 28 + 26);
        let live = v.at.is_none() && !learn;
        for (k, (_, s)) in v.cmds.iter().enumerate() {
            let y = 104 + k as i32 * 28;
            self.hi.text(60, y, s, if k == v.cmd { YELLOW } else { WHITE });
            if k == v.cmd {
                self.hand(56, y, !live);
            }
        }
        let on = v.at.and_then(|k| v.rows.get(k)).map(|r| r.0);
        let party_row = !v.selling && !learn;
        if !learn {
            let (per, h) = if v.selling { (PER_SELL, 304) } else { (PER, 224) };
            self.hi.window(RX, 8, RW, 36);
            self.hi.window(RX, 48, RW, h);
            let words = [self.t(110), self.t(163), self.t(174), self.t(175)];
            self.hi.text(RX + 44, 19, &words[0], CYAN);
            let cost = if v.spells { 406 } else { 250 };
            if v.spells {
                let l = self.t(52);
                self.hi.text_r(RX + 306, 19, &l, CYAN);
                self.hi.text_r(RX + cost, 19, &words[1], CYAN);
            } else {
                self.hi.text_r(RX + cost, 19, &words[1], CYAN);
                self.hi.text_r(RX + 326, 19, &words[2], CYAN);
                self.hi.text_r(RX + 428, 19, &words[3], CYAN);
            }
            if v.rows.is_empty() {
                let t = self.t(60);
                self.hi.text(RX + 44, 62, &t, GREY);
            }
            for (k, &(c, price)) in v.rows.iter().enumerate().skip(v.top).take(per) {
                let y = 62 + (k - v.top) as i32 * 28;
                let (have, worn) = (self.s.count(c), self.worn(c));
                let can = if v.selling { have > 0 } else { price <= self.s.gil };
                let base = if can { WHITE } else { GREY };
                let col = if v.at == Some(k) { YELLOW } else { base };
                self.row_name(RX + 40, y, c, col);
                if let (true, Kind::Ability(a)) = (v.spells, self.d.kind(c)) {
                    let l = self.d.i("ability", a, "ability_lv");
                    self.hi.text_r(RX + 306, y, &l.to_string(), col);
                } else {
                    self.hi.text_r(RX + 326, y, &(have + worn).to_string(), WHITE);
                    self.hi.text_r(RX + 418, y, &worn.to_string(), WHITE);
                }
                self.hi.text_r(RX + cost, y, &price.to_string(), col);
                if v.at == Some(k) {
                    self.hand(RX + 36, y, v.parked);
                }
            }
            self.scroll_marks(RX, 48, RW, h, v.top, per, v.rows.len());
        }
        if asking {
            self.dim();
        }
        // The parts that stay bright.
        self.hi.window(8, 48, LW, 36);
        let (g, gil) = (self.t(50), self.s.gil);
        self.pair(22, 59, 150, &g, &gil.to_string());
        if party_row {
            self.hi.window(RX, 276, RW, 76);
            let marks = on.map_or([0; 4], |c| self.suits(c));
            for k in 0..self.s.party.len() {
                let x = RX + 34 + k as i32 * 104;
                let (who, down) = ((self.s.party[k].cid, self.s.party[k].job), self.s.party[k].hp == 0);
                let pose = if down { "Down_00" } else if asking && marks[k] > 0 { "Win_00" } else { "Default_00" };
                self.figure_of(who, pose, x + 4, 282);
                match marks[k] {
                    1 => self.put_art("ui_common_shopstatusarrow01", x - 12, 288, 21, 15),
                    -1 => self.put_art("ui_common_shopstatusarrow02", x - 12, 288, 21, 15),
                    _ => {}
                }
                if let Some(Kind::Ability(a)) = on.map(|c| self.d.kind(c)) {
                    if self.s.party[k].knows(a) {
                        self.put_art("ui_common_shopequipped01", x + 66, 304, 24, 24);
                    }
                }
            }
        }
        self.hi.window(RX, 356, RW, 80);
        let t = on.map_or(String::new(), |c| if self.show_words { self.d.info(c).replace("\\n", " ") } else { self.about(c) });
        for (k, l) in gfx::wrap(&t, RW - 32).iter().take(2).enumerate() {
            self.hi.text(RX + 16, 370 + k as i32 * 26, l, WHITE);
        }
    }

    /// Moving through the goods and trading them.
    fn shop_list(&mut self, v: &mut Shop) {
        if v.rows.is_empty() {
            self.no_sound();
            return;
        }
        let per = if v.selling { PER_SELL } else { PER };
        let mut sel = 0usize;
        loop {
            if v.selling {
                v.rows = self.own_things();
                if v.rows.is_empty() {
                    return;
                }
            }
            let n = v.rows.len();
            sel = sel.min(n - 1);
            v.top = v.top.min(sel).max((sel + 1).saturating_sub(per));
            (v.at, v.parked) = (Some(sel), false);
            self.draw_shop(v, false, false);
            let mut more = Vec::new();
            if n > per {
                more.push((Key::Pages, self.t(104)));
            }
            if slot_of(&self.d, v.rows[sel].0).is_some() {
                more.push((Key::X, self.t(107)));
                if self.hit(pad::AUTO) {
                    self.move_sound();
                    self.show_words = !self.show_words;
                }
            }
            self.bar_ok(&more);
            self.end_frame();
            let nav = self.nav();
            let was = sel;
            if nav & pad::UP != 0 {
                sel = (sel + n - 1) % n;
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % n;
            }
            if self.hit(pad::PGUP) {
                sel = sel.saturating_sub(per);
            }
            if self.hit(pad::PGDN) {
                sel = (sel + per).min(n - 1);
            }
            if was != sel {
                self.move_sound();
                continue;
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return;
            }
            if !self.hit(pad::OK) {
                continue;
            }
            let (c, price) = v.rows[sel];
            if v.spells {
                if price > self.s.gil {
                    self.no_sound();
                } else {
                    self.ok_sound();
                    self.learn(v, c, price);
                }
                continue;
            }
            let have = self.s.count(c);
            let mut most = if v.selling { have } else if price > 0 { (self.s.gil / price).min(99 - have) } else { 0 };
            if let Some(&(_, l)) = v.limit.iter().find(|x| x.0 == c).filter(|_| !v.selling) {
                most = most.min(l);
            }
            if most <= 0 {
                self.no_sound();
                continue;
            }
            self.ok_sound();
            v.parked = true;
            let q = self.t(if v.selling { 142 } else { 139 });
            if let Some(n) = self.how_many(v, &q, c, price, Some(most)) {
                if v.selling {
                    self.s.take(c, n);
                    self.s.give(1, price * n);
                } else {
                    self.s.gil -= price * n;
                    self.s.give(c, n);
                }
                self.se(7);
            }
        }
    }
    /// The question and the row with number and total.  Without `most` it is a
    /// single spell and only its level and price are shown.
    fn how_many(&mut self, v: &Shop, q: &str, c: i32, price: i32, most: Option<i32>) -> Option<i32> {
        let mut n = 1;
        let behind = most.is_none().then(|| self.hi.clone());
        loop {
            if let Some(b) = &behind {
                self.hi.restore(&b);
            } else {
                self.draw_shop(v, true, false);
            }
            self.hi.window(116, 140, 420, 36);
            self.hi.text(132, 151, q, WHITE);
            self.hi.window(116, 180, 420, 72);
            let (a, b) = (self.t(110), self.t(163));
            self.hi.text(136, 194, &a, CYAN);
            self.hi.rule(130, 214, 392);
            self.row_name(134, 224, c, YELLOW);
            if let Some(most) = most {
                let (d, e) = (self.t(164), self.t(166));
                self.hi.text_r(360, 194, &b, CYAN);
                self.hi.text_r(446, 194, &d, CYAN);
                self.hi.text_r(518, 194, &e, CYAN);
                self.hi.text_r(360, 224, &price.to_string(), YELLOW);
                self.hi.text(392, 224, "x", WHITE);
                self.hi.text_r(430, 224, &n.to_string(), WHITE);
                if n > 1 {
                    self.hi.tri(382, 231, 7, 3, WHITE);
                }
                if n < most {
                    self.hi.tri(442, 231, 7, 1, WHITE);
                }
                self.hi.text_r(518, 224, &(n * price).to_string(), WHITE);
            } else {
                let l = self.t(52);
                let lv = if let Kind::Ability(a) = self.d.kind(c) { self.d.i("ability", a, "ability_lv") } else { 0 };
                self.hi.text_r(420, 194, &l, CYAN);
                self.hi.text_r(510, 194, &b, CYAN);
                self.hi.text_r(420, 224, &lv.to_string(), YELLOW);
                self.hi.text_r(510, 224, &price.to_string(), WHITE);
            }
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            if let Some(most) = most {
                let was = n;
                if nav & pad::RIGHT != 0 {
                    n = (n + 1).min(most);
                }
                if nav & pad::LEFT != 0 {
                    n = (n - 1).max(1);
                }
                if nav & pad::UP != 0 {
                    n = (n + 10).min(most);
                }
                if nav & pad::DOWN != 0 {
                    n = (n - 10).max(1);
                }
                if was != n {
                    self.move_sound();
                }
            }
            if self.hit(pad::OK) {
                return Some(n);
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return None;
            }
        }
    }

    /// Who learns the spell, and in which of the three places of its level.
    fn learn(&mut self, v: &mut Shop, c: i32, price: i32) {
        let Kind::Ability(a) = self.d.kind(c) else { return };
        // FFV: the party learns the spell at once, all of them together;
        // one already known isn't sold again.
        if self.d.game == 5 {
            if self.s.magic.contains(&a) {
                self.no_sound();
                return;
            }
            self.dim();
            let q = self.t(157);
            if self.how_many(v, &q, c, price, None).is_some() {
                self.s.learn_magic(a);
                self.s.gil -= price;
                self.se(7);
            }
            return;
        }
        let lv = (self.d.i("ability", a, "ability_lv") - 1).clamp(0, 7) as usize;
        let n = self.s.party.len();
        let can: Vec<bool> = self.s.party.iter().map(|p| p.can_learn(&self.d, a) && !p.knows(a)).collect();
        let free = |g: &Game, w: usize| g.s.party[w].spells[lv].iter().position(|&s| s == 0).unwrap_or(0);
        let mut at = can.iter().position(|&b| b).map(|w| (w, free(self, w)));
        v.at = None;
        loop {
            self.draw_shop(v, false, true);
            self.hi.window(RX, 8, RW, 36);
            let q = self.t(156);
            let (before, after) = q.split_once("(MAGC_N)").unwrap_or((&q, ""));
            let name = self.d.name(c).to_string();
            self.hi.text(RX + 16, 19, before, WHITE);
            self.label(RX + 18 + gfx::text_w(before), 19, &format!("{name}{after}"), WHITE);
            self.hi.window(RX, 48, RW, 304);
            let t = self.t(167).replace("(MAGC_L)", &(lv + 1).to_string());
            self.hi.text_c(RX + RW / 2, 62, &t, WHITE);
            self.hi.rule(RX + 14, 84, RW - 28);
            for w in 0..n {
                let (x, y) = (RX + 18 + (w as i32 % 2) * 212, 100 + (w as i32 / 2) * 124);
                let p = self.s.party[w].clone();
                self.hi.text(x, y, &p.name, if can[w] { WHITE } else { GREY });
                let here = at.is_some_and(|h| h.0 == w);
                self.figure_of((p.cid, p.job), if here { "Magic_00" } else { "Default_00" }, x + 4, y + 28);
                if !can[w] {
                    let t = self.t(if p.knows(a) { 169 } else { 168 });
                    self.hi.text(x + 68, y + 22, &t, GREY);
                }
                for k in 0..3usize {
                    let yy = y + 46 + k as i32 * 22;
                    match p.spells[lv][k] {
                        0 => self.put_art(if can[w] { "ui_common_shopmagicicon02" } else { "ui_common_shopmagicicon01" }, x + 94, yy, 16, 16),
                        s => {
                            let content = self.d.content_of_ability(s);
                            self.row_name(x + 90, yy + 1, content, if can[w] { WHITE } else { GREY });
                        }
                    }
                }
            }
            if let Some((w, k)) = at {
                self.finger(RX + 18 + (w as i32 % 2) * 212 + 88, 100 + (w as i32 / 2) * 124 + 47 + k as i32 * 22);
            }
            self.bar_ok(&[]);
            self.end_frame();
            if self.hit(pad::BACK) {
                self.back_sound();
                return;
            }
            let nav = self.nav();
            let Some((w, k)) = at else {
                if self.hit(pad::OK) {
                    self.no_sound();
                }
                continue;
            };
            let mut to = (w, k);
            if nav & pad::DOWN != 0 {
                to = if k < 2 { (w, k + 1) } else if w + 2 < n && can[w + 2] { (w + 2, 0) } else { to };
            }
            if nav & pad::UP != 0 {
                to = if k > 0 { (w, k - 1) } else if w >= 2 && can[w - 2] { (w - 2, 2) } else { to };
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 {
                // The next member who can learn it.
                let step = if nav & pad::RIGHT != 0 { 1 } else { n - 1 };
                let mut w2 = (w + step) % n;
                while !can[w2] {
                    w2 = (w2 + step) % n;
                }
                if w2 != w {
                    to = (w2, free(self, w2));
                }
            }
            if to != (w, k) {
                at = Some(to);
                self.move_sound();
                continue;
            }
            if self.hit(pad::OK) {
                self.ok_sound();
                let old = self.s.party[w].spells[lv][k];
                if old != 0 {
                    let q = self.t(155).replace("(FG_MAGC_N)", &strip(self.d.name(self.d.content_of_ability(old)))).replace("(LE_MAGC_N)", &strip(&name));
                    if !self.ask_over(&q, false) {
                        continue;
                    }
                }
                // Everything but the money goes dim behind the last question.
                self.dim();
                self.hi.window(8, 48, LW, 36);
                let (g, gil) = (self.t(50), self.s.gil);
                self.pair(22, 59, 150, &g, &gil.to_string());
                let q = self.t(157);
                if self.how_many(v, &q, c, price, None).is_some() {
                    self.s.party[w].spells[lv][k] = a;
                    self.s.gil -= price;
                    self.se(7);
                    return;
                }
            }
        }
    }
}
