//! The party and every number rule outside of battle.  See MECHANICS.md.
use crate::data::{Data, Kind};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The lasting conditions by their row in each game's `condition` table.
/// FFI numbers them from 4 (KO 4, Silence 5 … Confuse 11); FFII to FFVI
/// from 5 (KO 5, Silence 6, Sleep 7, Paralysis 8, Darkness 9, Poison 10,
/// Petrify 11, Confuse 12), so the numbers follow the game that is loaded.
static COND_SHIFT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
pub fn set_condition_numbers(game: u8) {
    COND_SHIFT.store(if game == 1 { 0 } else { 1 }, std::sync::atomic::Ordering::Relaxed);
}
fn cond_no(ff1: i32) -> i32 {
    ff1 + COND_SHIFT.load(std::sync::atomic::Ordering::Relaxed)
}
/// Which of the eight a condition row is, as one of the `Cond` names.
pub fn cond_kind(c: i32) -> Option<Cond> {
    use Cond::*;
    Some(match c - COND_SHIFT.load(std::sync::atomic::Ordering::Relaxed) {
        4 => Ko,
        5 => Silence,
        6 => Sleep,
        7 => Paralysis,
        8 => Dark,
        9 => Poison,
        10 => Stone,
        11 => Confuse,
        _ => return None,
    })
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cond {
    Ko,
    Silence,
    Sleep,
    Paralysis,
    Dark,
    Poison,
    Stone,
    Confuse,
}
#[allow(non_snake_case)]
pub fn KO() -> i32 { cond_no(4) }
#[allow(non_snake_case)]
pub fn SILENCE() -> i32 { cond_no(5) }
#[allow(non_snake_case)]
pub fn SLEEP() -> i32 { cond_no(6) }
#[allow(non_snake_case)]
pub fn PARALYSIS() -> i32 { cond_no(7) }
#[allow(non_snake_case)]
pub fn DARK() -> i32 { cond_no(8) }
#[allow(non_snake_case)]
pub fn POISON() -> i32 { cond_no(9) }
#[allow(non_snake_case)]
pub fn STONE() -> i32 { cond_no(10) }
#[allow(non_snake_case)]
pub fn CONFUSE() -> i32 { cond_no(11) }

#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Char {
    pub name: String,
    /// Row of `character_status` this member came from (who they are).
    pub cid: i32,
    pub job: i32,
    /// Magic points, for the games that use them (II to VI).
    pub mp: i32,
    pub mmp: i32,
    pub spirit: i32,
    pub magic: i32,
    /// Which growth and experience rows this member follows (FFII to FFVI).
    pub growth: i32,
    /// Spells and skills known, paid for with MP (FFII to FFVI).
    pub known: Vec<i32>,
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
    /// Content ids: weapon, shield, body, head, arms (FFVI: relic), and
    /// FFVI's second relic.  0 = nothing.  Saves of five still load.
    #[serde(deserialize_with = "gear_de")]
    pub gear: [i32; 6],
    /// FFVI: stands in the back row.
    pub back: bool,
    pub charges: [i32; 8],
    pub max_charges: [i32; 8],
    /// Ability ids, three per level.
    pub spells: [[i32; 3]; 8],
    /// Lasting conditions (KO, poison, stone …).
    pub cond: BTreeSet<i32>,
    /// FFIV: which of the five places this member stands in, once the
    /// player has set the order (none: the middle places, in turn).
    pub slot: Option<u8>,
    /// FFVI: the magicite held (the esper's number, 1 Ramuh … 27 Raiden; 0
    /// none).
    pub esper: i32,
    /// FFVI: how far each spell is learnt from magicite, out of 100.
    pub learning: std::collections::BTreeMap<i32, i32>,
    /// FFVI: what worn gear adds to `mhp` and `mmp`, which include it.
    pub worn_bonus: (i32, i32),
    /// FFV: ABP in each job, the abilities learnt (content ids: commands
    /// and support abilities), and those set in the job's free places
    /// (0 an empty place).
    pub abp: std::collections::BTreeMap<i32, i32>,
    pub learned: Vec<i32>,
    pub set: Vec<i32>,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Stats4 {
    pub str_: i32,
    pub agi: i32,
    pub vit: i32,
    pub int: i32,
    pub spi: i32,
    pub atk: i32,
    pub atk_x: i32,
    pub acc: i32,
    pub def: i32,
    pub def_x: i32,
    pub eva: i32,
    pub mdef: i32,
    pub mdef_x: i32,
    pub meva: i32,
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
            cid: job,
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
    /// A member as the game's own table describes them at the start: level,
    /// numbers, magic points and equipment (FFII to FFVI).
    pub fn from_status(d: &Data, cid: i32, name: &str) -> Char {
        let t = d.t("character_status");
        let g = |c: &str| t.i(cid, c);
        let mut ch = Char {
            name: name.into(),
            cid,
            job: g("job_id"),
            lv: g("lv").max(1),
            exp: g("exp"),
            hp: g("hp"),
            mhp: g("hp"),
            mp: g("mp"),
            mmp: g("mp"),
            str_: g("strength"),
            vit: g("vitality"),
            agi: g("agility"),
            int: g("intelligence"),
            spirit: g("spirit"),
            magic: g("magic"),
            growth: g("growth_curve_group_id"),
            luck: g("luck"),
            acc: g("accuracy_rate"),
            eva: g("evasion_rate"),
            meva: g("magic_evasion_rate"),
            ..Char::default()
        };
        for s in 0..5 {
            let c = g(&format!("content_id{}", s + 1));
            ch.gear[s] = if is_empty_gear(d, c) { 0 } else { c };
        }
        // Spells the job knows from the start (INT_ABILITY_n: content, job).
        let t = d.t("initialize_data");
        for &i in &t.ids {
            if t.s(i, "key_name").starts_with("INT_ABILITY_") && t.i(i, "value2") == ch.job {
                if let Kind::Ability(a) = d.kind(t.i(i, "value1")) {
                    ch.learn(a);
                }
            }
        }
        // FFV keeps only a member's own small numbers: the job adds its
        // strength, stamina, agility and magic (job.csv), and HP and MP come
        // from the level's base scaled by stamina and magic:
        // base × (stat + 32) / 32. Bartz as a Freelancer at Lv. 1: 4+24 = 28
        // strength, 20 × 59 / 32 = 36 HP, 3 × 57 / 32 = 5 MP, as in the
        // original's menu.
        if d.game == 5 && ch.mhp == 0 {
            let j = d.t("job");
            ch.str_ += j.i(ch.job, "strength");
            ch.vit += j.i(ch.job, "vitality");
            ch.agi += j.i(ch.job, "agility");
            ch.magic += j.i(ch.job, "magic");
            let t = d.t("growth_curve");
            // Everyone shares the one base table (group 1); the others'
            // groups (23, 45 …) have no rows.
            let group = ch.table_group(d, "growth_curve");
            if let Some(row) = t.ids.iter().copied().find(|&i| t.i(i, "group_id") == group && t.i(i, "lv") == ch.lv) {
                ch.mhp = t.i(row, "hp_value1") * (ch.vit + 32) / 32;
                ch.mmp = t.i(row, "mp_value1") * (ch.magic + 32) / 32;
                ch.hp = ch.mhp;
                ch.mp = ch.mmp;
            }
        }
        // FFVI's Terra already knows Cure and Fire, though learning.csv
        // starts at row 3 (her Lv. 6 Poisona): the original's Magic screen
        // in Narshe lists Cure, Fire.
        if d.game == 6 && cid == 1 {
            for content in [361, 370] {
                if let Kind::Ability(a) = d.kind(content) {
                    ch.learn(a);
                }
            }
        }
        ch.learn_by_level(d);
        ch
    }
    fn learn(&mut self, ability: i32) {
        if ability > 0 && !self.known.contains(&ability) {
            self.known.push(ability);
        }
    }
    /// Spells learned on reaching a level (`learning.csv` kind 1: level, job, content).
    pub fn learn_by_level(&mut self, d: &Data) {
        let t = d.t("learning");
        for &i in &t.ids {
            if t.i(i, "type_id") == 1 && t.i(i, "job_id") == self.job && t.i(i, "value1") <= self.lv {
                if let Kind::Ability(a) = d.kind(t.i(i, "content_id")) {
                    self.learn(a);
                }
            }
        }
    }
    /// The member's name from the game's own text (FFII to FFVI).
    pub fn default_name(d: &Data, cid: i32) -> String {
        crate::data::strip(d.msg(d.s("character_status", cid, "mes_id_name")))
    }
    pub fn alive(&self) -> bool {
        self.hp > 0 && !self.cond.contains(&KO()) && !self.cond.contains(&STONE())
    }
    pub fn heal(&mut self, n: i32) {
        if self.hp > 0 {
            self.hp = (self.hp + n).clamp(0, self.mhp);
        }
    }
    pub fn revive(&mut self, hp: i32) {
        self.cond.remove(&KO());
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
        for slot in 1..6 {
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
    /// FFIV's menu numbers: strength, agility, stamina, intellect and spirit
    /// with the equipment's bonuses, then attack, accuracy, defence, evasion,
    /// magic defence and magic evasion.  Fitted to the original's screens;
    /// see MECHANICS.md.
    pub fn stats4(&self, d: &Data) -> Stats4 {
        let mut s = Stats4 { str_: self.str_, agi: self.agi, vit: self.vit, int: self.int, spi: self.spirit, ..Stats4::default() };
        let mut weapon: Option<(usize, i32)> = None;
        let mut shield = false;
        let fav = self.favored_slot(d);
        let bonus = |s: &mut Stats4, t: &str, id: i32| {
            s.str_ += d.i(t, id, "strength");
            s.agi += d.i(t, id, "agility");
            s.vit += d.i(t, id, "vitality");
            s.int += d.i(t, id, "intelligence");
            s.spi += d.i(t, id, "spirit");
        };
        for (slot, &c) in self.gear.iter().enumerate() {
            match d.kind(c) {
                Kind::Weapon(w) => {
                    if weapon.is_none() || slot == fav {
                        weapon = Some((slot, w));
                    }
                    bonus(&mut s, "weapon", w);
                }
                Kind::Armor(a) => {
                    s.def += d.i("armor", a, "defense");
                    s.eva += d.i("armor", a, "evasion_rate");
                    s.mdef += d.i("armor", a, "ability_defense");
                    s.meva += d.i("armor", a, "ability_evasion_rate");
                    shield |= d.i("armor", a, "parts_group_id") == 2;
                    bonus(&mut s, "armor", a);
                }
                _ => {}
            }
        }
        let (atk, acc) = weapon.map_or((0, 50), |(_, w)| (d.i("weapon", w, "attack"), d.i("weapon", w, "accuracy_rate")));
        s.atk = atk + s.str_ / 4 + self.lv / 4;
        s.atk_x = 1 + s.str_ / 8 + s.agi / 16;
        s.acc = (acc + self.lv / 4).min(99);
        s.def += s.vit / 2;
        s.def_x = if shield { s.agi / 8 } else { 0 };
        s.mdef_x = (s.agi + s.int) / 32;
        s.meva += s.spi / 2;
        s
    }
    /// The hand this member favours: 1 right, 2 left, 3 both (FFIV).
    pub fn hand(&self, d: &Data) -> i32 {
        d.i("character_status", self.cid, "dominant_arm").max(1)
    }
    pub fn favored_slot(&self, d: &Data) -> usize {
        usize::from(self.hand(d) == 2)
    }
    /// Elements this equipment protects from.
    pub fn resists(&self, d: &Data) -> Vec<i32> {
        let mut v = Vec::new();
        for s in 1..6 {
            if let Kind::Armor(a) = d.kind(self.gear[s]) {
                v.extend(d.attributes(d.i("armor", a, "resistance_attribute")).into_iter().filter(|x| x.1 == 2).map(|x| x.0));
            }
        }
        v
    }
    /// Elements the armour gives as this kind (`attribute_group.type_id`:
    /// 1 weak, 2 half, 3 none, 4 taken in as health).
    pub fn elements(&self, d: &Data, kind: i32) -> Vec<i32> {
        (1..6).filter_map(|s| match d.kind(self.gear[s]) { Kind::Armor(a) => Some(d.attributes(d.i("armor", a, "resistance_attribute"))), _ => None }).flatten().filter(|x| x.1 == kind).map(|x| x.0).collect()
    }
    pub fn resists_cond(&self, d: &Data) -> Vec<i32> {
        (1..6)
            .filter_map(|s| match d.kind(self.gear[s]) {
                Kind::Armor(a) => Some(d.cond_group(d.i("armor", a, "resistance_condition"))),
                _ => None,
            })
            .flatten()
            .collect()
    }
    /// The member's rows in a growth or experience table; FFV's members
    /// all share group 1 (the others' groups, 23, 45 …, have no rows).
    fn table_group(&self, d: &Data, table: &str) -> i32 {
        let t = d.t(table);
        let g = self.growth.max(1);
        if t.ids.iter().any(|&i| t.i(i, "group_id") == g) {
            g
        } else {
            1
        }
    }
    /// Experience needed in total for a level (0 when the table has no such level).
    fn exp_at(&self, d: &Data, lv: i32) -> i32 {
        if d.game == 1 {
            return d.i("exp_table", lv, "total_exp");
        }
        let t = d.t("exp_table");
        let group = self.table_group(d, "exp_table");
        // FFV's job levels are type 101 rows in the same table.
        t.ids.iter().find(|&&i| t.i(i, "group_id") == group && t.i(i, "lv") == lv && t.i(i, "type_id") != 101).map_or(0, |&i| t.i(i, "total_exp"))
    }
    pub fn next_exp(&self, d: &Data) -> i32 {
        let need = self.exp_at(d, self.lv + 1);
        if self.lv >= 99 || need == 0 {
            0
        } else {
            (need - self.exp).max(0)
        }
    }
    /// Brings someone up to a level by the game's own growth, and to full
    /// health (tests start in the middle of the story this way).
    pub fn raise_to(&mut self, d: &Data, lv: i32, rng: &mut Rng) {
        while self.lv < lv {
            let need = self.exp_at(d, self.lv + 1) - self.exp;
            if need <= 0 || self.gain_exp(d, need, rng) == 0 {
                break;
            }
        }
        (self.hp, self.mp, self.charges) = (self.mhp, self.mmp, self.max_charges);
    }
    /// Adds experience; returns how many levels were gained.
    pub fn gain_exp(&mut self, d: &Data, n: i32, rng: &mut Rng) -> i32 {
        // FFII has no levels: its people grow by what they do.
        if d.game == 2 {
            return 0;
        }
        self.exp = (self.exp + n).min(9_999_999);
        let mut up = 0;
        loop {
            let need = self.exp_at(d, self.lv + 1);
            if self.lv >= 99 || need == 0 || self.exp < need {
                break;
            }
            if d.game == 1 {
                self.level_up(d, rng);
            } else {
                self.level_up_table(d, rng);
            }
            up += 1;
        }
        up
    }
    /// FFIII to FFVI: each level's row says what grows. Kind 1 adds the first
    /// value, kind 2 adds a random amount between the two, kind 3 sets a base
    /// that the game scales by stamina (FFV). Estimated from the tables' shape.
    fn level_up_table(&mut self, d: &Data, rng: &mut Rng) {
        self.lv += 1;
        let t = d.t("growth_curve");
        let group = self.table_group(d, "growth_curve");
        let Some(row) = t.ids.iter().copied().find(|&i| t.i(i, "group_id") == group && t.i(i, "lv") == self.lv) else { return };
        let grow = |kind: i32, a: i32, b: i32, now: i32, base: i32, rng: &mut Rng| match kind {
            2 => now + rng.range(a.min(b), a.max(b)),
            3 => (a * (base + 32) / 32).max(now),
            _ => now + a,
        };
        let k = t.i(row, "insert_type_1");
        let (old_h, old_m) = (self.mhp, self.mmp);
        self.mhp = grow(k, t.i(row, "hp_value1"), t.i(row, "hp_value2"), self.mhp, self.vit, rng).min(9999);
        self.mmp = grow(k, t.i(row, "mp_value1"), t.i(row, "mp_value2"), self.mmp, self.magic, rng).min(999);
        self.hp = (self.hp + self.mhp - old_h).min(self.mhp);
        self.mp = (self.mp + self.mmp - old_m).min(self.mmp);
        self.str_ = (self.str_ + t.i(row, "strength")).min(99);
        self.vit = (self.vit + t.i(row, "vitality")).min(99);
        self.agi = (self.agi + t.i(row, "agility")).min(99);
        self.int = (self.int + t.i(row, "intelligence")).min(99);
        self.spirit = (self.spirit + t.i(row, "spirit")).min(99);
        self.magic = (self.magic + t.i(row, "magic")).min(99);
        self.luck = (self.luck + t.i(row, "luck")).min(99);
        self.acc = (self.acc + t.i(row, "accuracy_rate")).min(255);
        self.meva = (self.meva + t.i(row, "magic_evasion_rate")).min(255);
        if d.game == 6 {
            self.esper_bonus(old_h, old_m);
        }
        self.learn_by_level(d);
    }
    /// FFVI's magicite bonus at a level-up, for the esper held.  The
    /// original keeps the table in its code (`MagicStoneData.GetBonusBaseValue`);
    /// these are the SNES game's, which the remaster's texts (MSG_MAG_INF_138
    /// to 167) match in kind.
    fn esper_bonus(&mut self, old_h: i32, old_m: i32) {
        let Some(b) = esper_bonus(self.esper) else { return };
        let (gh, gm) = (self.mhp - old_h, self.mmp - old_m);
        match b {
            Bonus::Hp(p) => self.mhp = (self.mhp + gh * p / 100).min(9999),
            Bonus::Mp(p) => self.mmp = (self.mmp + gm * p / 100).min(999),
            Bonus::Str(n) => self.str_ = (self.str_ + n).min(128),
            Bonus::Spd(n) => self.agi = (self.agi + n).min(128),
            Bonus::Sta(n) => self.vit = (self.vit + n).min(128),
            Bonus::Mag(n) => self.magic = (self.magic + n).min(128),
        }
        self.hp = self.hp.min(self.mhp);
        self.mp = self.mp.min(self.mmp);
    }
    /// FFVI: learning from the magicite held after a won fight; the spells
    /// newly learnt.  Each spell gains AP × its rate (`learning`, kind 2),
    /// and is known at 100.
    pub fn learn_from_esper(&mut self, d: &Data, ap: i32) -> Vec<i32> {
        if ap <= 0 {
            return vec![];
        }
        let stone = if self.esper == 0 { 0 } else { esper_content(d, self.esper) };
        let t = d.t("learning");
        let mut got = vec![];
        // (type 4: some gear teaches too, as the Paladin's Shield does Ultima)
        for r in t.ids.iter().copied().filter(|&r| match t.i(r, "type_id") {
            2 => stone > 0 && t.i(r, "value1") == stone,
            4 => d.game == 6 && self.gear.contains(&t.i(r, "value1")),
            _ => false,
        }) {
            let ab = d.i("content", t.i(r, "content_id"), "type_value");
            if self.known.contains(&ab) {
                continue;
            }
            let v = self.learning.entry(ab).or_insert(0);
            *v = (*v + ap * t.i(r, "value2")).min(100);
            if *v >= 100 {
                self.learning.remove(&ab);
                self.known.push(ab);
                got.push(ab);
            }
        }
        got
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
            Kind::Weapon(w) => d.job_allowed(d.i("weapon", w, "equip_job_group_id"), self.job) || self.may_wear(d, content),
            Kind::Armor(a) => d.job_allowed(d.i("armor", a, "equip_job_group_id"), self.job) || self.may_wear(d, content),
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
/// Whether this can go in that place.  FFIV's two hands each hold a weapon
/// or a shield.
/// FFVI's relics whose effect is the original's own code (the tables name
/// them only in their descriptions): their armour rows.
pub mod relic {
    pub const BERET: i32 = 23;
    pub const HYPNO_CROWN: i32 = 27;
    pub const EARRING: i32 = 98;
    pub const GIGAS_GLOVE: i32 = 99;
    pub const THIEFS_BRACER: i32 = 102;
    pub const HEROS_RING: i32 = 104;
    pub const HYPER_WRIST: i32 = 113;
    pub const DRAGON_HORN: i32 = 120;
    pub const MOLULUS_CHARM: i32 = 125;
    pub const WARD_BANGLE: i32 = 126;
    pub const ALARM_EARRING: i32 = 128;
    pub const GALE_HAIRPIN: i32 = 129;
    pub const SNIPER_EYE: i32 = 130;
    pub const GROWTH_EGG: i32 = 131;
    pub const TINTINNABULUM: i32 = 132;
    pub const SPRINT_SHOES: i32 = 133;
    /// `wear_function_group` function 62 values.
    pub const GAUNTLET: i32 = 251;
    pub const GENJI_GLOVE: i32 = 252;
    pub const MASTERS_SCROLL: i32 = 253;
    pub const MERIT_AWARD: i32 = 254;
    /// Gear that raises maximum HP or MP: the passive ability, and how many
    /// eighths (from the items' own texts: 1/8, 25 %, 50 %).
    pub const MORE_HP: [(i32, i32); 3] = [(245, 1), (286, 2), (288, 4)];
    pub const MORE_MP: [(i32, i32); 3] = [(244, 1), (287, 2), (289, 4)];
    pub const MP_HALF: i32 = 291;
    pub const MP_ONE: i32 = 292;
}
impl Char {
    /// FFVI: how many of this relic (armour row) the member wears.
    pub fn wears(&self, d: &Data, armor: i32) -> usize {
        if d.game != 6 {
            return 0;
        }
        self.gear[4..].iter().filter(|&&g| d.kind(g) == Kind::Armor(armor)).count()
    }
    /// FFVI: whether this piece of armour is on, in any place.
    pub fn has_on(&self, d: &Data, armor: i32) -> bool {
        d.game == 6 && self.gear.iter().any(|&g| d.kind(g) == Kind::Armor(armor))
    }
    /// FFVI: whether a worn relic's `wear_function_group` has function 62
    /// with this value (Genji Glove 252, Gold Hairpin 291 …).
    pub fn relic_fn(&self, d: &Data, v: i32) -> bool {
        d.game == 6 && self.gear.iter().any(|&g| matches!(d.kind(g), Kind::Armor(a) if d.functions(d.i("armor", a, "wear_function_group_id")).iter().any(|f| f[0] == 62 && f[1] == v)))
    }
    /// FFVI: maximum HP and MP follow the gear worn. Several pieces add up
    /// (estimated).
    pub fn fit_worn(&mut self, d: &Data) {
        if d.game != 6 {
            return;
        }
        let eighths = |list: &[(i32, i32)]| list.iter().filter(|m| self.relic_fn(d, m.0)).map(|m| m.1).sum::<i32>();
        let (hp, mp) = (self.mhp - self.worn_bonus.0, self.mmp - self.worn_bonus.1);
        let more = ((hp * eighths(&relic::MORE_HP) / 8).min(9999 - hp).max(0), (mp * eighths(&relic::MORE_MP) / 8).min(999 - mp).max(0));
        if more != self.worn_bonus {
            self.worn_bonus = more;
            (self.mhp, self.mmp) = (hp + more.0, mp + more.1);
            (self.hp, self.mp) = (self.hp.min(self.mhp), self.mp.min(self.mmp));
        }
    }
    /// What a spell costs this member: FFVI's Gold Hairpin halves it and
    /// the Celestriad makes it 1.
    pub fn mp_cost(&self, d: &Data, base: i32) -> i32 {
        if base > 0 && self.relic_fn(d, relic::MP_ONE) {
            1
        } else if self.relic_fn(d, relic::MP_HALF) {
            (base + 1) / 2
        } else {
            base
        }
    }
}
/// How many places for gear a member has: FFVI's second relic makes six.
pub fn gear_slots(d: &Data) -> usize {
    if d.game == 6 {
        6
    } else {
        5
    }
}
fn gear_de<'de, D: serde::Deserializer<'de>>(de: D) -> Result<[i32; 6], D::Error> {
    let v: Vec<i32> = Vec::deserialize(de)?;
    let mut g = [0; 6];
    for (k, x) in v.into_iter().take(6).enumerate() {
        g[k] = x;
    }
    Ok(g)
}
pub fn fits(d: &Data, slot: usize, content: i32) -> bool {
    if d.game == 6 && slot == 5 {
        return slot_of(d, content) == Some(4);
    }
    if d.game == 4 && slot < 2 {
        return matches!(slot_of(d, content), Some(0 | 1));
    }
    slot_of(d, content) == Some(slot)
}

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

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug, Default)]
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
    /// How fast the gauges fill in FFV and FFVI (0 to 4, 2 the usual), and
    /// whether time goes on while a target, a spell or an item is chosen.
    pub atb_speed: i32,
    pub atb_active: bool,
    /// The small map in the corner while walking.
    pub minimap: bool,
    /// Which scale the volumes are on: 1 is the original's (5 and 5 by
    /// default, measured to sound as loud); files from before had none.
    pub levels: u8,
}
impl Default for Options {
    fn default() -> Self {
        Options { bgm: 5, se: 5, run: false, fast: false, encounters: true, exp: 2, gil: 2, battle_speed: 1, atb_speed: 2, atb_active: false, minimap: true, levels: 1 }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
#[serde(default)]
pub struct State {
    pub party: Vec<Char>,
    /// FFIV: front (1) or back (2) for each of the five places
    /// (`Last.Defaine.User.CorpsId`); empty until set, the game's
    /// `INIT_CORPS_n` then.
    pub corps: Vec<i32>,
    /// The scripts' ScenarioVariable values, kept with the game (FFIII's
    /// opening counts its scenes with the first).
    pub svars: Vec<i32>,
    /// Members who have left for now; they come back as they were.
    pub reserve: Vec<Char>,
    /// FFVI: who has gone their own way (left by the story); the rest of
    /// the reserve waits to be chosen when a party is formed.
    pub away: BTreeSet<i32>,
    /// FFVI: the magicite owned, by esper number.
    pub espers: BTreeSet<i32>,
    /// FFVI: the parties when the story splits the heroes (two or three:
    /// the Narshe defence, the Phoenix Cave, Kefka's Tower): who is in each
    /// (character numbers) and where each was left.
    pub slots: Vec<(Vec<i32>, Option<Place>)>,
    /// Which of them is being played (1, 2 or 3); 0 with one party.
    pub slot: usize,
    /// A countdown some scenes run: seconds left and the script to play at zero.
    /// It goes on from map to map and is kept in a save, as in the original.
    pub timer: Option<(f32, String)>,
    /// The countdown runs unseen (FFVI's short ones, SetTimer i0 1).
    pub timer_hidden: bool,
    /// The countdown holds still ("pause the timer", during scenes).
    pub timer_held: bool,
    /// It stands still in fights; it runs on in scenes (SetTimer).
    pub timer_ways: (bool, bool),
    /// FFV: the jobs the crystals have given (the Freelancer is always
    /// there), and the spells the party knows.
    pub jobs: BTreeSet<i32>,
    pub magic: BTreeSet<i32>,
    /// FFV: the monster the Beastmaster caught (0 none).
    #[serde(default)]
    pub caught: i32,
    /// FFV: the party kept over the ending's credits.
    pub kept_party: Vec<i32>,
    pub gil: i32,
    pub items: Vec<(i32, i32)>,
    pub flags: BTreeSet<(u8, i32)>,
    pub at: Place,
    /// 1 on foot, 2 canoe, 3 airship, 4 ship, 5 a chocobo (FFV).
    pub ride: i32,
    /// The game's own transportation id of the chocobo (FFV: 3, Boko).
    pub mount: i32,
    /// Where the chocobo waits while the party walks.
    pub chocobo: Option<(i32, i32)>,
    /// The machine the party walks in on any map (FFVI's Magitek armor,
    /// transportation 6); 0 on foot.
    pub armor: i32,
    /// The last vehicle a scene set out (SetVehicle).
    #[serde(skip)]
    pub set_vehicle: i32,
    pub ship: Option<(i32, i32)>,
    pub airship: Option<(i32, i32)>,
    /// The worlds they wait on (0: whichever the party is on).
    pub airship_map: i32,
    pub chocobo_map: i32,
    /// FFVI: which airship waits or flies (transportation 4 Blackjack,
    /// 5 Falcon), and whether it is put out of sight (SwitchVehicleActive 0).
    pub airship_kind: i32,
    /// Flown in a scene without the airship: 7 esper Terra, 8 the bird with
    /// the letter; 0 otherwise.
    #[serde(default)]
    pub flown: i32,
    /// Where the airship hangs while the party is inside it: map, place in
    /// tiles, heading and height.
    #[serde(default)]
    pub hangs: Option<(i32, f32, f32, f32, f32)>,
    pub airship_hidden: bool,
    /// FFVI: which world-map record the map screen uses (ChangeGpsData:
    /// gps.csv ids; 4 and 5 are world1 with Figaro Castle's other places).
    pub gps: i32,
    pub canoe: bool,
    /// Event people present on the current map.
    pub events: Vec<String>,
    /// Trigger tiles a scene has hidden (map, entity): one-time events such
    /// as Narshe's ambushes hide their own trigger when done (sc_e_0002_1:
    /// Hide on entity 177), and stay spent until a scene lays that event
    /// layer out again.
    #[serde(default)]
    pub spent: Vec<(i32, i32)>,
    /// Ways back used by Teleport and Exit: leave map/point, entered map/point.
    pub telepo: Vec<[i32; 4]>,
    /// FFVI: Terra has learnt what she is (the command Trance).
    pub trance: bool,
    /// and the points saved up for it, 0-128 (`MagicLearningValue`).
    #[serde(default)]
    pub trance_ap: i32,
    pub secs: f64,
    pub steps: i32,
    pub seen: BTreeSet<i32>,
    pub kills: std::collections::BTreeMap<i32, i32>,
    /// FFVI: the formations met so far, by their Veldt number, and the group
    /// the Veldt drew from last.
    #[serde(default)]
    pub veldt: BTreeSet<i32>,
    #[serde(default)]
    pub veldt_at: i32,
    /// FFVI: fights won with the Cursed Shield on.
    #[serde(default)]
    pub shield_wins: i32,
    pub opt: Options,
}

impl State {
    pub fn new(d: &Data, party: Vec<Char>) -> State {
        State {
            party,
            corps: vec![],
            svars: vec![],
            reserve: Vec::new(),
            away: BTreeSet::new(),
            espers: BTreeSet::new(),
            slots: Vec::new(),
            slot: 0,
            gil: d.init("INIT_GIL").0,
            items: Vec::new(),
            flags: BTreeSet::new(),
            at: Place { map: 1, x: 145, y: 157, layer: 2, dir: 1 },
            ride: 1,
            ship: None,
            airship: None,
            airship_map: 0,
            chocobo_map: 0,
            mount: 0,
            chocobo: None,
            armor: 0,
            set_vehicle: 0,
            airship_kind: 0,
            flown: 0,
            hangs: None,
            airship_hidden: false,
            gps: 0,
            timer: None,
            timer_hidden: false,
            timer_held: false,
            timer_ways: (false, false),
            jobs: BTreeSet::new(),
            magic: BTreeSet::new(),
            caught: 0,
            kept_party: vec![],
            canoe: false,
            events: Vec::new(),
            spent: Vec::new(),
            telepo: Vec::new(),
            trance: false,
            trance_ap: 0,
            secs: 0.0,
            steps: 0,
            seen: BTreeSet::new(),
            kills: Default::default(),
            veldt: Default::default(),
            veldt_at: 0,
            shield_wins: 0,
            opt: Options::default(),
        }
    }
    /// Someone new, as they first come. FFVI brings them (`in_type_id` 2) to
    /// the average level of those with us, the reserve included, those who
    /// left and guests not, plus a bonus of their own (the original's list
    /// `correctLevelAtFirstTime`, 2026-12-25).
    pub fn fresh(&self, d: &Data, cid: i32) -> Char {
        let mut c = Char::from_status(d, cid, &Char::default_name(d, cid));
        if d.game != 6 || d.i("character_status", cid, "in_type_id") != 2 || cid >= 30 {
            return c;
        }
        let with: Vec<i32> = self.party.iter().chain(&self.reserve).filter(|c| c.cid <= 14 && !self.away.contains(&c.cid)).map(|c| c.lv).collect();
        if with.is_empty() {
            return c;
        }
        let more = match cid {
            2 | 3 | 5 | 6 | 8 | 12 | 13 | 17 | 19 | 24 | 25 | 28 => 2,
            11 | 16 | 29 => 5,
            15 | 18 | 22 => -3,
            _ => 0,
        };
        let lv = (with.iter().sum::<i32>() / with.len() as i32 + more).clamp(1, 99);
        c.raise_to(d, lv, &mut crate::rng::Rng::new(cid as u64));
        c
    }
    /// Someone joins: as they were when they left, or fresh from the table.
    pub fn join(&mut self, d: &Data, cid: i32) {
        self.away.remove(&cid);
        if self.party.iter().any(|c| c.cid == cid) {
            return;
        }
        let mut c = match self.reserve.iter().position(|c| c.cid == cid) {
            Some(k) => self.reserve.remove(k),
            None => {
                let mut c = self.fresh(d, cid);
                // FFV: Krile takes up Galuf's jobs, ABP and abilities.
                if d.game == 5 && cid == 5 {
                    if let Some(g) = self.party.iter().chain(&self.reserve).find(|c| c.cid == 3) {
                        (c.abp, c.learned, c.set) = (g.abp.clone(), g.learned.clone(), g.set.clone());
                        let job = g.job;
                        c.set_job(d, job);
                    }
                }
                c
            }
        };
        if d.game == 5 {
            for &a in &self.magic {
                if !c.known.contains(&a) {
                    c.known.push(a);
                }
            }
        }
        // FFVI's party is four at most; whoever else joins waits to be
        // chosen when a party is formed.
        if d.game == 6 && self.party.len() >= 4 {
            self.reserve.push(c);
            return;
        }
        self.party.push(c);
    }
    /// FFVI: makes exactly these characters the party, in this order, from
    /// the party, the reserve or (guests such as the Narshe moogles) fresh.
    pub fn take_party(&mut self, d: &Data, cids: &[i32]) {
        let mut new: Vec<Char> = cids.iter().filter(|&&c| c > 0 && !self.party.iter().chain(&self.reserve).any(|k| k.cid == c)).map(|&c| self.fresh(d, c)).collect();
        let mut pool: Vec<Char> = std::mem::take(&mut self.party);
        pool.append(&mut self.reserve);
        for &cid in cids.iter().filter(|&&c| c > 0) {
            let c = match pool.iter().position(|c| c.cid == cid) {
                Some(k) => pool.remove(k),
                None => match new.iter().position(|c| c.cid == cid) {
                    Some(k) => new.remove(k),
                    None => continue,
                },
            };
            self.party.push(c);
        }
        if self.party.is_empty() && !pool.is_empty() {
            self.party.push(pool.remove(0));
        }
        self.reserve = pool;
    }
    /// Whom a scene's command means: 0 the party, -1 everyone with us, or
    /// one character by number.
    pub fn meant(&mut self, who: i32) -> Vec<&mut Char> {
        let away = &self.away;
        match who {
            0 => self.party.iter_mut().collect(),
            -1 => self.party.iter_mut().chain(self.reserve.iter_mut().filter(|c| !away.contains(&c.cid))).collect(),
            n => self.party.iter_mut().chain(&mut self.reserve).filter(|c| c.cid == n).collect(),
        }
    }
    /// FFVI: keeps who the party now is, and where it stands, in its slot.
    pub fn store_slot(&mut self) {
        if self.slot > 0 {
            while self.slots.len() < self.slot {
                self.slots.push((vec![], None));
            }
            self.slots[self.slot - 1] = (self.party.iter().map(|c| c.cid).collect(), Some(self.at));
        }
    }
    /// The next party with anyone in it, after the one being played.
    pub fn next_slot(&self) -> Option<usize> {
        let n = self.slots.len();
        (1..=n).map(|k| (self.slot.max(1) - 1 + k) % n + 1).find(|&k| k != self.slot && !self.slots[k - 1].0.is_empty())
    }
    /// Someone leaves the party for now.
    pub fn leave(&mut self, cid: i32) {
        self.away.insert(cid);
        if let Some(k) = self.party.iter().position(|c| c.cid == cid) {
            if self.party.len() > 1 {
                let c = self.party.remove(k);
                self.reserve.push(c);
            }
        }
    }
    /// FFVI: Gau learns the ways of these monsters (Rage abilities, type 625,
    /// name their monster).
    pub fn learn_rages(&mut self, d: &Data, monsters: &[i32]) {
        let t = d.t("ability");
        let new: Vec<i32> = t.ids.iter().copied().filter(|&a| t.i(a, "type_id") == 625 && monsters.contains(&t.i(a, "data_a"))).collect();
        if let Some(c) = self.party.iter_mut().chain(&mut self.reserve).find(|c| c.cid == 12) {
            for a in new {
                if !c.known.contains(&a) {
                    c.known.push(a);
                }
            }
            c.known.sort();
        }
    }
    /// The name a character goes by now (party, reserve or their usual name).
    pub fn name_of(&self, d: &Data, cid: i32) -> String {
        self.party.iter().chain(&self.reserve).find(|c| c.cid == cid).map_or_else(|| Char::default_name(d, cid), |c| c.name.clone())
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
        for slot in 0..gear_slots(d) {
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
                .filter(|&c| fits(d, slot, c) && self.party[who].can_equip(d, c))
                // FFIV: the favoured hand takes a weapon, the other a shield.
                .filter(|&c| d.game != 4 || slot > 1 || matches!(d.kind(c), Kind::Weapon(_)) == (slot == self.party[who].favored_slot(d)))
                .max_by_key(|&c| score(c));
            if d.game == 4 {
                if let Some(b) = best.filter(|&b| score(b) > score(now)) {
                    self.equip(who, slot, b);
                }
                continue;
            }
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

/// A magicite's level-up bonus (FFVI).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bonus {
    Hp(i32),
    Mp(i32),
    Str(i32),
    Spd(i32),
    Sta(i32),
    Mag(i32),
}

/// FFVI: each esper's level-up bonus, by its number (1 Ramuh … 27 Raiden).
/// From the SNES game (estimated for the remaster; see `esper_bonus` above).
pub fn esper_bonus(esper: i32) -> Option<Bonus> {
    use Bonus::*;
    Some(match esper {
        1 => Sta(1),   // Ramuh
        3 => Hp(10),   // Siren
        4 => Mag(1),   // Cait Sith
        5 => Str(1),   // Ifrit
        8 => Mag(1),   // Maduin
        9 => Hp(10),   // Catoblepas
        10 => Mp(10),  // Phantom
        12 => Str(2),  // Bismarck
        13 => Sta(2),  // Golem
        14 => Mag(2),  // Zona Seeker
        15 => Mp(10),  // Seraph
        16 => Spd(1),  // Quetzalli
        17 => Mp(10),  // Fenrir
        18 => Mag(2),  // Valigarmanda
        19 => Hp(30),  // Midgardsormr
        20 => Sta(2),  // Lakshmi
        22 => Mp(30),  // Phoenix
        23 => Spd(1),  // Odin
        24 => Hp(50),  // Bahamut
        25 => Str(2),  // Ragnarok
        26 => Mp(50),  // Crusader
        27 => Spd(2),  // Raiden
        _ => return None,
    })
}

/// FFVI: the content row of an esper's magicite (type 9, value = its number).
pub fn esper_content(d: &Data, esper: i32) -> i32 {
    let t = d.t("content");
    t.ids.iter().copied().find(|&c| t.i(c, "type_id") == 9 && t.i(c, "type_value") == esper).unwrap_or(0)
}

/// FFVI: the esper's summon, an ability of group 2 named as the magicite is.
pub fn esper_summon(d: &Data, esper: i32) -> i32 {
    let stone = esper_content(d, esper);
    let name = d.s("content", stone, "mes_id_name").to_string();
    let t = d.t("content");
    t.ids.iter().copied().find(|&c| t.i(c, "type_id") == 4 && t.s(c, "mes_id_name") == name && d.i("ability", t.i(c, "type_value"), "ability_group_id") == 2).map_or(0, |c| t.i(c, "type_value"))
}
