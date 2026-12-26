//! FFVI's Coliseum: a thing is bet, one hero fights alone and by themselves,
//! and a win brings the prize.  The bet is gone either way.
use crate::battle::Outcome;
use crate::data::Kind;
use crate::game::Game;
use crate::gfx::{Img, O, WHITE, YELLOW};
use crate::platform as pad;

/// Bet, formation, prize, as the original's own code lists them (driver order
/// `colosseum`, 2026-12-25).  Everything else brings Typhon and an Elixir.
const BETS: [(i32, i32, i32); 105] = [
    (8, 1047, 25), (9, 1048, 328), (10, 1082, 19), (25, 1046, 323), (37, 1042, 291), (98, 1001, 306), (99, 1002, 101),
    (102, 1003, 94), (103, 1004, 99), (107, 1005, 117), (108, 1006, 117), (109, 1007, 117), (111, 1008, 111),
    (112, 1009, 112), (114, 1010, 113), (115, 1011, 207), (116, 1012, 115), (117, 1013, 116), (119, 1014, 117),
    (120, 1068, 119), (121, 1015, 120), (122, 1016, 102), (127, 1017, 143), (129, 1018, 144), (130, 1019, 239),
    (134, 1020, 141), (135, 1086, 135), (136, 1088, 143), (141, 1072, 142), (142, 1022, 143), (143, 1023, 127),
    (144, 1069, 129), (145, 1024, 154), (153, 1054, 152), (154, 1062, 143), (158, 1089, 152), (160, 1025, 161),
    (161, 1055, 166), (166, 1063, 168), (168, 1090, 259), (169, 1073, 168), (170, 1077, 169), (173, 1056, 168),
    (174, 1064, 174), (176, 1026, 181), (181, 1027, 181), (182, 1091, 169), (183, 1028, 181), (205, 1074, 212),
    (207, 1029, 208), (208, 1030, 207), (209, 1049, 211), (211, 1031, 209), (212, 1100, 242), (213, 1083, 293),
    (214, 1032, 215), (215, 1033, 241), (223, 1103, 234), (231, 1078, 223), (234, 1057, 240), (237, 1034, 235),
    (239, 1035, 317), (240, 1036, 237), (241, 1058, 254), (242, 1037, 239), (254, 1038, 259), (259, 1097, 259),
    (260, 1070, 260), (263, 1092, 263), (264, 1060, 208), (265, 1084, 268), (266, 1075, 37), (267, 1079, 212),
    (268, 1093, 265), (269, 1039, 270), (270, 1040, 271), (271, 1041, 272), (272, 1059, 266), (273, 1050, 274),
    (274, 1105, 322), (293, 1101, 37), (296, 1065, 297), (297, 1066, 296), (298, 1043, 306), (299, 1052, 300),
    (300, 1080, 299), (301, 1095, 304), (302, 1067, 303), (303, 1076, 304), (304, 1104, 316), (305, 1098, 316),
    (306, 1044, 94), (307, 1099, 209), (308, 1053, 209), (315, 1071, 305), (316, 1081, 304), (317, 1061, 25),
    (318, 1087, 318), (319, 1094, 316), (320, 1085, 322), (321, 1051, 322), (322, 1106, 316), (323, 1045, 328),
    (327, 1102, 328), (328, 1096, 327),
];
const USUAL: (i32, i32) = (1000, 8);
/// What can't be bet, though it lies in the bag.
const NOT: [i32; 18] = [39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 58, 93, 197, 198, 199, 200];
/// The one bet whose prize is kept secret.
const SECRET: i32 = 135;
const PER: usize = 20;

