//! What FFVI's conditions do to blows, magic and turns, and how they undo one
//! another. Read from the original's code (`…ConditionFunction`,
//! `ConditionUtility`, `ActSelect…`, 2026-12-25); MECHANICS.md, "FFVI's
//! conditions". Conditions are told by their type (`condition_type`).
use super::six_time::{FREEZE_T, SLEEP_T, STOP_T};
use super::*;

const PETRIFY_T: i32 = 11;
const CONFUSE_T: i32 = 12;
const IMAGE_T: i32 = 14;
const ZOMBIE_T: i32 = 34;
const BERSERK_T: i32 = 410;
const REFLECT_T: i32 = 413;
const INVISIBLE_T: i32 = 604;
const RERAISE_T: i32 = 602;
/// The raise it brings about.
const RAISES: i32 = 290;
/// What stays on someone who falls (the rows KO's own `erase_condition_group`
/// spares: petrified, imp, zombie, Reraise …).
const KEPT: [i32; 12] = [11, 13, 15, 31, 52, 53, 59, 67, 78, 84, 99, 108];

fn has_any(d: &Data, u: &Unit, types: &[i32]) -> bool {
    u.cond.iter().any(|c| types.contains(&d.i("condition", c.0, "condition_type")))
}
/// Who can't get out of the way, and whom magic finds because no blow does.
pub(super) fn open_to_magic(d: &Data, t: &Unit) -> bool {
    has_any(d, t, &[SLEEP_T, PETRIFY_T, STOP_T, FREEZE_T, INVISIBLE_T])
}
/// No blow finds the invisible, nor those with images of themselves.
pub(super) fn no_blow_lands(d: &Data, t: &Unit) -> bool {
    has_any(d, t, &[INVISIBLE_T, IMAGE_T])
}
/// Drawn as an outline only.
pub(super) fn unseen(d: &Data, u: &Unit) -> bool {
    has_any(d, u, &[INVISIBLE_T])
}
/// The rows of `erase_condition_group` a condition names: (kind, condition).
fn undoes(d: &Data, c: i32) -> Vec<(i32, i32)> {
    let grp = d.i("condition", c, "erase_condition_group_id");
    let t = d.t("erase_condition_group");
    t.ids.iter().filter(|&&r| t.i(r, "group_id") == grp).map(|&r| (t.i(r, "type_id"), t.i(r, "erase_condition"))).collect()
}
/// The invisible: only the edge of the picture (the original's `_HollowOut`;
/// heroes, drawn from their sheets, are see-through here: estimated).
pub(super) fn outline(p: &Img) -> Img {
    let mut o = p.clone();
    let clear = |x: i32, y: i32| x < 0 || y < 0 || x >= p.w || y >= p.h || p.px[(y * p.w + x) as usize] >> 24 < 128;
    for y in 0..p.h {
        for x in 0..p.w {
            if !(clear(x - 1, y) || clear(x + 1, y) || clear(x, y - 1) || clear(x, y + 1)) {
                o.px[(y * p.w + x) as usize] = 0;
            }
        }
    }
    o
}
impl Battle {
    /// What the figure's conditions mean for it, kept at hand.
    pub(super) fn six_refresh(&mut self, d: &Data, i: usize) {
        self.units[i].still = self.stands_still(d, i);
        self.units[i].zombie = has_any(d, &self.units[i], &[ZOMBIE_T]);
        self.units[i].ghost = unseen(d, &self.units[i]);
    }
    /// A condition takes hold, unless one already there keeps it out.
    pub(super) fn six_inflict(&mut self, d: &Data, i: usize, c: i32) {
        let rows = undoes(d, c);
        let held: Vec<i32> = self.units[i].cond.iter().map(|k| k.0).collect();
        let kept_out = held.iter().any(|&k| d.cond_group(d.i("condition", k, "condition_group_id")).contains(&c) || undoes(d, k).contains(&(6, c)));
        if kept_out {
            return;
        }
        // Both go: Imp on an imp, Sap on Regen.
        let both: Vec<i32> = rows.iter().filter(|r| r.0 == 4 && held.contains(&r.1)).map(|r| r.1).collect();
        let u = &mut self.units[i];
        if !both.is_empty() {
            u.cond.retain(|k| !both.contains(&k.0));
            return self.six_refresh(d, i);
        }
        if held.contains(&c) {
            return;
        }
        u.cond.retain(|k| !rows.contains(&(3, k.0)));
        if rows.iter().any(|r| r.0 == 5) {
            u.cond.retain(|k| rows.contains(&(5, k.0)));
        }
        u.fell |= c == KO();
        u.cond.push((c, 0));
        if c == KO() || c == STONE() && u.hero.is_none() {
            u.hp = 0;
            if !u.has(KO()) {
                u.cond.push((KO(), 0));
            }
        }
        self.six_refresh(d, i);
        // A zombie has nothing left to lose (0 HP there, 1 here).
        if self.units[i].zombie && self.units[i].up() {
            self.units[i].hp = 1;
        }
    }
    /// Harm or healing, as numbers. Zombies don't fall.
    pub(super) fn six_hurt(&mut self, i: usize, n: i32) {
        let u = &mut self.units[i];
        u.hp = (u.hp - n).clamp(i32::from(u.zombie), u.mhp.max(u.hp));
        if u.hp == 0 {
            u.cond.retain(|c| KEPT.contains(&c.0));
            u.fell = true;
            u.still = false;
            u.cond.push((KO(), 0));
        }
    }
    /// Monsters that are all zombies have lost (`condition.game_over_target`).
    pub(super) fn six_dead(&mut self, g: &Game) {
        let up = self.foes_up();
        if !self.six_game || up.is_empty() || !up.iter().all(|&k| self.units[k].zombie) {
            return;
        }
        for k in up {
            let u = &mut self.units[k];
            (u.hp, u.cond, u.fell) = (0, vec![(KO(), 0)], true);
            self.six_refresh(&g.d, k);
        }
    }
    /// Whoever falls with Reraise on gets up again, once
    /// (`ReraiseConditionFunction.ExecuteReraise`).
    pub(super) fn six_reraise(&mut self, g: &mut Game) {
        if !self.six_game {
            return;
        }
        while let Some(i) = (0..self.units.len()).find(|&i| self.units[i].has(KO()) && !self.units[i].away && has_any(&g.d, &self.units[i], &[RERAISE_T])) {
            self.units[i].cond = vec![(KO(), 0)];
            self.cast(g, i, RAISES, i, None);
        }
    }
    /// A blow aimed at someone: an image may go with it, and one that lands
    /// ends sleep and confusion (`condition.until_type` 16, 8 and 9).
    pub(super) fn six_struck(&mut self, g: &mut Game, t: usize, landed: bool) {
        if !self.six_game {
            return;
        }
        for c in self.units[t].cond.iter().map(|c| c.0).collect::<Vec<_>>() {
            let ends = match g.d.i("condition", c, "until_type") {
                8 | 9 => landed,
                16 => g.rng.range(0, 99) < g.d.i("condition", c, "until_value"),
                _ => false,
            };
            if ends {
                self.six_lift(&g.d, t, c);
            }
        }
    }
    /// Magic shows the invisible again (`until_type` 19).
    pub(super) fn six_spelled(&mut self, g: &Game, t: usize, ab: i32) {
        // (songs and the like, and the spell that hides them, don't)
        if matches!(g.d.i("ability", ab, "type_id"), 603 | 636 | 638) || ab == 125 {
            return;
        }
        if let Some(c) = self.cond_like(&g.d, t, INVISIBLE_T).filter(|&c| g.d.i("condition", c, "until_type") == 19) {
            self.six_lift(&g.d, t, c);
        }
    }
    /// Whom a move reaches once those with Reflect have thrown it back: from
    /// the other side to its caster, from one's own to any of the other side.
    /// It isn't thrown back twice.
    pub(super) fn six_reflect(&self, g: &mut Game, i: usize, ab: i32, targets: Vec<usize>) -> Vec<usize> {
        if !self.six_game || g.d.i("ability", ab, "invalid_reflection") != 0 {
            return targets;
        }
        let mine = self.units[i].hero.is_some();
        targets.into_iter().filter_map(|t| {
            let u = &self.units[t];
            if !has_any(&g.d, u, &[REFLECT_T]) || unseen(&g.d, u) {
                return Some(t);
            }
            if u.hero.is_some() != mine {
                return Some(i);
            }
            let others = if mine { self.foes_open() } else { self.heroes_up() };
            (!others.is_empty()).then(|| others[g.rng.range(0, others.len() as i32 - 1) as usize])
        }).collect()
    }
    /// The turn of someone who isn't their own master: going berserk, a
    /// zombie, a confused hero. (Confused monsters have a line in their
    /// scripts for it.)
    pub(super) fn six_will(&mut self, g: &mut Game, i: usize) -> Option<Act> {
        let me = self.units[i].hero;
        let any = |g: &mut Game, l: Vec<usize>| if l.is_empty() { None } else { Some(l[g.rng.range(0, l.len() as i32 - 1) as usize]) };
        let (friends, others) = if me.is_some() { (self.heroes_up(), self.foes_open()) } else { (self.foes_open(), self.heroes_up()) };
        if self.has_type(&g.d, i, ZOMBIE_T) {
            let all = friends.into_iter().chain(others).filter(|&k| k != i).collect();
            return Some(any(g, all).map_or(Act::Nothing, Act::Attack));
        }
        if self.has_type(&g.d, i, CONFUSE_T) {
            let k = me?;
            // Any order one could give, with the sides changed over.
            // (for this one move: nobody goes on dancing, raging or casting
            // after it; the choice is made again as it is carried out)
            let kept = (self.auto.clone(), self.twin.clone(), self.danced.clone(), self.units[i].clone());
            let own = self.own_mind(g, k);
            (self.auto, self.twin, self.danced, self.units[i]) = kept;
            let swap = |g: &mut Game, t: usize| if self.units[t].hero.is_some() { any(g, others.clone()) } else { any(g, friends.clone()) }.unwrap_or(i);
            let act = match own {
                Act::Attack(t) => Act::Attack(swap(g, t)),
                Act::Cast { ab, target, level } => Act::Cast { ab, target: swap(g, target & !ALL), level },
                // (nothing to steal among friends)
                _ => Act::Attack(swap(g, others.first().copied().unwrap_or(i))),
            };
            return Some(act);
        }
        if self.has_type(&g.d, i, BERSERK_T) {
            return Some(any(g, others).map_or(Act::Nothing, Act::Attack));
        }
        None
    }
}
