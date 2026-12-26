//! FFVI's moves: what each effect number (`function_group.functionN_id`) and
//! each routine of its own (`ability.process_prog`) does.  Read from the
//! original's code (`FunctionProvider`, `UniqueUpdateParameterProvider`);
//! MECHANICS.md, "FFVI's moves", has the list.
use super::*;

/// The foes that number 70 brings, four at a time: monster and place
/// (`BattleFunction70`'s own table).
const CALLED: [[(i32, i32); 4]; 3] = [[(223, 1), (223, 2), (223, 3), (223, 6)], [(295, 6), (353, 9), (354, 1), (355, 2)], [(2, 8), (2, 6), (2, 2), (2, 9)]];

/// Whether magic or a status takes hold (`CalcExecuteFF6.MagicExecution`,
/// `AddConditionExection`): a rate of 255 always does; else twice the
/// target's magic evasion off 256, times the rate.  Who sleeps, stands
/// frozen or can't move is always hit.
pub(super) fn hits(d: &Data, rng: &mut crate::rng::Rng, t: &Unit, ab: i32) -> bool {
    // Quakes and the like go under who floats (`IsForceMissAbilityForLeviteto`).
    if matches!(ab, 61 | 107 | 211 | 226 | 227 | 325 | 374) && t.afloat(d) {
        return false;
    }
    let rate = move_i(d, ab, "accuracy_rate").min(255);
    // A scroll thrown always hits.
    let sure = move_flags(d, ab).contains(&1) || ab < 0 && d.i("item", -ab, "throw_flag") != 0;
    if rate == 255 || sure || t.has(SLEEP()) || t.has(PARALYSIS()) {
        return true;
    }
    let open = (256 - t.st.meva * 2).clamp(1, 255);
    rng.range(0, 255) * 100 / 256 < open * rate / 256
}