impl Game {
    fn can_bet(&self, c: i32) -> bool {
        !NOT.contains(&c) && matches!(self.d.kind(c), Kind::Weapon(_) | Kind::Armor(_) | Kind::Item(_))
    }
    /// The whole visit; true once a fight was fought.
    pub fn coliseum(&mut self) -> bool {
        let mut sel = 0usize;
        self.fade_out(0xff000000, 0.3);
        loop {
            let things: Vec<i32> = self.s.items.iter().map(|i| i.0).filter(|&c| self.can_bet(c)).collect();
            sel = sel.min(things.len().saturating_sub(1));
            self.draw_bets(&things, sel);
            self.bar_ok(&[]);
            self.end_frame();
            if self.hit(pad::BACK) {
                self.back_sound();
                break;
            }
            if things.is_empty() {
                continue;
            }
            let (nav, was) = (self.nav(), sel);
            let n = things.len();
            if nav & pad::UP != 0 && sel >= 2 {
                sel -= 2;
            }
            if nav & pad::DOWN != 0 && sel + 2 < n {
                sel += 2;
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 && sel ^ 1 < n {
                sel ^= 1;
            }
            if self.hit(pad::PGUP) {
                sel = sel.saturating_sub(PER);
            }
            if self.hit(pad::PGDN) {
                sel = (sel + PER).min(n - 1);
            }
            if was != sel {
                self.move_sound();
            }
            if !self.hit(pad::OK) {
                continue;
            }
            self.ok_sound();
            self.draw_bets(&things, sel);
            let q = self.d.msg("MSG_SYSTEM_471").to_string();
            if !self.ask_over(&q, false) {
                continue;
            }
            let bet = things[sel];
            let (party, prize) = BETS.iter().find(|b| b.0 == bet).map_or(USUAL, |b| (b.1, b.2));
            let Some(k) = self.combatant(bet, party, prize) else { continue };
            self.duel(k, bet, party, prize);
            return true;
        }
        self.fade_in(0.3);
        false
    }
    fn draw_bets(&mut self, things: &[i32], sel: usize) {
        self.backdrop();
        self.hi.window(4, 4, 150, 36);
        let t = self.d.msg("MSG_SYSTEM_338").to_string();
        self.hi.text_c(79, 13, &t, WHITE);
        self.hi.window(156, 4, 480, 36);
        let t = self.d.msg("MSG_SYSTEM_339").to_string();
        self.hi.text(172, 13, &t, WHITE);
        self.hi.window(4, 44, 632, 296);
        let top = (sel / 2).saturating_sub(PER / 2 - 1) * 2;
        for (n, &c) in things.iter().enumerate().skip(top).take(PER) {
            let (x, y) = (48 + (n % 2) as i32 * 304, 60 + ((n - top) / 2) as i32 * 27);
            let col = if n == sel { YELLOW } else { WHITE };
            self.row_name(x, y, c, col);
            let have = format!(":{:>2}", self.s.count(c));
            self.hi.text_r(x + 250, y, &have, col);
            if n == sel {
                self.finger(x - 4, y);
            }
        }
        self.hi.window(4, 344, 632, 60);
        if let Some(&c) = things.get(sel) {
            let t = self.d.info(c).to_string();
            for (k, l) in crate::gfx::wrap(&t, 600).iter().take(2).enumerate() {
                self.hi.text(20, 354 + k as i32 * 22, l, WHITE);
            }
        }
    }
    /// The foe on the left, who will meet it on the right.
    fn combatant(&mut self, bet: i32, party: i32, prize: i32) -> Option<usize> {
        let bg = self.d.i("monster_party", party, "battle_background_asset_id").max(1);
        let place = self.d.s("battle_background_asset", bg, "asset_name").to_string();
        let ring = Img::load(&self.d.root.join("monster").join(format!("{place}.png")));
        let foe = (1..=9).map(|k| self.d.i("monster_party", party, &format!("monster{k}"))).find(|&m| m > 0).unwrap_or(0);
        let pic = crate::battle::monster_picture(&self.d, foe);
        let name = self.d.msg(self.d.s("monster", foe, "mes_id_name")).to_string();
        let mut k = 0usize;
        loop {
            let n = self.s.party.len();
            self.backdrop();
            self.hi.clear(0xff000000);
            if let Some(b) = &ring {
                // Twice its size, its middle in ours.
                let w = b.w.min(320);
                self.hi.stretch(b, (b.w - w) / 2, 0, w, b.h, (640 - w * 2) / 2, 20, w * 2, b.h * 2, O);
            }
            self.hi.window(4, 4, 314, 36);
            let secret = "??????".to_string();
            if prize == 0 || bet == SECRET {
                self.hi.text_c(161, 13, &secret, WHITE);
            } else {
                self.row_name(80, 13, prize, WHITE);
            }
            self.hi.window(322, 4, 314, 36);
            self.row_name(398, 13, bet, WHITE);
            if let Some(p) = &pic {
                let (w, h) = (p.w * 2, p.h * 2);
                self.hi.stretch(p, 0, 0, p.w, p.h, 168 - w / 2, (272 - h).max(44), w, h, O);
            }
            self.hi.text_c(320, 160, "VS.", WHITE);
            let who = (self.s.party[k].cid, self.s.party[k].job);
            self.figure_of(who, "Default_00", 440, 208);
            self.hi.window(88, 276, 160, 28);
            self.hi.text_c(168, 281, &name, WHITE);
            self.hi.window(392, 276, 160, 28);
            let me = self.s.party[k].name.clone();
            self.hi.text_c(472, 281, &me, WHITE);
            self.hi.window(4, 312, 632, 120);
            let t = self.d.msg("MSG_SYSTEM_340").to_string();
            self.hi.text_c(320, 322, &t, WHITE);
            self.hi.rule(20, 344, 600);
            for m in 0..n {
                let c = (self.s.party[m].cid, self.s.party[m].job);
                let pose = if self.s.party[m].alive() { "Default_00" } else { "Dying_00" };
                self.figure_of(c, pose, 60 + m as i32 * 140, 356);
            }
            self.finger(62 + k as i32 * 140, 384);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            if nav & pad::LEFT != 0 {
                k = (k + n - 1) % n;
                self.move_sound();
            }
            if nav & pad::RIGHT != 0 {
                k = (k + 1) % n;
                self.move_sound();
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return None;
            }
            if self.hit(pad::OK) {
                if self.s.party[k].alive() {
                    self.ok_sound();
                    return Some(k);
                }
                self.no_sound();
            }
        }
    }
    /// One against one; the hero needs no orders.
    fn duel(&mut self, k: usize, bet: i32, party: i32, prize: i32) {
        let mut others = std::mem::take(&mut self.s.party);
        let me = others.remove(k);
        self.s.party = vec![me];
        (self.alone, self.may_lose) = (true, true);
        let out = self.fight(party, 0, false, true);
        (self.alone, self.may_lose) = (false, false);
        others.insert(k, self.s.party.remove(0));
        self.s.party = others;
        self.s.take(bet, 1);
        self.battle_result = match out {
            Outcome::Won => 1,
            Outcome::Lost => 2,
            Outcome::Fled => 3,
        };
        if out == Outcome::Won && prize > 0 {
            self.s.give(prize, 1);
        }
        self.f.fade = (0xff000000, 1.0);
        self.f.fade_to = (1.0, 1.0);
    }
}
