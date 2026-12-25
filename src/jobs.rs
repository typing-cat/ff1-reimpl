//! FFV's jobs (docs/ff5/JOBS.md).  Each member has ABP in every job; a
//! job's levels are the totals in `exp_table` type 101 (group = job), and
//! reaching a level teaches the job's ability of that number
//! (`learning.csv` type 5: level, job, content).  The content is a command
//! (content type 7: Steal, White Magic Lv. 1 …) or a support ability
//! (content type 4, ability type 13: HP +10%, Equip Shields …).  A job's
//! commands are `job.change_command_1-4`; a 0 there is a free place for a
//! learned ability (Freelancer two, Mime three, the others one).  Crystals
//! hand out jobs with the SysCall ジョブ開放：<job>.

use crate::data::{Data, Kind};
use crate::game::Game;
use crate::gfx::{self, GREY, WHITE, YELLOW};
use crate::platform as pad;
use crate::rules::{Char, State};

/// FFV's support abilities that ours puts into effect (ability ids).
pub mod sup {
    pub const EQUIP_SHIELDS: i32 = 51;
    pub const EQUIP_ARMOR: i32 = 52;
    pub const EQUIP_RIBBONS: i32 = 53;
    pub const EQUIP_SWORDS: i32 = 54;
    pub const EQUIP_LANCES: i32 = 55;
    pub const EQUIP_KATANAS: i32 = 56;
    pub const EQUIP_AXES: i32 = 57;
    pub const EQUIP_BOWS: i32 = 58;
    pub const EQUIP_WHIPS: i32 = 59;
    pub const EQUIP_HARPS: i32 = 60;
    pub const ARTFUL_DODGER: i32 = 61;
    pub const HP10: i32 = 62;
    pub const HP20: i32 = 63;
    pub const HP30: i32 = 64;
    pub const MP10: i32 = 65;
    pub const MP30: i32 = 66;
    pub const BAREHANDED: i32 = 67;
    pub const TWO_HANDED: i32 = 68;
    pub const PHARMACOLOGY: i32 = 70;
    pub const COUNTER: i32 = 72;
    pub const SHIRAHADORI: i32 = 73;
    pub const LEARN: i32 = 74;
    pub const MAGIC_SHELL: i32 = 75;
    pub const BERSERK: i32 = 76;
    pub const VIGILANCE: i32 = 77;
    pub const FIRST_STRIKE: i32 = 78;
    pub const FIND_PASSAGES: i32 = 79;
    pub const LIGHT_STEP: i32 = 80;
    pub const FIND_PITS: i32 = 81;
    pub const EQUIP_RODS: i32 = 82;
    pub const SPRINT: i32 = 83;
}

/// What each job does by itself, as the original's job descriptions say
/// (the abilities are code there): the support abilities a job always
/// has.  Thief: Find Passages, Sprint, Vigilance; Monk: Barehanded,
/// Counter; Knight: Equip Shields, Armor, Swords; Berserker: Berserk;
/// Blue Mage: Learn; Mystic Knight: Magic Shell; Ranger: none in the
/// table here; Chemist: Pharmacology; Samurai: Shirahadori; Ninja: First
/// Strike; Dancer: Equip Ribbons; Dragoon: Equip Lances.
fn innate(job: i32) -> &'static [i32] {
    use sup::*;
    match job {
        2 => &[FIND_PASSAGES, SPRINT, VIGILANCE],
        3 => &[BAREHANDED, COUNTER],
        7 => &[EQUIP_SHIELDS, EQUIP_ARMOR, EQUIP_SWORDS],
        8 => &[FIRST_STRIKE],
        11 => &[EQUIP_LANCES],
        14 => &[BERSERK, EQUIP_AXES],
        15 => &[SHIRAHADORI, EQUIP_KATANAS],
        17 => &[PHARMACOLOGY],
        18 => &[EQUIP_RIBBONS],
        19 => &[LEARN],
        20 => &[MAGIC_SHELL],
        _ => &[],
    }
}

