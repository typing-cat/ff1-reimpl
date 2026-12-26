//! Fights.  The sums follow MECHANICS.md ("Battle").
use crate::data::{Data, Kind};
use crate::fx;
use crate::fx_paint;
use crate::game::{Game, W};
use crate::gfx::{self, Img, CYAN, GREEN, GREY, O, Opt, RED, WHITE, YELLOW};
use crate::map::Sheet;
use crate::platform as pad;
use crate::rules::*;
use crate::ui::Key;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    Won,
    Fled,
    Lost,
}

/// How far above its machine's foot a rider in Magitek armor sits (the
/// original's battle meshes: the rider's `pos` is 24 above the armor's).
const RIDER_UP: f32 = 24.0;

/// FFVI's battle scripts.
#[path = "six_moves.rs"]
mod six_moves;
#[path = "six_orders.rs"]
mod six_orders;
#[path = "six_places.rs"]
mod six_places;
#[path = "six_poses.rs"]
mod six_poses;
#[path = "six_states.rs"]
mod six_states;
#[path = "six_time.rs"]
mod six_time;
#[path = "story_fight.rs"]
mod story;

/// One line of a battle script: its order and numbers (i, r) and words (s).
#[derive(Clone)]
pub struct Line {
    op: String,
    i: Vec<i32>,
    r: Vec<f32>,
    s: Vec<String>,
}

/// Anyone in the fight.
#[derive(Clone, Default)]
pub struct Unit {
    /// Conditions that come with who one is or what one wears: back again
    /// after a fall (FFV, FFVI).
    worn: Vec<i32>,
    /// What one is without a monster's ways (Rage): absorbs, nothing from,
    /// weak, resists, safe from, its kinds.
    tame: Option<[Vec<i32>; 6]>,
    fell: bool,
    /// FFVI: what time has done to it; stopped, asleep or frozen.
    clock: six_time::Clock,
    still: bool,
    zombie: bool,
    ghost: bool,
    pub hero: Option<usize>,
    pub monster: i32,
    pub name: String,
    pub hp: i32,
    pub mhp: i32,
    pub st: Stats,
    pub int: i32,
    pub luck: i32,
    pub agi: i32,
    pub lv: i32,
    /// (condition, rounds since it began)
    pub cond: Vec<(i32, i32)>,
    pub resist: Vec<i32>,
    pub weak: Vec<i32>,
    /// Elements that do no harm, and those that heal.
    pub null: Vec<i32>,
    pub absorb: Vec<i32>,
    pub safe: Vec<i32>,
    pub species: Vec<i32>,
    /// A foe's magic points (a hero's are on the party's record).
    pub mp: i32,
    /// Elements and species this one's weapon is good against, and what it adds.
    pub hit_weak: Vec<i32>,
    pub hit_species: Vec<i32>,
    pub adds: i32,
    pub adds_el: i32,
    pub boss: bool,
    /// Leaves the fight the way great foes do (`disappear_type_id` other than
    /// 1), with their long crumbling sound; not every boss does (the Red
    /// Wings' foes in FFIV's opening are bosses that fade like any other).
    pub big_death: bool,
    /// An end of its own is playing: an effect takes it apart (Kefka).
    pub ends: bool,
    pub gone: bool,
    pub defending: bool,
    /// Place on the 320x240 field: middle of the feet.
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub sprite: usize,
    pub pose: &'static str,
    pub shift: f32,
    pub blink: f32,
    /// Which of the nine places of the formation.
    pub place: i32,
    /// Flashes white before acting.
    pub glow: f32,
    pub fade: f32,
    pub armed: bool,
    /// Not on the field yet, and seconds since a boss began to appear.
    pub away: bool,
    pub rises: Option<f32>,
    /// FFVI's own numbers (its formulas, `six_physical` and `six_magic`):
    /// vigor, battle power, magic power, magic defence, evasion and hit rate.
    pub six: Six,
    /// FFVI: its things were stolen already (a monster has them only once).
    pub robbed: bool,
    /// FFVI: its battle script's own numbers (VariableAssign, ValueCalc).
    pub ai_vars: [i32; 16],
    /// FFVI: for each table of its script, which of its lines comes next.
    pub ai_rot: Vec<(usize, usize)>,
    /// FFVI: whether it has had a turn yet (FirstAttackAct).
    pub ai_acted: bool,
    /// FFVI: when its timed moves were last made (IsTimerJump counts from
    /// here; TimerAttackAct starts it again), its mode (ModeSet,
    /// ModeCount), how long its lines' words stay up (ExecMsg, seconds) and
    /// the words it says after its next move (AttackAfterMes).
    pub ai_timer: f32,
    pub ai_mode: i32,
    pub ai_msg_secs: f32,
    pub ai_after: Vec<String>,
    pub ai_after_said: bool,
    /// FFVI: drawn in its shell and out of reach (condition 67, which
    /// Ymir's shell puts on and takes off its head every ten seconds: its
    /// moves 776 and 738, functions 9 and 11 of condition 67).  It takes no
    /// turns and nobody can pick it, but it has not fallen.
    pub hidden: bool,
    /// Drawn the other way round (a scene's `isSpriteReverse`).
    pub flip: bool,
    /// Faces the other way than usual (FFVI's back, pincer and side attacks).
    pub turn: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Six {
    /// FFVI relics: percent more physical and magic damage (Gigas Glove,
    /// Hero's Ring, Earring), a second weapon's power (Genji Glove), four
    /// blows at half (Master's Scroll), a two-handed grip (Gauntlet), sure
    /// hits (Sniper Eye).
    pub phys_up: i32,
    pub mag_up: i32,
    pub bp2: i32,
    pub four: bool,
    pub grip: bool,
    pub sure: bool,
    /// FFVI rows: in the back row (half the harm given and taken by blows,
    /// unless the weapon reaches: `weapon.back_flag`).
    pub back: bool,
    pub reach: bool,
    /// The defence as an imp.
    pub imp_def: i32,
    pub vig: i32,
    pub bp: i32,
    pub mag: i32,
    pub mdef: i32,
    pub eva: i32,
    pub hit: i32,
    /// The weapons' rows, right and left (0 none); with the Genji Glove on.
    pub arm: i32,
    pub arm2: i32,
    pub genji: bool,
    /// Which of the weapons strikes, in a plain attack.
    pub hand: usize,
    /// This blow: a plain Attack, by one with this many MP; coming down
    /// from a jump, in halves (3 = x 1.5, 4 with a spear).
    /// Thrown (`raw`): defence and rows don't count.
    pub plain: bool,
    pub raw: bool,
    pub mp: i32,
    pub jump: i32,
}

impl Unit {
    pub fn up(&self) -> bool {
        !self.gone && self.hp > 0 && !self.has(KO()) && !self.has(STONE())
    }
    pub fn has(&self, c: i32) -> bool {
        self.cond.iter().any(|k| k.0 == c)
    }
    /// FFVI: in a tentacle's grip (condition 63).
    pub fn held(&self) -> bool {
        self.hero.is_some() && self.has(63)
    }
    /// FFVI: healing harms it (species 1, or made so by Overcast's end).
    /// Off the ground (Float).
    pub fn afloat(&self, d: &Data) -> bool {
        self.cond.iter().any(|c| d.i("condition", c.0, "condition_type") == 409)
    }
    pub fn undead(&self) -> bool {
        self.zombie || self.species.contains(&1)
    }
    pub fn can_act(&self) -> bool {
        self.up() && !self.hidden && !self.still && !self.held() && !self.has(SLEEP()) && !self.has(PARALYSIS())
    }
    /// Sum of a lasting battle bonus.
    pub fn bonus(&self, d: &Data, what: i32) -> i32 {
        self.cond
            .iter()
            .map(|&(c, _)| {
                let g = d.i("condition", c, "parameter_group_id");
                let t = d.t("parameter_group");
                if g == 0 {
                    return 0;
                }
                t.ids.iter().filter(|&&i| t.i(i, "group_id") == g && t.i(i, "parameter_id") == what).map(|&i| t.i(i, "value") * if t.i(i, "vertical_id") == 2 { -1 } else { 1 }).sum()
            })
            .sum()
    }
    pub fn attack(&self, d: &Data) -> i32 {
        (self.st.atk + self.bonus(d, 10)).clamp(0, 255)
    }
    pub fn defence(&self, d: &Data) -> i32 {
        (self.st.def + self.bonus(d, 11)).clamp(0, 255)
    }
    pub fn evasion(&self, d: &Data) -> i32 {
        (self.st.eva + self.bonus(d, 17)).clamp(0, 255)
    }
    pub fn accuracy(&self, d: &Data) -> i32 {
        (self.st.acc + self.bonus(d, 16)).clamp(0, 255)
    }
    /// Elements warded off, including the Nul… spells.
    pub fn wards(&self, d: &Data) -> Vec<i32> {
        let mut v = self.resist.clone();
        for &(c, _) in &self.cond {
            v.extend(d.attributes(d.i("condition", c, "attribute_group_id")).into_iter().filter(|a| a.1 == 2).map(|a| a.0));
        }
        v
    }
}

pub struct Hit {
    pub dmg: i32,
    pub hits: i32,
    pub crit: bool,
    pub added: bool,
    /// MP the blow takes from who strikes.
    pub mp: i32,
}

/// How long a fighter holds each pose of a swing.
pub const POSE_SECS: f32 = 0.1;
/// A hero's strike pose, weapon down, for each swing (anim logs: 0.13 s).
pub const STRIKE_SECS: f32 = 0.13;
/// The raised pose before a second or later swing is only a frame or two.
pub const RERAISE_SECS: f32 = 0.033;
/// From the last hit spark fading to the damage showing (anim logs: 0.14 s).
pub const DAMAGE_DELAY: f32 = 0.14;
/// How long a damage number stays (anim logs: 0.7 s).
pub const POP_SECS: f32 = 0.7;
/// Each digit of a number hops this much later than the one on its left.
pub const DIGIT_LAG: f32 = 0.033;
/// Pause after a fighter steps back before the next one moves (anim logs:
/// 0.36 s from the damage leaving to the next swing, stepping included).
pub const BETWEEN_SECS: f32 = 0.16;
/// The command window slides in from the left at every hero's turn.
pub const SLIDE_SECS: f32 = 0.26;
pub const SLIDE_DOTS: f32 = 53.0;
/// A foe about to strike flashes this many times...
pub const FLASHES: i32 = 2;
/// ...each lasting this long, lit for half of it.
pub const FLASH_SECS: f32 = 0.2;
/// Most blows that still take one, two or three swings; more take four.
pub const SWING_STEPS: [i32; 3] = [1, 6, 11];

/// How many times a fighter swings for a number of blows.
pub fn swing_count(hits: i32) -> usize {
    SWING_STEPS.iter().position(|&s| hits <= s).unwrap_or(SWING_STEPS.len()) + 1
}

/// One whole physical attack.
pub fn physical(d: &Data, rng: &mut crate::rng::Rng, a: &Unit, t: &Unit) -> Hit {
    if d.game == 6 {
        return six_physical(d, rng, a, t);
    }
    if d.game == 5 {
        return five_physical(d, rng, a, t);
    }
    let mut hit = 205;
    let mut eva = t.evasion(d);
    let mut atk = a.attack(d);
    if a.has(DARK()) {
        hit -= 40;
        eva += 40;
    }
    if t.has(DARK()) {
        hit += 40;
        eva -= 40;
    }
    if a.hit_weak.iter().any(|e| t.weak.contains(e)) || a.hit_species.iter().any(|s| t.species.contains(s)) {
        hit += 40;
        atk += 4;
    }
    if t.has(SLEEP()) || t.has(PARALYSIS()) {
        atk = atk * 5 / 4;
    } else {
        hit += a.accuracy(d) - eva.max(0);
    }
    let hit = hit.clamp(1, 255);
    let crit_at = a.st.crit.min(hit);
    let speed = a.bonus(d, 22);
    let mut hits = a.st.hits;
    if speed > 0 {
        hits *= 2;
    } else if speed < 0 {
        hits /= 2;
    }
    let hits = hits.max(1);
    let def = t.defence(d);
    let mut out = Hit { dmg: 0, hits: 0, crit: false, added: false, mp: 0 };
    for _ in 0..hits {
        let r = rng.range(0, 200);
        if r > hit {
            continue;
        }
        let power = (atk + rng.range(0, atk)).min(255);
        let mut dmg = (power - def).max(1);
        if r <= crit_at {
            dmg += power;
            out.crit = true;
        }
        out.dmg += dmg;
        out.hits += 1;
        if out.hits == 1 && a.adds > 0 && !t.safe.contains(&a.adds) && !t.has(a.adds) {
            let base = if a.adds_el > 0 && t.wards(d).contains(&a.adds_el) { 0 } else { 100 };
            out.added = rng.range(0, 200) <= (base - t.st.meva).max(1);
        }
    }
    if t.defending && out.dmg > 0 {
        out.dmg = (out.dmg / 2).max(1);
    }
    out.dmg = out.dmg.min(9999);
    out
}
/// FFV's blow (the SNES formulas, docs/ff5/BATTLE.md): attack is the
/// weapon's plus up to an eighth more; heroes multiply (attack - defence)
/// by 2 + level × strength / 128 (knives add level × agility / 128),
/// monsters by their own multiplier (`monster.attack_count`).  A hit
/// lands when 0-99 falls under the weapon's hit rate less the target's
/// evasion; one blow in 32 is critical (double, defence ignored).
fn five_physical(d: &Data, rng: &mut crate::rng::Rng, a: &Unit, t: &Unit) -> Hit {
    let mut out = Hit { dmg: 0, hits: 0, crit: false, added: false, mp: 0 };
    let hero = a.hero.is_some();
    let (bp, rate) = if hero { (a.six.bp, a.six.hit) } else { (a.st.atk, a.st.acc.max(1)) };
    let eva = if t.hero.is_some() { t.six.eva } else { t.st.eva };
    let sure = t.has(SLEEP()) || t.has(PARALYSIS());
    let rate = if a.has(DARK()) { rate / 2 } else { rate };
    if !sure && rng.range(0, 99) >= (rate - eva).clamp(1, 100) {
        return out;
    }
    let lv = a.lv.max(1);
    let mut atk = bp + rng.range(0, (bp / 8).max(0));
    if a.six.bp2 > 0 {
        atk += a.six.bp2;
    }
    let crit = rng.range(0, 31) == 0;
    let def = if crit { 0 } else { t.defence(d) };
    let m = if hero { 2 + lv * a.six.vig / 128 + if a.six.reach { 0 } else { 0 } } else { a.st.hits.max(1) };
    let mut dmg = (atk - def).max(0) * m;
    if a.six.grip {
        dmg *= 2;
    }
    if crit {
        dmg *= 2;
        out.crit = true;
    }
    if t.defending {
        dmg /= 2;
    }
    // Rows: a blow from the back row, or at someone in it, does half,
    // unless the weapon reaches (bows, spears' back_flag).
    if (a.six.back && !a.six.reach) || t.six.back {
        dmg /= 2;
    }
    out.dmg = dmg.clamp(1, 9999);
    out.hits = 1;
    if a.adds > 0 && !t.safe.contains(&a.adds) && !t.has(a.adds) {
        out.added = rng.range(0, 200) <= (100 - t.st.meva).max(1);
    }
    out
}
/// FFV's spell: (power + up to an eighth - magic defence) × (4 + level ×
/// magic / 256); double on a weakness, half when warded.
fn five_magic(d: &Data, rng: &mut crate::rng::Rng, a: &Unit, t: &Unit, ab: i32, power: i32, harm: bool) -> i32 {
    let m = 4 + a.lv.max(1) * a.six.mag.max(a.int) / 256;
    let p = power + rng.range(0, (power / 8).max(0));
    let mdef = if harm { t.six.mdef.max(0) } else { 0 };
    let mut dmg = (p - mdef).max(0) * m;
    if harm {
        let el = d.i("ability", ab, "attribute_id");
        if el > 0 && t.weak.contains(&el) {
            dmg *= 2;
        } else if el > 0 && t.wards(d).contains(&el) {
            dmg /= 2;
        }
    }
    dmg.clamp(1, 9999)
}
/// FFVI's blow, step by step from the original's code
/// (`CalcExecuteFF6.PhysicalExecution`; MECHANICS.md, "FFVI's blows").
fn six_physical(d: &Data, rng: &mut crate::rng::Rng, a: &Unit, t: &Unit) -> Hit {
    let mut out = Hit { dmg: 0, hits: 0, crit: false, added: false, mp: 0 };
    let is = |u: &Unit, types: &[i32]| u.cond.iter().any(|c| types.contains(&d.i("condition", c.0, "condition_type")));
    let hero = a.hero.is_some();
    let two = a.six.bp2 > 0;
    let lv = a.lv.max(1);
    if six_states::no_blow_lands(d, t) {
        return out;
    }
    let sure = a.six.four || a.six.sure || is(t, &[7, 11, 17, 603]);
    // A plain attack is a blow at a time (`six_attack`).
    let hands = if hero && a.six.plain { a.six.hand..a.six.hand + 1 } else { 0..1 + two as usize };
    for hand in hands {
        let (bp, arm) = if hand == 0 { (a.six.bp, a.six.arm) } else { (a.six.bp2, a.six.arm2) };
        // To an imp every weapon but its own is worth 1, and that to others.
        let bp = if arm > 0 && !a.six.raw && a.has(IMP) != (arm == IMP_SPEAR) { 1 } else { bp };
        let bp = if a.six.grip { bp * 2 } else { bp };
        let prog = if arm > 0 { d.s("weapon", arm, "process_prog") } else { "" };
        let reach = arm > 0 && d.i("weapon", arm, "back_flag") == 1;
        let dice = match prog {
            "DICE" => 2,
            "CHEAT_DICE" => 3,
            _ => 0,
        };
        if dice > 0 {
            // The pips multiplied; alike they count once more. They never
            // miss, and nothing but Berserk changes them.
            let pips: Vec<i32> = (0..dice).map(|_| rng.range(1, 6)).collect();
            let alike = if pips.iter().all(|p| *p == pips[0]) { pips[0] } else { 1 };
            let dmg = 2 * lv * pips.iter().product::<i32>() * alike;
            out.dmg += if is(a, &[410]) { dmg * 3 / 2 } else { dmg }.min(9999);
            out.hits += 1;
            continue;
        }
        let mut dmg = if hero { bp + (lv * lv * (bp + (a.six.vig * 2).min(255)) / 256 * 3 / 2) % 65536 } else { lv * lv * (bp * 4 + rng.range(56, 63)) / 256 };
        if a.six.back && !reach && !a.six.raw && a.six.jump == 0 {
            dmg /= 2;
        }
        if a.six.four && a.six.plain {
            dmg /= 2;
        }
        if a.six.genji && two && a.six.plain {
            dmg = dmg * 3 / 4;
        }
        dmg = dmg * (100 + a.six.phys_up) / 100;
        if prog == "HAWK_EYE" && rng.range(0, 100) < 50 {
            dmg = if t.afloat(d) { dmg * 3 } else { dmg * 3 / 2 };
        }
        if a.six.jump > 0 {
            dmg = dmg * a.six.jump / 2;
        }
        // The Ultima Weapon goes by the HP, the Valiant Knife by those
        // lost; nothing guards against either.
        let (ultima, valiant) = (hero && arm == ULTIMA, hero && arm == VALIANT);
        if a.has(TRANCE) && !ultima {
            dmg *= 2;
        }
        if is(a, &[410]) && !ultima {
            // Berserk
            dmg = dmg * 3 / 2;
        }
        // Whether it hits.
        let mut rate = if arm > 0 { d.i("weapon", arm, "accuracy_rate") } else { a.six.hit }.max(1);
        if a.has(DARK()) {
            rate /= 2;
        }
        if is(t, &[12, 630, 34, 9, 602, 16]) {
            rate = rate * 5 / 4;
        }
        if is(t, &[407, 4, 10, 15]) {
            rate = rate * 3 / 4;
        }
        rate = rate.min(255);
        if !sure && rate < 255 && rng.range(0, 255) * 100 / 256 >= rate * 2 * (128 - t.six.eva).max(0) / 256 {
            continue;
        }
        dmg = dmg * rng.range(224, 255) / 256;
        if !a.six.raw && !ultima && !valiant {
            if t.has(23) || t.has(93) {
                // Protect
                dmg = dmg * 170 / 256;
            }
            dmg = dmg * (255 - if t.has(IMP) && t.hero.is_some() { t.six.imp_def } else { t.defence(d) }.clamp(0, 255)) / 256 + 1;
            if t.six.back && !reach {
                dmg /= 2;
            }
            if t.defending {
                dmg /= 2;
            }
            if hero && t.hero.is_some() {
                dmg /= 2;
            }
        }
        let el = if arm > 0 { d.i("weapon", arm, "attribute_id") } else { 0 };
        let sp = if arm > 0 && t.hero.is_none() { d.i("weapon", arm, "effective_species") } else { 0 };
        let mut sign = 1;
        if el > 0 && t.absorb.contains(&el) {
            sign = -1;
        } else if el > 0 && t.null.contains(&el) {
            dmg = 0;
        } else if el > 0 && t.wards(d).contains(&el) && !t.weak.contains(&el) {
            dmg /= 2;
        } else if el > 0 && t.weak.contains(&el) || sp > 0 && t.species.contains(&sp) {
            dmg *= 2;
        }
        if arm == HEALING_ROD && a.six.plain {
            sign = -1;
        }
        if ultima {
            let f = ((a.hp / 256 + 1) as f32 * lv as f32 / (a.mhp / 256 + 1) as f32) % 256.0;
            let low = ((dmg % 256) as f32 * f) as i32;
            let high = ((dmg / 256) as f32 * f) as i32 + low / 256;
            dmg = (low % 256 + high * 256) / 64 + 1;
        }
        // Some blades strike hard as long as there is MP for it.
        let cost = if hero && a.six.plain && !a.six.four && MP_BLADES.contains(&arm) { rng.range(10, 20) } else { 0 };
        let deep = cost > 0 && a.six.mp >= out.mp + cost;
        if deep {
            out.mp += cost;
        }
        let odds = if hero { if arm > 0 { d.i("weapon", arm, "critical_rate") } else { 3 } } else { d.i("monster", a.monster, "critical_rate") };
        if deep || !a.six.four && rng.range(0, 99) < odds {
            dmg *= 2;
            out.crit = true;
        }
        if valiant {
            dmg += (a.mhp - a.hp).max(0) * 6 / 5;
        }
        dmg = dmg.min(9999);
        out.dmg += sign * dmg;
        out.hits += 1;
    }
    if out.hits > 0 && out.dmg >= 0 {
        out.dmg = out.dmg.clamp(i32::from(!t.has(STONE())), 9999);
    }
    out.dmg = out.dmg.max(-9999);
    if out.hits > 0 && a.adds > 0 && !t.safe.contains(&a.adds) && !t.has(a.adds) {
        out.added = rng.range(0, 200) <= (100 - t.st.meva).max(1);
    }
    out
}
/// The weapons that take 10 to 20 MP for a sure critical hit
/// (`CalcExecuteCorrection.IsUseMpCriticalOccurrence`): Rune Blade, Organyx,
/// Lightbringer, Ragnarok, Punisher, for who can use magic. And the rod that heals whom it strikes.
const MP_BLADES: [i32; 5] = [14, 25, 28, 29, 61];
const HEALING_ROD: i32 = 53;
const ULTIMA: i32 = 30;
const VALIANT: i32 = 11;
const BLOOD_SWORD: i32 = 20;
/// FFVI's spell: power times 4 and the caster's level times magic power
/// (half again for foes), a little chance, double on a weakness, half when
/// warded, then magic defence takes its share out of 255.
/// A move's number in its table. FFVI's items and machines act as moves too:
/// they come as their number below zero.
fn move_i(d: &Data, ab: i32, col: &str) -> i32 {
    if ab < 0 { d.i("item", -ab, col) } else { d.i("ability", ab, col) }
}
fn move_flags(d: &Data, ab: i32) -> Vec<i32> {
    if ab <= 0 {
        return vec![];
    }
    d.group("content_flag_group", d.i("ability", ab, "content_flag_group_id"), "content_flag_id")
}
fn six_magic(d: &Data, rng: &mut crate::rng::Rng, a: &Unit, t: &Unit, ab: i32, power: i32, harm: bool, many: bool) -> i32 {
    // Read from the original's code: `CalcExecuteFF6.MagicExecution`, step by
    // step. Takedown (function 78) goes by the vigor in place of the magic.
    let flags = move_flags(d, ab);
    let machine = ab < 0 && d.i("item", -ab, "machine_flag") != 0;
    // Stone: eight times the power between equals (`GetMagicStatus`).
    let power = if ab > 0 && d.s("ability", ab, "process_prog") == "STONE" && a.lv == t.lv { power * 8 } else { power };
    let by_vigor = d.functions(move_i(d, ab, "battle_function_group_id")).iter().any(|f| f[0] == 78);
    let stat = if by_vigor { a.six.vig } else { a.six.mag };
    let grown = a.lv.max(1) * stat * power * if a.hero.is_some() { 2 } else { 3 } / 64;
    let mut dmg = (power * 4 + grown).min(0xffff);
    dmg = dmg * (100 + a.six.mag_up) / 100;
    if a.has(TRANCE) {
        dmg *= 2;
    }
    dmg = dmg * rng.range(224, 255) / 256 + 1;
    if harm && !flags.contains(&5) {
        dmg = dmg * (255 - t.six.mdef.clamp(0, 255)) / 256 + 1;
        if t.has(22) || t.has(94) {
            // Shell
            dmg = dmg * 170 / 256 + 1;
        }
    }
    if harm && a.hero.is_some() && t.hero.is_some() {
        dmg /= 2;
    }
    if t.has(TRANCE) {
        dmg /= 2;
    }
    if harm {
        let el = move_i(d, ab, "attribute_id");
        if el > 0 && t.weak.contains(&el) {
            dmg *= 2;
        } else if el > 0 && t.wards(d).contains(&el) {
            dmg /= 2;
        }
    }
    dmg = dmg.min(0xffff);
    if many && !machine && !flags.contains(&2) {
        dmg /= 2;
    }
    dmg.clamp(1, 9999)
}
/// FFVI: Terra in her other shape (condition type 621, `TranceConditions`).
const TRANCE: i32 = 56;
/// Laid on Terra by a scene (type 684, Phunbaba): Trance that doesn't end.
const TRANCE_LASTING: i32 = 108;
/// The condition types scenes lay on people and take off again (V, VI).
const SCENE_GIVEN: [i32; 6] = [521, 522, 607, 676, 677, 684];
/// The sheet a changed hero is drawn from: an imp, Terra in Trance.
fn form<'a>(forms: &'a [Option<Rc<Sheet>>; 2], u: &Unit) -> Option<&'a Rc<Sheet>> {
    if u.has(IMP) {
        return forms[1].as_ref();
    }
    forms[0].as_ref().filter(|_| u.has(TRANCE))
}
/// Umaro takes no orders (condition type 622).
const OWN_WAY: i32 = 59;
/// The Fanatics' Tower's rule (type 670), Imp (601), Shadow's dog (618).
const TOWER: i32 = 78;
const IMP: i32 = 13;
const DOG: i32 = 52;
/// What imps wear and wield well, and nobody else (`ParameterProvider`):
/// the Impartisan; Tortoise Shield, Saucer, Reed Cloak.
const IMP_SPEAR: i32 = 38;
const IMP_ARMOR: [i32; 3] = [16, 46, 71];
/// (14 in FFVI, 16 in FFV)
const DOOM: [i32; 2] = [14, 16];
/// How long a line a monster says stays up (`AttackAfterMes` and moves of
/// type 34; estimated from the messages' own 3 s at the slowest).
const LINE_SECS: f32 = 2.0;
/// How long each line of Libra stays (`ScanBattleFunction.IsFunctionEnd`).
const SCAN_SECS: f32 = 1.5;
/// Kefka at the very last.
const KEFKA: i32 = 299;
/// Added to a target: its whole side is meant.
const ALL: usize = 1 << 32;
/// Damage of an attack spell.
pub fn magic(d: &Data, rng: &mut crate::rng::Rng, a: &Unit, t: &Unit, ab: i32, power: i32) -> i32 {
    if d.game == 6 {
        return six_magic(d, rng, a, t, ab, power, true, false);
    }
    if d.game == 5 {
        return five_magic(d, rng, a, t, ab, power, true);
    }
    let mult = (if a.int < 50 { a.int / 10 } else { (a.int - 50) / 16 + 5 }).max(1);
    let el = d.i("ability", ab, "attribute_id");
    let warded = el > 0 && t.wards(d).contains(&el);
    let weak = el > 0 && t.weak.contains(&el);
    let mut dmg = mult * power + (a.luck + a.int) / 2 + rng.range(0, a.luck) / 2;
    let mut hit = 148 + d.i("ability", ab, "adding_hit_rate") - t.st.meva;
    if warded {
        hit = hit.min(d.i("ability", ab, "valid_hit_rate"));
    }
    if weak {
        hit += d.i("ability", ab, "weak_hit_rate");
    }
    if rng.range(0, 200) < hit {
        dmg += a.int / 5;
    }
    if warded {
        dmg /= 2;
    }
    if weak {
        dmg = dmg * 3 / 2;
    }
    if t.hero.is_some() {
        dmg -= if t.st.meva < 100 { dmg / 8 } else if t.st.meva < 200 { dmg / 4 } else { dmg / 2 };
    }
    dmg.clamp(1, 9999)
}
pub fn heal_amount(rng: &mut crate::rng::Rng, int: i32, power: i32, rank: i32, luck: i32) -> i32 {
    if power >= 999 {
        return power;
    }
    ((int + power) * rank.max(1) + rng.range(0, luck) / 2 - 1).max(1)
}
/// Whether a spell's condition takes hold.
pub fn afflicts(d: &Data, rng: &mut crate::rng::Rng, t: &Unit, ab: i32, cond: i32) -> bool {
    if t.safe.contains(&cond) || (t.boss && cond == KO() && d.i("ability", ab, "invalid_boss") != 0) {
        return false;
    }
    if d.game == 6 {
        return six_moves::hits(d, rng, t, ab);
    }
    let el = d.i("ability", ab, "attribute_id");
    let base = if el > 0 && t.wards(d).contains(&el) {
        0
    } else if el > 0 && t.weak.contains(&el) {
        188
    } else {
        148
    };
    let v = base + d.i("ability", ab, "adding_hit_rate") - t.st.meva;
    rng.range(0, 200) <= v
}
fn helpful(d: &Data, ab: i32) -> bool {
    d.i("ability", ab, "battle_renge_id") != 3 && d.i("ability", ab, "battle_renge_id") != 4
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Nothing,
    Attack(usize),
    Defend,
    Flee,
    /// Ability, target, charge level used (-1 none), item spent (content id).
    Cast { ab: i32, target: usize, level: i32 },
    Item { content: i32, target: usize },
    /// FFVI's Steal (Locke), and Mug: a blow and a steal at once.
    Steal { target: usize, mug: bool },
    /// FFVI's Tools (Edgar): a machine from the bag, kept after use.
    Tool { content: i32, target: usize },
    /// FFVI's Throw (Shadow): a weapon or scroll from the bag, used up.
    Throw { content: i32, target: usize },
    /// FFVI's Jump: a blow from above, half again as strong.
    Jump(usize),
    /// FFVI's Sketch (Relm): one of the drawn monster's own moves.
    Sketch(usize),
    /// FFV's Catch (Beastmaster): a weakened monster is taken along.
    Catch(usize),
    /// FFV's Release: the caught monster lets loose one of its moves.
    Release(usize),
}

struct Pop {
    text: String,
    color: u32,
    x: i32,
    y: i32,
    t: f32,
}

/// The battle's own digits (0..9, then green copies for healing) and the
/// words "HIT" and "HITS", from the original's damage display.
#[derive(Default)]
struct Digits {
    white: Vec<Img>,
    green: Vec<Img>,
    hit: Option<Img>,
    hits: Option<Img>,
}
impl Digits {
    fn load(root: &std::path::Path) -> Digits {
        let get = |n: &str| Img::load(&root.join("effect").join(format!("battle_common_damagenumber_{n}.png")));
        let white: Vec<Img> = (0..10).filter_map(|k| get(&k.to_string())).collect();
        if white.len() != 10 {
            return Digits::default();
        }
        // Healing shows the same digits in green (colour estimated).
        let green = white
            .iter()
            .map(|im| {
                let mut g = im.clone();
                for c in &mut g.px {
                    if *c >> 24 != 0 && (*c & 0xff) > 0x80 {
                        *c = (*c & 0xff000000) | 0x58f070;
                    }
                }
                g
            })
            .collect();
        Digits { white, green, hit: get("hit_2"), hits: get("hits_2") }
    }
    fn ready(&self) -> bool {
        self.white.len() == 10
    }
    /// Width on the 640x480 screen of a picture `w` dots wide: the original
    /// draws these at 5/6 of the size of everything else.
    fn size(w: i32) -> i32 {
        (w * 5 + 1) / 3
    }
    fn width(&self, n: &str) -> i32 {
        n.bytes().map(|b| Self::size(self.white[(b - b'0') as usize].w)).sum()
    }
    /// Draws a number with its left edge at `x` and top at `y`; `lift` gives
    /// each digit's rise (in screen dots) from its place in the number.
    fn draw(&self, hi: &mut Img, n: &str, x: i32, y: i32, green: bool, lift: &dyn Fn(usize) -> i32) {
        let set = if green { &self.green } else { &self.white };
        let mut at = x;
        for (k, b) in n.bytes().enumerate() {
            let im = &set[(b - b'0') as usize];
            let (w, h) = (Self::size(im.w), Self::size(im.h));
            hi.stretch(im, 0, 0, im.w, im.h, at, y - lift(k), w, h, O);
            at += w;
        }
    }
}

