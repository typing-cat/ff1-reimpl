//! The party and every number rule outside of battle.  See MECHANICS.md.
use crate::data::{Data, Kind};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const KO: i32 = 4;
pub const SILENCE: i32 = 5;
pub const SLEEP: i32 = 6;
pub const PARALYSIS: i32 = 7;
pub const DARK: i32 = 8;
pub const POISON: i32 = 9;
pub const STONE: i32 = 10;
pub const CONFUSE: i32 = 11;

#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
pub struct Char {
    pub name: String,
    pub job: i32,
    pub lv: i32,
    pub exp: i32,
    pub hp: i32,
    pub mhp: i32,
    pub str_: i32,
    pub vit: i32,
    pub agi: i32,
    pub int: i32,
    pub luck: i32,
    pub acc: i32,
    pub eva: i32,
    pub meva: i32,
    /// Content ids: weapon, shield, body, head, arms.  0 = nothing.
    pub gear: [i32; 5],
    pub charges: [i32; 8],
    pub max_charges: [i32; 8],
    /// Ability ids, three per level.
    pub spells: [[i32; 3]; 8],
    /// Lasting conditions (KO, poison, stone …).
    pub cond: BTreeSet<i32>,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Stats {
    pub atk: i32,
    pub acc: i32,
    pub hits: i32,
    pub def: i32,
    pub eva: i32,
    pub meva: i32,
    pub crit: i32,
}

impl Char {
    pub fn new(d: &Data, job: i32, name: &str) -> Char {
        let t = d.t("character_status");
        let g = |c: &str| t.i(job, c);
        let mut ch = Char {
            name: name.into(),
            job,
            lv: 1,
            hp: g("hp"),
            mhp: g("hp"),
            str_: g("strength"),
            vit: g("vitality"),
            agi: g("agility"),
            int: g("intelligence"),
            luck: g("luck"),
            acc: g("accuracy_rate"),
            eva: g("evasion_rate"),
            meva: g("magic_evasion_rate"),
            ..Char::default()
        };
        for l in 0..8 {
            ch.max_charges[l] = g(&format!("magical_times{}", l + 1));
        }
        ch.charges = ch.max_charges;
        for s in 0..5 {
            let c = g(&format!("content_id{}", s + 1));
            ch.gear[s] = if is_empty_gear(d, c) { 0 } else { c };
        }
        ch
    }
    pub fn alive(&self) -> bool {
        self.hp > 0 && !self.cond.contains(&KO) && !self.cond.contains(&STONE)
    }
    pub fn heal(&mut self, n: i32) {
        if self.hp > 0 {
            self.hp = (self.hp + n).clamp(0, self.mhp);
        }
    }
    pub fn revive(&mut self, hp: i32) {
        self.cond.remove(&KO);
        self.hp = hp.clamp(1, self.mhp);
    }
    /// Knights and ninjas hold at most 4 charges, everybody else 9.
    pub fn charge_cap(&self) -> i32 {
        match self.job {
            7 | 8 => 4,
            _ => 9,
        }
    }
    pub fn is_monk(&self) -> bool {
        self.job == 3 || self.job == 9
    }
    pub fn knows(&self, ability: i32) -> bool {
        self.spells.iter().flatten().any(|&s| s == ability)
    }
    pub fn stats(&self, d: &Data) -> Stats {
        let mut s = Stats { def: 0, eva: self.eva + self.agi, meva: self.meva, ..Stats::default() };
        let mut acc = self.acc + self.agi;
        let weapon = match d.kind(self.gear[0]) {
            Kind::Weapon(w) => Some(w),
            _ => None,
        };
        if let Some(w) = weapon {
            s.atk = d.i("weapon", w, "attack") + self.str_ / 2 + i32::from(self.job % 3 == 0);
            acc += d.i("weapon", w, "accuracy_rate");
            s.eva += d.i("weapon", w, "evasion_rate") - d.i("weapon", w, "weight");
            s.crit = d.i("weapon", w, "critical_rate");
        } else {
            s.atk = match self.job {
                3 => self.str_ / 2 + self.vit * 3 / 4,
                9 => self.str_ / 2 + self.vit,
                _ => self.str_ / 2,
            };
            if self.is_monk() {
                s.crit = self.lv;
            }
        }
        for slot in 1..5 {
            if let Kind::Armor(a) = d.kind(self.gear[slot]) {
                s.def += d.i("armor", a, "defense");
                s.eva += d.i("armor", a, "evasion_rate") - d.i("armor", a, "weight");
                s.meva += d.i("armor", a, "ability_evasion_rate").max(d.i("armor", a, "ability_defense"));
            } else if self.is_monk() {
                // Bare slots still protect monks and masters.
                s.def += match slot {
                    2 => self.vit * if self.job == 9 { 4 } else { 3 } / 8,
                    _ => self.vit / 8,
                };
            }
        }
        s.hits = (acc / 32 + 1).min(8);
        if weapon.is_none() && self.is_monk() {
            s.hits = (s.hits * 2).min(16);
        }
        s.acc = acc.min(255);
        s.atk = s.atk.min(255);
        s.def = s.def.min(255);
        s.eva = s.eva.clamp(0, 255);
        s.meva = s.meva.clamp(0, 255);
        s
    }
    /// Elements this equipment protects from.
    pub fn resists(&self, d: &Data) -> Vec<i32> {
        let mut v = Vec::new();
        for s in 1..5 {
            if let Kind::Armor(a) = d.kind(self.gear[s]) {
                v.extend(d.attributes(d.i("armor", a, "resistance_attribute")).into_iter().filter(|x| x.1 == 2).map(|x| x.0));
            }
        }
        v
    }
    pub fn resists_cond(&self, d: &Data) -> Vec<i32> {
        (1..5)
            .filter_map(|s| match d.kind(self.gear[s]) {
                Kind::Armor(a) => Some(d.cond_group(d.i("armor", a, "resistance_condition"))),
                _ => None,
            })
            .flatten()
            .collect()
    }
    pub fn next_exp(&self, d: &Data) -> i32 {
        if self.lv >= 99 {
            0
        } else {
            (d.i("exp_table", self.lv + 1, "total_exp") - self.exp).max(0)
        }
    }
    /// Adds experience; returns how many levels were gained.
    pub fn gain_exp(&mut self, d: &Data, n: i32, rng: &mut Rng) -> i32 {
        self.exp = (self.exp + n).min(9_999_999);
        let mut up = 0;
        while self.lv < 99 && self.exp >= d.i("exp_table", self.lv + 1, "total_exp") {
            self.level_up(d, rng);
            up += 1;
        }
        up
    }
    fn level_up(&mut self, d: &Data, rng: &mut Rng) {
        self.lv += 1;
        let t = d.t("growth_curve");
        let Some(row) = t.ids.iter().copied().find(|&i| t.i(i, "group_id") == self.job && t.i(i, "lv") == self.lv) else { return };
        let mut hp = self.vit / 4 + 1;
        if t.i(row, "hp_value1") == 1 || rng.range(1, 7) == 1 {
            hp += rng.range(20, 25);
        }
        self.mhp = (self.mhp + hp).min(999);
        self.hp = (self.hp + hp).min(self.mhp);
        let mut grow = |v: &mut i32, c: &str| {
            let g = t.i(row, c);
            *v = (*v + if g > 0 { g } else { i32::from(rng.range(1, 7) == 1) }).min(99);
        };
        grow(&mut self.str_, "strength");
        grow(&mut self.vit, "vitality");
        grow(&mut self.agi, "agility");
        grow(&mut self.int, "intelligence");
        grow(&mut self.luck, "luck");
        self.acc = (self.acc + t.i(row, "accuracy_rate")).min(255);
        self.meva = (self.meva + t.i(row, "magic_evasion_rate")).min(255);
        for l in 0..8 {
            let g = t.i(row, &format!("magical_times{}", l + 1));
            let new = (self.max_charges[l] + g).min(self.charge_cap());
            let d = (new - self.max_charges[l]).max(0);
            self.max_charges[l] += d;
            self.charges[l] += d;
        }
    }
    pub fn can_equip(&self, d: &Data, content: i32) -> bool {
        match d.kind(content) {
            Kind::Weapon(w) => d.job_allowed(d.i("weapon", w, "equip_job_group_id"), self.job),
            Kind::Armor(a) => d.job_allowed(d.i("armor", a, "equip_job_group_id"), self.job),
            _ => false,
        }
    }
    pub fn can_learn(&self, d: &Data, ability: i32) -> bool {
        d.job_allowed(d.i("ability", ability, "use_job_group_id"), self.job)
    }
}

pub fn is_empty_gear(d: &Data, content: i32) -> bool {
    match d.kind(content) {
        Kind::Weapon(w) => d.i("weapon", w, "type_id") == 2,
        Kind::Armor(a) => d.i("armor", a, "type_id") == 2,
        _ => true,
    }
}

/// Which slot a piece of equipment goes in.
pub fn slot_of(d: &Data, content: i32) -> Option<usize> {
    match d.kind(content) {
        Kind::Weapon(_) => Some(0),
        Kind::Armor(a) => Some((d.i("armor", a, "parts_group_id") - 1).clamp(1, 4) as usize),
        _ => None,
    }
}

/// How a job is promoted.
pub fn promoted(job: i32) -> i32 {
    if job <= 6 {
        job + 6
    } else {
        job
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub struct Place {
    pub map: i32,
    pub x: i32,
    pub y: i32,
    pub layer: u8,
    pub dir: u8,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Options {
    pub bgm: i32,
    pub se: i32,
    /// 0 walk by default, 1 run by default.
    pub run: bool,
    /// Walking twice as fast, everywhere.
    pub fast: bool,
    pub encounters: bool,
    /// Boosts in halves: 0, 1, 2, 4 and 8 stand for 0, 0.5, 1, 2 and 4 times.
    pub exp: i32,
    pub gil: i32,
    pub battle_speed: i32,
    /// The small map in the corner while walking.
    pub minimap: bool,
}
impl Default for Options {
    fn default() -> Self {
        Options { bgm: 7, se: 8, run: false, fast: false, encounters: true, exp: 2, gil: 2, battle_speed: 1, minimap: true }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct State {
    pub party: Vec<Char>,
    pub gil: i32,
    pub items: Vec<(i32, i32)>,
    pub flags: BTreeSet<(u8, i32)>,
    pub at: Place,
    /// 1 on foot, 2 canoe, 3 airship, 4 ship.
    pub ride: i32,
    pub ship: Option<(i32, i32)>,
    pub airship: Option<(i32, i32)>,
    pub canoe: bool,
    /// Event people present on the current map.
    pub events: Vec<String>,
    /// Ways back used by Teleport and Exit: leave map/point, entered map/point.
    pub telepo: Vec<[i32; 4]>,
    pub secs: f64,
    pub steps: i32,
    pub seen: BTreeSet<i32>,
    pub kills: std::collections::BTreeMap<i32, i32>,
    pub opt: Options,
}

impl State {
    pub fn new(d: &Data, party: Vec<Char>) -> State {
        State {
            party,
            gil: d.i("initialize_data", 5, "value1"),
            items: Vec::new(),
            flags: BTreeSet::new(),
            at: Place { map: 1, x: 145, y: 157, layer: 2, dir: 1 },
            ride: 1,
            ship: None,
            airship: None,
            canoe: false,
            events: Vec::new(),
            telepo: Vec::new(),
            secs: 0.0,
            steps: 0,
            seen: BTreeSet::new(),
            kills: Default::default(),
            opt: Options::default(),
        }
    }
    pub fn flag(&self, cat: u8, i: i32) -> bool {
        self.flags.contains(&(cat, i))
    }
    pub fn count(&self, content: i32) -> i32 {
        self.items.iter().find(|i| i.0 == content).map_or(0, |i| i.1)
    }
    /// Adds things (or gil); false when nothing more fits.
    pub fn give(&mut self, content: i32, n: i32) -> bool {
        if content == 1 {
            self.gil = (self.gil + n).min(999_999);
            return true;
        }
        match self.items.iter_mut().find(|i| i.0 == content) {
            Some(i) if i.1 >= 99 => false,
            Some(i) => {
                i.1 = (i.1 + n).min(99);
                true
            }
            None => {
                self.items.push((content, n.min(99)));
                true
            }
        }
    }
    pub fn take(&mut self, content: i32, n: i32) -> bool {
        let Some(p) = self.items.iter().position(|i| i.0 == content && i.1 >= n) else { return false };
        self.items[p].1 -= n;
        if self.items[p].1 == 0 {
            self.items.remove(p);
        }
        true
    }
    pub fn all_down(&self) -> bool {
        self.party.iter().all(|c| !c.alive())
    }
    pub fn average_level(&self) -> i32 {
        self.party.iter().map(|c| c.lv).sum::<i32>() / self.party.len().max(1) as i32
    }
    /// Puts a piece of equipment on, taking it from the bag.
    pub fn equip(&mut self, who: usize, slot: usize, content: i32) {
        let old = self.party[who].gear[slot];
        if content != 0 {
            self.take(content, 1);
        }
        if old != 0 {
            self.give(old, 1);
        }
        self.party[who].gear[slot] = content;
    }
    /// The strongest usable equipment for every slot.
    pub fn equip_best(&mut self, d: &Data, who: usize) {
        for slot in 0..5 {
            let score = |c: i32| match d.kind(c) {
                Kind::Weapon(w) => d.i("weapon", w, "attack") * 10 + d.i("weapon", w, "accuracy_rate") / 4,
                Kind::Armor(a) => d.i("armor", a, "defense") * 10 + d.i("armor", a, "ability_evasion_rate") - d.i("armor", a, "weight") / 4,
                _ => -1,
            };
            let now = self.party[who].gear[slot];
            let best = self
                .items
                .iter()
                .map(|i| i.0)
                .filter(|&c| slot_of(d, c) == Some(slot) && self.party[who].can_equip(d, c))
                .max_by_key(|&c| score(c));
            if let Some(b) = best {
                // Bare hands can beat a weapon for high-level monks.
                let mut t = self.party[who].clone();
                let before = t.stats(d);
                t.gear[slot] = b;
                let after = t.stats(d);
                let better = if slot == 0 { after.atk * after.hits > before.atk * before.hits } else { after.def > before.def || (after.def == before.def && score(b) > score(now)) };
                if better {
                    self.equip(who, slot, b);
                }
            }
        }
    }
}