/// The ABP totals of a job's levels, lowest first.
pub fn job_steps(d: &Data, job: i32) -> Vec<i32> {
    let t = d.t("exp_table");
    let mut v: Vec<(i32, i32)> = t.ids.iter().filter(|&&i| t.i(i, "type_id") == 101 && t.i(i, "group_id") == job).map(|&i| (t.i(i, "lv"), t.i(i, "total_exp"))).collect();
    v.sort();
    v.into_iter().map(|x| x.1).collect()
}

/// A job's commands in order; 0 is a free place, -1 an empty one.  The
/// Berserker's table row reads like the Freelancer's ([1,0,0,3]) but it
/// has one free place, as every job but the Freelancer and the Mime: its
/// second place, where a job command would be, stays empty (estimated:
/// the job is told apart by code in the original).
pub fn job_places(d: &Data, job: i32) -> [i32; 4] {
    let j = d.t("job");
    let mut p = [1, 2, 3, 4].map(|k| j.i(job, &format!("change_command_{k}")));
    if job == BERSERKER {
        p[1] = -1;
    }
    p
}
pub const BERSERKER: i32 = 14;

pub fn free_places(d: &Data, job: i32) -> usize {
    job_places(d, job).iter().filter(|&&c| c == 0).count()
}

impl Char {
    pub fn job_abp(&self, job: i32) -> i32 {
        self.abp.get(&job).copied().unwrap_or(0)
    }
    /// Levels gained in a job (0 until its first total is reached).
    pub fn job_gained(&self, d: &Data, job: i32) -> i32 {
        let a = self.job_abp(job);
        job_steps(d, job).iter().filter(|&&s| a >= s).count() as i32
    }
    /// All a job teaches has been learnt.
    pub fn job_master(&self, d: &Data, job: i32) -> bool {
        let n = job_steps(d, job).len() as i32;
        n > 0 && self.job_gained(d, job) >= n
    }
    /// ABP still wanted for the next level, if any.
    pub fn job_next(&self, d: &Data, job: i32) -> Option<i32> {
        let a = self.job_abp(job);
        job_steps(d, job).into_iter().find(|&s| a < s).map(|s| s - a)
    }
    /// ABP for the job now held; returns the abilities just learnt.
    pub fn gain_abp(&mut self, d: &Data, n: i32) -> Vec<i32> {
        let job = self.job;
        let cap = job_steps(d, job).last().copied().unwrap_or(0);
        if cap == 0 || n <= 0 {
            return Vec::new();
        }
        let a = (self.job_abp(job) + n).min(cap);
        self.abp.insert(job, a);
        self.learn_job(d, job)
    }
    /// Takes up every ability a job's levels have reached; the new ones.
    pub fn learn_job(&mut self, d: &Data, job: i32) -> Vec<i32> {
        let gained = self.job_gained(d, job);
        let t = d.t("learning");
        let mut new = Vec::new();
        let mut rows: Vec<(i32, i32)> = t.ids.iter().filter(|&&i| t.i(i, "type_id") == 5 && t.i(i, "job_id") == job && t.i(i, "value1") <= gained).map(|&i| (t.i(i, "value1"), t.i(i, "content_id"))).collect();
        rows.sort();
        for (_, c) in rows {
            if !self.learned.contains(&c) {
                self.learned.push(c);
                new.push(c);
            }
        }
        new
    }
    /// The support abilities in effect: those set in free places and the
    /// job's own.
    pub fn supports(&self, d: &Data) -> Vec<i32> {
        let mut v: Vec<i32> = self.set.iter().filter_map(|&c| match d.kind(c) {
            Kind::Ability(a) => Some(a),
            _ => None,
        }).collect();
        v.extend_from_slice(innate(self.job));
        // The Freelancer and the Mime have the innate abilities of every
        // job the member has mastered (SNES rule, estimated).
        if matches!(self.job, 1 | 22) {
            for j in 2..=21 {
                if self.job_master(d, j) {
                    v.extend_from_slice(innate(j));
                }
            }
        }
        v
    }
    pub fn has_support(&self, d: &Data, ab: i32) -> bool {
        d.game == 5 && self.supports(d).contains(&ab)
    }
    /// The battle commands in order: the job's own, and in each free
    /// place a set command (support abilities show nothing there).
    pub fn five_commands(&self, d: &Data) -> Vec<i32> {
        let mut set = self.set.iter();
        let mut out = Vec::new();
        for c in job_places(d, self.job) {
            if c > 0 {
                out.push(c);
            } else if c == 0 {
                if let Some(&s) = set.next().filter(|&&s| d.i("content", s, "type_id") == 7) {
                    out.push(d.i("content", s, "type_value"));
                }
            }
        }
        out
    }
    /// What may go in a free place: learnt abilities that aren't already
    /// the job's own command or set elsewhere.
    pub fn settable(&self, d: &Data) -> Vec<i32> {
        let own = job_places(d, self.job);
        self.learned
            .iter()
            .copied()
            .filter(|&c| !self.set.contains(&c))
            .filter(|&c| !(d.i("content", c, "type_id") == 7 && own.contains(&d.i("content", c, "type_value"))))
            .collect()
    }
    /// A new job: its strength, stamina, agility and magic in place of the
    /// old one's, HP and MP scaled to the new stamina and magic (HP = base
    /// × (stamina + 32) / 32), as many free places as it has.
    pub fn set_job(&mut self, d: &Data, job: i32) {
        if job == self.job || job <= 0 {
            return;
        }
        let j = d.t("job");
        let (old_vit, old_mag) = (self.vit, self.magic);
        let o = self.job;
        self.str_ += j.i(job, "strength") - j.i(o, "strength");
        self.vit += j.i(job, "vitality") - j.i(o, "vitality");
        self.agi += j.i(job, "agility") - j.i(o, "agility");
        self.magic += j.i(job, "magic") - j.i(o, "magic");
        let scale = |v: i32, old: i32, new: i32| (v * (new + 32) / (old + 32).max(1)).max(1);
        let (hp_was, mp_was) = (self.mhp, self.mmp);
        self.mhp = scale(self.mhp, old_vit, self.vit).min(9999);
        self.mmp = if self.mmp > 0 { scale(self.mmp, old_mag, self.magic).min(999) } else { 0 };
        self.hp = if self.hp > 0 { (self.hp * self.mhp / hp_was.max(1)).clamp(1, self.mhp) } else { 0 };
        self.mp = (self.mp * self.mmp / mp_was.max(1)).clamp(0, self.mmp);
        self.job = job;
        let n = free_places(d, job);
        self.set.truncate(n);
    }
    /// Equipment a support ability allows on top of the job's own.
    pub fn may_wear(&self, d: &Data, content: i32) -> bool {
        if d.game != 5 {
            return false;
        }
        let s = self.supports(d);
        match d.kind(content) {
            Kind::Weapon(w) => {
                let cat = d.i("weapon", w, "category_type");
                use sup::*;
                (s.contains(&EQUIP_SWORDS) && matches!(cat, 1 | 3))
                    || (s.contains(&EQUIP_LANCES) && cat == 6)
                    || (s.contains(&EQUIP_KATANAS) && cat == 4)
                    || (s.contains(&EQUIP_AXES) && cat == 8)
                    || (s.contains(&EQUIP_BOWS) && cat == 12)
                    || (s.contains(&EQUIP_WHIPS) && cat == 19)
                    || (s.contains(&EQUIP_HARPS) && cat == 16)
                    || (s.contains(&EQUIP_RODS) && cat == 11)
            }
            Kind::Armor(a) => {
                let part = d.i("armor", a, "parts_group_id");
                let group = d.i("armor", a, "equip_job_group_id");
                (s.contains(&sup::EQUIP_SHIELDS) && part == 2)
                    || (s.contains(&sup::EQUIP_ARMOR) && matches!(part, 3 | 4) && d.job_allowed(group, 7))
                    || (s.contains(&sup::EQUIP_RIBBONS) && d.job_allowed(group, 18) && part == 4)
            }
            _ => false,
        }
    }
}