/// The monsters' shadow on the ground (reference pictures of the original):
/// the figure upside down, squashed to an eighth of its height, dark and see-
/// through, lying across the line of its feet (two thirds above it, behind
/// the figure) and 3 dots to the right (**estimated** sizes).
const SHADOW_SQUASH: i32 = 8;
const SHADOW_SHIFT: i32 = 3;
const SHADOW_COLOUR: u32 = 0x60000000;
fn ground_shadow(p: &Img) -> (Img, i32) {
    let solid = |x: i32, y: i32| p.px[(y * p.w + x) as usize] >> 24 > 127;
    let foot = (0..p.h).rev().find(|&y| (0..p.w).any(|x| solid(x, y))).unwrap_or(p.h - 1);
    let h = ((foot + 1) / SHADOW_SQUASH).max(1);
    let mut s = Img::new(p.w, h);
    for y in 0..h {
        let from = foot - y * SHADOW_SQUASH;
        for x in 0..p.w {
            if (0..SHADOW_SQUASH).any(|k| from - k >= 0 && solid(x, from - k)) {
                s.px[(y * p.w + x) as usize] = SHADOW_COLOUR;
            }
        }
    }
    (s, foot - h * 2 / 3)
}

/// How high (in the original's dots) a damage digit stands above its place,
/// `t` seconds after it starts: a hop of 13 dots, then one of 3, still by
/// 0.3 s (anim logs of the original, FF5_DamageFont).
fn hop(t: f32) -> f32 {
    let arc = |c: f32, w: f32, h: f32| {
        let u = (t - c) / w;
        if u.abs() < 1.0 { h * (1.0 - u * u) } else { 0.0 }
    };
    arc(0.075, 0.09, 13.3).max(arc(0.213, 0.06, 3.2))
}

pub struct Battle {
    pub units: Vec<Unit>,
    /// The group's battle flags (see `Data::battle_flags`).
    pub flags: Vec<i32>,
    /// The fight has no tune of its own, so the map's music plays on
    /// (FFIV's Red Wings fights in the opening).
    pub keep_music: bool,
    /// When a death sound last began, so that foes falling together sound once.
    death_at: (f32, i32),
    backdrop: Option<Img>,
    /// The ground fought on (`battle_background_asset`): now, and at first.
    ground: (i32, i32),
    /// FFVI: who last ordered which dance (its group).
    danced: Vec<(usize, i32)>,
    /// FFVI: the move just made drew a plain blow.
    drew_blow: bool,
    /// FFVI: time goes on although a hero is being asked; the list was left
    /// for a moment, whose it was with the place on it, its page and how long
    /// both shoulder buttons were held; when the next order given is due.
    flowing: bool,
    paused: bool,
    resume: Option<(usize, usize, usize, f32)>,
    due_at: f32,
    /// Seconds a hero has been waiting for orders while moves were shown. The
    /// original takes orders meanwhile; here time stands still as long.
    owed: f32,
    /// Seconds that ran by on the open list since it was last left.
    listed: f32,
    /// Who has an order waiting or is acting.
    busy: Vec<usize>,
    /// Who has given an order that isn't carried out yet.
    waits: Vec<usize>,
    /// When the fight was won.
    won: Option<f32>,
    pics: Vec<Img>,
    /// Each monster picture's shadow on the ground, and the row of the picture
    /// it starts under.
    shadows: Vec<(Img, i32)>,
    sheets: Vec<Option<Rc<Sheet>>>,
    /// FFVI: the party fights from its Magitek armour (the field's armour,
    /// `Save::armor`): the machine's own battle picture, the rider over it,
    /// and Magitek for orders.
    mech: Option<Rc<Sheet>>,
    /// The foe the next step out heads for, and where a figure that walked
    /// out stood (its row) before it did.
    aim: Option<usize>,
    walked: Vec<(usize, i32)>,
    pops: Vec<Pop>,
    digits: Digits,
    show: Option<fx::Show>,
    /// Further hit sparks running at the same time, one for every swing.
    echoes: Vec<fx::Show>,
    /// The signs of lasting conditions: who, which effect, and its picture.
    marks: Vec<(usize, i32, fx::Show)>,
    scene: fx::Scene,
    /// The sheet that some layers of an effect are gathered on.
    sheet: Vec<u32>,
    banner: String,
    flash: f32,
    zoom: f32,
    weapon: Option<(usize, Rc<Sheet>, usize)>,
    /// FFVI: weapons in a hand or in the air (six_poses.rs).
    arms: Vec<six_poses::Arm>,
    /// Which blow of how many a hero's attack is at (0 of 1).
    blow: (usize, usize),
    active: Option<usize>,
    last: Vec<Act>,
    mem: Vec<usize>,
    spoils: bool,
    /// FFVI: a plain Attack is being made (its weapon's own routine may join
    /// in), whether the last blow hit, and what Ragnarok turned foes into.
    plain: bool,
    landed: bool,
    prizes: Vec<i32>,
    /// FFVI: the last order a hero gave (for Gogo's Mimic).
    last_hero: Option<Act>,
    /// What tours see as the screen: "battle", or "command" and "spells"
    /// while a hero is given orders.
    screen: &'static str,
    /// The formation (`monster_party` row) being fought.
    formation: i32,
    /// FFVI: heroes who have called their esper this fight (once each).
    summoned: Vec<usize>,
    /// What each member was told to do this round, for the party window.
    said: Vec<String>,
    /// "2 HITS" beside whoever was struck.
    /// The spell being cast reaches more than one.
    shared: bool,
    struck: Option<(usize, i32)>,
    pub round: i32,
    speed: f32,
    /// The field giving way as the fight begins, and whether the party's own
    /// figure stands on it.
    veil: Option<(fx::Show, bool)>,
    /// How large and how clear the backdrop is meanwhile.
    back: (f32, f32),
    /// FFVI's time gauges, one for each in the fight (0 empty, 1 full),
    /// empty while the fight is fought in rounds.
    atb: Vec<f32>,
    /// Seconds of fighting so far (FFVI's IsTimerJump).
    clock: f32,
    /// FFVI: a desperation attack has been used this battle.
    desperate: bool,
    /// FFVI: when each fighter's given order may be carried out.
    cast_at: Vec<f32>,
    /// FFVI: what is left of the Trance, in seconds; the rings that cast
    /// Shell or Protect once on who is nearly fallen, and have.
    trance: f32,
    rings: Vec<(usize, i32)>,
    /// Terra's sheet in Trance, and the imps'; whom Interceptor jumped at.
    forms: [Option<Rc<Sheet>>; 2],
    dog: Option<(usize, usize)>,
    /// FFVI: how the fight opened (1 normal … 5 first strike).
    opening: u8,
    /// FFVI: the battle script running beside an ordinary fight
    /// (`monster_party.script_name`, e.g. sc_b_0011 at the Whelk): its lines,
    /// where it stopped (at a SyncBattleAI), its own numbers, and whether it
    /// has hidden the command windows.
    side: Vec<Line>,
    side_pc: usize,
    side_vars: [i32; 16],
    side_calls: Vec<usize>,
    hide_ui: bool,
    /// What that script has going on.
    story: story::Story,
    /// Further moves a monster makes in the same turn (FFVI's LoopAct).
    extra: std::collections::VecDeque<(usize, Act)>,
    /// FFVI: a move made right after a hero's own (Dualcast's second
    /// spell, a controlled monster's move): whose turn, who moves, what.
    twin: Vec<(usize, usize, Act)>,
    /// FFVI: what the Golem still takes for the party, and the elements a
    /// Force Field keeps from everyone.
    golem: i32,
    six_game: bool,
    /// Seconds of the fight not yet dealt with (`six_pass`).
    passed: f32,
    warded: Vec<i32>,
    /// FFVI: heroes fighting by themselves (Rage, Dance) and the ability
    /// group their moves come from.
    auto: Vec<(usize, i32)>,
}

/// What a hero did to a monster, as FFVI's battle scripts ask about it.
#[derive(Clone, Copy, Debug)]
pub struct Struck {
    /// Who did it (usize::MAX: nobody).
    by: usize,
    /// The kind of move: its ability's `type_id` (4 Fight, 9 an esper, 1
    /// magic, 601 Bushido and so on); -1 an item, a tool or a throw.
    kind: i32,
    ab: i32,
    item: i32,
    physical: bool,
    damaged: bool,
    /// The element of what struck (attribute id: 1 fire, 2 ice, 3
    /// lightning, 4 earth, 5 water, 6 poison, 7 holy, 8 wind), 0 none.
    el: i32,
    /// Whom it struck, when a friend is asked (usize::MAX: the one asked).
    who: usize,
}
impl Default for Struck {
    fn default() -> Struck {
        Struck { by: usize::MAX, kind: 0, ab: 0, item: 0, physical: false, damaged: false, el: 0, who: usize::MAX }
    }
}
#[derive(Clone, Copy, Debug)]
enum Ev {
    Turn,
    Hit(Struck),
    Death,
}
/// The scripts' comparisons: ≦ ≧ ＝ ≠ ＜ ＞.
fn compare(a: i32, op: &str, b: i32) -> bool {
    match op {
        "≦" | "<=" => a <= b,
        "≧" | ">=" => a >= b,
        "≠" | "!=" => a != b,
        "＜" | "<" => a < b,
        "＞" | ">" => a > b,
        _ => a == b,
    }
}

/// Where FFVI puts a monster: one of nine places and the formation's offset.
fn foe_spot(d: &Data, party: i32, slot: i32) -> (i32, i32) {
    let (col, row) = ((slot - 1) / 3, (slot - 1) % 3);
    let (bx, by) = (-40 - 35 * col - 8 * (row - 1), 35 * (1 - row));
    let ox = d.i("monster_party", party, &format!("monster{slot}_x_position"));
    let oy = d.i("monster_party", party, &format!("monster{slot}_y_position"));
    (fx::MIDDLE.0 as i32 + bx + ox, fx::MIDDLE.1 as i32 - (by + oy))
}
fn monster_unit(d: &Data, id: i32) -> Unit {
    let g = |c: &str| d.i("monster", id, c);
    let attrs = d.attributes(g("resistance_attribute"));
    Unit {
        monster: id,
        name: d.msg(d.s("monster", id, "mes_id_name")).to_string(),
        hp: g("hp"),
        mhp: g("hp"),
        mp: g("mp"),
        lv: g("lv"),
        st: Stats { atk: g("attack"), acc: g("accuracy_rate"), hits: g("attack_count").max(1), def: g("defense"), eva: g("evasion_rate"), meva: g("magic_evasion_rate"), crit: g("critical_rate") },
        six: Six { vig: 0, bp: g("attack"), mag: g("ability_attack"), mdef: g("ability_defense"), eva: g("evasion_rate"), hit: g("accuracy_rate"), ..Six::default() },
        int: g("intelligence"),
        luck: g("luck"),
        agi: g("agility"),
        resist: attrs.iter().filter(|a| a.1 == 2).map(|a| a.0).collect(),
        weak: attrs.iter().filter(|a| a.1 == 1).map(|a| a.0).collect(),
        null: attrs.iter().filter(|a| a.1 == 3).map(|a| a.0).collect(),
        absorb: attrs.iter().filter(|a| a.1 == 4).map(|a| a.0).collect(),
        safe: d.cond_group(g("resistance_condition")),
        species: d.species(g("species")),
        adds: g("attack_plus"),
        adds_el: d.attributes(g("attack_attribute")).first().map_or(0, |a| a.0),
        // What it is born with: FFI names the condition, the others a group.
        cond: match g("initial_condition") {
            0 => vec![],
            c if d.game == 1 => vec![(c, 0)],
            c => d.cond_group(c).into_iter().map(|k| (k, 0)).collect(),
        },
        boss: g("boss") != 0,
        big_death: g("disappear_type_id") > 1,
        ends: false,
        fade: 1.0,
        armed: true,
        ..Unit::default()
    }
}
fn hero_unit(d: &Data, c: &Char, i: usize) -> Unit {
    let mut u = Unit {
        hero: Some(i),
        name: c.name.clone(),
        hp: c.hp,
        mhp: c.mhp,
        lv: c.lv,
        st: c.stats(d),
        int: c.int,
        luck: c.luck,
        agi: c.agi,
        cond: c.cond.iter().map(|&k| (k, 0)).collect(),
        resist: c.resists(d),
        weak: c.elements(d, 1),
        null: c.elements(d, 3),
        absorb: c.elements(d, 4),
        safe: c.resists_cond(d),
        pose: "Default_00",
        fade: 1.0,
        ..Unit::default()
    };
    if let Kind::Weapon(w) = d.kind(c.gear[0]) {
        u.hit_weak = d.attributes(d.i("weapon", w, "weak_attribute")).iter().map(|a| a.0).collect();
        u.hit_species = d.species(d.i("weapon", w, "effective_species"));
        u.armed = true;
    }
    if d.game == 5 {
        // FFV: the weapon's attack and hit rate, strength, magic, and the
        // armour's defences (docs/ff5/BATTLE.md, formulas).
        use crate::jobs::sup;
        let mut six = Six { vig: c.str_, mag: c.magic, eva: c.eva, bp: 0, hit: 100, mdef: 0, back: c.back, ..Six::default() };
        let (mut def, mut weapons, mut shield) = (0, 0, false);
        for g in c.gear {
            match d.kind(g) {
                Kind::Weapon(w) => {
                    weapons += 1;
                    if weapons == 2 {
                        six.bp2 = d.i("weapon", w, "attack");
                        continue;
                    }
                    six.bp = d.i("weapon", w, "attack");
                    six.hit = d.i("weapon", w, "accuracy_rate").max(1);
                    six.reach = d.i("weapon", w, "back_flag") == 1;
                }
                Kind::Armor(a) => {
                    shield |= d.i("armor", a, "parts_group_id") == 2;
                    def += d.i("armor", a, "defense");
                    six.mdef += d.i("armor", a, "ability_defense");
                    six.eva += d.i("armor", a, "evasion_rate");
                }
                _ => {}
            }
        }
        // Bare hands: a monk's fists grow with level (Barehanded), anyone
        // else's do little (SNES rules, estimated).
        if weapons == 0 {
            six.bp = if c.has_support(d, sup::BAREHANDED) { c.lv * 2 + 3 } else { 1 };
            six.hit = 100;
        }
        // Two-Handed: one weapon, no shield, twice the power.
        six.grip = weapons == 1 && !shield && c.has_support(d, sup::TWO_HANDED);
        u.st.def = def;
        let hp_up = [(sup::HP30, 30), (sup::HP20, 20), (sup::HP10, 10)].iter().find(|(a, _)| c.has_support(d, *a)).map_or(0, |x| x.1);
        if hp_up > 0 {
            u.mhp = (u.mhp * (100 + hp_up) / 100).min(9999);
            u.hp = u.hp.min(u.mhp);
        }
        if c.has_support(d, sup::BERSERK) && !u.cond.iter().any(|x| x.0 == 18) {
            u.cond.push((18, 0));
        }
        u.six = six;
    }
    if d.game == 6 {
        // Battle power and hit rate from the weapon (bare hands: the
        // member's own), defences and evasion from the armour.
        let mut six = Six { vig: c.str_, mag: c.magic, eva: c.eva, bp: d.i("character_status", c.cid, "attack"), hit: 100, mdef: 0, ..Six::default() };
        let mut def = 0;
        let mut weapons = 0;
        for g in c.gear {
            match d.kind(g) {
                Kind::Weapon(w) => {
                    weapons += 1;
                    if weapons == 2 {
                        (six.bp2, six.arm2) = (d.i("weapon", w, "attack"), w);
                        continue;
                    }
                    (six.bp, six.arm) = (d.i("weapon", w, "attack"), w);
                    six.hit = d.i("weapon", w, "accuracy_rate").max(1);
                    six.reach = d.i("weapon", w, "back_flag") == 1;
                }
                Kind::Armor(a) => {
                    let own = d.i("armor", a, "defense");
                    let imps = IMP_ARMOR.contains(&a);
                    def += if imps { own.min(1) } else { own };
                    six.mdef += d.i("armor", a, "ability_defense");
                    six.imp_def += if imps { own } else { own.min(1) };
                    six.eva += d.i("armor", a, "evasion_rate");
                }
                _ => {}
            }
        }
        u.st.def = def;
        // Relics (rules::relic; the amounts follow the SNES game, estimated).
        use crate::rules::relic::*;
        let earrings = c.wears(d, EARRING) as i32;
        six.mag_up = earrings * 25 + c.wears(d, HEROS_RING) as i32 * 25;
        six.phys_up = i32::from(c.wears(d, GIGAS_GLOVE) + c.wears(d, HEROS_RING) > 0) * 25;
        six.genji = c.relic_fn(d, GENJI_GLOVE);
        if c.wears(d, HYPER_WRIST) > 0 {
            six.vig = six.vig * 3 / 2;
        }
        six.four = c.relic_fn(d, MASTERS_SCROLL);
        six.grip = c.relic_fn(d, GAUNTLET) && weapons == 1 && c.gear[1] == 0;
        six.sure = c.wears(d, SNIPER_EYE) > 0;
        six.back = c.back;
        u.six = six;
        // Umaro's own mind (59).
        for k in d.cond_group(d.i("character_status", c.cid, "initial_condition_group")) {
            if matches!(k, OWN_WAY | DOG) {
                u.cond.push((k, 0));
            }
        }
        if u.has(TRANCE_LASTING) {
            u.cond.push((TRANCE, 0));
        }
    }
    // Lasting conditions worn gear puts on (`wear_condition_group_id`:
    // FFVI's Protect Ring and Angel Wings' Float, FFV's Hermes' Sandals'
    // Haste, Reflect Ring, Cursed Ring's Doom …).
    if matches!(d.game, 5 | 6) {
        for &g in &c.gear {
            if let Kind::Armor(a) = d.kind(g) {
                for k in d.cond_group(d.i("armor", a, "wear_condition_group_id")) {
                    if !u.has(k) {
                        u.cond.push((k, 0));
                    }
                }
            }
        }
        // (Doom from a ring comes once.)
        u.worn = u.cond.iter().map(|k| k.0).filter(|&k| k != DOOM[usize::from(d.game == 5)] && (k == TRANCE_LASTING || !c.cond.contains(&k))).collect();
    }
    u
}

impl Game {
    /// A whole fight, from the first flash to the spoils.
    /// `boss`: opens the way the story's great fights do.
    pub fn fight(&mut self, party: i32, bg: i32, scripted: bool, boss: bool) -> Outcome {
        let m = self.mixer();
        if self.d.game == 6 {
            self.met(party);
        }
        let mut b = Battle::new(self, party, bg);
        b.flags = self.d.battle_flags(party);
        let bgm = self.d.i("monster_party", party, "battle_bgm_asset_id");
        let bgm = if bgm > 0 { bgm } else if self.d.game == 1 { 77 } else { 0 };
        // Without a tune of its own the fight keeps whatever is playing.
        b.keep_music = bgm == 0 && m.lock().unwrap().music_id != 0;
        if std::env::var_os("FF1_TRACE").is_some() {
            eprintln!("fight {party}: tune {bgm}, playing {}, keeps it {}", m.lock().unwrap().music_id, b.keep_music);
        }
        if !b.keep_music {
            m.lock().unwrap().push();
        }
        self.se(13);
        if self.d.game == 6 {
            b.side_start(self);
        }
        if self.d.game == 6 {
            b.six_line_up(self, scripted);
            b.story.home = b.units.iter().map(|u| (u.x, u.y)).collect();
        }
        b.open(self, bgm, boss);
        let no_escape = self.d.i("monster_party", party, "not_escape") != 0;
        let out = match (b.flags.contains(&AUTO) && self.d.game != 6).then(|| b.event_code(self, party)).flatten() {
            Some(code) => b.run_event(self, &code).unwrap_or_else(|| b.run(self, no_escape, scripted)),
            None => b.run(self, no_escape, scripted),
        };
        // Back to the party's own records, but for a story fight that leaves
        // no trace and whoever only came for the fight.
        let own = self.s.party.len() - b.story.guests.len();
        b.keep(self);
        let guests = self.s.party.split_off(own);
        for (cid, way) in b.story.leaves.iter().map(|&c| (c, "離脱")).chain(b.story.joins.iter().map(|&c| (c, "加入"))) {
            let who = if cid == 4 { "シャドウ" } else { "ガウ" };
            self.call(&format!("メンバー{way}：{who}"));
        }
        if !b.story.joins.is_empty() {
            let prey = std::mem::take(&mut b.story.prey);
            let d = &self.d;
            self.s.learn_rages(d, &prey);
        }
        if out == Outcome::Lost && !self.may_lose && !b.flags.contains(&1) && !b.flags.contains(&23) {
            // The end of the game still shows them.
            self.s.party.extend(guests);
        }
        if out == Outcome::Lost && (b.flags.contains(&1) || b.flags.contains(&23)) {
            // A fight the story means to be lost: everyone gets up and it goes on.
            // FFII's party wakes in Altair fully healed (original, after the
            // Black Knights).
            let full = self.d.game == 2;
            for c in &mut self.s.party {
                c.cond.remove(&KO());
                c.hp = if full { c.mhp } else { c.hp.max(1) };
                if full {
                    c.mp = c.mmp;
                    c.cond.clear();
                }
            }
            b.leave(self);
            if !b.keep_music {
                let back = m.lock().unwrap().pop();
                if !back {
                    m.lock().unwrap().stop_music(0.0);
                }
            }
            return Outcome::Fled;
        }
        if out == Outcome::Lost && !self.may_lose {
            self.game_over(&mut b);
            return out;
        }
        b.leave(self);
        if !b.keep_music {
            let back = m.lock().unwrap().pop();
            if !back {
                m.lock().unwrap().stop_music(0.0);
            }
        }
        out
    }
    fn game_over(&mut self, b: &mut Battle) {
        match self.d.bgm_constant("BGM_BATTLE_LOSE") {
            0 => self.mixer().lock().unwrap().stop_music(0.5),
            n => self.music(n),
        }
        b.banner = self.d.sys(22).to_string();
        crate::defeat::told(self, &mut |g| b.draw(g));
        self.lost = true;
        self.mixer().lock().unwrap().stop_music(0.5);
        self.f = Default::default();
    }
}

/// Battle flags (`BattleFlagType`, numbered from 1 in the game's order).
const AUTO: i32 = 2;
const NO_RESULT: i32 = 3;
const NO_FANFARE: i32 = 4;
const NO_FANFARE_NO_RESULT: i32 = 10;

/// `Act::Cast` level for a spell paid with MP rather than a charge.
const MP_CAST: i32 = -2;
/// FFVI: a command's own technique, free (Bushido, Blitz, Dance, Rage, Pray).
const CMD_CAST: i32 = -5;
/// A monster's picture.
/// A character's battle picture turned to face the party.
fn facing_foe(s: &crate::map::Sheet) -> Option<Img> {
    let &(x, y, w, h) = s.rects.get("Default_00")?;
    let mut im = Img::new(w, h);
    for q in 0..h {
        for p in 0..w {
            im.px[(q * w + p) as usize] = s.img.px[((y + q) * s.img.w + x + w - 1 - p) as usize];
        }
    }
    Some(im)
}
pub fn monster_picture(d: &crate::data::Data, id: i32) -> Option<Img> {
    let a = d.i("monster", id, "monster_asset_id");
    Img::load(&d.root.join("monster").join(format!("{}_{}.png", d.s("monster_asset", a, "group_name"), d.s("monster_asset", a, "asset_name"))))
}
/// FFVI: seconds for Cyan's gauge to climb a level (estimated).
const BUSHIDO_STEP: f32 = 0.5;
/// `Act::Cast` level for FFVI's Magitek: free, and not stopped by silence.
const TEK_CAST: i32 = -3;
/// FFVI's Magitek (ability group 7): the first three beams and Healing
/// Force for anyone in the armour, all eight for Terra (the original's menu
/// for Wedge in the Narshe mines: Fire, Thunder and Ice Beam, Healing Force).
const TEK_ALL: [i32; 8] = [218, 219, 220, 221, 222, 223, 224, 225];
const TEK_SOME: [i32; 4] = [218, 219, 220, 222];

/// The windows along the bottom: commands, enemies and party.
const WIN_Y: i32 = 368;
const FOES_X: i32 = 126;
const PARTY_X: i32 = 290;

