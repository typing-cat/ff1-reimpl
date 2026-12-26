//! Time in FFVI's fights: how fast the gauges fill, how long conditions
//! last and what they do as time goes by. Read from the original's code
//! (`BattleProgressATBFF6`, 2026-12-25); MECHANICS.md, "Time in FFVI's fights".
//! Conditions are told by their type (`condition.condition_type`).
use super::*;

pub(super) const SLEEP_T: i32 = 7;
const POISON_T: i32 = 10;
const HASTE_T: i32 = 15;
const SLOW_T: i32 = 16;
pub(super) const STOP_T: i32 = 17;
const REGEN_T: i32 = 25;
/// The element poison harms with.
const POISON_ELEMENT: i32 = 6;
const DOOM_T: i32 = 404;
const SAP_T: i32 = 407;
pub(super) const FREEZE_T: i32 = 603;

/// What time has done to someone so far.
#[derive(Clone, Default)]
pub(super) struct Clock {
    /// How long each condition has been on (its row, seconds).
    held: Vec<(i32, f32)>,
    /// Seconds towards the next harm by poison, and by Sap or Regen.
    poison: f32,
    vital: f32,
    /// Doom: seconds towards the next count, and the counts left.
    count: f32,
    pub(super) doom: Option<i32>,
}
impl Battle {
    /// The condition of a type that someone has.
    pub(super) fn cond_like(&self, d: &Data, i: usize, ty: i32) -> Option<i32> {
        self.units[i].cond.iter().map(|c| c.0).find(|&c| d.i("condition", c, "condition_type") == ty)
    }
    /// Nothing goes on in someone stopped, asleep or frozen.
    pub(super) fn stands_still(&self, d: &Data, i: usize) -> bool {
        [SLEEP_T, STOP_T, FREEZE_T].iter().any(|&t| self.has_type(d, i, t))
    }
    /// 100, and half more or less with Haste or Slow.
    fn haste(&self, d: &Data, i: usize) -> f32 {
        let by = |t| self.cond_like(d, i, t).map_or(0, |c| d.i("condition", c, "rate_value1"));
        (100 + by(HASTE_T) - by(SLOW_T)).clamp(50, 150) as f32
    }
    /// How much of a gauge fills in a second (`ATBCalc`).
    pub(super) fn six_rate(&self, g: &Game, i: usize) -> f32 {
        if self.stands_still(&g.d, i) {
            return 0.0;
        }
        let u = &self.units[i];
        let load: i32 = u.hero.and_then(|h| g.s.party.get(h)).map_or(0, |c| {
            c.gear.iter().map(|&k| match g.d.kind(k) {
                Kind::Weapon(w) => g.d.i("weapon", w, "weight"),
                Kind::Armor(a) => g.d.i("armor", a, "weight"),
                _ => 0,
            }).sum()
        });
        let foe = if u.hero.is_none() { 1.2 } else { 1.0 };
        0.054545 * ((u.agi - load).max(0) as f32 / 21.0 + 1.0) * self.haste(&g.d, i) / 100.0 / foe
    }
    /// How full the gauges are at the start (`SetPreeMptive`).
    pub(super) fn six_start(g: &mut Game, hero: bool, first: bool, ambushed: bool) -> f32 {
        match (first, ambushed) {
            (true, _) => if hero { 1.0 } else { 0.0 },
            (_, true) => if hero { 0.0 } else { 1.0 },
            _ => g.rng.range(50, 80) as f32 / 100.0,
        }
    }
    /// The gauges fill while anything is on the screen but a hero's orders.
    pub(super) fn six_fill(&mut self, g: &Game) {
        if !self.six_game || self.active.is_some() || self.atb.len() < self.units.len() || self.story.forced > 0 {
            return;
        }
        let dt = g.dt * pace(g);
        self.passed += dt;
        self.clock += dt;
        for i in 0..self.units.len() {
            if self.units[i].up() && !self.units[i].hidden && !self.units[i].away {
                self.atb[i] = (self.atb[i] + dt * self.six_rate(g, i)).min(1.0);
            }
        }
    }
    /// What the time gone by does: conditions end, poison and Sap harm,
    /// Regen heals, Doom counts down. True if anyone was harmed or healed.
    pub(super) fn six_pass(&mut self, g: &mut Game) -> bool {
        if !self.six_game {
            return false;
        }
        let dt = std::mem::take(&mut self.passed);
        let mut told = false;
        for i in 0..self.units.len() {
            let mut k = std::mem::take(&mut self.units[i].clock);
            self.six_refresh(&g.d, i);
            if !self.units[i].up() || self.units[i].hidden {
                self.units[i].clock = Clock::default();
                continue;
            }
            // How long each has been on; 7, 9 and 15 (frozen: estimated)
            // end after so many seconds.
            let have: Vec<i32> = self.units[i].cond.iter().map(|c| c.0).collect();
            k.held.retain(|h| have.contains(&h.0));
            for c in have {
                match k.held.iter_mut().find(|h| h.0 == c) {
                    Some(h) => h.1 += dt,
                    None => k.held.push((c, 0.0)),
                }
            }
            let over: Vec<i32> = k.held.iter().filter(|h| matches!(g.d.i("condition", h.0, "until_type"), 7 | 9 | 15) && h.1 >= g.d.i("condition", h.0, "until_value") as f32).map(|h| h.0).collect();
            for c in over {
                self.six_lift(&g.d, i, c);
            }
            // Haste and Slow hurry and slow poison and Doom too.
            let quick = match self.haste(&g.d, i) as i32 {
                101.. => 2.0,
                ..=99 => 0.5,
                _ => 1.0,
            };
            if self.has_type(&g.d, i, STOP_T) {
                self.units[i].clock = k;
                continue;
            }
            let mhp = self.units[i].mhp;
            let mut harm = 0;
            if self.has_type(&g.d, i, POISON_T) {
                k.poison += dt * quick;
                // (the first after half the time)
                if k.poison >= 8.0 {
                    k.poison -= 16.0;
                    let el = |l: &[i32]| l.contains(&POISON_ELEMENT);
                    let u = &self.units[i];
                    let n = (mhp / 16).max(1);
                    harm += if el(&u.absorb) { -n } else if el(&u.null) { 0 } else if el(&u.weak) { n * 2 } else if el(&u.resist) { n / 2 } else { n };
                }
            } else {
                k.poison = 0.0;
            }
            let (regen, sap) = (self.has_type(&g.d, i, REGEN_T), self.has_type(&g.d, i, SAP_T));
            if regen || sap {
                k.vital += dt;
                if k.vital >= 3.0 {
                    k.vital -= 6.0;
                    let u = &self.units[i];
                    // Vitality, a monster's level (`estimated`).
                    let base = u.hero.and_then(|h| g.s.party.get(h)).map_or(u.lv, |c| c.vit);
                    let (undead, tranced) = (u.undead(), u.has(TRANCE));
                    let mut roll = || (mhp as f32 / 1000.0 * base as f32 * g.rng.range(90, 110) as f32 / 100.0) as i32;
                    if regen {
                        let n = roll().clamp(1, 255) * if tranced { 2 } else { 1 };
                        harm += if undead { n } else { -n };
                    }
                    if sap {
                        harm += (roll() / 2).clamp(1, 127);
                    }
                }
            } else {
                k.vital = 0.0;
            }
            if harm != 0 {
                if std::env::var_os("FF1_TRACE").is_some() {
                    eprintln!("  time {:.1} {} {harm}", self.clock, self.units[i].name);
                }
                self.hurt(i, harm);
                self.pop(i, harm.abs().to_string(), if harm < 0 { GREEN } else { WHITE });
                told = true;
            }
            // Doom counts down from its number, one every two seconds.
            if let Some(c) = self.cond_like(&g.d, i, DOOM_T).filter(|_| self.units[i].up()) {
                let left = k.doom.get_or_insert(g.d.i("condition", c, "until_value"));
                k.count += dt * match quick {
                    q if q > 1.0 => 1.5,
                    q => q,
                };
                while k.count >= 2.0 && *left > 0 {
                    k.count -= 2.0;
                    *left -= 1;
                }
                if *left <= 0 {
                    self.six_lift(&g.d, i, c);
                    k = Clock::default();
                    self.inflict(&g.d, i, KO());
                    told = true;
                }
            } else {
                (k.doom, k.count) = (None, 0.0);
            }
            self.units[i].clock = k;
        }
        told
    }
    /// A condition ends; whoever wakes starts with an empty gauge.
    pub(super) fn six_lift(&mut self, d: &Data, i: usize, c: i32) {
        self.units[i].cond.retain(|k| k.0 != c);
        self.six_refresh(d, i);
        if d.i("condition", c, "condition_type") == SLEEP_T && i < self.atb.len() {
            self.atb[i] = 0.0;
        }
    }
}
/// How fast time goes in fights: the setting, or twice by itself.
pub(super) fn pace(g: &Game) -> f32 {
    if g.auto_battle { 2.0 } else { [1.0, 1.5, 2.0][g.settings.battle_speed.clamp(0, 2) as usize] }
}