impl State {
    /// FFV: jobs handed out so far (the Freelancer always).
    pub fn job_open(&self, job: i32) -> bool {
        job == 1 || self.jobs.contains(&job)
    }
    /// FFV: a spell bought or learnt is known by the whole party, those
    /// waiting and those who join later.
    pub fn learn_magic(&mut self, ability: i32) {
        self.magic.insert(ability);
        for c in self.party.iter_mut().chain(self.reserve.iter_mut()) {
            if !c.known.contains(&ability) {
                c.known.push(ability);
            }
        }
    }
}

/// FFV: the spell groups (`ability.ability_group_id`: 1 white, 2 black,
/// 3 time, 4 spellblade, 5 summon, 6 song, 9 blue …) a magic command
/// covers.  `ability_group` lists, for the command's group, kinds of
/// magic by a number of their own (1, 2, 44, 45, 9, 11, 46, 40, 47); the
/// rows of groups 1 to 9 name one kind each, which gives the kind's
/// spell group (Red Magic, group 10: kinds 1 and 2 → white and black).
pub fn command_groups(d: &Data, cmd: i32) -> Vec<i32> {
    let grp = d.i("command", cmd, "ability_group_id");
    if grp <= 0 {
        return vec![];
    }
    let g = d.t("ability_group");
    let kind_of = |t: i32| g.ids.iter().find(|&&r| g.i(r, "type_id") == t && (1..=9).contains(&g.i(r, "group_id"))).map(|&r| g.i(r, "group_id"));
    g.ids.iter().filter(|&&r| g.i(r, "group_id") == grp).filter_map(|&r| kind_of(g.i(r, "type_id"))).collect()
}