/// One member's HP, MP and time gauge in the party's window (FFV, FFVI).
fn atb_row(g: &mut Game, k: usize, yy: i32, (hp, mhp, c): (i32, i32, u32), full: f32) {
    // FFVI (the original, Figaro's desert): name, HP / max, MP,
    // then the time gauge, silver while filling and gold when full.
    // Four figures (9999) move the slash and the HP left.
    let max = mhp.to_string();
    let slash = (PARTY_X + 154).min(PARTY_X + 204 - gfx::text_w(&max) - gfx::text_w("/") - 1);
    g.hi.text_r(slash - 4, yy, &hp.to_string(), c);
    g.hi.text(slash, yy, "/", WHITE);
    g.hi.text_r(PARTY_X + 204, yy, &max, WHITE);
    // Only those with Magic among their commands show MP (the
    // original: Terra's, not Locke's).
    let casts = |ch: &crate::rules::Char| (1..=6).any(|n| matches!(g.d.i("character_status", ch.cid, &format!("command_id{n}")), 7 | 31));
    if let Some(ch) = g.s.party.get(k).filter(|ch| ch.mmp > 0 && casts(ch)) {
        g.hi.text_r(PARTY_X + 250, yy, &ch.mp.to_string(), WHITE);
    }
    let (gx, gy, gw, gh) = (PARTY_X + 262, yy + 1, 72, 14);
    if let Some(f) = g.art("ui_common_atbgauge01", gw, gh) {
        g.hi.blit(&f, gx, gy);
    }
    let (fw, fh) = (gw - 8, gh - 8);
    let pic = if full >= 1.0 { "ui_common_atbgauge03" } else { "ui_common_atbgauge02" };
    if let Some(p) = g.art(pic, fw, fh) {
        let w = (fw as f32 * full.clamp(0.0, 1.0)).round() as i32;
        if w > 0 {
            g.hi.part(&p, 0, 0, w, fh, gx + 4, gy + 4, O);
        }
    }
}
/// The battle windows over a scene of the field: FFVI's frozen esper, which
/// strikes the three soldiers there (`BattleDummyUIManager`: monster 277 and
/// the party as it stands; the empty gauges are estimated).
pub fn windows_only(g: &mut Game) {
    g.hi.window(FOES_X, WIN_Y, 162, 108);
    g.hi.window(PARTY_X, WIN_Y, 346, 108);
    let n = crate::data::strip(g.d.msg(g.d.s("monster", 277, "mes_id_name")));
    let n = g.fit(&n, 120);
    g.hi.text(FOES_X + 14, WIN_Y + 13, &n, WHITE);
    for k in 0..g.s.party.len().min(4) {
        let yy = WIN_Y + 13 + k as i32 * 22;
        let (name, hp, mhp) = (g.s.party[k].name.clone(), g.s.party[k].hp, g.s.party[k].mhp);
        g.hi.text(PARTY_X + 14, yy, &name, WHITE);
        atb_row(g, k, yy, (hp, mhp, WHITE), 0.0);
    }
}
impl Battle {
    /// The fight's marks on the party's own records.
    fn keep(&self, g: &mut Game) {
        let own = g.s.party.len() - self.story.guests.len();
        let keep = if self.story.forced == 2 { 0 } else { own };
        for u in &self.units {
            if let Some(i) = u.hero.filter(|&i| i < keep) {
                let c = &mut g.s.party[i];
                c.hp = u.hp.clamp(0, c.mhp);
                // What a scene laid on them stays until a scene lifts it.
                let told: Vec<i32> = c.cond.iter().copied().filter(|&k| SCENE_GIVEN.contains(&g.d.i("condition", k, "condition_type"))).collect();
                c.cond = u.cond.iter().map(|k| k.0).filter(|k| [KO(), SILENCE(), DARK(), POISON(), STONE()].contains(k)).filter(|&k| k != SILENCE() && k != DARK()).collect();
                if g.d.game == 6 {
                    // (`condition.until_type` 3 of the common ones)
                    c.cond.extend(u.cond.iter().map(|k| k.0).filter(|&k| matches!(k, 9 | IMP | 15 | 17) && !u.worn.contains(&k)));
                }
                c.cond.extend(told);
                if c.hp == 0 && !c.cond.contains(&STONE()) {
                    c.cond.insert(KO());
                }
            }
        }
    }
    pub fn new(g: &mut Game, party: i32, bg: i32) -> Battle {
        let d = &g.d;
        let mut units: Vec<Unit> = Vec::new();
        let mut pics: Vec<Img> = Vec::new();
        let mut seen: HashMap<i32, usize> = HashMap::new();
        let mut columns: Vec<Vec<usize>> = vec![Vec::new(); 3];
        for slot in 1..=9 {
            let id = d.i("monster_party", party, &format!("monster{slot}"));
            if id == 0 {
                continue;
            }
            let mut u = monster_unit(d, id);
            // Some foes are people: their picture is a character's.
            let man = d.misc_rows("animation_enemy_params").find(|r| r["monster_id"].as_i64() == Some(id as i64)).map(|r| (r["character_status_id"].as_i64().unwrap_or(0) as i32, r["character_status_job_id"].as_i64().unwrap_or(0) as i32));
            if let Some(im) = man.filter(|_| !seen.contains_key(&id)).and_then(|(c, job)| d.char_asset(c, job)).and_then(|a| g.sheets.get(d.s("character_asset", a, "asset_name"))).and_then(|s| facing_foe(&s)) {
                pics.push(im);
                seen.insert(id, pics.len() - 1);
            }
            let pic = *seen.entry(id).or_insert_with(|| {
                pics.push(monster_picture(d, id).unwrap_or_else(|| Img::new(32, 32)));
                pics.len() - 1
            });
            u.sprite = pic;
            u.place = slot - 1;
            (u.w, u.h) = (pics[pic].w, pics[pic].h);
            columns[(slot as usize - 1) / 3].push(units.len());
            units.push(u);
        }
        // The last three places stand at the left, the first three nearest the
        // party; each row a little further left.  Measured on the wolves of the
        // reference pictures; the columns further in follow the same spacing.
        let mut left = 0;
        let filled = columns.iter().filter(|c| !c.is_empty()).count();
        for c in columns.iter().rev().filter(|c| !c.is_empty()) {
            let wide = c.iter().map(|&i| units[i].w).max().unwrap_or(32);
            let mid = if left > 0 { left + wide / 2 } else if filled == 1 { 73.max(wide / 2 + 24) } else { 56.max(wide / 2 + 22) };
            let tall = c.iter().map(|&i| units[i].h).max().unwrap_or(32);
            for (k, &i) in c.iter().enumerate() {
                let row = if c.len() == 1 { 1 } else { units[i].place % 3 };
                units[i].x = mid - row * 8;
                units[i].y = [68, 107, 146][row as usize].max(units[i].h + 14);
                if tall > 52 && c.len() > 1 {
                    // Bigger beasts share the height evenly.
                    units[i].y = 172 - (c.len() - 1 - k) as i32 * (150 - tall).clamp(20, 90) / (c.len() - 1) as i32;
                }
            }
            left = mid + wide / 2 + 14;
        }
        // Squeeze very wide groups onto the small screen.
        let right = units.iter().map(|u| u.x + u.w / 2).max().unwrap_or(0);
        if right > 218 && d.game != 6 {
            let from = units.iter().map(|u| u.x - u.w / 2).min().unwrap_or(0);
            let f = 214.0 / (right - from) as f32;
            for u in &mut units {
                u.x = 4 + u.w / 2 + ((u.x - u.w / 2 - from) as f32 * f) as i32;
            }
        }
        if d.game == 6 {
            // FFVI places each monster from its party's own numbers: one of
            // nine places, plus that monster's offset (x right, y up). The
            // places form three columns 35 dots apart going left from 40
            // dots left of the middle, rows 35 dots apart, each row 8 dots
            // further left than the one above (fitted exactly to the
            // original's anim logs of Narshe's guards and Silver Lobos:
            // places 2, 4, 5 and 9). The spot is the picture's foot, in the
            // original's battle measure (0,0 the middle, our 160,116).
            for u in units.iter_mut() {
                (u.x, u.y) = foe_spot(d, party, u.place as i32 + 1);
            }
        }
        let mut sheets = Vec::new();
        for (i, c) in g.s.party.iter().enumerate() {
            let mut u = hero_unit(d, c, i);
            if d.game == 6 {
                // The original's places (anim logs at Narshe: feet at 82,16,
                // 92,-3, 102,-22 and on, 10 right and 19 down each); the back
                // row a step further from the foes.
                u.x = 242 + i as i32 * 10 + if c.back { 11 } else { 0 };
                u.y = 100 + i as i32 * 19;
            } else {
                u.x = 246 + i as i32 * 8;
                u.y = 86 + i as i32 * 24;
            }
            (u.w, u.h) = (24, 30);
            units.push(u);
        }
        for c in &g.s.party {
            let mut n = g.d.char_asset(c.cid, c.job).map_or(String::new(), |i| g.d.s("character_asset", i, "asset_name").to_string());
            if let Some(p) = g.disguise(c.cid) {
                n = format!("bc_{p}");
            }
            sheets.push(g.sheets.get(&n));
        }
        let bg = if bg > 0 { bg } else { g.d.i("monster_party", party, "battle_background_asset_id").max(1) };
        let name = g.d.s("battle_background_asset", bg, "asset_name").to_string();
        let backdrop = Img::load(&g.d.root.join("monster").join(format!("{name}.png")));
        let n = g.s.party.len();
        g.expect_effects(&units);
        let shadows = pics.iter().map(ground_shadow).collect();
        // Gau among the foes goes by the name he was given.
        for u in units.iter_mut().filter(|u| u.name.contains('(')) {
            u.name = g.fill_text(&u.name);
        }
        Battle {
            units,
            backdrop,
            ground: (bg, bg),
            danced: vec![],
            drew_blow: false,
            flowing: false,
            paused: false,
            resume: None,
            due_at: f32::MAX,
            owed: 0.0,
            listed: 0.0,
            busy: vec![],
            waits: vec![],
            won: None,
            shadows,
            pics,
            sheets,
            // The machine's battle picture: the original names none in its
            // tables (bc_ff6_p022 is the only armour among the battle sheets).
            mech: if g.d.game == 6 && g.s.armor > 0 { g.sheets.get("bc_ff6_p022") } else { None },
            aim: None,
            walked: Vec::new(),
            pops: vec![],
            digits: Digits::load(&g.d.root),
            show: None,
            echoes: vec![],
            marks: vec![],
            scene: fx::Scene::default(),
            sheet: vec![],
            banner: String::new(),
            flash: 0.0,
            zoom: 1.0,
            weapon: None,
            arms: vec![],
            blow: (0, 1),
            active: None,
            last: vec![Act::Nothing; n],
            mem: vec![0; n],
            spoils: false,
            plain: false,
            landed: false,
            prizes: vec![],
            last_hero: None,
            screen: "battle",
            formation: party,
            summoned: Vec::new(),
            clock: 0.0,
            desperate: false,
            cast_at: Vec::new(),
            trance: 0.0,
            rings: Vec::new(),
            forms: if g.d.game == 6 { [g.sheets.get("bc_ff6_p001_tr"), g.sheets.get("bc_ff6_p016")] } else { [None, None] },
            dog: None,
            opening: 1,
            side: Vec::new(),
            side_pc: 0,
            side_vars: [0; 16],
            side_calls: Vec::new(),
            hide_ui: false,
            story: Default::default(),
            extra: Default::default(),
            twin: Vec::new(),
            golem: 0,
            six_game: g.d.game == 6,
            passed: 0.0,
            warded: Vec::new(),
            auto: Vec::new(),
            flags: Vec::new(),
            keep_music: false,
            death_at: (-1.0, 0),
            said: vec![String::new(); n],
            shared: false,
            struck: None,
            round: 0,
            speed: 1.0,
            veil: None,
            back: (1.0, 1.0),
            atb: Vec::new(),
        }
    }
    pub fn heroes(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.units.len()).filter(|&i| self.units[i].hero.is_some())
    }
    pub fn foes(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.units.len()).filter(|&i| self.units[i].hero.is_none())
    }
    pub fn foes_up(&self) -> Vec<usize> {
        self.foes().filter(|&i| self.units[i].up() && !self.units[i].hidden).collect()
    }
    /// The foes that can be picked: not Vargas behind his bears (condition
    /// 76, NotTargeting) while anyone else stands.
    pub fn foes_open(&self) -> Vec<usize> {
        let up = self.foes_up();
        let open: Vec<usize> = up.iter().copied().filter(|&i| !self.six_game || !self.units[i].has(76)).collect();
        if open.is_empty() || self.atb.is_empty() { up } else { open }
    }
    pub fn heroes_up(&self) -> Vec<usize> {
        self.heroes().filter(|&i| self.units[i].up()).collect()
    }
    fn hero_at(&self, i: usize) -> usize {
        self.heroes().nth(i).unwrap()
    }

    // ---- picture --------------------------------------------------------
    pub fn draw(&mut self, g: &mut Game) {
        g.screen = self.screen;
        self.six_fill(g);
        g.probe.insert("foe_hp", self.foes().map(|i| self.units[i].hp.max(0)).sum());
        let lo = &mut g.lo;
        // Everyone stands in the middle 320 columns; on a wider screen only
        // the backdrop reaches the sides.
        lo.ox = 0;
        lo.clear(0xff000000);
        if let Some(b) = &self.backdrop {
            // The painted part sits inside a black rim; show its middle, down
            // to the very bottom where the windows leave gaps.
            let w = lo.w.min(b.w - 40);
            let h = 232.min(b.h - 24);
            let x = (lo.w - w) / 2;
            // A tall one (the last fight's tower) begins at its foot and is
            // climbed by the battle script: its own rows, no rim. The
            // original's screen starts 8 rows below ours.
            if b.h > 300 {
                let top = *self.story.view.get_or_insert((b.h - 216) as f32) as i32 - 8;
                let jolt = if self.story.trembles { ((g.time * 30.0) as i32 * 7919 % 5) - 2 } else { 0 };
                let rows = lo.h.min(b.h - top);
                lo.part(b, (b.w - w) / 2, top, w, rows, x + jolt, 0, O);
                for k in rows..lo.h {
                    lo.part(b, (b.w - w) / 2, 2 * b.h - 1 - top - k, w, 1, x + jolt, k, O);
                }
            } else {
            lo.part(b, (b.w - w) / 2, 12, w, h, x, 0, O);
            // The last rows are mirrored to reach the edge of a 4:3 screen.
            for k in 0..lo.h - h {
                lo.part(b, (b.w - w) / 2, 12 + h - 1 - k, w, 1, x, h + k, O);
            }
            }
        }
        let (size, clear) = self.back;
        if size > 1.0 || clear < 1.0 {
            let all = lo.clone();
            let (w, h) = ((all.w as f32 / size) as i32, (all.h as f32 / size) as i32);
            lo.clear(0xff000000);
            if clear > 0.0 {
                lo.stretch(&all, (all.w - w) / 2, (all.h - h) / 2, w, h, 0, 0, all.w, all.h, Opt { alpha: (clear.min(1.0) * 256.0) as u32, ..O });
            }
        }
        lo.ox = (lo.w - 320).max(0) / 2;
        self.play_effects(g);
        let rest: Vec<&'static str> = (0..self.units.len()).map(|i| self.six_rest(g, i)).collect();
        let cheer = self.six_cheer(g);
        let lo = &mut g.lo;
        for d in self.show.iter().chain(self.story.plays.iter().filter_map(|p| p.show.as_ref())).map(|s| s.backdrop()).chain(self.story.dim) {
            fx_paint::dye(&mut lo.px, &d);
        }
        // Two of an effect's layers lie behind everyone.
        for layer in [4, 2] {
            Self::paint_layer(self.show.as_ref(), &mut self.scene, &mut self.sheet, layer, lo);
        }
        let mut order: Vec<usize> = (0..self.units.len()).collect();
        order.sort_by_key(|&i| self.units[i].y);
        for i in order {
            let dye = self.show.as_ref().map(|s| s.dye(i)).into_iter().chain(self.story.plays.iter().filter_map(|p| p.show.as_ref()).map(|s| s.dye(i))).chain(self.marks.iter().filter(|m| m.0 == i).map(|m| m.2.dye(i))).find(|d| *d != fx::PLAIN);
            let above = self.story.above as i32;
            let shows = || self.show.iter().chain(self.story.plays.iter().filter_map(|p| p.show.as_ref()));
            let melt = shows().find_map(|s| s.melt(i));
            let sway = shows().map(|s| s.sway(i)).find(|w| *w != (0.0, 0.0)).unwrap_or_default();
            let clear = self.story.party.map_or(1.0, |p| p.0);
            let u = &mut self.units[i];
            if u.away || u.hero.is_some() && clear <= 0.0 {
                continue;
            }
            if self.six_game && (self.mech.is_none() || u.hero.is_none()) {
                // (its fighters don't flicker when they are hit)
                u.blink = 0.0;
            }
            if u.blink > 0.0 {
                u.blink -= g.dt * self.speed;
            }
            let flicker = u.up() && u.blink > 0.0 && (u.blink * 24.0) as i32 % 2 == 0;
            if u.hero.is_none() {
                let to = if u.up() && !u.hidden { 1.0 } else { 0.0 };
                if !u.ends {
                    u.fade += (to - u.fade).clamp(-g.dt * 2.5 * self.speed, g.dt * 2.5);
                }
                if u.fade <= 0.0 || flicker {
                    continue;
                }
                let p = &self.pics[u.sprite];
                let x = u.x - p.w / 2 + u.shift as i32;
                // Nothing under one that hangs in the air (Kefka at the last).
                if u.rises.is_none() && !u.ends && !(g.d.game == 6 && u.monster == KEFKA) {
                    let (sh, foot) = &self.shadows[u.sprite];
                    lo.part(sh, 0, 0, sh.w, sh.h, x + SHADOW_SHIFT, u.y - p.h + foot, Opt { flip: u.turn, alpha: (u.fade.clamp(0.0, 1.0) * 256.0) as u32, ..O });
                }
                if u.glow > 0.0 {
                    u.glow -= g.dt * self.speed / 1.5;
                }
                // Lit for the first half of every flash.
                let dye = if u.glow > 0.0 && (u.glow / FLASH_SECS).fract() > 0.5 {
                    Some(fx::ACTING)
                } else if u.fade < 1.0 && !u.ends {
                    Some(fx::FALLING)
                } else {
                    dye
                };
                if let Some(t) = u.rises {
                    // Out of the dark, the taller the slower.
                    let k = (0.15 + 0.85 * t * 128.0 / p.h.max(1) as f32).min(1.0);
                    let dark = p.dyed(0, 0, p.w, p.h, &fx::Dye { mul: [k, k, k, 1.0], ..fx::PLAIN });
                    lo.part(&dark, 0, 0, p.w, p.h, x, u.y - p.h, Opt { flip: u.turn, alpha: (t.min(1.0) * 256.0) as u32, ..O });
                    continue;
                }
                let mut dyed = dye.or(melt.as_ref().map(|_| fx::PLAIN)).map(|d| p.dyed(0, 0, p.w, p.h, &d));
                if let (Some(im), Some((by, left))) = (dyed.as_mut(), &melt) {
                    fx_paint::melt(im, by, *left);
                } else if let Some(im) = dyed.as_mut().filter(|_| u.fade < 1.0) {
                    fx_paint::crumble(im, u.fade * 1.15);
                }
                let hollow = u.ghost.then(|| six_states::outline(dyed.as_ref().unwrap_or(p)));
                lo.part(hollow.as_ref().or(dyed.as_ref()).unwrap_or(p), 0, 0, p.w, p.h, x + sway.0.round() as i32, u.y - p.h - above - sway.1.round() as i32, Opt { flip: u.turn, ..O });
                crate::trace::body("foe", i, &u.name, (x, u.y - p.h, p.w, p.h), u.fade, false);
            } else if let Some(s) = form(&self.forms, u).or(self.sheets.get(u.hero.unwrap()).and_then(|s| s.as_ref())) {
                let pose = if self.story.staged {
                    u.pose
                } else if u.has(KO()) || u.hp == 0 {
                    "Down_00"
                } else if u.blink > 0.0 {
                    "Damage_00"
                } else if u.pose == "Win_00" && cheer.is_some() {
                    cheer.unwrap_or(u.pose)
                } else if u.pose != "Default_00" {
                    u.pose
                } else if u.has(STONE()) || u.has(SLEEP()) || u.has(PARALYSIS()) || u.has(POISON()) || u.hp * 4 <= u.mhp {
                    "Dying_00"
                } else if u.defending {
                    "Ready_00"
                } else if self.story.runs {
                    // Running from the Phantom Train all the while.
                    ["WalkL_00", "WalkL_01", "WalkL_00", "WalkL_02"][(g.frame / 8 % 4) as usize]
                } else if self.six_game && self.mech.is_none() {
                    rest[i]
                } else {
                    "Default_00"
                };
                // In the armour the machine is drawn first and the rider over
                // it, only its top 24 rows, their foot 24 dots above the
                // machine's (anim logs of the original at Narshe: the rider's
                // picture is shifted a quarter down in its frame and cut off;
                // Idle_00 standing, its walking pictures while the machine
                // walks; the machine WalkL_01 standing).
                let walking = pose.starts_with("WalkL_");
                let pose = match &self.mech {
                    Some(_) if u.has(KO()) || u.hp == 0 => if s.rects.contains_key("RideL_01") { "RideL_01" } else { "Dying_00" },
                    Some(_) if walking => pose,
                    Some(_) if s.rects.contains_key("Idle_00") && matches!(pose, "Default_00" | "Dying_00" | "Ready_00") => "Idle_00",
                    _ => pose,
                };
                if let Some(&(sx, sy, w, h)) = s.rects.get(pose).or_else(|| s.rects.get("Default_00")) {
                    let x = u.x - w / 2 + u.shift as i32;
                    let o = Opt { flip: self.story.turned && matches!(pose, "Default_00" | "Idle_00") || u.flip != u.turn, alpha: (clear * if u.ghost { 90.0 } else { 256.0 }) as u32, ..O };
                    if let Some(m) = &self.mech {
                        let k = if walking && m.rects.contains_key(pose) { pose } else { "WalkL_01" };
                        if let Some(&(mx, my, mw, mh)) = m.rects.get(k) {
                            let x = u.x - mw / 2 + u.shift as i32;
                            match dye {
                                Some(d) => lo.part(&m.img.dyed(mx, my, mw, mh, &d), 0, 0, mw, mh, x, u.y - mh, o),
                                None => lo.part(&m.img, mx, my, mw, mh, x, u.y - mh, o),
                            }
                            crate::trace::body("armor", i, k, (x, u.y - mh, mw, mh), 1.0, false);
                        }
                        let rows = (h - 8).max(0);
                        let top = u.y - 24 - rows;
                        match dye {
                            Some(d) => lo.part(&s.img.dyed(sx, sy, w, rows, &d), 0, 0, w, rows, x, top, o),
                            None => lo.part(&s.img, sx, sy, w, rows, x, top, o),
                        }
                        crate::trace::body("rider", i, pose, (x, top, w, rows), 1.0, false);
                    } else {
                        if clear >= 1.0 {
                            lo.fill(x + 8, u.y - 3, 16, 3, 0x50000000);
                        }
                        match dye {
                            Some(d) => lo.part(&s.img.dyed(sx, sy, w, h, &d), 0, 0, w, h, x, u.y - h, o),
                            None => lo.part(&s.img, sx, sy, w, h, x, u.y - h, o),
                        }
                        crate::trace::body("hero", i, pose, (x, u.y - h, w, h), 1.0, false);
                    }
                    if let Some((who, ws, n)) = &self.weapon {
                        if *who == i {
                            let k = format!("Default_{n:02}");
                            if let Some(&(wx, wy, ww, wh)) = ws.rects.get(&k).or_else(|| ws.rects.get("Default_00")) {
                                // Every frame is held by its lowest dots, the grip,
                                // which stays in the hand while the blade swings over.
                                let solid = |px: i32, py: i32| ws.img.px[((wy + py) * ws.img.w + wx + px) as usize] >> 24 > 127;
                                let foot = (0..wh).rev().find(|&py| (0..ww).any(|px| solid(px, py))).unwrap_or(wh - 1);
                                let grip = (0..ww).find(|&px| solid(px, foot)).unwrap_or(0);
                                let (hand, y) = (u.x + u.shift as i32 - 8 * u.way() as i32, u.y - 11 - foot);
                                let x = if u.turn { hand - (ww - 1 - grip) } else { hand - grip };
                                lo.part(&ws.img, wx, wy, ww, wh, x, y, Opt { flip: u.turn, ..O });
                            }
                        }
                    }
                }
            }
        }
        for a in &self.arms {
            a.draw(&mut g.lo);
        }
        for m in &self.marks {
            Self::paint_layer(Some(&m.2), &mut self.scene, &mut self.sheet, 0, &mut g.lo);
        }
        // Layer 5: those layer-4 parts that cover their targets (fx::Cast::front).
        for layer in [5, 0, 1, 3] {
            Self::paint_layer(self.show.as_ref(), &mut self.scene, &mut self.sheet, layer, &mut g.lo);
            for e in self.echoes.iter().chain(self.story.plays.iter().filter_map(|p| p.show.as_ref())) {
                Self::paint_layer(Some(e), &mut self.scene, &mut self.sheet, layer, &mut g.lo);
            }
        }
        if let Some((x, y)) = self.show.as_ref().map(|s| s.shake()).filter(|s| *s != (0, 0)) {
            let was = g.lo.clone();
            g.lo.blit(&was, x, y);
        }
        let mut bare = false;
        if let Some((s, figure)) = &self.veil {
            s.scene(0, &mut self.scene);
            fx_paint::paint(&self.scene, &mut g.lo, None);
            if *figure && s.figure() {
                let mut lo = std::mem::take(&mut g.lo);
                g.draw_leader(&mut lo);
                g.lo = lo;
            }
            bare = s.cover() > 0.5;
        }
        g.lo.double_to(&mut g.hi);
        g.lo.ox = 0;
        if bare {
            return;
        }
        if let Some(a) = self.active {
            let u = &self.units[a];
            let (x, y) = ((u.x + u.shift as i32) * 2, (u.y - u.h) * 2 - 14 + ((g.time * 6.0).sin() * 2.0) as i32);
            g.hi.tri(x, y + 1, 11, 2, 0xff303840);
            g.hi.tri(x, y, 9, 2, WHITE);
        }
        if self.flash > 0.0 {
            self.flash -= g.dt * 5.0;
            g.hi.fade(0xffffffff, self.flash.clamp(0.0, 0.7));
        }
        let digits = &self.digits;
        for p in &mut self.pops {
            // Real seconds at the usual battle speed.
            p.t += g.dt * self.speed / 1.5;
            let number = digits.ready() && !p.text.is_empty() && p.text.bytes().all(|b| b.is_ascii_digit());
            if number {
                // Each digit starts its hop a moment after the one to its left.
                let w = digits.width(&p.text);
                let t = p.t;
                digits.draw(&mut g.hi, &p.text, p.x * 2 - w / 2, p.y * 2 - 8, p.color == GREEN, &|k| (hop(t - DIGIT_LAG * k as f32) * 2.0).round() as i32);
            } else {
                let up = ((p.t * 7.5).min(1.0) * std::f32::consts::PI).sin() * 16.0;
                g.hi.text_c(p.x * 2, p.y * 2 - 7 - up as i32, &p.text, p.color);
            }
        }
        self.pops.retain(|p| p.t < POP_SECS);
        // Doom's count over the head.
        for u in self.units.iter().filter(|u| u.up() && !u.hidden) {
            if let Some(n) = u.clock.doom {
                g.hi.text_c(u.x * 2, (u.y - u.h.max(24)) * 2 - 16, &n.to_string(), WHITE);
            }
        }
        if let Some((i, n)) = self.struck {
            let u = &self.units[i];
            let n = n.to_string();
            // Above where the damage will show, a little toward the middle.
            let toward = if u.hero.is_some() { -16 } else { 16 };
            let (x, y) = (u.x * 2 + toward, (u.y - u.h / 2) * 2 - 8 - 28);
            let word = if n == "1" { digits.hit.as_ref() } else { digits.hits.as_ref() };
            if let (true, Some(word)) = (digits.ready(), word) {
                let (ww, wh) = (Digits::size(word.w), Digits::size(word.h));
                let nw = digits.width(&n);
                let left = x - (nw + 2 + ww) / 2;
                digits.draw(&mut g.hi, &n, left, y, false, &|_| 0);
                g.hi.stretch(word, 0, 0, word.w, word.h, left + nw + 2, y + Digits::size(10) - wh - 2, ww, wh, O);
            } else {
                let t = g.d.sys(if n == "1" { 41 } else { 288 }).to_string();
                let w = gfx::text_w(&n);
                g.hi.text_on(x, y, &n, WHITE, 2, 0x01000000);
                g.hi.text_on(x + w + 6, y, &t, WHITE, 2, 0x01000000);
            }
        }
        if !self.banner.is_empty() {
            let w = gfx::text_w(&self.banner) + 60;
            g.hi.window((W - w) / 2, 8, w, 40);
            g.hi.text_c(W / 2, 21, &self.banner, WHITE);
        }
        // The scene's countdown, where the field shows it.
        if let Some((t, _)) = g.s.timer.as_ref().filter(|_| matches!(g.d.game, 5 | 6) && !g.s.timer_hidden) {
            let s = t.max(0.0) as i32;
            let txt = format!("{:02}:{:02}", s / 60, s % 60);
            g.hi.window(W - 120, 12, 108, 36);
            g.hi.text_c(W - 66, 22, &txt, WHITE);
        }
        self.panel(g);
        if self.story.shade.1 > 0.0 {
            g.hi.fade(0xff000000, self.story.shade.1);
        }
    }
    fn paint_layer(show: Option<&fx::Show>, scene: &mut fx::Scene, sheet: &mut Vec<u32>, layer: usize, lo: &mut Img) {
        let Some(s) = show.filter(|s| s.has(layer)) else { return };
        s.scene(layer, scene);
        fx_paint::paint(scene, lo, (layer > 0).then_some(sheet));
    }
    /// Moves the effects on and keeps the signs of lasting conditions in step
    /// with who has them.
    fn play_effects(&mut self, g: &mut Game) {
        // At the usual battle speed they run at the original's own pace.
        let dt = g.dt * if g.auto_battle { 2.0 } else { self.speed / 1.5 };
        // `frail` in a tour: any blow fells a monster, to get on with a scene.
        if g.probe.contains_key("frail") {
            for i in self.foes_up() {
                self.units[i].hp = self.units[i].hp.min(1);
            }
        }
        // `fell N`: the foe at place N falls (0: all of them).
        if let Some(n) = g.probe.remove("fell") {
            for i in self.foes().filter(|&i| n == 0 || self.units[i].place == n - 1).collect::<Vec<_>>() {
                if self.units[i].up() {
                    self.units[i].hp = 0;
                    self.units[i].cond = vec![(KO(), 0)];
                }
            }
        }
        // `undying`: the party's HP come back at once, to see a fight to its end.
        // (`undying 2`: the foes' as well, for what comes with time.)
        if let Some(n) = g.probe.get("undying").copied() {
            for u in self.units.iter_mut().filter(|u| u.hero.is_some() || n == 2 && u.hp > 0) {
                u.fell |= u.has(KO());
                u.cond.retain(|c| c.0 != KO() && c.0 != STONE());
                u.hp = u.mhp;
            }
        }
        // `foehp N`: the foes are down to N, to reach a boss's next stage.
        if let Some(n) = g.probe.remove("set_foe_hp") {
            for i in self.foes_up() {
                self.units[i].hp = self.units[i].hp.min(n);
            }
        }
        // The tour can ask for any effect, to look at it.
        if let Some(v) = g.probe.remove("show_fx") {
            let (id, how) = (v / 10, v % 10);
            let (heroes, foes) = (self.heroes_up(), self.foes_up());
            let (by, at) = match how {
                0 => (heroes[0], vec![foes[0]]),
                1 => (heroes[0], foes),
                2 => (foes[0], vec![heroes[0]]),
                3 => (heroes[0], vec![heroes[1]]),
                _ => (foes[0], heroes),
            };
            let spots: Vec<(usize, fx::Spot)> = at.iter().map(|&i| (i, self.spot(&g.d, i))).collect();
            self.show = g.effect(id).map(|e| fx::Show::new(e, (by, self.caster_spot(&g.d, by)), &spots, how == 2 || how == 4, 77));
        }
        g.probe.insert("fx_on", self.show.is_some() as i32);
        if self.show.as_mut().is_some_and(|s| !s.step(dt)) {
            self.show = None;
        }
        self.echoes.retain_mut(|s| s.step(dt));
        self.play_story(g.dt);
        if let Some(v) = g.probe.remove("mark") {
            self.units[(v / 1000) as usize].cond = vec![(v % 1000, 9)];
        }
        let mut want: Vec<(usize, i32)> = vec![];
        for (i, u) in self.units.iter().enumerate().filter(|(_, u)| u.up() || (u.hero.is_some() && u.has(STONE()))) {
            // One sign at a time, the one that came last.
            if let Some(id) = u.cond.iter().rev().map(|c| g.d.i("condition", c.0, "battle_effect_asset_id")).find(|id| *id > 0) {
                want.push((i, id));
            }
        }
        self.marks.retain(|m| want.contains(&(m.0, m.1)));
        for (i, id) in want {
            let spot = self.spot(&g.d, i);
            match self.marks.iter_mut().find(|m| m.0 == i) {
                Some(m) => {
                    m.2.move_to(spot);
                    m.2.step(dt);
                }
                None => {
                    if let Some(e) = g.effect(id) {
                        self.marks.push((i, id, fx::Show::new(e, (i, spot), &[(i, spot)], false, g.frame as u32 * 7 + i as u32)));
                    }
                }
            }
        }
    }
    /// Where someone stands, in the effects' own measure.
    fn spot(&self, d: &Data, i: usize) -> fx::Spot {
        let u = &self.units[i];
        let (mut face, mut mouth) = ([0.0; 2], [0.0; 2]);
        if u.hero.is_none() {
            let a = d.i("monster", u.monster, "monster_asset_id");
            let f = |k: &str| d.i("monster_asset", a, k) as f32;
            (face, mouth) = ([f("face_x_position") * u.way(), f("face_y_position")], [f("mouth_x_position") * u.way(), f("mouth_y_position")]);
        }
        // In Magitek armor the figure stands where its rider sits, 24 above
        // the machine's foot (the original's Slime at Ymir: its root, 6 up
        // from the spot, is 30 above the target machine's foot).
        let up = if u.hero.is_some() && self.mech.is_some() { RIDER_UP } else { 0.0 };
        fx::Spot { x: u.x as f32 + u.shift - fx::MIDDLE.0, y: fx::MIDDLE.1 - u.y as f32 + up, w: u.w as f32, h: u.h as f32, face, mouth }
    }
    /// The spot an effect starts from when this one does it.  In Magitek
    /// armor that is the machine's gun port, 14 dots above its foot: the
    /// beams start there (anim logs of the original at Narshe:
    /// EF_FF6_FireBeam_A00 at the machine's foot + (-11, +14)).  As a
    /// target the machine is met at its foot (Ymir's Slime in the original:
    /// its quad stands on the target machine's foot).
    fn caster_spot(&self, d: &Data, i: usize) -> fx::Spot {
        let mut s = self.spot(d, i);
        if self.units[i].hero.is_some() && self.mech.is_some() {
            s.y += 14.0 - RIDER_UP;
        }
        s
    }
    /// Names and health along the bottom.
    fn panel(&self, g: &mut Game) {
        if self.spoils || self.hide_ui {
            return;
        }
        g.hi.window(FOES_X, WIN_Y, 162, 108);
        g.hi.window(PARTY_X, WIN_Y, 346, 108);
        let row = |k: i32| WIN_Y + 13 + k * 22;
        // (by kind: the four Tentacles have a line each, tests/cases/ff6/open-pincer)
        let mut names: Vec<(i32, String, i32)> = Vec::new();
        for i in self.foes_up() {
            match names.iter_mut().find(|n| n.0 == self.units[i].monster) {
                Some(n) => n.2 += 1,
                None => names.push((self.units[i].monster, self.units[i].name.clone(), 1)),
            }
        }
        for (k, (_, n, c)) in names.iter().take(4).enumerate() {
            let n = g.fit(n, 120);
            g.hi.text(FOES_X + 14, row(k as i32), &n, WHITE);
            if *c > 1 {
                g.hi.text_r(FOES_X + 150, row(k as i32), &c.to_string(), WHITE);
            }
        }
        for i in self.heroes() {
            let u = &self.units[i];
            let k = u.hero.unwrap();
            let yy = row(k as i32);
            let c = if u.hp == 0 || u.has(STONE()) {
                RED
            } else if u.hp * 4 <= u.mhp {
                YELLOW
            } else {
                WHITE
            };
            g.hi.text(PARTY_X + 14, yy, &u.name, if self.active == Some(i) { YELLOW } else if u.hp == 0 { RED } else { WHITE });
            if !self.atb.is_empty() {
                atb_row(g, k, yy, (u.hp, u.mhp, c), self.atb.get(i).copied().unwrap_or(0.0));
                continue;
            }
            g.hi.text_r(PARTY_X + 176, yy, &u.hp.to_string(), c);
            g.hi.text(PARTY_X + 180, yy, "/", WHITE);
            g.hi.text_r(PARTY_X + 234, yy, &u.mhp.to_string(), WHITE);
            let mark = u.cond.iter().find_map(|&(c, _)| Some(match cond_kind(c)? {
                Cond::Ko => 39,
                Cond::Stone => 33,
                Cond::Poison => 34,
                Cond::Dark => 35,
                Cond::Paralysis => 36,
                Cond::Sleep => 37,
                Cond::Silence => 38,
                Cond::Confuse => 336,
            }));
            let (t, c) = match mark {
                Some(m) => (g.d.sys(m).to_string(), YELLOW),
                None => (self.said[k].clone(), WHITE),
            };
            let t = g.fit(&t, 92);
            g.hi.text(PARTY_X + 246, yy, &t, c);
        }
        // Fights the story plays by itself offer no auto-battle switch.
        if self.flags.contains(&AUTO) {
            return;
        }
        let t = g.d.msg("MSG_CFG_INF_113").to_string();
        let x = W - 16 - gfx::text_w(&t);
        g.hi.text(x, WIN_Y - 22, &t, if g.auto_battle { GREEN } else { WHITE });
        g.key_cap(Key::X, x - 27, WIN_Y - 25);
    }
    /// Lets time pass with the picture running.
    fn pause(&mut self, g: &mut Game, secs: f32) {
        self.speed = six_time::pace(g);
        let mut t = 0.0;
        while t < secs {
            self.draw(g);
            g.end_frame();
            if g.hit(pad::AUTO) && !self.flags.contains(&AUTO) {
                g.auto_battle = !g.auto_battle;
            }
            t += g.dt * self.speed;
        }
    }
    fn pop(&mut self, i: usize, text: String, color: u32) {
        let u = &self.units[i];
        // (FFVI's "Miss" is as white as its numbers)
        let color = if self.six_game && color == GREY { WHITE } else { color };
        self.pops.push(Pop { text, color, x: u.x, y: u.y - u.h / 2, t: 0.0 });
    }
    /// Plays an effect from `by` onto `at` and waits for it to end.
    fn effect(&mut self, g: &mut Game, fx_id: i32, by: usize, at: &[usize]) {
        g.se(g.d.i("battle_effect_asset", fx_id, "se_asset_id"));
        let Some(e) = g.effect(fx_id) else { return };
        let spots: Vec<(usize, fx::Spot)> = at.iter().map(|&i| (i, self.spot(&g.d, i))).collect();
        let reverse = self.units[by].hero.is_none() != self.units[by].turn;
        let show = fx::Show::new(e, (by, self.caster_spot(&g.d, by)), &spots, reverse, g.frame as u32 + 1);
        // Some go on with a second sound once they arrive.
        let mut second = Some(g.d.i("battle_effect_asset", fx_id, "se_asset_id_2")).filter(|s| *s > 0);
        let arrives = show.arrives();
        self.show = Some(show);
        while let Some(t) = self.show.as_ref().map(|s| s.t) {
            if t >= arrives {
                if let Some(s) = second.take() {
                    g.se(s);
                }
            }
            self.pause(g, 0.001);
        }
    }

    // ---- the opening --------------------------------------------------------
    /// The field gives way to the battle, then the foes come in from the left
    /// and the party from the right. Numbers from the original: MECHANICS.md,
    /// "How a fight begins".
    fn open(&mut self, g: &mut Game, bgm: i32, boss: bool) {
        for u in &mut self.units {
            u.away = true;
        }
        let rises = |d: &Data, u: &Unit| u.hero.is_none() && d.i("monster", u.monster, "in_type_id") == 6;
        let world = g.d.is_world(g.s.at.map);
        // When the music starts and when a boss begins to show.
        let (name, starts, shows) = if boss { ("encount_bossec", 1.1333, 1.5667) } else if world { ("encount_screenscale", 0.8167, 9.0) } else { ("encount_dungeon", 0.7333, 9.0) };
        let film = g.fx.lock().unwrap().get(name);
        let mut played = false;
        // How long a boss has already been showing.
        let mut risen = 0.0;
        if let Some(film) = film.filter(|_| g.f.map.is_some()) {
            // Out in the world the picture first draws back beyond the edges.
            let far = if world && !boss { 1.5 } else { 1.0 };
            let field = g.field_shot((g.lo.w as f32 * far) as i32, (240.0 * far) as i32, !world || boss);
            let mut s = fx::Show::opening(film, &field, g.frame as u32 * 31 + 5);
            let end = s.secs();
            while s.t < end - 0.001 {
                s.step(g.dt);
                if s.t >= starts && !played {
                    g.music(bgm);
                    played = true;
                }
                let covered = s.cover() >= 1.0;
                self.back = (s.told("back.size").unwrap_or(1.0).max(1.0), s.told("back.cover").unwrap_or(if covered { 0.0 } else { 1.0 }).clamp(0.0, 1.0));
                if s.t >= shows {
                    risen = s.t - shows;
                    for u in self.units.iter_mut().filter(|u| rises(&g.d, u)) {
                        u.away = false;
                        u.rises = Some(risen);
                    }
                }
                self.veil = Some((s, world && !boss));
                self.draw(g);
                g.end_frame();
                let Some((back, _)) = self.veil.take() else { break };
                s = back;
            }
            self.back = (1.0, 1.0);
        }
        if !played {
            g.music(bgm);
        }
        let mut t = 0.0;
        // (FFVI: those with an entrance of their own come after the others)
        let own: Vec<bool> = self.heroes().map(|i| self.six_game && self.six_own_way(g, i).is_some()).collect();
        loop {
            let (foes, party) = ((t * 1.3 / 0.375_f32).min(1.0), (t * 0.8 / 0.375_f32).min(1.0));
            let mut busy = party < 1.0;
            for u in &mut self.units {
                if let Some(k) = u.hero {
                    // Those who have fallen lie where they are.
                    let from = 160.0 + u.w as f32 * 0.5 - 92.0 + 24.0;
                    u.shift = if u.up() { (1.0 - party) * from * u.way() } else { 0.0 };
                    // They walk in (FFVI) or run with one arm swinging, a
                    // picture for 0.1 or 0.19 s (anim logs of all six).
                    u.pose = match g.d.game {
                        _ if party >= 1.0 || !u.up() => "Default_00",
                        6 => Battle::six_walk(t),
                        _ if (t / 0.19) as i32 % 2 == 0 => "RightAttack_01",
                        _ => "Default_00",
                    };
                    if own[k] {
                        continue;
                    }
                } else if rises(&g.d, u) {
                    let s = risen + t;
                    u.rises = (s < (u.h as f32 / 128.0).max(1.0)).then_some(s);
                    busy |= u.rises.is_some();
                } else {
                    // (from the side, the foes are the ones in the middle)
                    u.shift = if self.opening == six_places::SIDE { 0.0 } else { -(1.0 - foes) * 160.0 * u.way() };
                }
                u.away = false;
            }
            self.draw(g);
            g.end_frame();
            if !busy {
                break;
            }
            t += g.dt;
        }
        if self.six_game {
            self.six_enter(g);
        }
    }

    // ---- the fight ----------------------------------------------------------
    fn run(&mut self, g: &mut Game, no_escape: bool, scripted: bool) -> Outcome {
        // Higher average level makes good openings more likely.
        let foes = self.foes_up();
        let their = foes.iter().map(|&i| self.units[i].lv).sum::<i32>() / foes.len().max(1) as i32;
        let high = g.s.average_level() > their;
        let running = g.settings.run && !g.d.is_world(g.s.at.map);
        let (mut first, mut ambushed) = (false, false);
        if !scripted {
            let mut w = match (high, running) {
                (false, _) => [90, 5, 5],
                (true, true) => [85, 10, 5],
                (true, false) => [75, 20, 5],
            };
            // FFVI's Alarm Earring stops ambushes; the Gale Hairpin doubles
            // first strikes (estimated).
            // FFV's Vigilance (Thief) stops back attacks and First Strike
            // (Ninja) makes first strikes likelier, as FFVI's relics do.
            let five = |a: i32| g.s.party.iter().any(|c| c.has_support(&g.d, a));
            let wears = |r: i32| match r {
                crate::rules::relic::ALARM_EARRING if g.d.game == 5 => five(crate::jobs::sup::VIGILANCE),
                crate::rules::relic::GALE_HAIRPIN if g.d.game == 5 => five(crate::jobs::sup::FIRST_STRIKE),
                r => g.s.party.iter().any(|c| c.wears(&g.d, r) > 0),
            };
            if wears(crate::rules::relic::ALARM_EARRING) {
                w[2] = 0;
            }
            if wears(crate::rules::relic::GALE_HAIRPIN) {
                w[1] *= 2;
            }
            match g.rng.weighted(&w) {
                1 => first = true,
                2 => ambushed = true,
                _ => {}
            }
        }
        // FFVI: the formation's `battle_pattern1-6` say which openings it
        // allows (1 normal, 2 back attack, 3 surrounded, 4 side attack, 5 a
        // first strike); a formation that allows only one always opens so.
        let mut said = None;
        if g.d.game == 6 || g.d.game == 5 && !scripted {
            let allowed: Vec<bool> = (1..=6).map(|k| g.d.i("monster_party", self.formation, &format!("battle_pattern{k}")) == 1).collect();
            let only = allowed.iter().filter(|&&a| a).count() == 1;
            let pick = if g.d.game == 6 {
                self.opening as usize
            } else if only {
                allowed.iter().position(|&a| a).unwrap_or(0) + 1
            } else {
                // Rates as the SNES game's, estimated: back and surrounded
                // 1 in 16 between them, side 1 in 32, first strike 1 in 16.
                let w = [
                    240,
                    if allowed[1] { 8 } else { 0 },
                    if allowed[2] { 8 } else { 0 },
                    if allowed[3] { 8 } else { 0 },
                    if allowed[4] { 16 } else { 0 },
                ];
                g.rng.weighted(&w) + 1
            };
            (first, ambushed) = (matches!(pick, 4 | 5), matches!(pick, 2 | 3));
            self.opening = pick as u8;
            if g.d.game == 5 && std::env::var_os("FF1_TOUR").is_some() {
                eprintln!("tour: opening {pick} (allowed {allowed:?})");
            }
            // "Back attack!", "Surrounded!", "Side attack!", "Preemptive strike!".
            said = match pick {
                // FFV: "Back attack!" 42, "Preemptive strike!" 41.
                2 if g.d.game == 5 => Some(42),
                5 if g.d.game == 5 => Some(41),
                2 => Some(36),
                3 => Some(38),
                4 => Some(37),
                5 => Some(35),
                _ => None,
            };
            // A back attack turns the rows about.
            if pick == 2 && g.d.game == 5 {
                for u in self.units.iter_mut().filter(|u| u.hero.is_some()) {
                    u.six.back = !u.six.back;
                }
            }
            // Surrounded or from the side, rows don't count.
            if matches!(pick, 3 | 4) && g.d.game == 5 {
                for u in self.units.iter_mut() {
                    u.six.back = false;
                }
            }
        }
        self.pause(g, 0.15);
        if let Some(n) = said {
            self.banner = g.d.msg(&format!("MSG_SYSTEM_{n:03}")).to_string();
            self.pause(g, 1.1);
            self.banner.clear();
        } else if first || ambushed {
            self.banner = g.d.sys(if first { 20 } else { 21 }).to_string();
            self.pause(g, 1.1);
            self.banner.clear();
        }
        if matches!(g.d.game, 5 | 6) {
            let out = self.run_atb(g, no_escape, first, ambushed);
            self.waits.clear();
            return out;
        }
        loop {
            self.round += 1;
            for u in &mut self.units {
                u.defending = false;
            }
            self.said.iter_mut().for_each(|s| s.clear());
            let mut acts: Vec<(usize, Act)> = Vec::new();
            if !ambushed {
                match self.commands(g, no_escape) {
                    Some(a) => {
                        for (i, act) in a {
                            if act == Act::Defend {
                                self.units[i].defending = true;
                            }
                            acts.push((i, act));
                        }
                    }
                    None => acts.clear(),
                }
            }
            if !first {
                for i in self.foes_up() {
                    acts.push((i, Act::Nothing));
                }
            }
            first = false;
            ambushed = false;
            let mut order: Vec<(i32, usize, Act)> = acts.into_iter().map(|(i, a)| ((self.units[i].agi + g.rng.range(0, 40)).min(255), i, a)).collect();
            order.sort_by(|a, b| b.0.cmp(&a.0));
            self.limit_streaks(&mut order);
            let mut k = 0;
            while k < order.len() {
                let (_, i, act) = order[k];
                k += 1;
                if !self.units[i].can_act() {
                    continue;
                }
                let act = if self.units[i].hero.is_none() { self.foe_choice(g, i) } else { act };
                if let Some(o) = self.act(g, i, act, no_escape) {
                    return o;
                }
                if let Some(o) = self.over(g) {
                    return o;
                }
            }
            if let Some(o) = self.end_of_round(g) {
                return o;
            }
        }
    }
    /// FFVI's active-time battle.  Everyone's gauge fills with their speed;
    /// a full monster acts, a full hero is asked for orders, and orders are
    /// carried out in the order given.  Measured in the original (Locke,
    /// speed 40, on Figaro's desert): a gauge refills in 6.85 s, steadily,
    /// from the end of the hero's action, so it fills at (speed + 20) / 411
    /// a second.  Time stands still while a hero chooses (the original
    /// stops it only in the lists and the pointing, not on the first
    /// command list: see docs/ff6/AUDIT.md).  Holding both shoulder buttons
    /// runs away, as in the original.
    /// What passing time does besides `six_pass`: those raised again wear
    /// their things, the fallen lose Rage and dances, Trance runs down, and a
    /// scene's countdown goes on (`secs`). True when that ran out.
    fn time_did(&mut self, g: &mut Game, gone: f32, secs: f32) -> bool {
        // Raised again: what is worn works again.
        for u in self.units.iter_mut().filter(|u| u.up() && !u.worn.is_empty() && u.fell) {
            u.fell = false;
            for k in u.worn.clone() {
                if !u.has(k) {
                    u.cond.push((k, 0));
                }
            }
        }
        for i in 0..self.units.len() {
            if self.units[i].has(KO()) {
                self.units[i].fell = true;
                // Rage and dances end there.
                self.auto.retain(|a| a.0 != i);
                if let Some(t) = self.units[i].tame.take() {
                    let u = &mut self.units[i];
                    [u.absorb, u.null, u.weak, u.resist, u.safe, u.species] = t;
                }
            }
        }
        self.six_trance_tick(g, gone);
        // FFVI: a scene's countdown keeps running through the fight; at
        // zero the fight ends and the field plays the countdown's script.
        if matches!(g.d.game, 5 | 6) && !g.s.timer_held && !g.s.timer_ways.0 {
            if let Some((t, _)) = g.s.timer.as_mut() {
                // (one that ran out before the fight waits for its end)
                if *t > 0.0 {
                    *t = (*t - secs).max(0.0);
                    return *t <= 0.0;
                }
            }
        }
        false
    }
    fn run_atb(&mut self, g: &mut Game, no_escape: bool, first: bool, ambushed: bool) -> Outcome {
        let mut n = self.units.len();
        self.atb = (0..n)
            .map(|i| match (self.units[i].hero.is_some(), first, ambushed) {
                (hero, ..) if self.six_game => self.six_start(g, hero, first, ambushed),
                (true, true, _) | (false, _, true) => 1.0,
                (true, _, true) | (false, true, _) => 0.0,
                _ => g.rng.range(0, 60) as f32 / 100.0,
            })
            .collect();
        let mut queue: std::collections::VecDeque<(usize, Act)> = std::collections::VecDeque::new();
        if g.d.game == 6 {
            self.side_pass(g);
        }
        // Heroes whose gauge is full, waiting to be given orders.
        let mut ready: Vec<usize> = Vec::new();
        let mut since_tick = 0.0f32;
        let mut held = 0.0f32;
        let mut idle = 0.0f32;
        let mut looked = 0.0f32;
        loop {
            if self.story.forced > 0 {
                return Outcome::Won;
            }
            // A scene may have brought someone in, or taken the orders back.
            n = self.units.len();
            self.atb.resize(n, 0.0);
            if std::mem::take(&mut self.story.drop_acts) {
                queue.clear();
                ready.clear();
            }
            // The first order given whose casting time is over is carried out.
            let due = queue.iter().position(|q| self.clock >= self.cast_at.get(q.0).copied().unwrap_or(0.0));
            self.busy = queue.iter().map(|q| q.0).collect();
            let next = due.and_then(|k| queue.remove(k));
            self.waits = queue.iter().map(|q| q.0).collect();
            if let Some((i, act)) = next {
                if self.units[i].can_act() {
                    let act = if self.units[i].hero.is_none() { self.foe_choice(g, i) } else { act };
                    self.units[i].defending = act == Act::Defend;
                    let before: Vec<(i32, Vec<(i32, i32)>, bool)> = self.units.iter().map(|u| (u.hp, u.cond.clone(), u.up())).collect();
                    if let (6, Some(h), Act::Cast { ab, .. }) = (g.d.game, self.units[i].hero, act) {
                        if g.d.i("ability", ab, "ability_group_id") == 1 {
                            self.story.casters.push(g.s.party[h].cid);
                        }
                    }
                    let act = self.told(g, i, act);
                    if let Some(o) = self.act(g, i, act, no_escape) {
                        return o;
                    }
                    // FFVI: Dualcast's second spell, a controlled monster's move.
                    while let Some(p) = self.twin.iter().position(|t| t.0 == i) {
                        let (_, who, a) = self.twin.remove(p);
                        if self.units[who].up() && !self.foes_up().is_empty() {
                            if let Some(o) = self.act(g, who, a, no_escape) {
                                return o;
                            }
                        }
                    }
                    // FFVI: the rest of a monster's LoopAct, then whatever
                    // the struck monsters' scripts answer with.
                    while let Some((k, a)) = self.extra.pop_front() {
                        if self.units[k].can_act() && !self.heroes_up().is_empty() {
                            if let Some(o) = self.act(g, k, a, no_escape) {
                                return o;
                            }
                        }
                    }
                    if matches!(g.d.game, 5 | 6) && self.units[i].hero.is_some() {
                        if let Some(o) = self.six_react(g, i, act, &before, no_escape) {
                            return o;
                        }
                    }
                    // FFVI: what a monster says after its move (AttackAfterMes:
                    // Vargas's taunts), once.
                    if matches!(g.d.game, 5 | 6) && self.units[i].hero.is_none() && !self.units[i].ai_after.is_empty() {
                        let secs = if self.units[i].ai_msg_secs > 0.0 { self.units[i].ai_msg_secs } else { 1.5 };
                        self.units[i].ai_after_said = true;
                        for w in std::mem::take(&mut self.units[i].ai_after) {
                            if g.d.has_msg(&w) {
                                self.banner = g.fill_text(g.d.msg(&w));
                                self.wait(g, secs);
                            }
                        }
                        self.banner.clear();
                    }
                    if g.d.game == 6 {
                        self.six_answer(g, i, act, &before);
                        self.six_watch(g);
                    }
                    self.side_pass(g);
                    if let Some(o) = self.over(g) {
                        return o;
                    }
                }
                // (The last fight may have moved on to its next round.)
                if self.story.drop_acts || i >= self.units.len() {
                    continue;
                }
                self.atb[i] = 0.0;
                if let Some(h) = self.units[i].hero {
                    self.said[h].clear();
                }
                continue;
            }
            // Running away: both shoulder buttons held for a second.
            if !no_escape && g.held(pad::PGUP) && g.held(pad::PGDN) {
                held += g.dt;
                if held > 1.0 {
                    held = 0.0;
                    if let Some(&h) = self.heroes_up().first() {
                        if let Some(o) = self.act(g, h, Act::Flee, no_escape) {
                            return o;
                        }
                    }
                }
            } else {
                held = 0.0;
            }
            // A hero with a full gauge is asked what to do.
            ready.retain(|&i| self.units[i].can_act() && !queue.iter().any(|q| q.0 == i));
            if let Some(was) = self.resume.filter(|w| ready.first() != Some(&w.0)) {
                if let Some(u) = self.units.get_mut(was.0) {
                    u.shift = 0.0;
                }
                self.resume = None;
            }
            self.due_at = queue.iter().map(|q| self.cast_at.get(q.0).copied().unwrap_or(0.0)).fold(f32::MAX, f32::min);
            if let Some(&i) = ready.first() {
                let k = self.units[i].hero.unwrap();
                let auto = self.auto.iter().find(|a| a.0 == i).map(|a| a.1);
                let act = if self.six_game && self.six_will(g, i).is_some() {
                    // (chosen as it is carried out)
                    Some(Act::Nothing)
                } else if !self.six_game && self.units[i].has(CONFUSE()) {
                    Some(Act::Attack(i))
                } else if g.d.game == 6 && self.units[i].has(OWN_WAY) {
                    Some(self.six_umaro(g, i))
                } else if let Some(grp) = auto {
                    Some(self.auto_move(g, i, grp))
                } else if g.alone {
                    Some(self.own_mind(g, k))
                } else if g.auto_battle {
                    {
                        let again = self.repeat(g, k);
                        Some(if self.six_game { self.six_again(g, k, again) } else { again })
                    }
                } else {
                    self.ask(g, k, false)
                };
                self.active = None;
                if std::mem::take(&mut self.paused) {
                    // Time's own work, and whoever is ready by now; then the
                    // list opens where it was.
                    let (gone, secs) = (self.passed, std::mem::take(&mut self.listed));
                    let harm = self.six_pass(g);
                    if self.time_did(g, gone, secs) {
                        return Outcome::Fled;
                    }
                    if harm {
                        self.pause(g, 0.4);
                        if let Some(o) = self.over(g) {
                            return o;
                        }
                    }
                    for i in 0..self.units.len().min(n) {
                        if self.six_full(i) && !ready.contains(&i) && !queue.iter().any(|q| q.0 == i) {
                            if self.units[i].hero.is_some() { ready.push(i) } else { queue.push_back((i, Act::Nothing)) }
                        }
                    }
                    if self.clock - looked > 0.5 {
                        looked = self.clock;
                        self.side_pass(g);
                        if self.story.forced > 0 || self.heroes_up().is_empty() || self.foes_up().is_empty() {
                            if let Some(o) = self.over(g) {
                                return o;
                            }
                        }
                    }
                    continue;
                }
                match act {
                    Some(a) => {
                        ready.remove(0);
                        self.last[k] = a;
                        self.said[k] = self.word(g, a);
                        // FFVI's casting time (`ability.ability_wait`: Attack
                        // 3, spells 5, Bushido 7 to 17; 0.1 s each, estimated).
                        let wait = match a {
                            Act::Attack(_) => g.d.i("ability", 1, "ability_wait"),
                            Act::Cast { ab, .. } => g.d.i("ability", ab, "ability_wait"),
                            _ => 0,
                        };
                        if self.cast_at.len() < n {
                            self.cast_at.resize(n, 0.0);
                        }
                        self.cast_at[i] = self.clock + wait as f32 * 0.1;
                        queue.push_back((i, a));
                        continue;
                    }
                    // Back hands the turn to the next one waiting.
                    None if ready.len() > 1 => ready.rotate_left(1),
                    None => {}
                }
            }
            // The battle script looks on in between, too.
            idle += g.dt;
            if idle > 0.5 && g.d.game == 6 {
                idle = 0.0;
                self.side_pass(g);
                if self.story.forced > 0 || self.heroes_up().is_empty() || self.foes_up().is_empty() {
                    if let Some(o) = self.over(g) {
                        return o;
                    }
                }
                continue;
            }
            // Time passes.
            self.draw(g);
            g.end_frame();
            let dt = g.dt * six_time::gauge_pace(g) + std::mem::take(&mut self.listed);
            let gone = self.passed;
            if self.six_pass(g) {
                self.pause(g, 0.4);
                if let Some(o) = self.over(g) {
                    return o;
                }
                // (someone else may stand there now)
                continue;
            }
            for i in 0..n {
                let u = &self.units[i];
                if !u.can_act() || u.away || queue.iter().any(|q| q.0 == i) || ready.contains(&i) {
                    continue;
                }
                // (FFVI's fill as they are drawn: `six_fill`)
                if !self.six_game {
                    let rate = (u.agi.clamp(0, 255) + 20) as f32 / 411.0;
                    self.atb[i] = (self.atb[i] + dt * rate).min(1.0);
                }
                if self.atb[i] >= 1.0 {
                    if std::env::var_os("FF1_TRACE").is_some() {
                        eprintln!("  full {:.1} {}", self.clock, u.name);
                    }
                    if u.hero.is_some() {
                        ready.push(i);
                    } else {
                        queue.push_back((i, Act::Nothing));
                    }
                }
            }
            // Poison, regeneration and waking up go by time, as rounds would.
            since_tick += dt;
            if !self.six_game {
                self.clock += dt;
            }
            if self.time_did(g, gone, dt) {
                return Outcome::Fled;
            }
            if since_tick >= 6.0 {
                since_tick = 0.0;
                self.round += 1;
                if !self.six_game {
                    if let Some(o) = self.end_of_round(g) {
                        return o;
                    }
                }
            }
        }
    }
    /// FFVI's Steal (`CalcExecuteFF6.StealExecution`, `BattleFunction52FF6`):
    /// (50 + own level - the target's) x 100 / 99, twice that with the
    /// Thief's Bracer, against 0-100. Then the second thing 32 times in 256
    /// if there is one, else the first. After that the monster has nothing
    /// more, even if the bag was full. Mug strikes first and must hit.
    fn steal(&mut self, g: &mut Game, i: usize, t: usize, mug: bool) {
        if mug {
            self.attack(g, i, t);
            if !self.landed {
                return;
            }
        } else {
            self.step_out(g, i, true);
        }
        let m = self.units[t].monster;
        let (first, second) = if self.units[t].robbed { (0, 0) } else { (g.d.i("monster", m, "steal_content_id1"), g.d.i("monster", m, "steal_content_id2")) };
        let text = if first <= 0 && second <= 0 {
            g.d.msg("MSG_SYSTEM_002").to_string()
        } else {
            let mut chance = (self.units[i].lv + 50 - self.units[t].lv) * 100;
            if self.units[i].hero.is_some_and(|h| g.s.party[h].wears(&g.d, crate::rules::relic::THIEFS_BRACER) > 0) {
                chance *= 2;
            }
            let won = g.rng.range(0, 100) * 99 < chance;
            let got = match won {
                true if second > 0 && g.rng.range(0, 255) < 32 => second,
                true => first,
                false => 0,
            };
            self.units[t].robbed |= got > 0;
            if got > 0 && g.s.give(got, 1) {
                g.d.msg("MSG_SYSTEM_004").replace("(ITEM_N)", &g.d.plain_name(got))
            } else {
                g.d.msg("MSG_SYSTEM_003").to_string()
            }
        };
        self.banner = text;
        self.pause(g, 1.0);
        self.banner.clear();
        if !mug {
            self.step_out(g, i, false);
        }
    }
    /// A hero's FFVI commands (`character_status.command_id1-6`), each with
    /// its name and whether it can be chosen.  `command.release_type` 3
    /// shows one only in a state (53: riding Magitek armour, 56: Trance),
    /// 5 hides one in the states named; in the armour only Magitek and
    /// Items are offered (the original, Narshe).
    fn six_commands(&self, g: &Game, k: usize) -> Vec<(i32, String, bool)> {
        if g.d.game == 5 {
            return self.five_commands(g, k);
        }
        let c = &g.s.party[k];
        let me = &self.units[self.hero_at(k)];
        let mut states: Vec<i32> = if self.mech.is_some() { vec![53] } else { vec![] };
        states.extend([TRANCE, TOWER].into_iter().filter(|&k| me.has(k)));
        let mut out = Vec::new();
        let mut own: Vec<i32> = (1..=6).map(|n| g.d.i("character_status", c.cid, &format!("command_id{n}"))).collect();
        // Once Terra has learnt it, Trance stands where Revert will.
        if let Some(at) = own.iter().position(|&k| k == 9).filter(|_| g.s.trance) {
            own.insert(at, 8);
        }
        for id in own {
            if id <= 0 {
                continue;
            }
            // Relics that change a command (function 61: Dragoon Boots make
            // Attack Jump, Brigand's Glove Steal Mug, Soul of Thamasa Magic
            // Dualcast …).
            let id = c.gear.iter().filter_map(|&gc| match g.d.kind(gc) {
                Kind::Armor(a) => g.d.functions(g.d.i("armor", a, "wear_function_group_id")).into_iter().find(|f| f[0] == 61 && f[1] == id).map(|f| f[2]),
                _ => None,
            }).next().unwrap_or(id);
            let (rt, v1, v2) = (g.d.i("command", id, "release_type"), g.d.i("command", id, "release_value1"), g.d.i("command", id, "release_value2"));
            let shown = match rt {
                3 => states.contains(&v1),
                5 => !states.contains(&v1) && !(v2 > 0 && states.contains(&v2)),
                _ => true,
            } && (self.mech.is_none() || matches!(id, 3 | 26));
            if !shown {
                continue;
            }
            let group = g.d.i("command", id, "ability_group_id");
            let usable = match id {
                1 | 2 | 3 | 5 | 10 | 11 | 19 | 26 | 27 | 29 => true,
                23 => c.known.iter().any(|&a| g.d.i("ability", a, "type_id") == 625),
                // Leap: on the Veldt, and not by the last one there.
                24 => g.on_veldt() && g.s.party.len() > 1,
                7 | 31 => (c.known.iter().any(|&a| g.d.i("ability", a, "ability_group_id") == 1) || self.summon_of(g, k) > 0) && !me.has(SILENCE()),
                12 | 15 | 17 | 22 => c.known.iter().any(|&a| g.d.i("ability", a, "ability_group_id") == group),
                13 => !self.throwables(g).is_empty(),
                14 => !self.tools(g).is_empty(),
                21 => g.s.gil > 0,
                25 => self.last_hero.is_some(),
                8 => g.s.trance_ap >= 8,
                16 => self.six_runes(g, k),
                9 | 18 | 20 | 28 | 30 => true,
                _ => false,
            };
            // In the Fanatics' Tower only magic (and items) will do.
            let usable = usable && (!me.has(TOWER) || matches!(id, 3 | 7 | 31)) && (!me.has(IMP) || matches!(id, 1 | 2 | 3 | 5 | 7 | 31));
            out.push((id, g.d.msg(g.d.s("command", id, "mes_id_name")).to_string(), usable));
        }
        // Maduin has no orders of his own and never fights in the story.
        if out.is_empty() {
            out.push((1, g.d.msg(g.d.s("command", 1, "mes_id_name")).to_string(), true));
        }
        out
    }
    /// FFV: the job's commands and the abilities set in its free places
    /// (jobs.rs); magic commands are greyed when no spell they cover is
    /// known, Steal-like ones never.
    fn five_commands(&self, g: &Game, k: usize) -> Vec<(i32, String, bool)> {
        let c = &g.s.party[k];
        let me = &self.units[self.hero_at(k)];
        let mut out = Vec::new();
        for id in c.five_commands(&g.d) {
            let name = crate::data::strip(g.d.msg(g.d.s("command", id, "mes_id_name")));
            let group = g.d.i("command", id, "ability_group_id");
            let usable = if group > 0 {
                !self.five_spells(g, k, id).is_empty() && (group == 6 || !me.has(SILENCE()))
            } else {
                match id {
                    18 => !self.throwables(g).is_empty(),
                    20 => g.s.gil > 0,
                    44 => self.last_hero.is_some(),
                    31 => g.s.caught > 0,
                    _ => true,
                }
            };
            out.push((id, name, usable));
        }
        out
    }
    /// FFV: the spells a magic command covers that the party knows: those
    /// of its groups' types (`ability_group`) up to its level.
    fn five_spells(&self, g: &Game, k: usize, cmd: i32) -> Vec<i32> {
        let d = &g.d;
        let lv = d.i("command", cmd, "command_lv");
        let groups = crate::jobs::command_groups(d, cmd);
        let mut v: Vec<i32> = g.s.party[k].known.iter().copied().filter(|&a| groups.contains(&d.i("ability", a, "ability_group_id")) && (lv == 0 || d.i("ability", a, "ability_lv") <= lv)).collect();
        v.sort_by_key(|&a| (d.i("ability", a, "ability_lv"), d.i("ability", a, "sort_id")));
        v.dedup();
        v
    }
    /// What a chosen FFV command asks for next.
    fn five_order(&mut self, g: &mut Game, k: usize, id: i32) -> Option<Act> {
        let me = self.hero_at(k);
        let group = g.d.i("command", id, "ability_group_id");
        match id {
            1 => self.pick_blow(g).map(Act::Attack),
            2 | 7 => Some(Act::Defend),
            3 => self.pick_item(g, k),
            // Row: as FFVI's (half harm from the back).
            5 => {
                self.six_row(g, me);
                Some(Act::Nothing)
            }
            12 | 13 => self.pick_target(g, 3, None).map(|t| Act::Steal { target: t, mug: id == 13 }),
            30 => self.pick_target(g, 3, None).map(Act::Catch),
            31 if g.s.caught > 0 => self.pick_target(g, 3, None).map(Act::Release),
            31 => None,
            14 => self.pick_target(g, 3, None).map(Act::Jump),
            18 => {
                let list = self.throwables(g);
                let c = self.pick_from_bag(g, &list)?;
                self.pick_target(g, 3, None).map(|t| Act::Throw { content: c, target: t })
            }
            // Mimic: the last order any hero gave.
            44 => self.last_hero,
            // Dualcast (Red Magic's and the others'): two spells in a turn.
            77 | 94..=99 => {
                let list = self.five_spells(g, k, id);
                let first = self.pick_list(g, k, Some((list.clone(), true)))?;
                let second = self.pick_list(g, k, Some((list, true)))?;
                self.twin.retain(|t| t.0 != me);
                self.twin.push((me, me, second));
                Some(first)
            }
            // White, Black, Time, Summon, Red and Blue Magic, Spellblade
            // (MP); Sing (free).
            _ if group > 0 => {
                let list = self.five_spells(g, k, id);
                let costs = g.d.i("command", id, "consume_type") == 1;
                self.pick_list(g, k, Some((list, costs)))
            }
            // The rest use the command's own ability (Kick, Focus, Chakra,
            // Scram, Smoke, Image, Gil Toss, Animals, Aim, Rapid Fire,
            // Check, Scan, Calm, Gaia, Flirt, Dance, Mix's simple form …).
            _ => {
                let ab = g.d.i("command", id, "ability_id");
                if ab <= 0 {
                    return None;
                }
                let t = if g.d.i("ability", ab, "battle_renge_id") == 5 { me } else { self.pick_ability(g, ab, me)? };
                Some(Act::Cast { ab, target: t, level: CMD_CAST })
            }
        }
    }
    /// FFVI: what Shadow can throw (weapons and scrolls marked throwable).
    fn throwables(&self, g: &Game) -> Vec<(i32, i32)> {
        let d = &g.d;
        g.s.items.iter().filter(|i| match d.kind(i.0) {
            Kind::Weapon(w) => d.i("weapon", w, "throw_flag") == 1,
            Kind::Item(v) => d.i("item", v, "throw_flag") == 1,
            _ => false,
        }).copied().collect()
    }
    /// FFVI: Edgar's machines in the bag (`item.machine_flag`).
    fn tools(&self, g: &Game) -> Vec<(i32, i32)> {
        let d = &g.d;
        g.s.items.iter().filter(|i| matches!(d.kind(i.0), Kind::Item(v) if d.i("item", v, "machine_flag") == 1)).copied().collect()
    }
    /// A list of things from the bag (Throw, Tools); the one chosen.
    fn pick_from_bag(&mut self, g: &mut Game, list: &[(i32, i32)]) -> Option<i32> {
        if list.is_empty() {
            g.no_sound();
            return None;
        }
        let mut sel = 0usize;
        loop {
            self.draw(g);
            g.hi.window(20, 60, 600, 272);
            let top = (sel / 2).saturating_sub(7);
            for (n, it) in list.iter().enumerate().skip(top * 2).take(16) {
                let (x, y) = (70 + (n % 2) as i32 * 285, 78 + ((n / 2) - top) as i32 * 27);
                let name = g.d.name(it.0).to_string();
                g.label(x, y, &name, WHITE);
                g.hi.text_r(x + 236, y, &it.1.to_string(), WHITE);
            }
            g.finger(66 + (sel % 2) as i32 * 285, 78 + ((sel / 2) - top) as i32 * 27);
            let t = g.d.info(list[sel].0).to_string();
            g.hi.text(40, 304, &t, YELLOW);
            g.end_frame();
            let nav = g.nav();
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
                g.move_sound();
            }
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
            if g.hit(pad::OK) {
                g.ok_sound();
                return Some(list[sel].0);
            }
        }
    }
    /// FFVI: the summon of the esper member `k` holds, if not yet called
    /// this fight.
    fn summon_of(&self, g: &Game, k: usize) -> i32 {
        let c = &g.s.party[k];
        if c.esper == 0 || self.summoned.contains(&k) {
            return 0;
        }
        crate::rules::esper_summon(&g.d, c.esper)
    }
    /// A plain list of names, two to a row; the one chosen.
    fn pick_names(&mut self, g: &mut Game, names: &[String]) -> Option<usize> {
        if names.is_empty() {
            g.no_sound();
            return None;
        }
        let mut sel = 0usize;
        loop {
            self.draw(g);
            g.hi.window(20, 60, 600, 272);
            let top = (sel / 2).saturating_sub(8);
            for (n, name) in names.iter().enumerate().skip(top * 2).take(18) {
                let (x, y) = (70 + (n % 2) as i32 * 285, 78 + ((n / 2) - top) as i32 * 27);
                g.label(x, y, name, WHITE);
            }
            g.finger(66 + (sel % 2) as i32 * 285, 78 + ((sel / 2) - top) as i32 * 27);
            g.end_frame();
            let nav = g.nav();
            let was = sel;
            if nav & pad::UP != 0 && sel >= 2 {
                sel -= 2;
            }
            if nav & pad::DOWN != 0 && sel + 2 < names.len() {
                sel += 2;
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 && (sel ^ 1) < names.len() {
                sel ^= 1;
            }
            if was != sel {
                g.move_sound();
            }
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
            if g.hit(pad::OK) {
                g.ok_sound();
                return Some(sel);
            }
        }
    }
    /// Cyan's gauge: it climbs through the techniques he knows; OK picks the
    /// one it has reached.
    fn bushido_gauge(&mut self, g: &mut Game, techs: &[i32]) -> Option<i32> {
        if techs.is_empty() {
            g.no_sound();
            return None;
        }
        let mut t = 0.0f32;
        loop {
            let lv = ((t / BUSHIDO_STEP) as usize).min(techs.len() - 1);
            self.draw(g);
            g.hi.window(120, 60, 400, 96);
            for n in 0..techs.len() {
                let c = if n <= lv { YELLOW } else { 0xff404040 };
                g.hi.fill(140 + n as i32 * 45, 80, 40, 16, c);
            }
            let name = g.d.ability_name(techs[lv]);
            g.hi.text_c(320, 112, &name, WHITE);
            g.end_frame();
            t += g.dt;
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
            if g.hit(pad::OK) {
                g.ok_sound();
                return Some(techs[lv]);
            }
        }
    }
    /// What a chosen FFVI command asks for next.
    fn six_order(&mut self, g: &mut Game, k: usize, id: i32) -> Option<Act> {
        if g.d.game == 5 {
            return self.five_order(g, k, id);
        }
        let me = self.hero_at(k);
        match id {
            // Row: the hero steps to the other row at once; Defend guards.
            5 => {
                self.six_row(g, me);
                Some(Act::Nothing)
            }
            2 => Some(Act::Defend),
            1 => self.pick_blow(g).map(Act::Attack),
            3 => self.pick_item(g, k),
            10 | 11 => self.pick_target(g, 3, None).map(|t| Act::Steal { target: t, mug: id == 11 }),
            26 => self.pick_tek(g, k),
            7 => self.pick_mp_spell(g, k),
            // Dualcast: two spells, one after the other in the same turn.
            31 => {
                let first = self.pick_mp_spell(g, k)?;
                let second = self.pick_mp_spell(g, k)?;
                self.twin.retain(|t| t.0 != me);
                self.twin.push((me, me, second));
                Some(first)
            }
            // Possess: the hero and a monster (not a boss) are both gone.
            29 => self.pick_target(g, 3, None).map(|t| Act::Cast { ab: g.d.i("command", 29, "ability_id"), target: t, level: CMD_CAST }),
            // Control: a monster is won over (`six_control`) and makes one of its own moves (its `command_group`) at whom
            // the player points, right after.  Ours controls it for that one
            // move; the original keeps it until the hero is hurt.
            19 => {
                let t = self.pick_target(g, 3, None)?;
                let ty = g.d.i("monster", self.units[t].monster, "command_group_type");
                let cg = g.d.t("command_group");
                let moves: Vec<i32> = cg.ids.iter().filter(|&&r| cg.i(r, "group_type") == ty).map(|&r| g.d.i("command", cg.i(r, "command_id"), "ability_id")).filter(|&a| a > 0).collect();
                let won = !moves.is_empty() && self.six_control(g, k, t);
                if !won {
                    self.banner = g.d.sys(17).to_string();
                    self.pause(g, 0.8);
                    self.banner.clear();
                    return Some(Act::Nothing);
                }
                let names: Vec<String> = moves.iter().map(|&a| if a == 1 { g.d.msg(g.d.s("command", 1, "mes_id_name")).to_string() } else { g.d.ability_name(a) }).collect();
                let pick = self.pick_names(g, &names)?;
                let ab = moves[pick];
                let at = if ab == 1 { self.pick_blow(g)? } else { self.pick_ability(g, ab, me)? };
                let a = if ab == 1 { Act::Attack(at) } else { Act::Cast { ab, target: at, level: CMD_CAST } };
                self.twin.push((me, t, a));
                Some(Act::Nothing)
            }
            // Rage: Gau takes up a monster's ways, learned by Leap, and
            // fights alone with its moves (`rage_ability_random_group_id`)
            // to the end of the fight.
            23 => {
                let list: Vec<i32> = g.s.party[k].known.iter().filter(|&&a| g.d.i("ability", a, "type_id") == 625).map(|&a| g.d.i("ability", a, "data_a")).collect();
                let names: Vec<String> = list.iter().map(|&m| crate::data::strip(g.d.msg(g.d.s("monster", m, "mes_id_name")))).collect();
                let pick = self.pick_names(g, &names)?;
                Some(self.rage(g, me, list[pick]))
            }
            // Dance: Mog dances on by himself, each turn a step of the
            // dance chosen (ability_random_group 1-8 for dances 164-171).
            22 => {
                let list: Vec<i32> = g.s.party[k].known.iter().copied().filter(|&a| g.d.i("ability", a, "ability_group_id") == 6).collect();
                let names: Vec<String> = list.iter().map(|&a| g.d.ability_name(a)).collect();
                let pick = self.pick_names(g, &names)?;
                Some(self.dance(g, me, list[pick]))
            }
            // Bushido: the gauge fills, a level each half second (estimated),
            // up to the highest technique Cyan knows; OK lets it go.
            12 => {
                let mut list: Vec<i32> = g.s.party[k].known.iter().copied().filter(|&a| g.d.i("ability", a, "ability_group_id") == 3).collect();
                list.sort_by_key(|&a| g.d.i("ability", a, "ability_wait"));
                let ab = self.bushido_gauge(g, &list)?;
                let t = self.pick_ability(g, ab, me)?;
                Some(Act::Cast { ab, target: t, level: CMD_CAST })
            }
            13 => {
                let list = self.throwables(g);
                let c = self.pick_from_bag(g, &list)?;
                self.pick_target(g, 3, None).map(|t| Act::Throw { content: c, target: t })
            }
            14 => {
                let list = self.tools(g);
                let c = self.pick_from_bag(g, &list)?;
                let t = match g.d.kind(c) {
                    Kind::Item(v) => self.pick_for_item(g, v, me),
                    _ => self.pick_target(g, 3, None),
                };
                t.map(|t| Act::Tool { content: c, target: t })
            }
            18 => self.pick_target(g, 3, None).map(Act::Sketch),
            30 => self.pick_target(g, 3, None).map(Act::Jump),
            // Slot: three reels, each stopped with OK; three alike win.
            20 => {
                let ab = self.slot_reels(g)?;
                Some(self.at_whom(g, me, ab))
            }
            // Mimic (Gogo): the last order any hero gave, again.
            25 => self.last_hero.map(|a| if matches!(a, Act::Cast { ab: 6 | 7, .. }) { Act::Nothing } else { a }),
            // Gil Toss, Shock, Runic, Trance, Revert: the command's own
            // ability (`command.ability_id`).
            8 | 9 | 16 | 21 | 24 | 28 => {
                let ab = g.d.i("command", id, "ability_id");
                let t = if g.d.i("ability", ab, "battle_renge_id") == 5 { me } else { self.pick_ability(g, ab, me)? };
                Some(Act::Cast { ab, target: t, level: CMD_CAST })
            }
            // Pray: the command's own ability, on everyone.
            27 => {
                let ab = g.d.i("command", id, "ability_id");
                Some(Act::Cast { ab, target: me, level: CMD_CAST })
            }
            id => {
                let group = g.d.i("command", id, "ability_group_id");
                let costs = g.d.i("command", id, "consume_type") == 1;
                let list: Vec<i32> = g.s.party[k].known.iter().copied().filter(|&a| g.d.i("ability", a, "ability_group_id") == group).collect();
                if costs {
                    self.pick_list(g, k, Some((list, true)))
                } else {
                    self.pick_list(g, k, Some((list, false)))
                }
            }
        }
    }
    /// Foes may not act too many times in a row.
    fn limit_streaks(&self, order: &mut [(i32, usize, Act)]) {
        let n = order.iter().filter(|o| self.units[o.1].hero.is_none()).count();
        let max = [0, 1, 2, 3, 4, 4, 5, 5, 6, 6][n.min(9)];
        let mut streak = 0;
        for k in 0..order.len() {
            if self.units[order[k].1].hero.is_some() {
                streak = 0;
                continue;
            }
            streak += 1;
            if streak > max {
                if let Some(j) = (k + 1..order.len()).find(|&j| self.units[order[j].1].hero.is_some()) {
                    order[k..=j].rotate_right(1);
                    streak = 0;
                }
            }
        }
    }
    fn over(&mut self, g: &mut Game) -> Option<Outcome> {
        self.six_dead(g);
        self.six_reraise(g);
        if let Some(o) = self.side_over(g) {
            return Some(o);
        }
        // (zombies don't count: `condition.game_over_target`)
        if self.heroes_up().iter().all(|&k| self.units[k].zombie) {
            self.pause(g, 0.6);
            // Being blown away (Snort) isn't falling: condition 3 is no
            // `game_over_target`. The fight is over as if they had run
            // (estimated when some fell and others were blown away).
            if g.d.game == 6 && self.heroes().any(|i| self.units[i].away && self.units[i].hp > 0) {
                return Some(Outcome::Fled);
            }
            return Some(Outcome::Lost);
        }
        if self.foes_up().is_empty() && self.units.iter().any(|u| u.ends && u.fade > 0.0) {
            self.plays_done(g);
        }
        if self.foes_up().is_empty() && self.story_goes_on() {
            return None;
        }
        if self.foes_up().is_empty() && self.units.iter().any(|u| u.ends && u.monster == KEFKA) && g.d.game == 6 {
            // Nobody cheers: from the dimmed sky straight to black.
            return Some(Outcome::Won);
        }
        if self.foes_up().is_empty() {
            self.pause(g, 0.5);
            self.won(g);
            return Some(Outcome::Won);
        }
        None
    }
    /// The end of a won fight: the spoils, or for the story's fights marked
    /// NoResultNoSave only the fanfare (and not even that with NoFanfare).
    fn won(&mut self, g: &mut Game) {
        // The map's music playing on is not cut by the fanfare either.
        let quiet = self.keep_music || self.flags.contains(&NO_FANFARE) || self.flags.contains(&NO_FANFARE_NO_RESULT);
        if !(self.flags.contains(&NO_RESULT) || self.flags.contains(&NO_FANFARE_NO_RESULT)) {
            return self.victory(g);
        }
        g.auto_battle = false;
        if !quiet {
            if let n @ 1.. = g.d.bgm_constant("BGM_BATTLE_WIN") {
                g.music(n);
            }
            for i in self.heroes_up() {
                self.units[i].pose = "Win_00";
            }
            self.pause(g, 2.0);
        }
    }

    // ---- FFVI's battle scripts: story_fight.rs --------------------------------
    /// A battle script's words: the field's message window, low on the
    /// screen with the speaker's name (story_cha), over the fight; each page
    /// waits for the button (the original at the Whelk: "Hold it!").
    fn talk(&mut self, g: &mut Game, key: &str) {
        let who = g.d.speaker(key).map(str::to_string);
        let text = g.d.msg(key).to_string();
        crate::trace::event("msg", key);
        let at = std::mem::replace(&mut g.msg_at, 2);
        for (p, stops) in g.pages_stops(&text) {
            let total: usize = p.iter().map(|l| l.chars().count()).sum();
            let mut shown = 0.0f32;
            let mut stop = stops.iter().copied();
            let mut wait_at = stop.next().unwrap_or(total);
            loop {
                self.draw(g);
                g.draw_message_as(who.as_deref(), &p, shown as usize, false);
                g.end_frame();
                shown = (shown + 1.5).min(wait_at as f32);
                if g.hit(pad::OK) {
                    if (shown as usize) < wait_at {
                        shown = wait_at as f32;
                    } else if wait_at < total {
                        wait_at = stop.next().unwrap_or(total);
                    } else {
                        break;
                    }
                }
            }
        }
        g.msg_at = at;
    }

    // ---- fights the story plays by itself ------------------------------------
    /// The battle script of a fight marked Auto: `monster_party.script_name`
    /// names a row of `script`, whose file lies in `ai/`.
    fn event_code(&self, g: &Game, party: i32) -> Option<Vec<(String, Vec<i32>, Vec<f32>)>> {
        let id = g.d.i("monster_party", party, "script_name");
        let name = g.d.s("script", id, "script_name").to_lowercase();
        if id == 0 || name.is_empty() || name == "none" {
            return None;
        }
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::games::resolve(&g.d.root.join("ai").join(format!("{name}.json")))).ok()?).ok()?;
        let nums = |o: &serde_json::Value, k: &str| -> Vec<f64> { o[k].as_array().into_iter().flatten().map(|x| x.as_f64().unwrap_or(0.0)).collect() };
        let lines = v["Mnemonics"].as_array()?.iter().map(|m| {
            let o = &m["operands"];
            let mut i: Vec<i32> = nums(o, "iValues").iter().map(|&x| x as i32).collect();
            let mut r: Vec<f32> = nums(o, "rValues").iter().map(|&x| x as f32).collect();
            i.resize(8, 0);
            r.resize(8, 0.0);
            (m["mnemonic"].as_str().unwrap_or("").to_string(), i, r)
        });
        Some(lines.collect())
    }
    /// Who a battle script means: side 1 the party (by character number, 0
    /// for the first standing), side 2 the monsters (by their place 1-9, 0 for
    /// the first standing).
    fn script_unit(&self, g: &Game, side: i32, who: i32) -> Option<usize> {
        if side == 1 {
            let heroes = self.heroes_up();
            heroes.iter().copied().find(|&k| self.units[k].hero.is_some_and(|h| g.s.party.get(h).is_some_and(|c| c.cid == who))).or_else(|| heroes.first().copied())
        } else {
            let foes = self.foes_up();
            foes.iter().copied().find(|&k| self.units[k].place as i32 == who - 1).or_else(|| foes.first().copied())
        }
    }
    /// Plays a fight's own script (FFIV's Red Wings fights in the opening):
    /// everyone does what it says, the player gives no orders.  `None` when
    /// the script leaves foes standing, so the fight goes on as usual.
    fn run_event(&mut self, g: &mut Game, code: &[(String, Vec<i32>, Vec<f32>)]) -> Option<Outcome> {
        self.pause(g, 0.15);
        let mut pc = 0usize;
        let mut calls: Vec<usize> = Vec::new();
        let mut steps = 0;
        while pc < code.len() && steps < 500 {
            steps += 1;
            let (name, i, r) = &code[pc];
            pc += 1;
            match name.as_str() {
                "Exit" | "BattleForceExit" => break,
                "Call" => {
                    calls.push(pc);
                    pc = i[0].max(0) as usize;
                }
                "Return" => match calls.pop() {
                    Some(back) => pc = back,
                    None => break,
                },
                "Wait" => self.pause(g, r[0]),
                "PlaySE" => g.se(i[0]),
                // side, who, ability (1 = attack), target side, target
                "BattleAction" => {
                    let (Some(a), Some(t)) = (self.script_unit(g, i[0], i[1]), self.script_unit(g, i[3], i[4])) else { continue };
                    if i[2] <= 1 {
                        self.attack(g, a, t);
                    } else {
                        self.cast(g, a, i[2], t, None);
                    }
                    if self.heroes_up().is_empty() {
                        self.pause(g, 0.6);
                        return Some(Outcome::Lost);
                    }
                }
                // side, who (0 = all), condition: KO wipes the foes out.
                "BattleCondition" => {
                    let all: Vec<usize> = if i[0] == 1 { self.heroes_up() } else { self.foes_up() };
                    let hit: Vec<usize> = if i[1] == 0 { all } else { self.script_unit(g, i[0], i[1]).into_iter().collect() };
                    for k in hit {
                        self.inflict(&g.d, k, i[2]);
                    }
                    self.pause(g, 0.8);
                }
                _ => {}
            }
        }
        if !self.foes_up().is_empty() {
            return None;
        }
        self.pause(g, 0.5);
        self.won(g);
        Some(Outcome::Won)
    }
    fn end_of_round(&mut self, g: &mut Game) -> Option<Outcome> {
        let mut hurt = false;
        for i in 0..self.units.len() {
            if !self.units[i].up() {
                continue;
            }
            if self.units[i].has(POISON()) {
                let n = (self.units[i].mhp / 16).max(1);
                self.hurt(i, n);
                self.pop(i, n.to_string(), GREEN);
                hurt = true;
            }
            if g.d.game == 1 && self.units[i].has(29) {
                // Beasts that knit their wounds.
                let n = (self.units[i].mhp / 20).max(1);
                let u = &mut self.units[i];
                if u.hp < u.mhp {
                    u.hp = (u.hp + n).min(u.mhp);
                }
            }
            // Sleep and the like wear off by themselves.
            let mut woke = Vec::new();
            for c in &mut self.units[i].cond {
                c.1 += 1;
                let v = match cond_kind(c.0) {
                    Some(Cond::Sleep) => 80,
                    Some(Cond::Paralysis) => 10,
                    Some(Cond::Confuse) => 25,
                    _ => 0,
                };
                if v > 0 && g.rng.range(0, 99) < v {
                    woke.push(c.0);
                }
            }
            self.units[i].cond.retain(|c| !woke.contains(&c.0));
        }
        if hurt {
            self.pause(g, 0.7);
        }
        self.over(g)
    }
    fn hurt(&mut self, i: usize, n: i32) {
        if self.six_game {
            return self.six_hurt(i, n);
        }
        let u = &mut self.units[i];
        u.hp = (u.hp - n).clamp(0, u.mhp.max(u.hp));
        if u.hp == 0 {
            u.cond.clear();
            u.fell = true;
            u.cond.push((KO(), 0));
        } else if n > 0 {
            u.cond.retain(|c| c.0 != SLEEP() && c.0 != CONFUSE());
        }
    }
    fn inflict(&mut self, d: &Data, i: usize, c: i32) {
        if self.six_game {
            return self.six_inflict(d, i, c);
        }
        let u = &mut self.units[i];
        if !u.has(c) {
            let kind = |k: i32| d.i("condition", k, "condition_type");
            // What one already is keeps some out (`condition_group_id`).
            if c != KO() && u.cond.iter().any(|k| d.cond_group(d.i("condition", k.0, "condition_group_id")).contains(&c)) {
                return;
            }
            // Haste and slow undo one another.
            match (d.game, kind(c)) {
                (1, 15) => u.cond.retain(|k| k.0 != 16 && k.0 != 17),
                (1, 16 | 105) if u.has(15) => {
                    u.cond.retain(|k| k.0 != 15);
                    return;
                }
                (5, 15) => u.cond.retain(|k| kind(k.0) != 16),
                (5, 16) => u.cond.retain(|k| kind(k.0) != 15),
                _ => {}
            }
            u.fell |= c == KO();
            u.cond.push((c, 0));
        } else if d.game <= 2 && matches!(c, 19..=22 | 12..=14) && u.cond.iter().filter(|k| k.0 == c).count() < 4 {
            u.cond.push((c, 0));
        }
        if d.game == 1 && c == 30 {
            u.mhp += 200;
            u.hp += 200;
        }
        if c == KO() || (c == STONE() && u.hero.is_none()) {
            u.hp = 0;
            u.cond = vec![(KO(), 0)];
        }
    }

    /// What a foe does this time.
    fn foe_choice(&mut self, g: &mut Game, i: usize) -> Act {
        let heroes = self.heroes_up();
        if heroes.is_empty() {
            return Act::Nothing;
        }
        let w: Vec<i32> = heroes.iter().map(|&h| [100, 50, 25, 25][self.units[h].hero.unwrap().min(3)]).collect();
        let target = heroes[g.rng.weighted(&w)];
        if let Some(a) = if self.six_game { self.six_will(g, i) } else { None } {
            return a;
        }
        if !self.six_game && self.units[i].has(CONFUSE()) {
            let all: Vec<usize> = (0..self.units.len()).filter(|&k| k != i && self.units[k].up()).collect();
            return Act::Attack(all[g.rng.range(0, all.len() as i32 - 1) as usize]);
        }
        let ai = g.d.i("monster", self.units[i].monster, "script_id");
        let name = g.d.s("monster_ai_script", ai, "script_name").to_lowercase();
        let script = std::fs::read(g.d.root.join("ai").join(format!("{name}.json"))).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
        if matches!(g.d.game, 5 | 6) {
            if let Some(v) = &script {
                if let Some(mut acts) = self.six_script(g, i, v, Ev::Turn, target) {
                    self.units[i].ai_acted = true;
                    if acts.is_empty() {
                        return Act::Nothing;
                    }
                    let first = acts.remove(0);
                    self.extra.extend(acts.into_iter().map(|a| (i, a)));
                    return first;
                }
            }
        }
        let table = script.and_then(|v| {
            let m = v["Mnemonics"].as_array()?.iter().find(|m| m["mnemonic"] == "Act")?.clone();
            let nums = |k: &str| -> Vec<i32> { m["operands"][k].as_array().into_iter().flatten().map(|x| x.as_f64().unwrap_or(0.0) as i32).collect() };
            Some((nums("iValues"), nums("rValues")))
        });
        let Some(t) = table else { return Act::Attack(target) };
        self.ai_act(g, i, target, t)
    }
    /// The battle script of unit `i`, if its monster has one.
    fn script_of(&self, g: &Game, i: usize) -> Option<serde_json::Value> {
        let ai = g.d.i("monster", self.units[i].monster, "script_id");
        let name = g.d.s("monster_ai_script", ai, "script_name").to_lowercase();
        std::fs::read(g.d.root.join("ai").join(format!("{name}.json"))).ok().and_then(|b| serde_json::from_slice(&b).ok())
    }
    /// FFVI's battle scripts (docs/ff6/BATTLE.md, "Monster scripts").  The
    /// script is read from the top each time the monster has a turn, is hit
    /// or falls.  Condition lines jump to the line their last number names
    /// when they hold (IsMyCondition 12 → its "混乱" (confused) label,
    /// IsCheckHp, IsVariableComparison, DamagedJump, IsRecevieAbility …) and
    /// fall through when not.  The first StartTable … EndTable reached holds
    /// what the monster may do: Act and LoopAct on its turn, the
    /// CounterAct family when hit, FinalAttackAct when it falls.  Several
    /// Act lines in a table take turns (Vargas: attack, Gale Cut, attack).
    /// Returns None when no table is reached.
    fn six_script(&mut self, g: &mut Game, i: usize, v: &serde_json::Value, ev: Ev, target: usize) -> Option<Vec<Act>> {
        let ms = v["Mnemonics"].as_array()?;
        let nums = |m: &serde_json::Value, k: &str| -> Vec<i32> { m["operands"][k].as_array().into_iter().flatten().map(|x| x.as_f64().unwrap_or(0.0) as i32).collect() };
        let hit = match ev {
            Ev::Hit(h) => h,
            _ => Struck::default(),
        };
        let mut pc = 0usize;
        let mut table: Option<usize> = None;
        let mut lines: Vec<(String, Vec<i32>, Vec<i32>)> = Vec::new();
        // The words each line says as it is used (an Act's sValues).
        let mut said: Vec<Vec<String>> = Vec::new();
        for _ in 0..4096 {
            let Some(m) = ms.get(pc) else { break };
            pc += 1;
            let name = m["mnemonic"].as_str().unwrap_or("");
            let iv = nums(m, "iValues");
            let rv = nums(m, "rValues");
            let op = m["operands"]["sValues"].as_array().and_then(|s| s.iter().filter_map(|x| x.as_str()).find(|x| !x.is_empty()).map(str::to_string)).unwrap_or_default();
            let a = |k: usize| iv.get(k).copied().unwrap_or(0);
            let side = |s: i32| -> Vec<usize> { if s == 1 { self.heroes_up() } else { self.foes_up() } };
            let holds = match name {
                "IsMyCondition" => Some((self.units[i].has(a(0)), a(1))),
                "IsNotCondition" => Some((!self.has_type(&g.d, i, a(0)), a(1))),
                "IsCheckHp" => Some((compare(self.units[i].hp, &op, a(0)), a(1))),
                "IsVariableComparison" => Some((compare(self.units[i].ai_vars[a(0).clamp(0, 15) as usize], &op, a(1)), a(2))),
                "IsOnlyAlive" => Some((self.foes_open() == vec![i], a(0))),
                // Its seconds count again from each time it jumps (Ymir's
                // head goes in and comes out every ten seconds).
                "IsTimerJump" => {
                    let due = self.clock - self.units[i].ai_timer >= rv.first().copied().unwrap_or(0) as f32;
                    if due && matches!(ev, Ev::Turn) {
                        self.units[i].ai_timer = self.clock;
                    }
                    Some((due, a(0)))
                }
                // [side, who, condition, line, 1 has it / 0 hasn't]: side 2
                // with who 1-9 is the monster in that place of the formation
                // (Ymir's shell asks whether its head, place 2, is hidden);
                // otherwise read as about the monster itself (estimated).
                "IsCondition" => {
                    let k = self.placed(a(0), a(1)).unwrap_or(i);
                    Some((self.units[k].has(a(2)) == (a(4) == 1), a(3)))
                }
                // Weak to element n now, and struck by element n (Number 024
                // shifts its weakness when hit).
                "IsWeakCheck" => Some((self.units[i].weak.contains(&a(0)), a(1))),
                "IsReverseAttribute" => Some((hit.el != 0 && hit.el == a(0), a(1))),
                // The monster itself has just acted (the original asks whether
                // it chose a move): Ultros counts his turns by it.
                "IsEnemyAttackJump" => Some((matches!(ev, Ev::Turn), a(0))),
                "IsEnemyUnitIndex" => Some((self.units[i].place + 1 == a(0), a(1))),
                // [side, level, line]: the party's average level at most n (estimated).
                "IsLevelCheck" => Some((g.s.average_level() <= a(1), a(2))),
                // Reflect.
                "IsCheckEnemyConditionAllReflex" => Some((self.heroes_up().iter().all(|&k| self.has_type(&g.d, k, 413)), a(0))),
                "IsCheckPlayerConditionAll" => Some((self.heroes_up().iter().all(|&k| self.units[k].has(a(0))), a(1))),
                "IsCheckMp" => Some((compare(self.units[i].mp, &op, a(0)), a(1))),
                // [side, slot, line, 2]: the monster in that place (counted
                // from 1) has fallen (estimated reading).
                "IsUnitAlive" => Some((self.foes().any(|k| self.units[k].place + 1 == a(1) && !self.units[k].up()) == (a(3) == 2), a(2))),
                "IsGroupAlive" => Some((self.foes().filter(|&k| self.units[k].monster == self.units[i].monster).all(|k| self.units[k].up()), a(0))),
                "IsUnitAliveCount" => Some((compare(side(a(0)).len() as i32, &op, a(1)), a(2))),
                // [side, condition type, 1 has it / 0 hasn't, line]: anyone there.
                "IsCheckUnitStatus" => Some((side(a(0)).iter().chain(self.heroes().filter(|&h| a(0) == 1 && !self.units[h].up()).collect::<Vec<_>>().iter()).any(|&k| self.has_type(&g.d, k, a(1)) == (a(2) == 1)), a(3))),
                // An ally in that place was struck: its friend answers.
                "IsReverseUnit" => Some((hit.who != usize::MAX && hit.who != i && self.placed(a(0), a(1)) == Some(hit.who), a(2))),
                "IsCheckPlayerId" => Some((self.heroes().any(|h| self.units[h].hero.is_some_and(|p| g.s.party.get(p).is_some_and(|c| c.cid == a(0)))), a(1))),
                "IsCheckMonsterPTId" => Some((self.formation == a(0), a(1))),
                "DamagedJump" => Some((hit.damaged, a(0))),
                // A theft that came off counts as a hit too (the merchant's and
                // the cadet's clothes).
                "IsRecevieAttackByHit" => Some((hit.damaged && hit.physical || hit.ab == 8 && self.units[i].robbed, a(0))),
                "IsRecevieAbility" | "IsRecevieAbilitySystem" => Some((hit.by != usize::MAX && hit.ab == a(0), a(1))),
                "IsRecevieItem" => Some((hit.item != 0 && hit.item == a(0), a(1))),
                "IsCheckReceiveCommand" | "IsReceiveCommand" => Some((hit.kind != 0 && hit.kind == a(0), a(1))),
                "IsCounterTypeId" => Some((hit.kind != 0 && (a(0) == 1 && hit.physical || a(0) == 2 && !hit.physical), a(1))),
                // FFV: [mode, line] when the script's mode is n (Metamorph's
                // shapes).
                "IsModeSelecting" => Some((self.units[i].ai_mode == a(0), a(1))),
                // FFV: [1 fight / 2 magic / 3 item, line] (estimated).
                "IsCounterTypeIdAllSystemType" => Some((hit.kind != 0 && match a(0) { 1 => hit.physical, 3 => hit.item != 0, _ => !hit.physical && hit.item == 0 }, a(1))),
                // FFV: [side, parameter, 0 = / 1 > / 2 <, value, line]; read
                // as the monster's own HP (estimated: Byblos's 800).
                "IsParameterValue" => Some((match a(2) { 0 => self.units[i].hp == a(3), 1 => self.units[i].hp > a(3), _ => self.units[i].hp < a(3) }, a(4))),
                // FFV: [element, line] when struck by that element.
                "IsRecevieAttribute" => Some((hit.el != 0 && hit.el == a(0), a(1))),
                _ => None,
            };
            if let Some((yes, to)) = holds {
                if yes && to > 0 {
                    pc = to as usize;
                }
                continue;
            }
            match name {
                "JumpBattleAI" if a(0) > 0 => pc = a(0) as usize,
                "JumpBattleAI" | "Exit" | "EndTable" => break,
                "StartTable" => {
                    table = Some(pc - 1);
                    lines.clear();
                    said.clear();
                }
                "VariableAssign" => self.units[i].ai_vars[a(0).clamp(0, 15) as usize] = a(1),
                // [side, place, condition type]: Naked (668) leaves the
                // merchant or the cadet in his birthday suit, monster 316.
                "IsUnitAddCondition" if a(2) == 668 => {
                    if let Some(k) = self.placed(a(0), a(1)) {
                        self.looks_like(g, k, 316);
                    }
                }
                "IsUnitAddCondition" => {
                    if let (Some(k), Some(c)) = (self.placed(a(0), a(1)), g.d.cond_of_type(a(2))) {
                        self.inflict(&g.d, k, c);
                    }
                }
                // What it was about to do is off: its gauge starts over.
                "MonsterActRemove" => {
                    if let Some(x) = self.atb.get_mut(i) {
                        *x = 0.0;
                    }
                    self.units[i].ai_rot.retain(|x| x.0 as i32 != a(0));
                }
                "ModeSet" => self.units[i].ai_mode = a(0),
                "ModeCount" => self.units[i].ai_mode += 1,
                "ExecMsg" => self.units[i].ai_msg_secs = rv.first().copied().unwrap_or(2).max(1) as f32,
                "AttackAfterMes" if self.units[i].ai_after_said => {}
                "AttackAfterMes" => self.units[i].ai_after = m["operands"]["sValues"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| !x.is_empty()).map(str::to_string).collect(),
                "DeleteExecMsg" => {
                    self.units[i].ai_after.clear();
                    self.units[i].ai_msg_secs = 0.0;
                }
                // Every n seconds the variable goes up by one (estimated).
                "TimerAddValiable" if a(1) > 0 && table.is_none() => {
                    let k = a(0).clamp(0, 15) as usize;
                    self.units[i].ai_vars[k] = (self.clock / a(1) as f32) as i32;
                }
                "ValueCalc" => {
                    let k = a(0).clamp(0, 15) as usize;
                    let v = &mut self.units[i].ai_vars[k];
                    *v = if op.contains('－') || op.contains('-') { *v - a(1) } else { *v + a(1) };
                }
                _ if table.is_some() => {
                    lines.push((name.to_string(), iv.clone(), rv.clone()));
                    let words: Vec<String> = m["operands"]["sValues"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).filter(|x| !x.is_empty() && g.d.has_msg(x)).map(str::to_string).collect();
                    said.push(words);
                }
                _ => {}
            }
        }
        let t = table?;
        let pick = |g: &mut Game, abs: &[i32], rates: &[i32]| -> Option<i32> {
            let n = abs.len().min(rates.len());
            if n == 0 || rates[..n].iter().all(|&r| r <= 0) {
                return abs.first().copied();
            }
            Some(abs[g.rng.weighted(&rates[..n])])
        };
        let mut chosen: Vec<(i32, usize)> = Vec::new();
        let mut named: Vec<(i32, usize)> = Vec::new();
        match ev {
            Ev::Turn => {
                let first = !self.units[i].ai_acted;
                // A timed move comes first once its seconds have gone by since
                // the last one: [seconds, moves...] [0, rates...].
                let timed = lines.iter().find(|l| l.0 == "TimerAttackAct" && self.clock - self.units[i].ai_timer >= l.1.first().copied().unwrap_or(0) as f32);
                let turns: Vec<&(String, Vec<i32>, Vec<i32>)> = lines.iter().filter(|l| matches!(l.0.as_str(), "Act" | "LoopAct" | "ActForTarget" | "IsConditionAct" | "IsUsedConditionTargetAct" | "ActForConditionTarget" | "ActForConditionTargetOnTurn") || first && matches!(l.0.as_str(), "FirstAttackAct" | "FirstLoopAttackAct")).collect();
                let opening: Vec<&&(String, Vec<i32>, Vec<i32>)> = turns.iter().filter(|l| matches!(l.0.as_str(), "FirstAttackAct" | "FirstLoopAttackAct")).collect();
                let line = if let Some(l) = timed {
                    self.units[i].ai_timer = self.clock;
                    Some(l)
                } else if let Some(l) = opening.first() {
                    Some(**l)
                } else {
                    let turns: Vec<_> = turns.into_iter().filter(|l| !l.0.starts_with("First")).collect();
                    (!turns.is_empty()).then(|| {
                        let r = self.units[i].ai_rot.iter().position(|x| x.0 == t);
                        let k = r.map_or(0, |r| self.units[i].ai_rot[r].1) % turns.len();
                        match r {
                            Some(r) => self.units[i].ai_rot[r].1 = k + 1,
                            None => self.units[i].ai_rot.push((t, 1)),
                        }
                        turns[k]
                    })
                };
                if let Some(l) = line {
                    // Its words first, if the script lets them show (ExecMsg).
                    let k = lines.iter().position(|x| std::ptr::eq(x, l)).unwrap_or(usize::MAX);
                    if let Some(words) = said.get(k).filter(|w| !w.is_empty()) {
                        let secs = if self.units[i].ai_msg_secs > 0.0 { self.units[i].ai_msg_secs } else { 1.5 };
                        for w in words.clone() {
                            self.banner = g.fill_text(g.d.msg(&w));
                            self.wait(g, secs);
                        }
                        self.banner.clear();
                    }
                    let (name, iv, rv) = l;
                    match name.as_str() {
                        "LoopAct" | "FirstLoopAttackAct" => chosen.extend(iv.iter().map(|&ab| (ab, target))),
                        "TimerAttackAct" => chosen.extend(pick(g, &iv[1.min(iv.len())..], &rv[1.min(rv.len())..]).map(|ab| (ab, target))),
                        // [side, place, move]: at the monster in that place of
                        // the formation, whatever the move's own reach (Ymir's
                        // shell at its head); else at the hero.
                        "ActForTarget" => match self.placed(iv[0], iv[1]) {
                            Some(k) => named.push((iv.get(2).copied().unwrap_or(1), k)),
                            None => chosen.push((iv.get(2).copied().unwrap_or(1), target)),
                        },
                        // [condition type, move] at those who have it.
                        "IsUsedConditionTargetAct" => {
                            if let Some(k) = self.heroes_up().into_iter().find(|&k| self.has_type(&g.d, k, iv[0])) {
                                chosen.push((iv.get(1).copied().unwrap_or(1), k));
                            }
                        }
                        // [condition type, moves...] one of them, at a hero who has it.
                        "ActForConditionTargetOnTurn" => {
                            if let Some(k) = self.heroes_up().into_iter().find(|&k| self.has_type(&g.d, k, iv[0])) {
                                chosen.extend(pick(g, &iv[1..], &rv[1.min(rv.len())..]).map(|ab| (ab, k)));
                            }
                        }
                        // FFV: [condition type, move] at a hero who has it.
                        "ActForConditionTarget" => {
                            if let Some(k) = self.heroes().find(|&k| self.has_type(&g.d, k, iv[0])) {
                                chosen.push((iv.get(1).copied().unwrap_or(1), k));
                            }
                        }
                        "IsConditionAct" => {
                            // 0 the monster itself, 1 the party, 2 its own side.
                            let mut who: Vec<usize> = match iv[0] {
                                0 => vec![i],
                                1 => self.heroes().collect(),
                                _ => self.foes_up(),
                            };
                            who.retain(|&k| self.has_type(&g.d, k, iv[1]));
                            if !who.is_empty() {
                                let k = who[g.rng.range(0, who.len() as i32 - 1) as usize];
                                chosen.push((iv.get(2).copied().unwrap_or(1), k));
                            }
                        }
                        _ => chosen.extend(pick(g, iv, rv).map(|ab| (ab, target))),
                    }
                }
            }
            Ev::Hit(h) => {
                let by = if h.by < self.units.len() { h.by } else { target };
                let ok: Vec<&(String, Vec<i32>, Vec<i32>)> = lines
                    .iter()
                    .filter(|(n, iv, _)| match n.as_str() {
                        "CounterAct" | "CounterActAll" | "CounterActRandom" | "CounterPlayerAct" | "AllActForCounter" => true,
                        "DamagedCounterAct" => h.damaged,
                        "CounterActByHit" => h.physical,
                        "CounterActReceiveCommand" => h.kind == iv[0],
                        "CounterActByAbility" => h.ab == iv[0],
                        "CounterActAttribute" | "CounterActAttributeMultiAbility" => h.el != 0 && h.el == iv[0],
                        "CounterActByForAiTypeId" => h.kind == iv[0],
                        "CounterActAnyConditionTarget" => true,
                        // FFV's own counters.
                        "TargetedHitAllCounterAct" | "TargetedHitAllCounterActOne" | "AllActForCounterOne" => true,
                        "DamagedCounterActOne" => h.damaged,
                        "CounterActRecevieAbility" | "CounterActByAbilityOne" => h.ab == iv[0],
                        _ => false,
                    })
                    .collect();
                if !ok.is_empty() {
                    let r = self.units[i].ai_rot.iter().position(|x| x.0 == t + 100_000);
                    let k = r.map_or(0, |r| self.units[i].ai_rot[r].1) % ok.len();
                    match r {
                        Some(r) => self.units[i].ai_rot[r].1 = k + 1,
                        None => self.units[i].ai_rot.push((t + 100_000, 1)),
                    }
                    let (n, iv, rv) = ok[k];
                    // Those naming a command or an ability put it first, with
                    // a rate of 0.
                    let skip = match n.as_str() {
                        "CounterActReceiveCommand" | "CounterActByAbility" | "CounterActRecevieAbility" | "CounterActByAbilityOne" | "CounterActAttribute" | "CounterActAttributeMultiAbility" | "CounterActByForAiTypeId" => 1,
                        "CounterActAnyConditionTarget" => 2,
                        _ => 0,
                    };
                    let (abs, rates) = (&iv[skip.min(iv.len())..], &rv[skip.min(rv.len())..]);
                    // [side, condition, moves...]: at someone of that side who
                    // has the condition, else back at the striker.
                    let at = if n == "CounterActAnyConditionTarget" {
                        let who: Vec<usize> = if iv[0] == 1 { self.heroes_up() } else { self.foes_up() };
                        who.into_iter().find(|&k| self.units[k].has(iv[1])).unwrap_or(by)
                    } else {
                        by
                    };
                    chosen.extend(pick(g, abs, rates).map(|ab| (ab, at)));
                }
            }
            Ev::Death => {
                for (n, iv, rv) in &lines {
                    match n.as_str() {
                        "FinalAttackAct" => chosen.extend(pick(g, iv, rv).map(|ab| (ab, target))),
                        "FinalLoopAttackAct" => chosen.extend(iv.iter().map(|&ab| (ab, target))),
                        _ => {}
                    }
                }
            }
        }
        let mut acts: Vec<Act> = chosen.into_iter().filter_map(|(ab, t)| self.ai_ability(g, i, t, ab)).collect();
        acts.extend(named.into_iter().map(|(ab, target)| Act::Cast { ab, target, level: -1 }));
        Some(acts)
    }
    /// FFVI scripts' [side, place]: the monster in that place (1-9) of the
    /// formation, when side is 2.
    /// A foe wears another monster's picture and name from here on.
    fn looks_like(&mut self, g: &Game, k: usize, monster: i32) {
        let Some(p) = monster_picture(&g.d, monster) else { return };
        self.shadows.push(ground_shadow(&p));
        let feet = self.units[k].y;
        let u = &mut self.units[k];
        (u.w, u.h, u.sprite, u.y) = (p.w, p.h, self.pics.len(), feet);
        u.name = crate::data::strip(g.d.msg(g.d.s("monster", monster, "mes_id_name")));
        self.pics.push(p);
    }
    /// Has a condition of this type (`condition.csv`, condition_type): some
    /// script lines name the type, others the row.
    fn has_type(&self, d: &Data, k: usize, ty: i32) -> bool {
        self.units[k].cond.iter().any(|c| d.i("condition", c.0, "condition_type") == ty)
    }
    fn placed(&self, side: i32, place: i32) -> Option<usize> {
        if side != 2 || !(1..=9).contains(&place) {
            return None;
        }
        self.foes().find(|&k| self.units[k].place == place - 1 && !self.units[k].gone && self.units[k].hp > 0)
    }
    /// What a monster's script line does after the battle so far: counters
    /// from those a hero struck, last attacks from those who fell.
    fn six_react(&mut self, g: &mut Game, i: usize, act: Act, before: &[(i32, Vec<(i32, i32)>, bool)], no_escape: bool) -> Option<Outcome> {
        let mut hit = Struck { by: i, ..Struck::default() };
        match act {
            // Steal is a move of its own (8), not a blow: Locke's merchant
            // and soldier in South Figaro answer to it.
            Act::Steal { mug: false, .. } => (hit.kind, hit.ab) = (4, 8),
            Act::Attack(_) | Act::Jump(_) | Act::Steal { .. } => (hit.kind, hit.ab, hit.physical) = (4, 1, true),
            Act::Cast { ab, .. } => {
                hit.ab = ab;
                hit.el = g.d.i("ability", ab, "attribute_id");
                hit.kind = g.d.i("ability", ab, "type_id");
            }
            Act::Throw { content, .. } => (hit.kind, hit.ab, hit.item, hit.physical) = (-1, 10, crate::data::kind_value(g.d.kind(content)), true),
            Act::Tool { content, .. } | Act::Item { content, .. } => (hit.kind, hit.item) = (-1, crate::data::kind_value(g.d.kind(content))),
            _ => return None,
        }
        for k in self.foes().collect::<Vec<_>>() {
            let Some((hp0, c0, up0)) = before.get(k) else { continue };
            let u = &self.units[k];
            let fell = *up0 && !u.up();
            // Whoever is aimed at notices, even when nothing changes (Gau at
            // full health, given dried meat).
            let aimed = matches!(act, Act::Steal { target, .. } | Act::Item { target, .. } | Act::Cast { target, .. } if target == k);
            if !fell && (!*up0 || (u.hp == *hp0 && u.cond == *c0 && !aimed)) {
                // Untouched, but a friend may answer for the one who was hit
                // (the Dream Stooges).
                if g.d.game == 6 && u.can_act() {
                    let friend = self.foes().filter(|&j| j != k).find(|&j| before.get(j).is_some_and(|b| b.2 && self.units[j].hp < b.0));
                    if let (Some(j), Some(v)) = (friend, self.script_of(g, k)) {
                        let (side, place) = (2, self.units[j].place + 1);
                        let asks = v["Mnemonics"].as_array().into_iter().flatten().any(|m| m["mnemonic"] == "IsReverseUnit" && m["operands"]["iValues"][0] == side && m["operands"]["iValues"][1] == place);
                        if asks {
                            let acts = self.six_script(g, k, &v, Ev::Hit(Struck { who: j, ..hit }), i).unwrap_or_default();
                            for a in acts {
                                if self.heroes_up().is_empty() {
                                    break;
                                }
                                if let Some(o) = self.act(g, k, a, no_escape) {
                                    return Some(o);
                                }
                            }
                        }
                    }
                }
                continue;
            }
            let ev = if fell { Ev::Death } else { Ev::Hit(Struck { damaged: u.hp < *hp0, ..hit }) };
            if !fell && !u.can_act() {
                continue;
            }
            let Some(v) = self.script_of(g, k) else { continue };
            let acts = self.six_script(g, k, &v, ev, i).unwrap_or_default();
            if std::env::var_os("FF1_TOUR").is_some() {
                eprintln!("tour: {} answers {ev:?} with {acts:?}", self.units[k].name);
            }
            for a in acts {
                if self.heroes_up().is_empty() {
                    break;
                }
                if let Some(o) = self.act(g, k, a, no_escape) {
                    return Some(o);
                }
            }
        }
        None
    }
    fn ai_act(&mut self, g: &mut Game, i: usize, target: usize, (acts, rates): (Vec<i32>, Vec<i32>)) -> Act {
        let n = acts.len().min(rates.len());
        if n == 0 {
            return Act::Attack(target);
        }
        let ab = acts[g.rng.weighted(&rates[..n])];
        self.ai_ability(g, i, target, ab).unwrap_or(Act::Nothing)
    }
    /// A monster's move by its ability number.  FFVI's 696 is "do nothing"
    /// (no name, no effect; the scripts give it as the other half of
    /// "counter 35% of the time").
    fn ai_ability(&mut self, g: &mut Game, i: usize, target: usize, ab: i32) -> Option<Act> {
        Some(match ab {
            696 if g.d.game == 6 => return None,
            // FFV's "do nothing" is 673 (the Skip command's ability).
            673 if g.d.game == 5 => return None,
            0 | 1 => Act::Attack(target),
            95 | 3 => {
                // Only the weak think of running from stronger people.
                if g.s.average_level() >= self.units[i].lv + 4 || self.units[i].hp * 2 < self.units[i].mhp {
                    Act::Flee
                } else {
                    Act::Attack(target)
                }
            }
            ab => {
                if self.units[i].has(SILENCE()) && g.d.i("ability", ab, "condition_group_id") == 4 {
                    return Some(Act::Attack(target));
                }
                let target = match g.d.i("ability", ab, "battle_renge_id") {
                    1 | 2 | 5 => i,
                    _ => target,
                };
                Act::Cast { ab, target, level: -1 }
            }
        })
    }

    /// The order a test wants given in place of a hero's own.
    fn told(&mut self, g: &mut Game, i: usize, act: Act) -> Act {
        let hero = self.units[i].hero;
        // `cast MOVE [1]` in a tour: the next hero to act does this instead,
        // to a foe (1: to themselves).
        let act = match g.probe.remove("cast").filter(|_| hero.is_some()) {
            Some(v) => Act::Cast { ab: v / 10, target: if v % 10 == 1 { i } else { self.foes_up().first().copied().unwrap_or(i) }, level: -1 },
            None => act,
        };
        // The story robot offers Gau (monsters 549 and 550) dried meat.
        let act = match self.foes_up().into_iter().find(|&k| hero.is_some() && g.probe.contains_key("feed") && matches!(self.units[k].monster, 549 | 550)) {
            Some(k) if g.s.items.iter().any(|i| i.0 == 24) => Act::Item { content: 24, target: k },
            _ => act,
        };
        act
    }
    /// Carries one action out.
    fn act(&mut self, g: &mut Game, i: usize, act: Act, no_escape: bool) -> Option<Outcome> {
        let hero = self.units[i].hero;
        let act = if self.six_game && hero.is_some() {
            self.six_will(g, i).unwrap_or(act)
        } else if hero.is_some() && self.units[i].has(CONFUSE()) {
            let all: Vec<usize> = (0..self.units.len()).filter(|&k| k != i && self.units[k].up()).collect();
            Act::Attack(all[g.rng.range(0, all.len() as i32 - 1) as usize])
        } else {
            act
        };
        if hero.is_some() && matches!(g.d.game, 5 | 6) && !matches!(act, Act::Nothing | Act::Flee) {
            self.last_hero = Some(act);
        }
        // FFVI's desperation attacks: a hero below 1/8 of their HP who
        // attacks may, 1 time in 16 and once a battle, use their own (Riot
        // Blade … the 228-239 in the character's ability group; SNES rule,
        // estimated).
        let act = match (act, hero) {
            (Act::Attack(t), Some(h)) if g.d.game == 6 && !self.desperate && self.mech.is_none() && self.units[i].hp * 8 < self.units[i].mhp && self.units[t].hero.is_none() && g.rng.range(0, 15) == 0 => {
                let grp = g.d.i("character_status", g.s.party[h].cid, "ability_random_group_id");
                let t2 = g.d.t("ability_random_group");
                match t2.ids.iter().map(|&r| t2.i(r, "ability_id")).find(|&a| t2.ids.iter().any(|&r| t2.i(r, "group_id") == grp && t2.i(r, "ability_id") == a) && (228..=239).contains(&a)) {
                    Some(ab) => {
                        self.desperate = true;
                        Act::Cast { ab, target: t, level: -1 }
                    }
                    None => act,
                }
            }
            _ => act,
        };
        if self.six_game {
            self.six_turn_to(i, act);
        }
        if self.six_game && self.dance_step(g, i, act) {
            return None;
        }
        match act {
            Act::Nothing | Act::Defend => {}
            Act::Tool { content, target } => self.use_thing(g, i, content, target, false),
            Act::Throw { content, target } => {
                if !g.s.take(content, 1) {
                    return None;
                }
                if let Kind::Weapon(w) = g.d.kind(content) {
                    // A thrown blade: a sure blow with its battle power,
                    // twice as hard as wielding it.
                    let mut a = self.units[i].clone();
                    (a.six.bp, a.six.arm, a.six.bp2, a.six.four, a.six.sure, a.six.raw) = (g.d.i("weapon", w, "attack"), w, 0, false, true, true);
                    self.step_out(g, i, true);
                    self.banner = g.d.plain_name(content);
                    self.pause(g, 0.3);
                    self.banner.clear();
                    let t = if self.units[target].up() { target } else { self.foes_open().first().copied()? };
                    let h = physical(&g.d, &mut g.rng, &a, &self.units[t]);
                    self.six_struck(g, t, h.hits > 0);
                    self.land(g, t, h.hits, h.dmg * 2);
                    self.step_out(g, i, false);
                } else {
                    self.use_thing(g, i, content, target, true);
                }
            }
            Act::Jump(target) => {
                let mut t = if self.units[target].up() { target } else { self.foes_open().first().copied()? };
                let mut a = self.units[i].clone();
                if g.d.game == 6 {
                    let spear = g.d.i("weapon", a.six.arm.max(1), "category_type") == 6;
                    (a.six.jump, a.six.four, a.six.sure) = (if spear { 4 } else { 3 }, false, true);
                } else {
                    a.six.bp = a.six.bp * 3 / 2;
                }
                // Up out of sight, then down on the foe; the Dragon Horn
                // comes down two to four times on foes at random (SNES-like,
                // estimated).
                let horn = self.units[i].hero.is_some_and(|h| g.s.party[h].wears(&g.d, crate::rules::relic::DRAGON_HORN) > 0);
                let falls = if horn { g.rng.range(2, 4) } else { 1 };
                self.step_out(g, i, true);
                self.units[i].fade = 0.0;
                self.pause(g, 0.5);
                for n in 0..falls {
                    if n > 0 {
                        let foes = self.foes_up();
                        let Some(&k) = foes.get(g.rng.range(0, foes.len() as i32 - 1).max(0) as usize) else { break };
                        t = k;
                        self.pause(g, 0.3);
                    }
                    let h = physical(&g.d, &mut g.rng, &a, &self.units[t]);
                    self.six_struck(g, t, h.hits > 0);
                    self.land(g, t, h.hits.max(1), h.dmg);
                }
                self.units[i].fade = 1.0;
                self.step_out(g, i, false);
            }
            // FFV's Catch: a monster below 1/8 of its HP (not a boss) is
            // taken along, one at a time (SNES rule, estimated); Release
            // lets it use one of its `release_ability_random_group_id`
            // moves on the foes and lets it go.
            Act::Catch(target) => {
                let u = &self.units[target];
                if u.up() && !u.boss && u.hp * 8 < u.mhp.max(1) {
                    g.s.caught = u.monster;
                    self.units[target].gone = true;
                    self.units[target].hp = 0;
                    self.banner = g.d.msg("MSG_SYSTEM_050").to_string();
                } else {
                    let k = if u.boss { "MSG_SYSTEM_079" } else { "MSG_SYSTEM_051" };
                    self.banner = g.d.msg(k).to_string();
                }
                self.pause(g, 0.9);
                self.banner.clear();
            }
            Act::Release(target) => {
                let m = std::mem::take(&mut g.s.caught);
                let grp = g.d.i("monster", m, "release_ability_random_group_id");
                let t = g.d.t("ability_random_group");
                let rows: Vec<(i32, i32)> = t.ids.iter().copied().filter(|&r| t.i(r, "group_id") == grp).map(|r| (t.i(r, "ability_id"), t.i(r, "invocation_rate").max(1))).collect();
                self.banner = crate::data::strip(g.d.msg(g.d.s("monster", m, "mes_id_name")));
                self.pause(g, 0.6);
                self.banner.clear();
                if rows.is_empty() {
                    let h = physical(&g.d, &mut g.rng, &self.units[i], &self.units[target]);
                    self.six_struck(g, target, h.hits > 0);
                    self.land(g, target, h.hits, h.dmg);
                } else {
                    let w: Vec<i32> = rows.iter().map(|r| r.1).collect();
                    let ab = rows[g.rng.weighted(&w)].0;
                    self.cast(g, i, ab, target, None);
                }
            }
            Act::Sketch(target) => {
                // One of the two moves the monster's group gives (its
                // `release_ability_random_group_id`), by their rates.
                let grp = g.d.i("monster", self.units[target].monster, "release_ability_random_group_id");
                let t = g.d.t("ability_random_group");
                let rows: Vec<i32> = t.ids.iter().copied().filter(|&r| t.i(r, "group_id") == grp).collect();
                let won = !rows.is_empty() && self.six_sketch(g, i, target);
                let t = g.d.t("ability_random_group");
                if !won {
                    self.banner = g.d.sys(17).to_string();
                    self.pause(g, 0.8);
                    self.banner.clear();
                    return None;
                }
                let w: Vec<i32> = rows.iter().map(|&r| t.i(r, "invocation_rate").max(1)).collect();
                let ab = t.i(rows[g.rng.weighted(&w)], "ability_id");
                let foe = self.foes_up().first().copied().unwrap_or(target);
                let to = if ab == 1 { foe } else { target };
                // The drawing has the monster's own strength.
                let own = (self.units[i].six, self.units[i].lv, self.units[i].st);
                let m = &self.units[target];
                let (six, lv, st) = (m.six, m.lv, m.st);
                (self.units[i].six, self.units[i].lv, self.units[i].st) = (six, lv, st);
                if ab == 1 {
                    // (a monster's vigor, which its table doesn't hold)
                    self.units[i].six.vig = 56 + g.rng.range(0, 7);
                    let h = physical(&g.d, &mut g.rng, &self.units[i], &self.units[to]);
                    self.six_struck(g, to, h.hits > 0);
                    self.land(g, to, h.hits, h.dmg);
                } else {
                    self.cast(g, i, ab, to, None);
                }
                (self.units[i].six, self.units[i].lv, self.units[i].st) = own;
            }
            Act::Flee => {
                if hero.is_none() {
                    self.units[i].gone = true;
                    self.banner = format!("{}: {}", self.units[i].name, g.d.sys(32));
                    g.se(17);
                    self.pause(g, 0.8);
                    self.banner.clear();
                    return None;
                }
                let foes = self.foes_up();
                let their = foes.iter().map(|&k| self.units[k].lv).sum::<i32>() / foes.len().max(1) as i32;
                let base = if g.s.average_level() > their { 50 } else { 30 };
                let ok = !no_escape && g.rng.range(0, 100) <= (self.units[i].luck + base).min(100);
                self.banner = g.d.sys(if ok { 18 } else { 19 }).to_string();
                if ok {
                    g.se(17);
                    for k in 0..30 {
                        for h in self.heroes_up() {
                            self.units[h].shift = k as f32 * 3.0 * self.units[h].way();
                        }
                        self.pause(g, 0.016);
                    }
                    return Some(Outcome::Fled);
                }
                self.pause(g, 0.8);
                self.banner.clear();
            }
            Act::Attack(t) if g.d.game == 6 && hero.is_some() => self.six_attack(g, i, t),
            Act::Attack(t) => self.attack(g, i, t),
            Act::Steal { target, mug } => self.steal(g, i, target, mug),
            Act::Cast { ab, target, level } => {
                let Some(ab) = self.foe_pays(g, i, ab) else { return None };
                // The later games pay with MP (`ability.use_value`).
                if let (Some(h), true) = (hero, level == MP_CAST) {
                    if self.units[i].has(SILENCE()) {
                        self.banner = g.d.sys(65).to_string();
                        self.pause(g, 0.8);
                        self.banner.clear();
                        return None;
                    }
                    let cost = g.s.party[h].mp_cost(&g.d, g.d.i("ability", ab, "use_value"));
                    let c = &mut g.s.party[h];
                    if c.mp < cost {
                        return None;
                    }
                    c.mp -= cost;
                    if g.d.game == 6 && g.d.i("ability", ab, "ability_group_id") == 2 {
                        self.summoned.push(h);
                    }
                }
                if let (Some(h), true) = (hero, level >= 0) {
                    if self.units[i].has(SILENCE()) {
                        self.banner = g.d.sys(65).to_string();
                        self.pause(g, 0.8);
                        self.banner.clear();
                        return None;
                    }
                    let c = &mut g.s.party[h].charges[level as usize];
                    if *c == 0 {
                        return None;
                    }
                    *c -= 1;
                }
                self.cast(g, i, ab, target, None);
                if hero.is_none() && g.d.game == 5 {
                    self.blue_learn(g, ab, target);
                }
            }
            Act::Item { content, target } => {
                let Kind::Item(it) = g.d.kind(content) else {
                    // Gear that holds a spell.
                    let ab = match g.d.kind(content) {
                        Kind::Weapon(w) => g.d.i("weapon", w, "trigger_ability_id"),
                        Kind::Armor(a) => g.d.i("armor", a, "trigger_ability_id"),
                        _ => 0,
                    };
                    if ab > 0 {
                        self.cast(g, i, ab, target, Some(g.d.plain_name(content)));
                    }
                    return None;
                };
                if !g.s.take(content, 1) {
                    return None;
                }
                let targets = self.reach(&mut g.rng, i, g.d.i("item", it, "battle_renge_id"), target);
                self.step_out(g, i, true);
                self.banner = g.d.plain_name(content);
                self.units[i].pose = "Win_00";
                self.effect(g, g.d.i("item", it, "battle_effect_asset_id"), i, &targets);
                let (fg, v) = (g.d.i("item", it, "battle_function_group_id"), g.d.i("item", it, "standard_value"));
                let own = if g.d.game == 6 { -it } else { 0 };
                for &t in &targets {
                    self.apply(g, i, t, own, fg, v);
                }
                self.units[i].pose = "Default_00";
                self.pause(g, 0.6);
                self.banner.clear();
                self.step_out(g, i, false);
            }
        }
        None
    }
    /// FFV's Learn: a monster's Blue Magic (spell group 9) that reaches
    /// a hero with Learn (the Blue Mage's own, or set) and who can still
    /// act is learnt by the whole party, "Learned (MAGC_N)!"
    /// (MSG_SYSTEM_057).
    fn blue_learn(&mut self, g: &mut Game, ab: i32, target: usize) {
        if g.d.i("ability", ab, "ability_group_id") != 9 || g.s.magic.contains(&ab) {
            return;
        }
        let wide_hit = g.d.i("ability", ab, "battle_renge_id");
        let reached: Vec<usize> = if matches!(wide_hit, 4 | 6 | 8) { self.heroes().collect() } else { vec![target] };
        let learner = reached.into_iter().find(|&k| self.units[k].up() && self.units[k].hero.is_some_and(|h| g.s.party[h].has_support(&g.d, crate::jobs::sup::LEARN)));
        if learner.is_some() {
            g.s.learn_magic(ab);
            let name = g.d.plain_name(g.d.content_of_ability(ab));
            self.banner = g.d.msg("MSG_SYSTEM_057").replace("(MAGC_N)", &name);
            self.wait(g, 1.2);
            self.banner.clear();
        }
    }
    /// A blow's outcome on `t`: a miss, or the damage shown.
    fn land(&mut self, g: &mut Game, t: usize, hits: i32, dmg: i32) {
        if hits == 0 {
            self.pop(t, g.d.sys(40).to_string(), GREY);
        } else {
            self.hurt(t, dmg);
            self.units[t].blink = 0.35;
            if dmg < 0 { self.pop(t, (-dmg).to_string(), GREEN) } else { self.pop(t, dmg.to_string(), WHITE) }
            if !self.units[t].up() && self.units[t].hero.is_none() {
                self.death_sound(g, t);
            }
        }
        self.wait(g, POP_SECS);
    }
    /// An item or machine used on its target(s): all foes for ranges that
    /// reach them all (FFVI's Bioblaster, Auto Crossbow).  `spend` takes one
    /// from the bag first (Throw's scrolls); a tool is kept.
    fn use_thing(&mut self, g: &mut Game, i: usize, content: i32, target: usize, spend: bool) {
        let Kind::Item(it) = g.d.kind(content) else { return };
        if spend && !g.s.take(content, 1) {
            return;
        }
        let targets = self.reach(&mut g.rng, i, g.d.i("item", it, "battle_renge_id"), target);
        if targets.is_empty() {
            return;
        }
        self.step_out(g, i, true);
        self.banner = g.d.plain_name(content);
        self.units[i].pose = "Win_00";
        self.effect(g, g.d.i("item", it, "battle_effect_asset_id"), i, &targets);
        let (fg, v) = (g.d.i("item", it, "battle_function_group_id"), g.d.i("item", it, "standard_value"));
        let own = if g.d.game == 6 { -it } else { 0 };
        self.shared = g.d.game == 6 && targets.len() > 1;
        for &t in &targets {
            self.apply(g, i, t, own, fg, v);
        }
        self.shared = false;
        self.units[i].pose = "Default_00";
        self.pause(g, 0.6);
        self.banner.clear();
        self.step_out(g, i, false);
    }
    /// Moves a figure sideways to `to` over six frames.
    fn slide_to(&mut self, g: &mut Game, i: usize, to: f32) {
        let from = self.units[i].shift;
        if from == to {
            return;
        }
        for k in 1..=6 {
            self.units[i].shift = from + (to - from) * k as f32 / 6.0;
            self.pause(g, 0.016);
        }
    }
    fn step_out(&mut self, g: &mut Game, i: usize, out: bool) {
        let aim = self.aim.take();
        // In Magitek armor the machine walks up to the foe it fires at and
        // back (anim logs of the original at Narshe: it stops where its foot
        // is the foe's width and 48 dots right of the foe's, on the foe's
        // row, about 0.37 s each way, stepping WalkL_00, 01, 02, 01).
        if self.mech.is_some() && self.units[i].hero.is_some() {
            let dest = if out { aim.map(|t| (self.units[t].x + self.units[t].w + 48, self.units[t].y)) } else { None };
            let home = self.walked.iter().position(|w| w.0 == i);
            let walk = match (dest, home) {
                (Some((x, y)), _) => Some((x as f32 - self.units[i].x as f32, y)),
                (None, Some(k)) if !out => Some((0.0, self.walked.remove(k).1)),
                _ => None,
            };
            if let Some((to_x, to_y)) = walk {
                if out {
                    self.walked.push((i, self.units[i].y));
                }
                let (fx, fy) = (self.units[i].shift, self.units[i].y as f32);
                let n = 22;
                for k in 1..=n {
                    let f = k as f32 / n as f32;
                    self.units[i].shift = fx + (to_x - fx) * f;
                    self.units[i].y = (fy + (to_y as f32 - fy) * f).round() as i32;
                    self.units[i].pose = ["WalkL_00", "WalkL_01", "WalkL_02", "WalkL_01"][(k / 5) % 4];
                    self.pause(g, 0.016);
                }
                self.units[i].pose = "Default_00";
                return;
            }
        }
        let to = if !out {
            0.0
        } else if self.units[i].hero.is_some() {
            if self.six_game { self.six_step(i) } else { -18.0 }
        } else {
            // Foes never leave their places.
            0.0
        };
        let from = self.units[i].shift;
        let walks = self.six_game && self.mech.is_none() && self.units[i].hero.is_some() && from != to;
        for k in 1..=6 {
            if walks {
                self.units[i].pose = "WalkL_00";
            }
            self.units[i].shift = from + (to - from) * k as f32 / 6.0;
            if walks { self.wait(g, 0.0157) } else { self.pause(g, 0.016) }
        }
        if walks {
            self.units[i].pose = "Default_00";
        }
    }
    fn attack(&mut self, g: &mut Game, i: usize, t: usize) {
        // A fallen target hands over to the next one on its side.
        let side = self.units[t].hero.is_some();
        let t = if self.units[t].up() && !self.units[t].hidden {
            t
        } else {
            let alive = if side { self.heroes_up() } else { self.foes_open() };
            match alive.first() {
                Some(&a) => a,
                None => return,
            }
        };
        self.aim = self.units[t].hero.is_none().then_some(t);
        // FFVI's heroes hop at their foe and back (six_poses.rs).
        let hops = self.six_game && self.mech.is_none() && self.units[i].hero.is_some();
        if !hops {
            self.step_out(g, i, true);
        }
        let mut h = physical(&g.d, &mut g.rng, &self.units[i], &self.units[t]);
        // Shadow's dog keeps off half the blows (`WildFangConditionFunction`),
        // and may strike back (`six_answer`).
        if g.d.game == 6 && h.hits > 0 && self.dog_blocks(g, i, t) {
            (h.hits, h.dmg, h.added) = (0, 0, false);
        }
        // The Golem takes the blow.
        let kept = self.golem > 0 && self.units[t].hero.is_some() && self.units[i].hero.is_none() && h.hits > 0;
        if kept {
            self.golem = (self.golem - h.dmg).max(0);
            h.dmg = 0;
            h.added = false;
        }
        if std::env::var_os("FF1_TRACE").is_some() {
            eprintln!("  blow {} on {}: {} x{}{}", self.units[i].name, self.units[t].name, h.dmg, h.hits, if h.crit { " critical" } else { "" });
        }
        self.landed = h.hits > 0;
        self.six_struck(g, t, h.hits > 0);
        if let (Some(p), true) = (self.units[i].hero, h.mp > 0) {
            g.s.party[p].mp = (g.s.party[p].mp - h.mp).max(0);
        }
        let had = self.units[t].hp;
        let edge = if self.plain && self.landed { self.six_edge(g, i, t) } else { None };
        let mut fx_id = g.d.constant("FIGHT_DEFAULT_EFFECT_ASSET", 124);
        if let Some(k) = self.units[i].hero {
            let gear = g.s.party[k].gear[0];
            let w = match g.d.kind(gear) {
                Kind::Weapon(w) => w,
                _ => 1,
            };
            fx_id = g.d.i("weapon", w, "battle_effect_asset_id");
            let sheet = g.d.s("battle_equipment_asset", g.d.i("weapon", w, "battle_equipment_asset_id"), "asset_name").to_string();
            let sheet = if gear == 0 { None } else { g.sheets.get(&sheet) };
            // One swing for every few blows (MECHANICS.md, "Battle animation"):
            // a raised pose (0.1 s, a frame or two for later swings) and a
            // strike of 0.13 s, the weapon sweeping through its frames, with a
            // hit spark at every strike (anim logs of the original).
            // The count of blows shows over the target from the first swing.
            if h.hits > 0 && !self.six_game {
                self.struck = Some((t, h.hits));
            }
            if hops {
                self.six_strike(g, i, t, &h);
            }
            let swings = if hops { 0 } else { swing_count(self.units[i].st.hits) };
            for n in 0..swings {
                let left = gear == 0 && n % 2 == 1;
                let poses = if left { ["LeftAttack_00", "LeftAttack_01"] } else { ["RightAttack_00", "RightAttack_01"] };
                self.units[i].pose = poses[0];
                self.weapon = sheet.clone().map(|s| (i, s, 0));
                self.wait(g, if n == 0 { POSE_SECS } else { RERAISE_SECS });
                self.units[i].pose = poses[1];
                if h.hits > 0 {
                    if n == 0 && h.crit {
                        self.critical(g, fx_id, i);
                    }
                    self.spark(g, fx_id, i, t);
                }
                for f in 1..=3 {
                    self.weapon = sheet.clone().map(|s| (i, s, f));
                    self.wait(g, STRIKE_SECS / 3.0);
                }
            }
            self.weapon = None;
            self.units[i].pose = "Default_00";
            while !self.echoes.is_empty() {
                self.pause(g, 0.001);
            }
        } else {
            fx_id = g.d.i("monster", self.units[i].monster, "battle_effect_asset_id");
            // A foe stays where it is and flashes twice before it strikes; the
            // count of blows is up from the first flash.
            if h.hits > 0 && !self.six_game {
                self.struck = Some((t, h.hits));
            }
            self.units[i].glow = FLASHES as f32 * FLASH_SECS;
            self.wait(g, FLASHES as f32 * FLASH_SECS);
            if self.six_game {
                self.wait(g, six_poses::AIM_SECS);
                if h.hits == 0 {
                    self.six_guard(g, t);
                }
            }
            if h.hits > 0 {
                if h.crit {
                    self.critical(g, fx_id, i);
                }
                if self.six_game {
                    self.six_reel(g, fx_id, i, t);
                } else {
                    self.effect(g, fx_id, i, &[t]);
                }
            }
        }
        // (more blows to come: they don't wait for the number to go)
        let more = self.blow.0 + 1 < self.blow.1;
        if h.hits == 0 {
            g.se(33);
            self.pop(t, g.d.sys(40).to_string(), GREY);
            self.wait(g, if more { six_poses::NEXT_BLOW } else { 0.35 });
        } else {
            if !self.six_game {
                self.wait(g, DAMAGE_DELAY);
            }
            self.struck = None;
            if let Some(fell) = edge {
                h.dmg = if fell { self.units[t].hp } else { self.units[t].hp - self.units[t].mhp };
                h.added = false;
            }
            self.hurt(t, h.dmg);
            self.units[t].blink = 0.35;
            if self.units[t].defending {
                g.se(34);
            }
            match edge {
                Some(true) => {}
                Some(false) => self.pop(t, (-h.dmg).to_string(), GREEN),
                None if h.dmg < 0 => self.pop(t, (-h.dmg).to_string(), GREEN),
                None => self.pop(t, h.dmg.to_string(), WHITE),
            }
            // The Blood Sword gives what it takes.
            let u = &self.units[i].six;
            if self.plain && [u.arm, u.arm2][u.hand.min(1)] == BLOOD_SWORD && h.dmg > 0 {
                let n = h.dmg.min(had);
                self.units[i].hp = (self.units[i].hp + n).min(self.units[i].mhp);
                self.pop(i, n.to_string(), GREEN);
            }
            if h.added && self.units[t].up() {
                let c = self.units[i].adds;
                self.inflict(&g.d, t, c);
                self.pause(g, 0.3);
                self.name_condition(g, t, c);
            }
            if !self.units[t].up() && self.units[t].hero.is_none() {
                self.death_sound(g, t);
            }
            self.wait(g, if more { six_poses::NEXT_BLOW } else { POP_SECS });
            self.banner.clear();
        }
        self.weapon = None;
        self.units[i].pose = "Default_00";
        if !hops {
            self.step_out(g, i, false);
        }
        if self.blow.0 + 1 >= self.blow.1 {
            self.wait(g, BETWEEN_SECS);
        }
    }
    /// The sound of a foe leaving the fight, once for all who fall together.
    fn death_sound(&mut self, g: &mut Game, t: usize) {
        if g.d.game == 6 {
            // The original names these four in its code (PlayDisappearEffect).
            let own = match self.units[t].monster {
                128 => 1238,
                161 => 1163,
                256 => 1043,
                299 => 1041,
                _ => 0,
            };
            if own > 0 && !self.units[t].ends {
                self.units[t].ends = true;
                self.play(g, t, own, Some(t));
                return;
            }
        }
        let id = if self.units[t].big_death { 16 } else { 15 };
        if self.death_at != (g.time, id) {
            self.death_at = (g.time, id);
            g.se(id);
        }
    }
    /// Waits `secs` seconds as the original takes them at the usual battle
    /// speed (shorter or longer with the "Battle Speed" setting).
    fn wait(&mut self, g: &mut Game, secs: f32) {
        self.pause(g, secs * 1.5);
    }
    fn critical(&mut self, g: &mut Game, fx_id: i32, i: usize) {
        self.flash = 0.8;
        let own = g.d.i("battle_effect_asset", fx_id, "critical_se_asset_id");
        g.se(if own > 0 { own } else if self.units[i].hero.is_some() { 31 } else { 32 });
    }
    /// Starts a hit spark on `t` without waiting for it, so the sparks of
    /// several swings overlap as in the original.
    fn spark(&mut self, g: &mut Game, fx_id: i32, by: usize, t: usize) {
        g.se(g.d.i("battle_effect_asset", fx_id, "se_asset_id"));
        let Some(e) = g.effect(fx_id) else { return };
        let show = fx::Show::new(e, (by, self.caster_spot(&g.d, by)), &[(t, self.spot(&g.d, t))], self.units[by].hero.is_none(), g.frame as u32 + 1);
        self.echoes.push(show);
    }
    fn name_condition(&mut self, g: &Game, t: usize, c: i32) {
        let k = g.d.s("condition", c, "mes_id_name").to_string();
        let s = match cond_kind(c) {
            Some(Cond::Confuse) => g.d.sys(336).to_string(),
            Some(Cond::Stone) => g.d.sys(33).to_string(),
            _ if k != "None" => crate::data::strip(g.d.msg(&k)),
            _ => return,
        };
        self.pop(t, s, YELLOW);
    }
    fn cast(&mut self, g: &mut Game, i: usize, ab: i32, aimed: usize, shown: Option<String>) {
        let target = aimed & !ALL;
        if std::env::var_os("FF1_TRACE").is_some() {
            let (a, b) = (&self.units[i], &self.units[target]);
            eprintln!("  move {:.1} {} (place {}, {} HP) {ab} on {} vars {:?}", self.clock, a.name, a.place + 1, a.hp, b.name, &a.ai_vars[..12]);
        }
        if g.d.game == 6 && ab == 16 {
            // Leap: off into the foes; the battle script does the rest.
            self.play(g, i, 1025, None);
            self.plays_done(g);
            self.units[i].away = true;
            self.story.leapt = true;
            return;
        }
        if g.d.game == 6 && ab == 200 {
            let (fg, power) = (g.d.i("ability", ab, "battle_function_group_id"), g.d.i("ability", ab, "standard_value"));
            return self.six_throw(g, i, target, fg, power);
        }
        if g.d.game == 6 && self.draws_another(g, i, ab, aimed) {
            // (its own counter, which the monster's script looks at, still counts)
            let fg = g.d.i("ability", ab, "battle_function_group_id");
            return self.six_once(g, i, ab, fg, &[target]);
        }
        if g.d.game == 6 && ab == six_orders::BLITZ_FAILED {
            return self.blitz_spoilt(g);
        }
        // FFVI's Possess: the hero and the monster (not a boss) both go.
        if g.d.game == 6 && ab == g.d.i("command", 29, "ability_id") && self.units[i].hero.is_some() {
            if self.units[target].boss || !self.units[target].up() {
                self.pop(target, g.d.sys(17).to_string(), GREY);
                return;
            }
            let hp = self.units[target].hp;
            self.land(g, target, 1, hp);
            self.units[i].gone = true;
            self.units[i].hp = 0;
            return;
        }
        let d = &g.d;
        let range = d.i("ability", ab, "battle_renge_id");
        let mine = self.units[i].hero.is_some();
        let mut targets = self.reach(&mut g.rng, i, range, aimed);
        if targets.is_empty() {
            return;
        }
        // Ultros' tentacles go for someone he knows, while they stand.
        if g.d.game == 6 && g.d.s("ability", ab, "process_prog") == "ALIVE_PLAYER_TO_USE_TAKOASHI" {
            let who = g.d.i("ability", ab, "data_c");
            if let Some(k) = self.heroes_up().into_iter().find(|&k| self.units[k].hero.and_then(|p| g.s.party.get(p)).is_some_and(|c| c.cid == who)) {
                targets = vec![k];
            }
        }
        // FFVI: a scene's move is its effect, a line is said in the banner.
        let quiet = g.d.game == 6 && matches!(g.d.i("ability", ab, "type_id"), 34 | 35);
        if quiet {
            let line = g.d.ability_name(ab);
            if !line.is_empty() {
                self.banner = g.fill_text(&line);
                self.pause(g, LINE_SECS);
                self.banner.clear();
            }
            let fx_id = g.d.i("ability", ab, "battle_effect_asset_id");
            if fx_id > 0 {
                self.play(g, i, fx_id, targets.first().copied());
                self.plays_done(g);
            }
            self.six_quiet(g, i, ab, &targets);
            return;
        }
        let targets = self.six_reflect(g, i, ab, targets);
        if targets.is_empty() {
            return;
        }
        self.aim = (targets.len() == 1 && self.units[targets[0]].hero.is_none()).then(|| targets[0]);
        self.step_out(g, i, true);
        self.banner = shown.unwrap_or_else(|| g.d.ability_name(ab));
        // (FFVI's hold their arms up all through: tests/cases/ff6/cast-step)
        let arms = if self.six_game { ["Win_00"; 2] } else { ["SkillReady_00", "SkillReady_01"] };
        if mine {
            self.units[i].pose = arms[0];
        } else {
            self.units[i].glow = FLASHES as f32 * FLASH_SECS;
            self.wait(g, FLASHES as f32 * FLASH_SECS);
        }
        // White and black magic gather around the caster first.
        match g.d.i("ability", ab, "type_id") {
            k @ (1 | 2) => self.effect(g, k, i, &[i]),
            _ => self.pause(g, 0.25),
        }
        if mine {
            self.units[i].pose = arms[1];
        }
        let vis: Vec<usize> = targets.clone();
        // A foe's spell on heroes: they stand hurt until the numbers show.
        let reel: Vec<usize> = if self.six_game && !mine { targets.iter().copied().filter(|&t| self.units[t].hero.is_some() && self.units[t].up()).collect() } else { vec![] };
        for &t in &reel {
            self.units[t].pose = "Damage_00";
        }
        self.effect(g, g.d.i("ability", ab, "battle_effect_asset_id"), i, &vis);
        let fg = g.d.i("ability", ab, "battle_function_group_id");
        let power = g.d.i("ability", ab, "standard_value");
        // The spell's name stays up until the numbers show (anim logs).
        self.wait(g, DAMAGE_DELAY);
        self.banner.clear();
        for t in reel {
            self.units[t].pose = "Default_00";
        }
        if self.six_game {
            self.units[i].pose = "Default_00";
            self.step_out(g, i, false);
        }
        self.shared = targets.len() > 1 && (g.d.game == 6 || g.d.game != 1 && matches!(range, 6 | 14 | 20 | 21));
        for &t in &targets {
            self.apply(g, i, t, ab, fg, power);
        }
        self.shared = false;
        self.wait(g, POP_SECS);
        self.units[i].pose = "Default_00";
        self.step_out(g, i, false);
        self.wait(g, BETWEEN_SECS);
        if g.d.game == 6 {
            for &t in &targets {
                self.six_spelled(g, t, ab);
            }
            self.six_once(g, i, ab, fg, &targets);
        }
    }
    /// Magic that reaches more than one does half to each: read from
    /// FFVI's code, `CalcExecuteFF6.MagicExecution` (tools don't share);
    /// estimated for FFII to FFV.
    fn share(&self, n: i32) -> i32 {
        if self.shared { (n / 2).max(1) } else { n }
    }
    /// Libra (`ScanBattleFunction`): one line after another in the banner.
    /// `sure` works on those that resist too; `what` 1 tells the HP alone
    /// (FFV's Check), 3 the level first.
    fn scan(&mut self, g: &mut Game, t: usize, sure: bool, what: i32) {
        let u = &self.units[t];
        let d = &g.d;
        let word = |key: &str| {
            let c = d.t("message_conclusion");
            c.ids.iter().find(|&&i| c.s(i, "key_name") == key).map_or("", |&i| d.msg(c.s(i, "message_id"))).to_string()
        };
        let flags = d.group("monster_flag_group", d.i("monster", u.monster, "monster_flag_group_id"), "monster_flag_id");
        let foe = u.hero.is_none() && !sure;
        let mut say = Vec::new();
        if foe && flags.contains(&1) {
            say.push(word(if d.game == 6 { "BATTLE_NO_SCAN" } else { "BATTLE_NO_EFFECT" }));
        } else {
            let hp = word("BATTLE_HP_STATUS").replace("(FC_0)", &u.hp.max(0).to_string()).replace("(FC_9)", &u.mhp.to_string());
            if d.game == 6 || what == 3 {
                say.push(word("BATTLE_LV_STATUS").replace("(LV_V)", &u.lv.to_string()));
            }
            // FFIII's great foes keep theirs to themselves (flag 14).
            let hidden = foe && flags.contains(&14);
            say.push(if hidden { word("BATTLE_HP_UNKNOWN") } else { hp });
            if d.game == 6 {
                let (mp, most) = u.hero.map_or((u.mp, d.i("monster", u.monster, "mp")), |p| (g.s.party[p].mp, g.s.party[p].mmp));
                say.push(word("BATTLE_MP_STATUS").replace("(MC_0)", &mp.to_string()).replace("(MC_9)", &most.to_string()));
            }
            if what != 1 {
                let a = d.t("attribute_group");
                let mut weak = u.weak.clone();
                weak.sort_unstable();
                weak.dedup();
                let before = say.len();
                if hidden {
                    say.push(word("BATTLE_UNKNOWN_WEAK_POINT"));
                } else {
                    say.extend(weak.iter().filter_map(|&w| a.ids.iter().find(|&&i| a.i(i, "attribute_id") == w && a.s(i, "mes_id_name").starts_with("MSG")).map(|&i| d.msg(a.s(i, "mes_id_name")).to_string())));
                }
                if say.len() == before {
                    say.push(word("BATTLE_NO_WEAK_POINT"));
                }
                for c in [402, 401, 409, 10, 34, 32, 7, 8, 12, 410, 6, 14] {
                    if d.cond_of_type(c).is_some_and(|id| u.has(id)) {
                        say.push(word(&format!("BATTLE_GRANT_CONDITION_TYPE_{c}")));
                    }
                }
            }
        }
        for line in say.into_iter().filter(|l| !l.is_empty()) {
            self.banner = g.fill_text(&line);
            self.wait(g, SCAN_SECS);
        }
        self.banner.clear();
    }
    /// Applies a spell's or an item's effects to one target.
    fn apply(&mut self, g: &mut Game, i: usize, t: usize, ab: i32, fg: i32, power: i32) {
        let mut done = false;
        // FFVI's Lv. 3/4/5 Lore only reach those whose level is a multiple
        // of it (`process_prog` LEVEL3, LEVEL4, LEVEL5).
        if g.d.game == 6 {
            if !self.six_level(g, t, ab) {
                self.pop(t, g.d.sys(40).to_string(), GREY);
                return;
            }
        }
        for f in g.d.functions(fg) {
            if g.d.game == 6 {
                if let Some(did) = self.six_effect(g, i, t, ab, f, power) {
                    done |= did;
                    continue;
                }
            }
            match f[0] {
                50 => {
                    self.scan(g, t, f[1] == 1, f[2]);
                    done = true;
                }
                1 => {
                    if f[2] == 20 {
                        if let Some(h) = self.units[t].hero {
                            let c = &mut g.s.party[h];
                            for l in 0..8 {
                                if power >= 999 || c.charges[l] < c.max_charges[l] {
                                    c.charges[l] = (c.charges[l] + power).min(c.max_charges[l]);
                                }
                            }
                            done = true;
                        }
                        continue;
                    }
                    if self.units[t].has(STONE()) || (self.units[t].hp <= 0 && !done) {
                        continue;
                    }
                    let n = if f[1] == 1 {
                        power
                    } else if g.d.game == 6 {
                        six_magic(&g.d, &mut g.rng, &self.units[i], &self.units[t], ab, power, false, self.shared)
                    } else if g.d.game == 5 {
                        five_magic(&g.d, &mut g.rng, &self.units[i], &self.units[t], ab, power, false)
                    } else {
                        heal_amount(&mut g.rng, self.units[i].int, power, f[3], self.units[t].luck)
                    };
                    let n = if f[1] == 1 || g.d.game == 6 { n } else { self.share(n) };
                    if g.d.game == 6 && self.units[t].undead() {
                        self.hurt(t, n);
                        self.units[t].blink = 0.35;
                        self.pop(t, n.to_string(), WHITE);
                        if !self.units[t].up() && self.units[t].hero.is_none() {
                            self.death_sound(g, t);
                        }
                        done = true;
                        continue;
                    }
                    let u = &mut self.units[t];
                    let was = u.hp;
                    u.hp = (u.hp + n).min(u.mhp);
                    let got = u.hp - was;
                    self.pop(t, got.to_string(), GREEN);
                    done = true;
                }
                3 | 78 => {
                    if g.d.game == 6 && !six_moves::hits(&g.d, &mut g.rng, &self.units[t], ab) {
                        self.pop(t, g.d.sys(40).to_string(), GREY);
                        return;
                    }
                    let n = if g.d.game == 6 {
                        six_magic(&g.d, &mut g.rng, &self.units[i], &self.units[t], ab, power, true, self.shared)
                    } else {
                        self.share(magic(&g.d, &mut g.rng, &self.units[i], &self.units[t], ab, power))
                    };
                    if g.d.game == 6 && f[1] == 2 {
                        // Rasp: its MP go instead.
                        self.six_harm_mp(g, t, n);
                        done = true;
                        continue;
                    }
                    // Holy light only harms the undead and were-creatures it names.
                    let only_undead = move_i(&g.d, ab, "attribute_id") == 9 && self.units[t].hero.is_none() && !self.units[t].weak.contains(&9);
                    if only_undead {
                        self.pop(t, g.d.sys(17).to_string(), GREY);
                        done = true;
                        continue;
                    }
                    let el = move_i(&g.d, ab, "attribute_id");
                    if el > 0 && self.units[t].absorb.contains(&el) {
                        // The whole amount shows, whatever was missing (the
                        // original: 1145 on Kefka with 10 HP).
                        let u = &mut self.units[t];
                        u.hp = (u.hp + n).min(u.mhp);
                        self.pop(t, n.to_string(), GREEN);
                        done = true;
                        continue;
                    }
                    if el > 0 && (self.units[t].null.contains(&el) || self.warded.contains(&el)) {
                        self.pop(t, g.d.sys(40).to_string(), GREY);
                        done = true;
                        continue;
                    }
                    self.hurt(t, n);
                    self.units[t].blink = 0.35;
                    self.pop(t, n.to_string(), WHITE);
                    if !self.units[t].up() && self.units[t].hero.is_none() {
                        self.death_sound(g, t);
                    }
                    done = true;
                }
                6 => {
                    self.units[t].st.eva = (self.units[t].st.eva - 20).max(0);
                    done = true;
                }
                9 if g.d.game == 6 && f[1] == 67 => {
                    let u = &mut self.units[t];
                    u.hidden = true;
                    if !u.has(67) {
                        u.cond.push((67, 0));
                    }
                    done = true;
                }
                11 if g.d.game == 6 && f[1] == 67 => {
                    let u = &mut self.units[t];
                    u.hidden = false;
                    u.cond.retain(|c| c.0 != 67);
                    done = true;
                }
                // Death gives the undead all their life back; what wakes the
                // fallen fells them.
                9 if g.d.game == 6 && f[1] == KO() && self.units[t].up() && self.units[t].undead() && !g.d.s("ability", ab, "process_prog").starts_with("LEVEL") => {
                    let u = &mut self.units[t];
                    let n = u.mhp - u.hp;
                    u.hp = u.mhp;
                    self.pop(t, n.to_string(), GREEN);
                    done = true;
                }
                11 | 12 if g.d.game == 6 && self.units[t].up() && self.units[t].undead() && (f[1] == KO() || f[0] == 12 && g.d.cond_group(f[1]).contains(&KO())) => {
                    if self.units[t].safe.contains(&KO()) {
                        self.pop(t, g.d.sys(40).to_string(), GREY);
                    } else {
                        self.inflict(&g.d, t, KO());
                        if self.units[t].hero.is_none() {
                            self.death_sound(g, t);
                        }
                    }
                    return;
                }
                9 => {
                    let c = f[1];
                    // (FFVI's machines and its moves on all foes aren't named
                    // harmful by their range: there the sides tell)
                    let good = if g.d.game == 6 { self.units[i].hero.is_some() == self.units[t].hero.is_some() } else { helpful(&g.d, ab) || ab == 0 };
                    if good || afflicts(&g.d, &mut g.rng, &self.units[t], ab, c) {
                        if self.units[t].up() {
                            self.inflict(&g.d, t, c);
                            if !good {
                                self.name_condition(g, t, c);
                            }
                            if c == KO() && self.units[t].hero.is_none() {
                                g.se(15);
                            }
                        }
                    } else {
                        self.pop(t, g.d.sys(40).to_string(), GREY);
                    }
                    done = true;
                }
                11 => {
                    let u = &mut self.units[t];
                    let had = u.has(f[1]);
                    u.cond.retain(|c| c.0 != f[1]);
                    if f[1] == KO() && had {
                        u.hp = 0;
                        done = true;
                    } else if f[1] == KO() {
                        // Nobody to wake: the cure after it does not apply either.
                        break;
                    } else {
                        done |= had;
                    }
                }
                12 => {
                    let l = g.d.cond_group(f[1]);
                    self.units[t].cond.retain(|c| !l.contains(&c.0));
                    done = true;
                }
                // FFII to FFVI: a blow (the Guard's "Critical"), made
                // stronger by the ability's own routine ("multiply" by
                // data_a percent).
                2 if g.d.game != 1 => {
                    if self.units[t].has(STONE()) || !self.units[t].up() {
                        continue;
                    }
                    // Umaro's charge and throw strike with the move's own power.
                    let mut by = self.units[i].clone();
                    if g.d.game == 6 && matches!(ab, 200 | 201) {
                        (by.six.bp, by.six.arm, by.six.bp2, by.six.sure, by.six.raw) = (g.d.i("ability", ab, "standard_value"), 0, 0, true, true);
                    }
                    let mut h = physical(&g.d, &mut g.rng, &by, &self.units[t]);
                    if g.d.game == 6 && h.hits > 0 && self.dog_blocks(g, i, t) {
                        h.hits = 0;
                    }
                    self.six_struck(g, t, h.hits > 0);
                    if h.hits == 0 {
                        self.pop(t, g.d.sys(40).to_string(), GREY);
                    } else {
                        let pct = if g.d.s("ability", ab, "process_prog") == "multiply" { g.d.i("ability", ab, "data_a").max(1) } else { 100 };
                        let n = (h.dmg * pct / 100).clamp(if g.d.game == 6 { -9999 } else { 1 }, 9999);
                        self.hurt(t, n);
                        self.units[t].blink = 0.35;
                        if n < 0 { self.pop(t, (-n).to_string(), GREEN) } else { self.pop(t, n.to_string(), WHITE) }
                        if !self.units[t].up() && self.units[t].hero.is_none() {
                            self.death_sound(g, t);
                        }
                    }
                    done = true;
                }
                // There the ability's own routine (process_prog). FFVI's
                // always comes with an effect of its own ("multiply" is done
                // with the blow above). For FFII to FFV the routines that
                // hurt or heal (FFV's spells: ELEMENT_DAMAGE, HEAL …) do so
                // by the usual reckoning; the others are not done yet.
                23 if g.d.game != 1 => {
                    let prog = g.d.s("ability", ab, "process_prog").to_string();
                    if g.d.game == 6 {
                        if self.units[t].up() && !self.units[t].has(STONE()) {
                            done |= self.six_routine(g, i, t, ab, power);
                        }
                        done |= self.units[t].hero.is_none() || !self.units[t].up();
                        continue;
                    }
                    if self.units[t].has(STONE()) {
                        continue;
                    }
                    if prog.contains("HEAL") && self.units[t].up() {
                        let n = heal_amount(&mut g.rng, self.units[i].int, power.max(1), 1, self.units[t].luck);
                        let u = &mut self.units[t];
                        let was = u.hp;
                        u.hp = (u.hp + n).min(u.mhp);
                        let got = u.hp - was;
                        self.pop(t, got.to_string(), GREEN);
                        done = true;
                    } else if (prog.contains("DAMAGE") || prog.starts_with("BREATH") || prog == "MONSTER2" || prog == "MGC_PHY_ATTACK") && self.units[t].up() {
                        let n = self.share(magic(&g.d, &mut g.rng, &self.units[i], &self.units[t], ab, power.max(1)));
                        self.hurt(t, n);
                        self.units[t].blink = 0.35;
                        self.pop(t, n.to_string(), WHITE);
                        if !self.units[t].up() && self.units[t].hero.is_none() {
                            self.death_sound(g, t);
                        }
                        done = true;
                    }
                }
                23 => {
                    let el = g.d.i("ability", ab, "attribute_id");
                    let warded = el > 0 && self.units[t].wards(&g.d).contains(&el);
                    if ab == 64 {
                        self.units[t].resist.clear();
                        self.units[t].safe.clear();
                        self.units[t].cond.retain(|c| c.0 < 12);
                        done = true;
                    } else if !warded && self.units[t].hp <= 300 {
                        let c = match ab {
                            52 => PARALYSIS(),
                            60 => DARK(),
                            _ => KO(),
                        };
                        self.inflict(&g.d, t, c);
                        self.name_condition(g, t, c);
                        done = true;
                    }
                }
                // A foe's own flight (the merchant without his clothes);
                // the party's is Teleport's, elsewhere.
                16 if self.units[i].hero.is_none() && self.units[t].hero.is_none() => {
                    self.units[t].gone = true;
                    done = true;
                }
                27 => {
                    // Fear: foes run.
                    if afflicts(&g.d, &mut g.rng, &self.units[t], ab, 0) && !self.units[t].boss {
                        self.units[t].gone = true;
                        done = true;
                    }
                }
                _ => {}
            }
        }
        if !done {
            self.pop(t, g.d.sys(17).to_string(), GREY);
        }
    }

    // ---- commands -------------------------------------------------------
    fn commands(&mut self, g: &mut Game, _no_escape: bool) -> Option<Vec<(usize, Act)>> {
        let n = g.s.party.len();
        let mut acts: Vec<Option<Act>> = vec![None; n];
        let mut k = 0usize;
        let mut back = false;
        while k < n {
            let i = self.hero_at(k);
            if !self.units[i].can_act() || self.units[i].has(CONFUSE()) {
                acts[k] = Some(if self.units[i].has(CONFUSE()) { Act::Attack(i) } else { Act::Nothing });
                if back {
                    if k == 0 {
                        back = false;
                        k += 1;
                    } else {
                        k -= 1;
                    }
                } else {
                    k += 1;
                }
                continue;
            }
            back = false;
            if g.auto_battle {
                acts[k] = Some(self.repeat(g, k));
                self.said[k] = self.word(g, acts[k].unwrap());
                k += 1;
                // A frame lets the player stop it.
                self.pause(g, 0.02);
                continue;
            }
            match self.ask(g, k, k > 0) {
                Some(a) => {
                    acts[k] = Some(a);
                    self.last[k] = a;
                    self.said[k] = self.word(g, a);
                    if a == Act::Flee {
                        // One decides for all.
                        for (j, act) in acts.iter_mut().enumerate() {
                            if j != k {
                                *act = Some(Act::Nothing);
                            }
                        }
                        break;
                    }
                    k += 1;
                }
                None if g.auto_battle => {}
                None => {
                    if k > 0 {
                        k -= 1;
                        self.said[k].clear();
                        back = true;
                    }
                }
            }
        }
        self.active = None;
        Some((0..n).map(|k| (self.hero_at(k), acts[k].unwrap_or(Act::Nothing))).collect())
    }
    /// How the party window names an order.
    fn word(&self, g: &Game, a: Act) -> String {
        match a {
            Act::Attack(_) => g.d.sys(29).to_string(),
            Act::Defend => g.d.sys(30).to_string(),
            Act::Flee => g.d.sys(32).to_string(),
            Act::Cast { ab, .. } => g.d.plain_name(g.d.content_of_ability(ab)),
            Act::Item { content, .. } => g.d.plain_name(content),
            Act::Steal { mug, .. } => g.d.msg(if mug { "MSG_CMD_NAME_07" } else { "MSG_CMD_NAME_06" }).to_string(),
            Act::Tool { content, .. } | Act::Throw { content, .. } => g.d.plain_name(content),
            Act::Jump(_) => g.d.msg("MSG_CMD_NAME_23").to_string(),
            Act::Sketch(_) => g.d.msg("MSG_CMD_NAME_14").to_string(),
            Act::Catch(_) => crate::data::strip(g.d.msg(g.d.s("command", 30, "mes_id_name"))),
            Act::Release(_) => crate::data::strip(g.d.msg(g.d.s("command", 31, "mes_id_name"))),
            Act::Nothing => String::new(),
        }
    }
    /// The same order as last time, or a plain attack.
    fn repeat(&self, g: &Game, k: usize) -> Act {
        let foes = self.foes_up();
        let first = foes.first().copied().unwrap_or(0);
        let again = |target: usize| {
            let u = &self.units[target & !ALL];
            if u.hero.is_none() && !u.up() { first | target & ALL } else { target }
        };
        match self.last[k] {
            Act::Cast { ab, target, level } if level == MP_CAST && g.s.party[k].mp >= g.s.party[k].mp_cost(&g.d, g.d.i("ability", ab, "use_value")) => {
                let target = again(target);
                Act::Cast { ab, target, level }
            }
            Act::Cast { ab, target, level } if level >= 0 && g.s.party[k].charges[level as usize] > 0 => {
                let target = again(target);
                Act::Cast { ab, target, level }
            }
            Act::Defend => Act::Defend,
            Act::Item { content, target } if g.s.count(content) > 0 => Act::Item { content, target },
            Act::Steal { target, mug } if self.units[target].up() => Act::Steal { target, mug },
            Act::Tool { content, target } if g.s.count(content) > 0 => Act::Tool { content, target: again(target) },
            Act::Throw { content, target } if g.s.count(content) > 0 => Act::Throw { content, target: again(target) },
            Act::Jump(t) | Act::Sketch(t) if !self.units[t].up() => Act::Attack(first),
            a @ (Act::Jump(_) | Act::Sketch(_)) => a,
            // Trance isn't for the next turn too, nor for Gogo (estimated).
            Act::Cast { ab: 6 | 7, level: CMD_CAST, .. } if g.d.game == 6 => Act::Attack(first),
            Act::Cast { ab, target, level: CMD_CAST } => {
                let target = again(target);
                Act::Cast { ab, target, level: CMD_CAST }
            }
            Act::Cast { ab, target, level: TEK_CAST } => {
                let target = again(target);
                Act::Cast { ab, target, level: TEK_CAST }
            }
            _ if self.mech.is_some() => Act::Cast { ab: TEK_ALL[0], target: first, level: TEK_CAST },
            Act::Attack(t) if self.units[t].up() && self.units[t].hero.is_none() => Act::Attack(t),
            _ => Act::Attack(first),
        }
    }
    /// A hero's orders; the screen is named "command" meanwhile (for tours).
    fn ask(&mut self, g: &mut Game, k: usize, can_back: bool) -> Option<Act> {
        let keep = self.screen;
        self.screen = "command";
        let a = self.ask_orders(g, k, can_back);
        self.screen = keep;
        a
    }
    fn ask_orders(&mut self, g: &mut Game, k: usize, _can_back: bool) -> Option<Act> {
        let i = self.hero_at(k);
        self.active = Some(i);
        // The hero steps forward to take orders and back once given them
        // (owner, 2026-12-23), at the pace of the step before a swing.
        let resumed = self.resume.take().filter(|r| r.0 == i);
        // (FFVI's stands still: logs of tests/cases/ff6/open-side)
        if !self.six_game {
            self.slide_to(g, i, -10.0);
        }
        // The first page holds the usual orders, the second defending and flight.
        let atb = matches!(g.d.game, 5 | 6);
        let mut sel = if atb { self.mem[k].min(self.six_commands(g, k).len().saturating_sub(1)) } else { self.mem[k].min(2) };
        let mut page = 0usize;
        let can_cast = g.s.party[k].spells.iter().flatten().any(|&s| s != 0);
        // The window slides in from the left, easing in and out (anim logs:
        // 53 dots of this screen in 0.26 s at every hero's turn).
        let mut slid = 0.0f32;
        let mut run_held = 0.0f32;
        if let Some(was) = resumed {
            (sel, page, run_held) = (was.1, was.2, was.3);
            slid = SLIDE_SECS;
        }
        let r = loop {
            self.flowing = self.six_game && self.owed <= 0.0;
            self.owed = (self.owed - g.dt).max(0.0);
            if self.flowing {
                self.listed += g.dt * six_time::gauge_pace(g);
            }
            if self.flowing && self.six_breaks_in() {
                (self.paused, self.flowing) = (true, false);
                self.resume = Some((i, sel, page, run_held));
                return None;
            }
            self.draw(g);
            let u = (slid / SLIDE_SECS).min(1.0);
            let dx = -(SLIDE_DOTS * (1.0 - u * u * (3.0 - 2.0 * u))).round() as i32;
            slid += g.dt * self.speed / 1.5;
            let six = if atb && page == 0 { self.six_commands(g, k) } else { Vec::new() };
            let names: Vec<(String, bool)> = if page == 1 && atb {
                // The original's second page holds Defend alone; running
                // away is holding both shoulder buttons.
                vec![(g.t(30), true)]
            } else if page == 1 {
                vec![(g.t(30), true), (g.t(32), true)]
            } else if atb {
                six.iter().map(|c| (c.1.clone(), c.2)).collect()
            } else if self.mech.is_some() {
                // In the armour: Magitek and items only (the original's
                // menu; Attack gives way while it is ridden).
                vec![(g.d.msg("MSG_CMD_NAME_30").to_string(), true), (g.t(42), true)]
            } else {
                vec![(g.t(29), true), (g.t(43), can_cast), (g.t(42), true)]
            };
            g.hi.window(4 + dx, WIN_Y, 120, 108);
            for (n, (t, ok)) in names.iter().enumerate() {
                g.hi.text(34 + dx, WIN_Y + 13 + n as i32 * 22, t, if n == sel { YELLOW } else if *ok { WHITE } else { GREY });
            }
            // FFVI names no pages, only "More Commands" by the arrows' key.
            if g.d.game != 6 {
                g.hi.tri(12 + dx, WIN_Y - 14, 8, 3, WHITE);
                g.hi.text(20 + dx, WIN_Y - 21, &format!("{}/2", page + 1), WHITE);
                g.hi.tri(64 + dx, WIN_Y - 14, 8, 1, WHITE);
            }
            let more = g.t(100);
            g.hi.text_on(100 + dx, WIN_Y - 21, &more, WHITE, 2, 0);
            g.key_cap(Key::Sides, 76 + dx, WIN_Y - 25);
            g.finger(31 + dx, WIN_Y + 13 + sel as i32 * 22);
            g.end_frame();
            let nav = g.nav();
            let n = names.len();
            if nav & pad::UP != 0 {
                sel = (sel + n - 1) % n;
                g.move_sound();
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 1) % n;
                g.move_sound();
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 {
                (page, sel) = (1 - page, 0);
                g.move_sound();
                continue;
            }
            if g.hit(pad::AUTO) {
                g.auto_battle = true;
                break None;
            }
            if atb && g.held(pad::PGUP) && g.held(pad::PGDN) {
                run_held += g.dt;
                if run_held > 1.0 {
                    break Some(Act::Flee);
                }
            } else {
                run_held = 0.0;
            }
            if g.hit(pad::BACK) {
                g.back_sound();
                break None;
            }
            if g.hit(pad::OK) {
                if !names[sel].1 {
                    g.no_sound();
                    continue;
                }
                g.ok_sound();
                if page == 1 {
                    break Some(if sel == 0 { Act::Defend } else { Act::Flee });
                }
                self.mem[k] = sel;
                if atb {
                    self.flowing = self.six_game && g.settings.atb_active;
                    if let Some(a) = self.six_order(g, k, six[sel].0) {
                        break Some(a);
                    }
                    continue;
                }
                let a = match sel {
                    0 if self.mech.is_some() => self.pick_tek(g, k),
                    0 => self.pick_blow(g).map(Act::Attack),
                    1 if self.mech.is_some() => self.pick_item(g, k),
                    1 => self.pick_spell(g, k),
                    _ => self.pick_item(g, k),
                };
                if a.is_some() {
                    break a;
                }
            }
        };
        self.flowing = false;
        self.slide_to(g, i, 0.0);
        r
    }
    /// Pointing at whoever a spell or a move may reach (MECHANICS,
    /// "Aiming"): the pointer starts on the side its `system_id` names.
    fn pick_ability(&mut self, g: &mut Game, ab: i32, me: usize) -> Option<usize> {
        let (r, sys) = (g.d.i("ability", ab, "battle_renge_id"), g.d.i("ability", ab, "system_id"));
        self.pick_from(g, r, sys, Some(me))
    }
    /// The same for an item.
    fn pick_for_item(&mut self, g: &mut Game, it: i32, me: usize) -> Option<usize> {
        let (r, sys) = (g.d.i("item", it, "battle_renge_id"), g.d.i("item", it, "system_id"));
        self.pick_from(g, r, sys, Some(me))
    }
    /// A plain blow, and what counts as one: a friend can be struck too
    /// from FFII on (the blow's own range).
    fn pick_blow(&mut self, g: &mut Game) -> Option<usize> {
        self.pick_from(g, g.d.i("ability", 1, "battle_renge_id"), 3, None)
    }
    fn pick_target(&mut self, g: &mut Game, range: i32, me: Option<usize>) -> Option<usize> {
        self.pick_from(g, range, 3, me)
    }
    fn pick_from(&mut self, g: &mut Game, range: i32, sys: i32, me: Option<usize>) -> Option<usize> {
        let heroes: Vec<usize> = self.heroes().filter(|&k| !self.units[k].gone).collect();
        let foes = self.foes_open();
        let mine = me.and_then(|m| heroes.iter().position(|&l| l == m)).unwrap_or(0);
        if range == 5 {
            return self.point(g, vec![me.unwrap_or(0)]).map(|_| me.unwrap_or(0));
        }
        if range == 9 {
            let all: Vec<usize> = foes.iter().chain(&heroes).copied().collect();
            return self.point(g, all).map(|_| foes.first().copied().unwrap_or(0) | ALL);
        }
        // What may be pointed at: [one, all] of the foes, of the heroes.
        let may = [
            [matches!(range, 3 | 6 | 7 | 14 | 20 | 21), matches!(range, 4 | 6 | 8 | 13 | 14 | 16 | 20 | 21)],
            [matches!(range, 1 | 6 | 7 | 12 | 20), matches!(range, 2 | 6 | 8 | 20)],
        ];
        let may = [may[0].map(|b| b && !foes.is_empty()), may[1].map(|b| b && !heroes.is_empty())];
        let some = |s: usize| may[s][0] || may[s][1];
        let mut side = usize::from(matches!(sys, 1 | 2 | 4));
        if !some(side) {
            side = 1 - side;
        }
        if !some(side) {
            return None;
        }
        let whole = |s: usize| may[s][1] && (!may[s][0] || matches!(range, 20 | 21));
        let mut all = whole(side);
        let mut sel = [foes.len().max(1) - 1, mine];
        loop {
            let list = if side == 0 { &foes } else { &heroes };
            let t: Vec<usize> = if all { list.clone() } else { vec![list[sel[side]]] };
            self.draw(g);
            self.pointers(g, &t);
            g.end_frame();
            let nav = g.nav();
            let was = (side, all, sel);
            // The foes stand to the left, or to the right in an ambush.
            let mid = |l: &[usize]| l.iter().map(|&k| self.units[k].x).sum::<i32>() / l.len().max(1) as i32;
            let foes_left = foes.is_empty() || heroes.is_empty() || mid(&foes) <= mid(&heroes);
            let (left, right) = (nav & pad::LEFT != 0, nav & pad::RIGHT != 0);
            // Out: away from the other side.
            let out = if (side == 0) == foes_left { left } else { right };
            let across = (left || right) && !out;
            let near = if all || nav & pad::DIRS == 0 { None } else { self.nearest(list, sel[side], nav, side == 1) };
            if let Some(k) = near {
                sel[side] = k;
            } else if out && !all && may[side][1] {
                all = true;
            } else if across && all && may[side][0] {
                all = false;
            } else if across && some(1 - side) {
                side = 1 - side;
                all = !may[side][0];
            }
            if was != (side, all, sel) {
                g.move_sound();
            }
            if g.hit(pad::OK) {
                g.ok_sound();
                let list = if side == 0 { &foes } else { &heroes };
                return Some(if all { list[0] | ALL } else { list[sel[side]] });
            }
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
        }
    }
    /// The nearest one of `list` in the pressed direction.  Heroes stand
    /// one below the other: only up and down step among them.
    fn nearest(&self, list: &[usize], sel: usize, nav: u32, heroes: bool) -> Option<usize> {
        if heroes && nav & (pad::LEFT | pad::RIGHT) != 0 {
            return None;
        }
        let a = (self.units[list[sel]].x, self.units[list[sel]].y);
        let near = |(k, &i): (usize, &usize)| {
            let (dx, dy) = (self.units[i].x - a.0, self.units[i].y - a.1);
            let (along, across) = if nav & pad::UP != 0 {
                (-dy, dx)
            } else if nav & pad::DOWN != 0 {
                (dy, dx)
            } else if nav & pad::LEFT != 0 {
                (-dx, dy)
            } else {
                (dx, dy)
            };
            (along > 3).then_some((along + across.abs() * 2, k))
        };
        list.iter().enumerate().filter(|(k, _)| *k != sel).filter_map(near).min().map(|b| b.1)
    }
    /// A pointer at each of these, and whom they point at by name.
    fn pointers(&self, g: &mut Game, t: &[usize]) {
        for &i in t {
            let u = &self.units[i];
            if t.len() == 1 || (g.time * 10.0) as i32 % 2 == 0 {
                g.finger((u.x - u.w / 2) * 2 + 4, (u.y - u.h / 2) * 2 - 8);
            }
        }
        let name = match t {
            [i] => self.units[*i].name.clone(),
            _ => g.d.sys(if t.iter().all(|&i| self.units[i].hero.is_some()) { 94 } else { 96 }).to_string(),
        };
        let w = gfx::text_w(&name) + 50;
        g.hi.window((W - w) / 2, 8, w, 40);
        g.hi.text_c(W / 2, 21, &name, WHITE);
    }
    /// Pointing where there is nothing to choose: OK or back.
    fn point(&mut self, g: &mut Game, t: Vec<usize>) -> Option<()> {
        loop {
            self.draw(g);
            self.pointers(g, &t);
            g.end_frame();
            if g.hit(pad::OK) {
                g.ok_sound();
                return Some(());
            }
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
        }
    }
    /// Whom a move of this range reaches, when aimed at `target`.
    fn reach(&self, rng: &mut crate::rng::Rng, i: usize, range: i32, target: usize) -> Vec<usize> {
        let (all, t) = (target & ALL != 0, target & !ALL);
        let mine = self.units[i].hero.is_some();
        let heroes = || if mine { self.heroes().filter(|&k| !self.units[k].gone).collect() } else { self.heroes_up() };
        let foes = || if mine { self.foes_open() } else { self.foes_up() };
        let side = |h: bool| -> Vec<usize> { if h { heroes() } else { foes() } };
        // One of them; if that one is down by now, a foe takes the place.
        let one = |t: usize| {
            let u = &self.units[t];
            if u.up() && !u.hidden || u.hero.is_some() == mine {
                vec![t]
            } else {
                side(u.hero.is_some()).first().copied().into_iter().collect()
            }
        };
        match range {
            5 => vec![i],
            2 => side(mine),
            4 | 16 => side(!mine),
            8 => side(self.units[t].hero.is_some()),
            9 => {
                let mut v = side(!mine);
                v.extend(if mine { self.heroes_up() } else { self.foes_up() });
                v
            }
            13 => {
                let v = side(!mine);
                if v.is_empty() { v } else { vec![v[rng.range(0, v.len() as i32 - 1) as usize]] }
            }
            _ if all => side(self.units[t].hero.is_some()),
            3 | 6 | 7 | 14 | 20 | 21 => one(t),
            _ => vec![t],
        }
    }
    /// FFII to FFVI: the spells a member knows, two to a row, with their MP cost.
    fn pick_mp_spell(&mut self, g: &mut Game, k: usize) -> Option<Act> {
        if g.d.game == 6 {
            // FFVI's Magic lists only magic, not Bushido, Blitz and the rest;
            // the held esper's summon comes first, once a fight.
            let mut list: Vec<i32> = g.s.party[k].known.iter().copied().filter(|&a| g.d.i("ability", a, "ability_group_id") == 1).collect();
            match self.summon_of(g, k) {
                0 => {}
                s => list.insert(0, s),
            }
            return self.pick_list(g, k, Some((list, true)));
        }
        self.pick_list(g, k, None)
    }
    /// FFVI's Magitek from the armour: free, its own list.
    fn pick_tek(&mut self, g: &mut Game, k: usize) -> Option<Act> {
        let c = &g.s.party[k];
        let all = matches!(c.job, 1 | 19);
        let list: Vec<i32> = if all { TEK_ALL.to_vec() } else { TEK_SOME.to_vec() };
        self.pick_list(g, k, Some((list, false)))
    }
    /// Spells known, paid for with MP; or a list of its own, paid for with
    /// MP or free (`(list, costs)`: Magitek, Bushido, Blitz, Dance, Rage
    /// are free, Lore costs MP).
    fn pick_list(&mut self, g: &mut Game, k: usize, own: Option<(Vec<i32>, bool)>) -> Option<Act> {
        let keep = self.screen;
        self.screen = "spells";
        let a = self.pick_list_in(g, k, own);
        self.screen = keep;
        a
    }
    fn pick_list_in(&mut self, g: &mut Game, k: usize, own: Option<(Vec<i32>, bool)>) -> Option<Act> {
        let mut sel = 0usize;
        let mut top = 0usize;
        const ROWS: usize = 8;
        let tek = own.as_ref().is_some_and(|o| !o.1);
        let magitek = own.as_ref().is_some_and(|o| o.0.iter().all(|a| TEK_ALL.contains(a)) && !o.0.is_empty());
        loop {
            self.draw(g);
            let ch = g.s.party[k].clone();
            let list = own.as_ref().map_or(&ch.known, |o| &o.0);
            g.hi.window(20, 60, 600, 272);
            if !tek {
                g.hi.text(40, 70, &format!("{} {}/{}", g.d.sys(283), ch.mp, ch.mmp), CYAN);
            }
            if list.is_empty() {
                g.hi.text(40, 104, g.d.sys(60), GREY);
            }
            if sel / 2 < top {
                top = sel / 2;
            }
            if sel / 2 >= top + ROWS - 1 {
                top = sel / 2 + 2 - ROWS;
            }
            for (n, &s) in list.iter().enumerate().skip(top * 2).take((ROWS - 1) * 2) {
                let (x, y) = (60 + (n % 2) as i32 * 290, 100 + (n / 2 - top) as i32 * 27);
                let cost = if tek { 0 } else { ch.mp_cost(&g.d, g.d.i("ability", s, "use_value")) };
                let usable = ch.mp >= cost && g.d.i("ability", s, "battle_function_group_id") > 0 && (g.d.game != 6 || s == 75 || !self.units[self.hero_at(k)].has(IMP));
                let name = g.d.name(g.d.content_of_ability(s)).to_string();
                g.label(x, y, &name, if usable { WHITE } else { GREY });
                if !tek {
                    g.hi.text_r(x + 250, y, &cost.to_string(), if usable { WHITE } else { GREY });
                }
            }
            if !list.is_empty() {
                g.finger(56 + (sel % 2) as i32 * 290, 100 + (sel / 2 - top) as i32 * 27);
                let t = g.d.info(g.d.content_of_ability(list[sel])).to_string();
                // (a long one takes two lines)
                let cut = if crate::gfx::text_w(&t) > 560 { t.char_indices().filter(|c| c.1 == ' ' && crate::gfx::text_w(&t[..c.0]) <= 560).last().map_or(t.len(), |c| c.0) } else { t.len() };
                g.hi.text(40, if cut < t.len() { 284 } else { 304 }, &t[..cut], YELLOW);
                g.hi.text(40, 304, t[cut..].trim_start(), YELLOW);
            }
            g.end_frame();
            let nav = g.nav();
            let n = list.len().max(1);
            if nav & pad::DIRS != 0 {
                g.move_sound();
            }
            if nav & pad::UP != 0 {
                sel = (sel + n - 2.min(n)) % n;
            }
            if nav & pad::DOWN != 0 {
                sel = (sel + 2) % n;
            }
            if nav & (pad::LEFT | pad::RIGHT) != 0 {
                sel = (sel ^ 1).min(n - 1);
            }
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
            if g.hit(pad::OK) {
                let Some(&s) = list.get(sel) else {
                    g.no_sound();
                    continue;
                };
                if !tek && (ch.mp < ch.mp_cost(&g.d, g.d.i("ability", s, "use_value")) || self.units[self.hero_at(k)].has(SILENCE())) || g.d.i("ability", s, "battle_function_group_id") == 0 {
                    g.no_sound();
                    continue;
                }
                g.ok_sound();
                // Blitz asks for its buttons, and for no target.
                if g.d.game == 6 && g.d.i("ability", s, "ability_group_id") == 4 {
                    if let Some(ab) = self.blitz_buttons(g, s) {
                        return Some(self.at_whom(g, self.hero_at(k), ab));
                    }
                    continue;
                }
                if let Some(t) = self.pick_ability(g, s, self.hero_at(k)) {
                    return Some(Act::Cast { ab: s, target: t, level: if magitek { TEK_CAST } else if tek { CMD_CAST } else { MP_CAST } });
                }
            }
        }
    }
    fn pick_spell(&mut self, g: &mut Game, k: usize) -> Option<Act> {
        if g.d.game != 1 {
            return self.pick_mp_spell(g, k);
        }
        let (mut l, mut c) = (0usize, 0usize);
        // Start on the first spell known.
        'find: for a in 0..8 {
            for b in 0..3 {
                if g.s.party[k].spells[a][b] != 0 {
                    (l, c) = (a, b);
                    break 'find;
                }
            }
        }
        loop {
            self.draw(g);
            let ch = g.s.party[k].clone();
            g.hi.window(20, 60, 600, 272);
            for a in 0..8 {
                let y = 78 + a as i32 * 27;
                g.hi.text(40, y, &format!("{}{}", g.d.sys(52), a + 1), CYAN);
                g.hi.text(100, y, &format!("{}/{}", ch.charges[a], ch.max_charges[a]), if ch.charges[a] > 0 { WHITE } else { GREY });
                for b in 0..3 {
                    let s = ch.spells[a][b];
                    if s != 0 {
                        let n = g.d.name(g.d.content_of_ability(s)).to_string();
                        let usable = ch.charges[a] > 0 && g.d.i("ability", s, "battle_function_group_id") > 0;
                        g.label(176 + b as i32 * 148, y, &n, if usable { WHITE } else { GREY });
                    }
                }
            }
            g.finger(172 + c as i32 * 148, 78 + l as i32 * 27);
            let s = ch.spells[l][c];
            if s != 0 {
                let t = g.d.info(g.d.content_of_ability(s)).to_string();
                g.hi.text(40, 304, &t, YELLOW);
            }
            g.end_frame();
            let nav = g.nav();
            if nav & pad::DIRS != 0 {
                g.move_sound();
            }
            if nav & pad::UP != 0 {
                l = (l + 7) % 8;
            }
            if nav & pad::DOWN != 0 {
                l = (l + 1) % 8;
            }
            if nav & pad::LEFT != 0 {
                c = (c + 2) % 3;
            }
            if nav & pad::RIGHT != 0 {
                c = (c + 1) % 3;
            }
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
            if g.hit(pad::OK) {
                if s == 0 || ch.charges[l] == 0 || g.d.i("ability", s, "battle_function_group_id") == 0 || self.units[self.hero_at(k)].has(SILENCE()) {
                    g.no_sound();
                    continue;
                }
                g.ok_sound();
                if let Some(t) = self.pick_ability(g, s, self.hero_at(k)) {
                    return Some(Act::Cast { ab: s, target: t, level: l as i32 });
                }
            }
        }
    }
    fn pick_item(&mut self, g: &mut Game, k: usize) -> Option<Act> {
        let d = &g.d;
        let me = self.hero_at(k);
        // Things from the bag, then worn or carried gear that holds a spell.
        let mut list: Vec<(i32, i32, i32)> = g.s.items.iter().filter(|i| matches!(d.kind(i.0), Kind::Item(v) if d.i("item", v, "battle_function_group_id") > 0)).map(|i| (i.0, i.1, 0)).collect();
        let spell = |c: i32| match d.kind(c) {
            Kind::Weapon(w) => d.i("weapon", w, "trigger_ability_id"),
            Kind::Armor(a) => d.i("armor", a, "trigger_ability_id"),
            _ => 0,
        };
        list.extend(g.s.items.iter().filter(|i| spell(i.0) > 0).map(|i| (i.0, i.1, spell(i.0))));
        list.extend(g.s.party[k].gear.iter().filter(|&&c| spell(c) > 0).map(|&c| (c, 1, spell(c))));
        if list.is_empty() {
            g.no_sound();
            self.banner = g.d.sys(293).to_string();
            self.pause(g, 0.9);
            self.banner.clear();
            return None;
        }
        let mut sel = 0usize;
        loop {
            self.draw(g);
            g.hi.window(20, 60, 600, 272);
            let top = (sel / 2).saturating_sub(7);
            for (n, it) in list.iter().enumerate().skip(top * 2).take(16) {
                let (x, y) = (70 + (n % 2) as i32 * 285, 78 + ((n / 2) - top) as i32 * 27);
                let name = g.d.name(it.0).to_string();
                g.label(x, y, &name, WHITE);
                g.hi.text_r(x + 236, y, &it.1.to_string(), WHITE);
            }
            g.finger(66 + (sel % 2) as i32 * 285, 78 + ((sel / 2) - top) as i32 * 27);
            let t = g.d.info(list[sel].0).to_string();
            g.hi.text(40, 304, &t, YELLOW);
            g.end_frame();
            let nav = g.nav();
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
                g.move_sound();
            }
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
            if g.hit(pad::OK) {
                g.ok_sound();
                let (c, _, ab) = list[sel];
                let t = match g.d.kind(c) {
                    Kind::Item(it) => self.pick_for_item(g, it, me),
                    _ if ab > 0 => self.pick_ability(g, ab, me),
                    _ => None,
                };
                if let Some(t) = t {
                    return Some(Act::Item { content: c, target: t });
                }
            }
        }
    }

    // ---- after the fight -------------------------------------------------
    fn victory(&mut self, g: &mut Game) {
        self.spoils = true;
        self.won = Some(g.time);
        self.screen = "results";
        g.auto_battle = false;
        match g.d.bgm_constant("BGM_BATTLE_WIN") {
            0 => {}
            n => g.music(n),
        }
        for i in self.heroes_up() {
            self.units[i].pose = "Win_00";
            self.units[i].cond.retain(|c| [KO(), STONE(), POISON()].contains(&c.0));
        }
        let beaten: Vec<i32> = self.foes().filter(|&i| !self.units[i].gone).map(|i| self.units[i].monster).collect();
        let boost = |n: i32, k: i32| match k {
            0 => 0,
            1 => n / 2,
            k => n * (1 << (k - 2)),
        };
        let exp: i32 = if self.flags.contains(&11) { 0 } else { beaten.iter().map(|&m| g.d.i("monster", m, "exp")).sum() };
        let gil = if self.flags.contains(&12) { 0 } else { boost(beaten.iter().map(|&m| g.d.i("monster", m, "gill")).sum(), g.settings.gil) };
        for &m in &beaten {
            *g.s.kills.entry(m).or_insert(0) += 1;
        }
        // The spoils are shared by those still standing.
        let up: Vec<usize> = self.heroes_up().iter().map(|&i| self.units[i].hero.unwrap()).collect();
        let each = boost(exp / up.len().max(1) as i32, g.settings.exp);
        g.s.give(1, gil);
        let mut found = Vec::new();
        let mut finds: Vec<(i32, i32)> = std::mem::take(&mut self.prizes).into_iter().map(|c| (c, 1)).collect();
        for &m in &beaten {
            let (rate, c) = (g.d.i("monster", m, "drop_rate"), g.d.i("monster", m, "drop_content_id1"));
            if c > 0 && rate > 0 && g.rng.range(1, 100) <= rate {
                finds.push((c, g.d.i("monster", m, "drop_content_id1_value").max(1)));
            }
        }
        for (c, n) in finds {
            {
                if g.s.give(c, n) {
                    // FFVI lists each find with its count, alike ones once.
                    let name = g.d.name(c).to_string();
                    if g.d.game == 6 {
                        match found.iter_mut().find(|f: &&mut (String, i32)| f.0 == name) {
                            Some(f) => f.1 += n,
                            None => found.push((name, n)),
                        }
                    } else {
                        found.push((name, 0));
                    }
                }
            }
        }
        // Everyone's share, before and after.
        let mut grown: Vec<(usize, Char, Char, i32)> = Vec::new();
        for &h in &up {
            g.s.party[h].hp = self.units[self.hero_at(h)].hp.min(g.s.party[h].mhp);
            let before = g.s.party[h].clone();
            // FFVI's Growth Egg doubles its wearer's share.
            let mine = if g.s.party[h].wears(&g.d, crate::rules::relic::GROWTH_EGG) > 0 { each * 2 } else { each };
            let n = {
                let (s, d, r) = (&mut g.s, &g.d, &mut g.rng);
                s.party[h].gain_exp(d, mine, r)
            };
            grown.push((h, before, g.s.party[h].clone(), n));
        }
        // FFVI: Magic AP for the formation (`get_value`; `get_ap` is 0 in
        // every row); each hero learns from the
        // magicite they hold ("(CHA_N) learned (MAGC_N)!").
        let mut learnt = Vec::new();
        let ap = if g.d.game == 6 && !self.flags.contains(&11) { g.d.i("monster_party", self.formation, "get_value") } else { 0 };
        if g.s.trance && !g.alone && up.iter().any(|&h| g.s.party[h].cid == 1) {
            g.s.trance_ap = (g.s.trance_ap + ap).min(128);
        }
        // FFV: ABP for the job each standing member holds.
        let abp = if g.d.game == 5 && !self.flags.contains(&11) { g.d.i("monster_party", self.formation, "get_ap") } else { 0 };
        if ap > 0 {
            for &h in &up {
                let got = {
                    let (s, d) = (&mut g.s, &g.d);
                    s.party[h].learn_from_esper(d, ap)
                };
                for ab in got {
                    let name = g.d.plain_name(g.d.content_of_ability(ab));
                    learnt.push(g.d.msg("MSG_SYSTEM_048").replace("(CHA_N)", &g.s.party[h].name).replace("(MAGC_N)", &name));
                }
            }
        }
        if g.d.game == 6 && !g.alone {
            for &h in &up {
                if let Some(ab) = self.dance_learnt(g, h) {
                    let name = g.d.plain_name(g.d.content_of_ability(ab));
                    learnt.push(g.d.msg("MSG_SYSTEM_048").replace("(CHA_N)", &g.s.party[h].name).replace("(MAGC_N)", &name));
                }
            }
        }
        let mut abp_lines: Vec<String> = Vec::new();
        // "(CHA_N)'s job leveled up!", "Learned (MAGC_N)!", "(CHA_N)
        // mastered (MAGC_N)!" (MSG_SYSTEM_091-093).
        if abp > 0 {
            for &h in &up {
                let job = g.s.party[h].job;
                let was = g.s.party[h].job_master(&g.d, job);
                let got = {
                    let (s, d) = (&mut g.s, &g.d);
                    s.party[h].gain_abp(d, abp)
                };
                let name = g.s.party[h].name.clone();
                if !got.is_empty() {
                    abp_lines.push(crate::data::strip(&g.d.msg("MSG_SYSTEM_091").replace("(CHA_N)", &name)));
                }
                for c in got {
                    abp_lines.push(crate::data::strip(&g.d.msg("MSG_SYSTEM_092").replace("(MAGC_N)", &g.d.plain_name(c))));
                }
                if !was && g.s.party[h].job_master(&g.d, job) {
                    abp_lines.push(crate::data::strip(&g.d.msg("MSG_SYSTEM_093").replace("(CHA_N)", &name).replace("(MAGC_N)", &g.job_name(job))));
                }
            }
        }
        self.pause(g, 0.9);
        self.share_out(g, gil, boost(exp, g.settings.exp), each, &grown);
        if abp > 0 {
            let head = format!("{}  {abp}", crate::data::strip(g.d.msg("MSG_SYSTEM_144")));
            let mut lines = vec![];
            if !abp_lines.is_empty() {
                lines.extend(abp_lines);
            } else {
                lines.push(String::new());
            }
            self.results(g, &head, &lines);
        }
        if ap > 0 {
            let head = format!("{}  {ap}", crate::data::strip(g.d.msg("MSG_SYSTEM_103")));
            let lines = if learnt.is_empty() { vec![String::new()] } else { learnt };
            self.results(g, &head, &lines);
        }
        if !found.is_empty() {
            let t = g.t(25);
            let found: Vec<String> = found.into_iter().map(|(n, k)| if k > 0 { format!("{n}\t{k}") } else { n }).collect();
            self.results(g, &t, &found);
        }
        for (h, before, c, n) in grown {
            if n == 0 {
                continue;
            }
            g.se(911);
            let head = format!("{}  {}", c.name, g.d.sys(28));
            let mut l = vec![format!("{} {} > {}", g.d.sys(52), before.lv, c.lv)];
            for (t, a, b) in [(53, before.mhp, c.mhp), (79, before.str_, c.str_), (80, before.agi, c.agi), (81, before.int, c.int), (82, before.vit, c.vit), (83, before.luck, c.luck)] {
                if b > a {
                    l.push(format!("{} {} > {}", g.d.sys(t), a, b));
                }
            }
            for a in 0..8 {
                if c.max_charges[a] > before.max_charges[a] {
                    l.push(format!("{} {}{}: {} > {}", g.d.sys(43), g.d.sys(52), a + 1, before.max_charges[a], c.max_charges[a]));
                }
            }
            let i = self.hero_at(h);
            (self.units[i].hp, self.units[i].mhp) = (c.hp, c.mhp);
            self.results(g, &head, &l);
        }
    }
    /// The button that closes a window of spoils, just below it.
    fn close_hint(&self, g: &mut Game, y: i32) {
        self.hint(g, y, 1, 380);
    }
    /// A button and its word, right-aligned at `right`, `y` its top.
    fn hint(&self, g: &mut Game, y: i32, word: i32, right: i32) {
        let t = g.t(word);
        let x = right - gfx::text_w(&t);
        g.hi.text(x, y + 4, &t, WHITE);
        let w = g.key_cap(Key::Ok, x, -100);
        g.key_cap(Key::Ok, x - w - 6, y);
    }
    /// Money and experience; the shares run down as they are taken in.
    fn share_out(&mut self, g: &mut Game, gil: i32, exp: i32, each: i32, grown: &[(usize, Char, Char, i32)]) {
        for i in self.heroes_up() {
            self.units[i].pose = "Default_00";
        }
        let mut t = 0.0f32;
        let six = g.d.game == 6;
        loop {
            self.draw(g);
            if six {
                // FFVI's own: Gil and EXP on two rows; below, each member's
                // share and what the next level needs; "Next" under it
                // (measured on the original's screen at Narshe, 1280x720,
                // brought to our measure: x*0.6-24, y*0.6+16; the EXP column
                // a little left, as our letters are wider).
                g.hi.window(16, 62, 358, 53);
                g.hi.window(16, 118, 358, 106);
                let (a, b, c) = (g.t(23), g.t(24), g.t(78));
                g.hi.text(29, 73, &a, CYAN);
                g.hi.text_r(182, 73, &gil.to_string(), WHITE);
                g.hi.text(29, 91, &b, CYAN);
                g.hi.text_r(182, 91, &exp.to_string(), WHITE);
                g.hi.text_r(196, 130, &b, CYAN);
                g.hi.text_r(363, 130, &c, CYAN);
                let f = ((t - 0.7) / 1.0).clamp(0.0, 1.0);
                let got = (each as f32 * f) as i32;
                for (k, (_, before, after, _)) in grown.iter().enumerate() {
                    let y = 147 + k as i32 * 17;
                    let first = before.next_exp(&g.d);
                    let next = if got < first { first - got } else { after.next_exp(&g.d) + each - got };
                    g.hi.text(29, y, &after.name, WHITE);
                    g.hi.text_r(196, y, &(each - got).to_string(), WHITE);
                    g.hi.text_r(363, y, &next.to_string(), WHITE);
                }
                self.hint(g, 229, 26, 372);
                g.end_frame();
                t += g.dt;
                if t > 0.3 && (g.hit(pad::OK) || g.hit(pad::BACK)) {
                    g.ok_sound();
                    if t >= 1.7 {
                        return;
                    }
                    t = 1.7;
                }
                if t > 20.0 {
                    return;
                }
                continue;
            }
            g.hi.window(16, 96, 372, 40);
            g.hi.window(16, 138, 372, 134);
            let (a, b, c) = (g.t(23), g.t(24), g.t(78));
            g.pair(30, 109, 126, &a, &gil.to_string());
            g.pair(204, 109, 170, &b, &exp.to_string());
            g.hi.text_r(196, 152, &b, CYAN);
            g.hi.text_r(374, 152, &c, CYAN);
            let f = ((t - 0.7) / 1.0).clamp(0.0, 1.0);
            let got = (each as f32 * f) as i32;
            for (h, before, after, _) in grown {
                let y = 176 + *h as i32 * 22;
                let first = before.next_exp(&g.d);
                let next = if got < first { first - got } else { after.next_exp(&g.d) + each - got };
                g.hi.text(30, y, &after.name, WHITE);
                g.hi.text_r(196, y, &(each - got).to_string(), WHITE);
                g.hi.text_r(374, y, &next.to_string(), WHITE);
            }
            self.close_hint(g, 278);
            g.end_frame();
            t += g.dt;
            if t > 0.3 && (g.hit(pad::OK) || g.hit(pad::BACK)) {
                g.ok_sound();
                if t >= 1.7 {
                    return;
                }
                t = 1.7;
            }
            if t > 20.0 {
                return;
            }
        }
    }
    fn results(&mut self, g: &mut Game, head: &str, lines: &[String]) {
        for page in lines.chunks(9) {
            let mut t = 0.0;
            loop {
                self.draw(g);
                if g.d.game == 6 {
                    // FFVI's: the heading in the middle of its own window,
                    // the list below with each count after a colon
                    // ("Potion : 1"), "Close" under it (the original at
                    // Narshe; measured as in `share_out`).
                    g.hi.window(16, 62, 358, 36);
                    g.hi.text_c(195, 73, head, WHITE);
                    let h = (page.len() as i32 * 17 + 22).max(122);
                    g.hi.window(16, 102, 358, h);
                    for (k, l) in page.iter().enumerate() {
                        let (name, n) = l.split_once('\t').unwrap_or((l.as_str(), ""));
                        let y = 113 + k as i32 * 17;
                        g.label(29, y, name, WHITE);
                        if !n.is_empty() {
                            g.hi.text(166, y, &format!(": {n}"), WHITE);
                        }
                    }
                    self.hint(g, 106 + h, 1, 372);
                } else {
                    let h = page.len() as i32 * 24 + 28;
                    g.hi.window(16, 96, 372, 40);
                    g.hi.text(30, 109, head, YELLOW);
                    g.hi.window(16, 138, 372, h);
                    for (k, l) in page.iter().enumerate() {
                        g.label(30, 153 + k as i32 * 24, l, WHITE);
                    }
                    self.close_hint(g, 144 + h);
                }
                g.end_frame();
                t += g.dt;
                if (t > 0.3 && (g.hit(pad::OK) || g.hit(pad::BACK))) || t > 20.0 {
                    g.ok_sound();
                    break;
                }
            }
        }
    }
    fn leave(&mut self, g: &mut Game) {
        for k in 0..14 {
            self.draw(g);
            g.hi.fade(0xff000000, k as f32 / 13.0);
            g.end_frame();
        }
        let _ = self.zoom;
    }
}