impl Battle {
    /// The weapons in a hero's hands: their rows.
    fn six_arms(&self, g: &Game, i: usize) -> Vec<i32> {
        let Some(h) = self.units[i].hero else { return vec![] };
        g.s.party[h].gear[..2].iter().filter_map(|&c| if let Kind::Weapon(w) = g.d.kind(c) { Some(w) } else { None }).collect()
    }
    /// A hero's plain Attack: some weapons make something else of it, or
    /// follow it with a spell of their own (`battle_extra_data.json`,
    /// `FunctionProvider.CheckAndChangeStealAttackAbility`). Each hand has
    /// its own try, and the spell needs a hit and a standing target
    /// (both estimated).
    pub(super) fn six_attack(&mut self, g: &mut Game, i: usize, t: usize) {
        let list = |g: &Game, name: &str, ab: &str, w: i32| -> Option<(i32, i32)> {
            let row = g.d.extra_rows(name).find(|r| r["weapon_id"].as_i64() == Some(w as i64))?;
            Some((row[ab].as_i64()? as i32, row["ability_per"].as_i64()? as i32))
        };
        let foe = self.units[t].hero.is_none();
        for w in self.six_arms(g, i) {
            if foe && g.d.s("weapon", w, "process_prog") == "THIEFS_KNIFE" && g.rng.range(0, 100) < 25 {
                return self.steal(g, i, t, true);
            }
            if let Some((ab, per)) = list(g, "change_ability_by_weapon", "change_ability_id", w) {
                if g.rng.range(0, 100) < per {
                    return self.cast(g, i, ab, t, None);
                }
            }
        }
        self.plain = true;
        // (MP blades ask for someone who can use magic: a magicite, or
        // the command Magic or Dualcast)
        let casts = self.units[i].hero.is_some_and(|h| {
            let c = &g.s.party[h];
            c.esper > 0 || (1..=6).any(|k| matches!(g.d.i("character_status", c.cid, &format!("command_id{k}")), 7 | 31))
        });
        (self.units[i].six.plain, self.units[i].six.mp) = (true, if casts { self.mp_of(g, i) } else { 0 });
        self.attack(g, i, t);
        (self.plain, self.units[i].six.plain) = (false, false);
        for w in self.six_arms(g, i) {
            let Some((ab, per)) = list(g, "add_ability_weapon", "ability_id", w) else { continue };
            if !self.landed || !self.units[t].up() || self.units[t].hidden || g.rng.range(0, 100) >= per {
                continue;
            }
            if std::env::var_os("FF1_TRACE").is_some() {
                eprintln!("  weapon {w} brings {ab}");
            }
            let (fx, fg, power) = (g.d.i("ability", ab, "battle_effect_asset_id"), g.d.i("ability", ab, "battle_function_group_id"), g.d.i("ability", ab, "standard_value"));
            self.effect(g, fx, i, &[t]);
            self.wait(g, DAMAGE_DELAY);
            self.apply(g, i, t, ab, fg, power);
            self.wait(g, POP_SECS);
        }
    }
    /// Blades that fell at a blow (`HitCalcAssasinWeapon`,
    /// `HitCalcSwordThatCutsIron`): 25 in 101, unless the target is safe from
    /// it. Assassins' weapons always give the undead all their HP. Some(true):
    /// it falls, Some(false): it is healed.
    pub(super) fn six_edge(&self, g: &mut Game, i: usize, t: usize) -> Option<bool> {
        let u = &self.units[t];
        for w in self.six_arms(g, i) {
            let prog = g.d.s("weapon", w, "process_prog");
            let bar = match prog {
                "ASSASIN_WEAPON" if u.undead() && !u.safe.contains(&103) => return Some(false),
                "ASSASIN_WEAPON" if !u.undead() => KO(),
                "SWORD_THAT_CUTS_IRON" => 72,
                _ => continue,
            };
            if !u.safe.contains(&bar) && g.rng.range(0, 100) < 25 {
                if std::env::var_os("FF1_TRACE").is_some() {
                    eprintln!("  weapon {w} fells {}", u.name);
                }
                return Some(true);
            }
        }
        None
    }
    /// Ragnarok turns a foe into a thing (`monster_exchange_item`).
    fn six_ragnarok(&mut self, g: &mut Game, t: usize, item: bool) {
        let m = self.units[t].monster as i64;
        let row = g.d.extra_rows("monster_exchange_item").find(|r| r["monster_id"].as_i64() == Some(m)).cloned();
        let won = row.and_then(|r| {
            let per = g.d.extra_rows("monster_exchange_weight").find(|w| w["weight_id"] == r["weight_id"])?["weight"].as_f64()?;
            let things: Vec<i32> = r["exchange_content_ids"].as_array()?.iter().filter_map(|v| v.as_i64()).map(|v| v as i32).collect();
            let k = if item { g.rng.range(0, 1) * 2 } else { g.rng.range(0, 3) };
            if (g.rng.range(0, 9999) as f64) < per * 100.0 { things.get(k as usize).copied() } else { None }
        });
        match won {
            Some(thing) if self.units[t].up() && self.units[t].hero.is_none() => {
                self.prizes.push(thing);
                let hp = self.units[t].hp;
                self.hurt(t, hp);
                self.death_sound(g, t);
            }
            _ => self.six_miss(g, t),
        }
    }
    /// Whether a foe is won over by Control
    /// (`UserAddConditionFunctionSerial.CheckHittable`).
    pub(super) fn six_control(&self, g: &mut Game, i: usize, t: usize) -> bool {
        const BAR: [i32; 18] = [3, 5, 7, 8, 10, 11, 12, 17, 34, 410, 511, 603, 604, 625, 628, 630, 659, 660];
        let u = &self.units[t];
        if u.boss || g.d.extra_rows("not_manipulate_monster_list").any(|r| r["monster_id"].as_i64() == Some(u.monster as i64)) || u.cond.iter().any(|c| BAR.contains(&g.d.i("condition", c.0, "condition_type"))) {
            return false;
        }
        let crown = self.units[i].hero.is_some_and(|h| g.s.party[h].has_on(&g.d, crate::rules::relic::HYPNO_CROWN));
        let chance = (100 - (u.lv - self.units[i].lv) * 5) * if crown { 2 } else { 1 };
        chance >= 100 || g.rng.range(0, 100) < chance
    }
    /// Whether a sketch comes off (`UniqueUpdateParameterProvider.HitCalc`).
    pub(super) fn six_sketch(&self, g: &mut Game, i: usize, t: usize) -> bool {
        let u = &self.units[t];
        let kind = |c: i32| g.d.i("condition", c, "condition_type");
        if u.cond.iter().any(|c| kind(c.0) == 604) || u.safe.iter().any(|&c| kind(c) == 620) {
            return false;
        }
        let beret = self.units[i].hero.is_some_and(|h| g.s.party[h].has_on(&g.d, crate::rules::relic::BERET));
        let chance = (20 + self.units[i].lv - u.lv) * 5 * if beret { 2 } else { 1 };
        g.rng.range(0, 100) < chance
    }
    /// HP that number 32, 33 and 34 speak of: of whom (1 the one who acts,
    /// 2 the target), how it is reckoned, and by how much
    /// (`BaseValueFixedHPFunction`).
    fn six_share(&self, g: &mut Game, i: usize, t: usize, (who, how, n): (i32, i32, i32), power: i32) -> i32 {
        let u = &self.units[if who == 1 { i } else { t }];
        let n1 = n.max(1);
        match how {
            1 => u.hp,
            2 => u.hp * n / 100,
            3 => u.hp / n1,
            4 => u.mhp * n / 100,
            5 => u.mhp / n1,
            6 => u.mhp - u.hp,
            7 => g.rng.range(0, u.mhp / n1),
            8 => u.mhp * power / 16,
            _ => 0,
        }
    }
    /// Harm with its number, and the fall that may come of it.
    fn six_harm(&mut self, g: &mut Game, t: usize, n: i32) {
        self.hurt(t, n);
        self.units[t].blink = 0.35;
        self.pop(t, n.to_string(), WHITE);
        if !self.units[t].up() && self.units[t].hero.is_none() {
            self.death_sound(g, t);
        }
    }
    pub(super) fn six_harm_mp(&mut self, g: &mut Game, t: usize, n: i32) {
        let had = self.mp_of(g, t);
        let n = n.min(had).max(0);
        self.set_mp(g, t, had - n);
        self.pop(t, format!("{n} MP"), WHITE);
    }
    fn six_heal(&mut self, t: usize, n: i32) {
        let u = &mut self.units[t];
        u.hp = (u.hp + n).min(u.mhp);
        self.pop(t, n.to_string(), GREEN);
    }
    fn six_miss(&mut self, g: &Game, t: usize) {
        self.pop(t, g.d.sys(40).to_string(), GREY);
    }
    fn mp_of(&self, g: &Game, i: usize) -> i32 {
        self.units[i].hero.map_or(self.units[i].mp, |p| g.s.party[p].mp)
    }
    fn set_mp(&mut self, g: &mut Game, i: usize, mp: i32) {
        match self.units[i].hero {
            Some(p) => {
                let c = &mut g.s.party[p];
                c.mp = mp.clamp(0, c.mmp);
            }
            None => self.units[i].mp = mp.max(0),
        }
    }
    /// One of a move's effects on one target.  `None`: a number that
    /// `apply` knows itself.  Else whether it did something, or already
    /// said that it didn't.
    pub(super) fn six_effect(&mut self, g: &mut Game, i: usize, t: usize, ab: i32, f: [i32; 4], power: i32) -> Option<bool> {
        let there = self.units[t].up();
        Some(match f[0] {
            // A whole group of conditions at once.
            10 | 63 => {
                // 63 only takes hold of those who have a condition already
                // (Reflect???: on whom Reflect lies).
                if !there || f[0] == 63 && !self.units[t].has(f[3]) {
                    self.six_miss(g, t);
                    return Some(true);
                }
                let mine = self.units[i].hero.is_some() == self.units[t].hero.is_some();
                let mut any = false;
                for c in g.d.cond_group(f[1]) {
                    if mine || !self.units[t].safe.contains(&c) && hits(&g.d, &mut g.rng, &self.units[t], ab) {
                        self.inflict(&g.d, t, c);
                        any = true;
                    }
                }
                if !any {
                    self.six_miss(g, t);
                }
                true
            }
            // Draining: harm by magic (69) or by a blow (77), of HP (1) or MP
            // (2), no more than the target has and the drainer lacks; from
            // the undead it goes the other way.  13 is the drainer's part.
            69 | 77 => {
                if !there {
                    return Some(true);
                }
                if !hits(&g.d, &mut g.rng, &self.units[t], ab) {
                    self.six_miss(g, t);
                    return Some(true);
                }
                let n = if f[0] == 69 { magic(&g.d, &mut g.rng, &self.units[i], &self.units[t], ab, power) } else { physical(&g.d, &mut g.rng, &self.units[i], &self.units[t]).dmg };
                let undead = self.units[t].undead();
                let (from, to) = if undead { (i, t) } else { (t, i) };
                if f[1] == 2 {
                    let room = self.units[to].hero.map_or(i32::MAX, |p| g.s.party[p].mmp - g.s.party[p].mp);
                    let n = n.min(self.mp_of(g, from)).min(room).max(0);
                    let (a, b) = (self.mp_of(g, from), self.mp_of(g, to));
                    self.set_mp(g, from, a - n);
                    self.set_mp(g, to, b + n);
                    self.pop(from, format!("{n} MP"), WHITE);
                    self.pop(to, format!("{n} MP"), GREEN);
                } else {
                    let n = n.min(self.units[from].hp).min(self.units[to].mhp - self.units[to].hp).max(0);
                    self.six_harm(g, from, n);
                    self.six_heal(to, n);
                }
                true
            }
            13 => true,
            // The two rows change places.
            17 => {
                let u = &mut self.units[t];
                u.six.back = !u.six.back;
                if let Some(p) = u.hero {
                    g.s.party[p].back = u.six.back;
                }
                true
            }
            32 => {
                if there {
                    let n = self.six_share(g, i, t, (f[1], f[2], f[3]), power);
                    self.six_heal(t, n.max(0));
                }
                there
            }
            // A part of the target's HP, or as much as the caster has (1) or
            // lacks (6).  Bosses and those safe from instant death are spared,
            // but not from Self-Destruct.
            33 => {
                if !there {
                    return Some(true);
                }
                let u = &self.units[t];
                let spared = u.hero.is_none() && (u.boss || u.safe.contains(&KO())) && ab != 163;
                if spared || !hits(&g.d, &mut g.rng, &self.units[t], ab) {
                    self.six_miss(g, t);
                    return Some(true);
                }
                let n = self.six_share(g, i, t, (f[1], f[2], f[3]), power).clamp(0, 9999);
                self.six_harm(g, t, n);
                true
            }
            // Raise's part: HP after waking.
            34 => {
                let n = self.six_share(g, i, t, (f[1], f[2], f[3]), power).max(1);
                let u = &mut self.units[t];
                if u.hp <= 0 && !u.has(KO()) {
                    u.hp = n.min(u.mhp);
                    self.pop(t, n.to_string(), GREEN);
                }
                true
            }
            // Heartless Angel.
            56 => {
                if there {
                    self.units[t].hp = self.units[t].hp.min(f[1].max(1));
                }
                true
            }
            // Rippler: the two swap what ails and helps them.
            64 => {
                let kappa = 13;
                if !there || self.units[t].safe.contains(&kappa) || !hits(&g.d, &mut g.rng, &self.units[t], ab) {
                    self.six_miss(g, t);
                } else {
                    let part = |u: &mut Unit| -> Vec<(i32, i32)> {
                        let (go, stay) = u.cond.iter().copied().partition(|c| c.0 < 34);
                        u.cond = stay;
                        go
                    };
                    let (a, b) = (part(&mut self.units[i]), part(&mut self.units[t]));
                    self.units[i].cond.extend(b);
                    self.units[t].cond.extend(a);
                }
                true
            }
            // Humbaba's breath takes one of the party away, as long as more
            // than two stand.
            66 => {
                let up = self.heroes_up();
                if up.len() > 2 {
                    let k = up[g.rng.range(0, up.len() as i32 - 1) as usize];
                    self.six_leave(k);
                    self.story.blown.extend(self.units[k].hero.map(|p| g.s.party[p].cid));
                } else {
                    self.six_miss(g, t);
                }
                true
            }
            // A hero blown out of the fight (Snort); a foe that leaves.
            16 if f[1] == 2 || self.units[i].hero.is_none() => {
                if self.units[t].hero.is_none() && self.units[t].boss && t != i {
                    self.six_miss(g, t);
                } else if there {
                    self.six_leave(t);
                }
                true
            }
            // Handled once for the whole move (`six_once`) or elsewhere.
            19 | 20 | 38 | 43 | 46 | 54 | 70 | 71 => true,
            _ => return None,
        })
    }
    fn six_leave(&mut self, t: usize) {
        self.units[t].gone = true;
        self.units[t].away = self.units[t].hero.is_some();
    }
    /// A move that shows no name and no numbers: a scene's (type 35) or a
    /// monster's line (34, its name is the line).
    pub(super) fn six_quiet(&mut self, g: &mut Game, i: usize, ab: i32, targets: &[usize]) {
        let fg = g.d.i("ability", ab, "battle_function_group_id");
        for f in g.d.functions(fg) {
            for &t in targets {
                match f[0] {
                    9 if matches!(f[1], 67 | 84) => self.dive(t, f[1], true),
                    11 if matches!(f[1], 67 | 84) => self.dive(t, f[1], false),
                    9 => self.inflict(&g.d, t, f[1]),
                    11 => self.units[t].cond.retain(|c| c.0 != f[1]),
                    10 => {
                        for c in g.d.cond_group(f[1]) {
                            self.inflict(&g.d, t, c);
                        }
                    }
                    12 => {
                        let l = g.d.cond_group(f[1]);
                        self.units[t].cond.retain(|c| !l.contains(&c.0));
                    }
                    _ => {
                        self.six_effect(g, i, t, ab, f, g.d.i("ability", ab, "standard_value"));
                    }
                }
            }
        }
        self.six_once(g, i, ab, fg, targets);
    }
    /// What a move does once, whoever it is aimed at.
    pub(super) fn six_once(&mut self, g: &mut Game, i: usize, ab: i32, fg: i32, targets: &[usize]) {
        let fs = g.d.functions(fg);
        for f in &fs {
            match f[0] {
                20 => self.six_call(g, i, f[1], f[2], f[3] == 1),
                70 => {
                    for (m, p) in CALLED[(f[1] - 1).clamp(0, 2) as usize] {
                        self.six_call(g, i, m, p, false);
                    }
                }
                // On the one who acts: 5 falls with it, 62 as well.
                38 if f[3] == 1 => self.units[i].cond.retain(|c| c.0 != f[1]),
                38 if matches!(f[1], 5 | 62) => {
                    self.units[i].hp = 0;
                    self.units[i].cond = vec![(KO(), 0)];
                }
                38 if matches!(f[1], 66 | 69 | 28 | 45) => {}
                38 => self.inflict(&g.d, i, f[1]),
                46 => {
                    let k = format!("MSG_SYSTEM_{:03}", f[1]);
                    if g.d.has_msg(&k) && !g.d.msg(&k).contains('(') {
                        self.banner = g.d.msg(&k).to_string();
                        self.wait(g, 1.2);
                        self.banner.clear();
                    }
                }
                _ => {}
            }
        }
        let prog = g.d.s("ability", ab, "process_prog").to_string();
        let [a, b, c] = ["data_a", "data_b", "data_c"].map(|n| g.d.i("ability", ab, n));
        let var = |k: i32| k.clamp(0, 15) as usize;
        let own = &mut self.units[i].ai_vars;
        match prog.as_str() {
            // The monsters' own counters, which their scripts look at.
            "ADD_VARIABLE_CALC" => own[var(b)] += c,
            "SET_VARIABLE_CALC" => own[var(b)] = c,
            "ADD_VARIABLE_CALC_TWO_DIMENTIONAL" => {
                own[var(a)] += c;
                own[var(b)] += c;
            }
            "CRANE_BATTLE_VARIABLE_CALC" => own[3] += 1,
            "VARGAS_BATTLE_VARIABLE_CALC" => own[2] += 1,
            "IFRIT_SHIVA_BATTLE_VARIABLE_CALC" => own[4] = 0,
            // A step to the side.
            "MOVE" => {
                let (from, to) = (self.units[i].x, self.units[i].x + a);
                let mut t = 0.0;
                while t < 0.3 {
                    t += g.dt;
                    self.units[i].x = from + ((to - from) as f32 * (t / 0.3).min(1.0)) as i32;
                    self.draw(g);
                    g.end_frame();
                }
            }
            "BATTLE_FORCE" => self.story.forced = 2,
            "BATTLE_FORCE_ON_SAVE" => self.story.forced = 1,
            // The targets are gone at a stroke, seen or not.
            "SM_ERASER" => {
                // Meant for a whole side, it finds those out of sight too.
                let all: Vec<usize> = if targets.len() > 1 || matches!(g.d.i("ability", ab, "battle_renge_id"), 2 | 12) { self.foes().filter(|&k| self.units[k].hero.is_some() == self.units[i].hero.is_some()).collect() } else { targets.to_vec() };
                for t in all {
                    self.units[t].hidden = false;
                    self.units[t].hp = 0;
                    if !self.units[t].has(KO()) {
                        self.units[t].cond.push((KO(), 0));
                    }
                }
            }
            "ATB_CHANGE" => {
                for &t in targets {
                    if let Some(v) = self.atb.get_mut(t) {
                        *v = a.clamp(0, 100) as f32 / 100.0;
                    }
                }
            }
            // One element hurts from now on, another heals, the rest do
            // nothing.
            "BARRIERCHANGE" => {
                let mut left: Vec<i32> = (1..=8).collect();
                let w = left.remove(g.rng.range(0, 7) as usize);
                let h = left.remove(g.rng.range(0, 6) as usize);
                let u = &mut self.units[i];
                (u.weak, u.absorb, u.null) = (vec![w], vec![h], left);
                u.resist.clear();
            }
            // Those it had taken in are let go.
            "THROW_PLAYER" => {
                own[3] = 0;
                own[4] = 0;
                for k in self.heroes().collect::<Vec<_>>() {
                    self.units[k].cond.retain(|c| c.0 != 63);
                }
            }
            "SM_RAGNAROK" | "SM_RAGNAROK_ITEM" => {
                if let Some(&t) = targets.first() {
                    self.six_ragnarok(g, t, g.d.s("ability", ab, "process_prog") == "SM_RAGNAROK_ITEM");
                }
            }
            // Tapir: who sleeps is healed whole, a zombie by an eighth, and
            // both lose what ails them (`UniqueExection`).
            "BAKU" => {
                for &t in targets {
                    let u = &self.units[t];
                    if !u.up() || !u.has(SLEEP()) && !u.has(15) {
                        continue;
                    }
                    let n = if u.has(SLEEP()) { 9999 } else { u.mhp / 8 };
                    let l = g.d.cond_group(410);
                    self.units[t].cond.retain(|c| !l.contains(&c.0));
                    self.six_heal(t, n);
                }
            }
            "GOLEM" => self.golem = self.units[i].hp,
            // One more element that harms nobody.
            "ForceField" => {
                let left: Vec<i32> = (1..=8).filter(|e| !self.warded.contains(e)).collect();
                if !left.is_empty() {
                    self.warded.push(left[g.rng.range(0, left.len() as i32 - 1) as usize]);
                }
            }
            "DRAGON" => {
                // HP and MP of a foe for the whole of the dragoon's own
                // reckoning: as Drain and Osmose at once.
                for &t in targets {
                    for kind in [1, 2] {
                        self.six_effect(g, i, t, ab, [69, kind, 0, 0], g.d.i("ability", ab, "standard_value"));
                    }
                }
            }
            _ => {}
        }
        // Moves that lead on to others.
        for f in &fs {
            let next: &[i32] = match f[0] {
                71 => &f[1..4],
                54 => &f[2..3],
                _ => &[],
            };
            for &n in next.iter().filter(|&&n| n > 0 && n != ab) {
                if self.units[i].up() {
                    let t = targets.first().copied().unwrap_or(i);
                    self.cast(g, i, n, t, None);
                }
            }
        }
    }
    /// A foe called into the fight: to its place of the nine, or the first
    /// one free.  Who lies there makes room.
    fn six_call(&mut self, g: &mut Game, by: usize, monster: i32, place: i32, same_hp: bool) {
        let taken = |b: &Battle, p: i32| b.foes().any(|k| b.units[k].place == p - 1 && b.units[k].up() && !b.units[k].hidden);
        let place = if place == 0 { (1..=9).find(|&p| !taken(self, p)).unwrap_or(0) } else { place };
        if place == 0 || taken(self, place) {
            return;
        }
        for k in self.foes().collect::<Vec<_>>() {
            if self.units[k].place == place - 1 {
                self.units[k].gone = true;
                self.units[k].place = -1;
            }
        }
        self.add_foe(g, monster, place);
        if same_hp {
            let hp = self.units[by].hp;
            if let Some(u) = self.units.last_mut() {
                u.hp = hp.min(u.mhp);
            }
        }
    }
    /// The routines that hurt or help each target (`process_prog`).
    pub(super) fn six_routine(&mut self, g: &mut Game, i: usize, t: usize, ab: i32, power: i32) -> bool {
        let prog = g.d.s("ability", ab, "process_prog").to_string();
        let foes = if self.units[i].hero.is_some() { self.foes_up().len() } else { self.heroes_up().len() }.max(1) as i32;
        let n = match prog.as_str() {
            // 1000 Needles.
            "FixedDamage" => 1000 * power.max(1),
            // Traveler: steps ÷ 32.
            "WALK_COUNT" => g.s.steps / power.max(1),
            // Gil Toss: level × 30 gil thrown, twice that in harm, shared.
            "GIL_THROW" => {
                let cost = self.units[i].lv.max(1) * 30 / foes;
                if self.units[i].hero.is_some() {
                    if g.s.gil < cost {
                        return false;
                    }
                    g.s.gil -= cost;
                }
                cost * 2
            }
            // The target's level × 80, shared by all it hits, and its
            // element is asked about.
            "FLARE_STAR" => {
                let n = self.units[t].lv.max(1) * 80 / foes;
                let el = g.d.i("ability", ab, "attribute_id");
                let u = &self.units[t];
                if u.null.contains(&el) {
                    0
                } else if u.weak.contains(&el) {
                    n * 2
                } else if u.wards(&g.d).contains(&el) {
                    n / 2
                } else {
                    n
                }
            }
            // Chakra: Sabin's HP, shared by the others.
            "CHAKRA" => {
                let others = (self.heroes().filter(|&k| !self.units[k].gone).count() as i32 - 1).max(1);
                if t != i {
                    let n = self.units[i].hp / others;
                    self.six_heal(t, n);
                }
                return true;
            }
            // Level down to half.
            "DISCHORD" => {
                if hits(&g.d, &mut g.rng, &self.units[t], ab) {
                    self.units[t].lv = (self.units[t].lv / 2).max(1);
                } else {
                    self.six_miss(g, t);
                }
                return true;
            }
            // Overcast: who falls gets up as undead.
            "GAST_SMOKE" => {
                self.inflict(&g.d, t, 34);
                return true;
            }
            // The others are the whole move's (`six_once`).
            _ => return true,
        };
        if n <= 0 {
            self.six_miss(g, t);
        } else {
            self.six_harm(g, t, n.min(9999));
        }
        true
    }
    /// Whether an attack that asks for a level finds it (Lv. 3/4/5; Lv. ?
    /// Holy takes the last digit of the gil, and misses on 0).
    pub(super) fn six_level(&self, g: &Game, t: usize, ab: i32) -> bool {
        let n = match g.d.s("ability", ab, "process_prog") {
            "LEVEL_RANDOM_HOLY" => g.s.gil % 10,
            p => match p.strip_prefix("LEVEL").and_then(|n| n.parse::<i32>().ok()) {
                Some(n) => n,
                None => return true,
            },
        };
        n > 0 && self.units[t].lv.max(1) % n == 0
    }
}