/// FFV: whether a member's commands let them cast this spell (White
/// Magic Lv. 3 casts white spells of level 3 and below; Red Magic white
/// and black to 3; Summon, Time, Blue, Sing, Spellblade likewise).
pub fn can_cast(d: &Data, c: &Char, ability: i32) -> bool {
    let ag = d.i("ability", ability, "ability_group_id");
    let lv = d.i("ability", ability, "ability_lv");
    ag > 0 && c.five_commands(d).into_iter().any(|cmd| command_groups(d, cmd).contains(&ag) && (d.i("command", cmd, "command_lv") == 0 || lv <= d.i("command", cmd, "command_lv")))
}

impl Game {
    /// FFV: the job a crystal gives (ジョブ開放：<job>), by its Japanese name.
    pub fn open_job(&mut self, ja: &str) {
        let found = self.d.ja_jobs.iter().filter(|(_, n)| ja.contains(n.as_str())).max_by_key(|(_, n)| n.chars().count()).map(|p| p.0);
        if let Some(id) = found {
            self.s.jobs.insert(id);
        }
    }
    /// A member chosen with the menu's hand on one of its own rows.
    fn pick_member_row(&mut self, row: usize) -> Option<usize> {
        let mut sel = 0usize;
        loop {
            self.backdrop();
            self.party_panel(Some((sel, false)));
            self.left_column_row(row, true);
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
    fn msg_sys(&self, n: i32) -> String {
        crate::data::strip(self.d.msg(&format!("MSG_SYSTEM_{n:03}")))
    }
    /// FFV's Jobs: the jobs handed out so far, each with its level (or
    /// "Mastered!"); choosing one, after asking, changes job.  Equipment the
    /// new job can't use goes back to the bag and the best is put on.
    pub fn jobs_menu(&mut self, row: usize) {
        let Some(w) = self.pick_member_row(row) else { return };
        let jobs: Vec<i32> = (1..=22).filter(|&j| self.s.job_open(j) && self.d.t("job").ids.contains(&j)).collect();
        let mut sel = jobs.iter().position(|&j| j == self.s.party[w].job).unwrap_or(0);
        loop {
            self.screen = "jobs";
            self.backdrop();
            let c = self.s.party[w].clone();
            self.hi.window(8, 8, crate::game::W - 16, 64);
            let head = format!("{}  {}", c.name, self.job_name(c.job));
            self.hi.text(32, 22, &head, WHITE);
            let lvl = if c.job_master(&self.d, c.job) { self.msg_sys(170) } else { format!("{} {}", self.msg_sys(141), c.job_gained(&self.d, c.job) + 1) };
            self.hi.text(360, 22, &lvl, WHITE);
            let next = c.job_next(&self.d, c.job).map_or(String::new(), |n| format!("{} {}", self.msg_sys(144), n));
            self.hi.text_r(crate::game::W - 32, 22, &next, WHITE);
            self.hi.window(8, 80, crate::game::W - 16, 360);
            for (k, &j) in jobs.iter().enumerate() {
                let (x, y) = (48 + (k % 3) as i32 * 196, 96 + (k / 3) as i32 * 40);
                let col = if k == sel { YELLOW } else { WHITE };
                self.hi.text(x, y, &self.job_name(j), col);
                // The Freelancer has no job levels.
                let lv = if job_steps(&self.d, j).is_empty() { String::new() } else if c.job_master(&self.d, j) { "★".to_string() } else { format!("{}", c.job_gained(&self.d, j) + 1) };
                self.hi.text_r(x + 150, y, &lv, if j == c.job { YELLOW } else { GREY });
            }
            let (fx, fy) = (44 + (sel % 3) as i32 * 196, 96 + (sel / 3) as i32 * 40);
            self.finger(fx, fy);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            let n = jobs.len();
            let was = sel;
            if nav & pad::LEFT != 0 && sel > 0 {
                sel -= 1;
            }
            if nav & pad::RIGHT != 0 && sel + 1 < n {
                sel += 1;
            }
            if nav & pad::UP != 0 && sel >= 3 {
                sel -= 3;
            }
            if nav & pad::DOWN != 0 && sel + 3 < n {
                sel += 3;
            }
            if was != sel {
                self.move_sound();
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return;
            }
            if self.hit(pad::OK) {
                let j = jobs[sel];
                if j == c.job {
                    self.no_sound();
                    continue;
                }
                self.ok_sound();
                let q = format!("{}\n{}", self.msg_sys(165), self.msg_sys(305));
                if !self.ask_over(&q, true) {
                    continue;
                }
                self.change_job(w, j);
            }
        }
    }
    /// Member `w` takes up job `j`.
    pub fn change_job(&mut self, w: usize, j: i32) {
        let d = &self.d;
        self.s.party[w].set_job(d, j);
        // What the new job can't use back into the bag, then the best.
        for slot in 0..crate::rules::gear_slots(d) {
            let g = self.s.party[w].gear[slot];
            if g != 0 && !self.s.party[w].can_equip(d, g) {
                self.s.party[w].gear[slot] = 0;
                self.s.give(g, 1);
            }
        }
        let (s, d) = (&mut self.s, &self.d);
        s.equip_best(d, w);
        self.rebuild_men();
    }
    /// FFV's Abilities: the job's commands with its free places; a free
    /// place takes any learnt ability, or none.
    pub fn abilities_menu(&mut self, row: usize) {
        let Some(w) = self.pick_member_row(row) else { return };
        let mut sel = 0usize;
        loop {
            self.screen = "abilities";
            let c = self.s.party[w].clone();
            let places = job_places(&self.d, c.job);
            let free: Vec<usize> = (0..4).filter(|&k| places[k] == 0).collect();
            if free.is_empty() {
                self.no_sound();
                return;
            }
            sel = sel.min(free.len() - 1);
            self.backdrop();
            self.hi.window(8, 8, crate::game::W - 16, 64);
            let head = format!("{}  {}", c.name, self.job_name(c.job));
            self.hi.text(32, 22, &head, WHITE);
            self.hi.text(32, 46, &self.msg_sys(166), GREY);
            self.hi.window(8, 80, 300, 200);
            let mut set = c.set.iter();
            for (k, &p) in places.iter().enumerate() {
                let y = 96 + k as i32 * 40;
                let name = if p < 0 {
                    String::new()
                } else if p != 0 {
                    crate::data::strip(self.d.msg(self.d.s("command", p, "mes_id_name")))
                } else {
                    let s = set.next().copied().unwrap_or(0);
                    if s == 0 { "—".to_string() } else { crate::data::strip(self.d.name(s)) }
                };
                let col = if p != 0 { GREY } else if free.get(sel) == Some(&k) { YELLOW } else { WHITE };
                self.hi.text(48, y, &name, col);
            }
            self.finger(44, 96 + free[sel] as i32 * 40);
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            if nav & pad::UP != 0 && sel > 0 {
                sel -= 1;
                self.move_sound();
            }
            if nav & pad::DOWN != 0 && sel + 1 < free.len() {
                sel += 1;
                self.move_sound();
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return;
            }
            if self.hit(pad::OK) {
                self.ok_sound();
                if let Some(pick) = self.pick_ability(w) {
                    let c = &mut self.s.party[w];
                    while c.set.len() <= sel {
                        c.set.push(0);
                    }
                    c.set[sel] = pick;
                    // An emptied place stays where it is (0).
                    let n = free_places(&self.d, self.s.party[w].job);
                    self.s.party[w].set.truncate(n);
                }
            }
        }
    }
    /// The learnt abilities to choose from (0: leave the place empty).
    fn pick_ability(&mut self, w: usize) -> Option<i32> {
        let mut list = vec![0];
        list.extend(self.s.party[w].settable(&self.d));
        let mut sel = 0usize;
        loop {
            self.backdrop();
            self.hi.window(8, 8, crate::game::W - 16, crate::game::H - 16);
            self.hi.text(32, 22, &self.msg_sys(164), WHITE);
            let top = (sel / 2).saturating_sub(7);
            for (k, &c) in list.iter().enumerate().skip(top * 2).take(16) {
                let (x, y) = (48 + (k % 2) as i32 * 300, 60 + ((k / 2) - top) as i32 * 30);
                let name = if c == 0 { self.msg_sys(173) } else { crate::data::strip(self.d.name(c)) };
                self.hi.text(x, y, &name, if k == sel { YELLOW } else { WHITE });
            }
            self.finger(44 + (sel % 2) as i32 * 300, 60 + ((sel / 2) - top) as i32 * 30);
            if let Some(&c) = list.get(sel).filter(|&&c| c != 0) {
                let info = crate::data::strip(self.d.info(c));
                let lines = gfx::wrap(&info, crate::game::W - 80);
                for (k, l) in lines.iter().take(2).enumerate() {
                    self.hi.text(32, crate::game::H - 70 + k as i32 * 22, l, WHITE);
                }
            }
            self.bar_ok(&[]);
            self.end_frame();
            let nav = self.nav();
            let was = sel;
            if nav & pad::UP != 0 && sel >= 2 {
                sel -= 2;
            }
            if nav & pad::DOWN != 0 && sel + 2 < list.len() {
                sel += 2;
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 && (sel ^ 1) < list.len() {
                sel ^= 1;
            }
            if was != sel {
                self.move_sound();
            }
            if self.hit(pad::BACK) {
                self.back_sound();
                return None;
            }
            if self.hit(pad::OK) {
                self.ok_sound();
                return Some(list[sel]);
            }
        }
    }
}