impl Game {
    pub fn effect(&self, id: i32) -> Option<std::sync::Arc<fx::Effect>> {
        if id <= 0 {
            return None;
        }
        let n = self.d.s("battle_effect_asset", id, "asset_name").to_lowercase();
        self.fx.lock().unwrap().get(&n)
    }
    /// Reads the effects this fight is sure to need while it opens.
    fn expect_effects(&self, units: &[Unit]) {
        let d = &self.d;
        let mut ids: Vec<i32> = vec![];
        for u in units {
            match u.hero {
                Some(k) => ids.push(match d.kind(self.s.party[k].gear[0]) {
                    Kind::Weapon(w) => d.i("weapon", w, "battle_effect_asset_id"),
                    _ => d.i("weapon", 1, "battle_effect_asset_id"),
                }),
                None => ids.push(d.i("monster", u.monster, "battle_effect_asset_id")),
            }
        }
        ids.extend([1, 2]);
        ids.sort();
        ids.dedup();
        let names: Vec<String> = ids.into_iter().filter(|i| *i > 0).map(|i| d.s("battle_effect_asset", i, "asset_name").to_lowercase()).collect();
        let store = self.fx.clone();
        std::thread::spawn(move || {
            for n in names {
                if let Ok(mut s) = store.lock() {
                    s.get(&n);
                }
            }
        });
    }
}
