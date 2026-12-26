//! Plays the story by itself: `FF1_STORY=<frames>` starts a new game and walks
//! about by the game's own rules, preferring what it hasn't tried since the
//! story last moved on. It says each flag, map and scene as it comes, so a
//! place where the story can't go on shows as one where nothing new happens.
use crate::field::{DX, DY};
use crate::game::Game;
use crate::platform as pad;
use crate::selftest::{Driver, Test};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

type Spot = (i32, i32, u8);
/// What there is to do: step on an event, go through an exit, act on someone.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Aim {
    Event(i32),
    Exit(i32, i32),
    Act(i32),
}
struct Goal {
    map: i32,
    aim: Aim,
    path: VecDeque<usize>,
    /// Which way to look, for someone to act on.
    look: Option<usize>,
}
pub struct Robot {
    left: u64,
    rng: crate::rng::Rng,
    flags: BTreeSet<(u8, i32)>,
    /// How often each thing was tried: ever, and since the story moved on.
    ever: HashMap<(i32, Aim), i32>,
    lately: HashMap<(i32, Aim), i32>,
    seen: HashMap<i32, i32>,
    goal: Option<Goal>,
    /// Frames without a finished step, and on the same order of a scene.
    still: u32,
    at: (i32, i32, i32),
    waiting: (u64, String),
    dull: u32,
    patience: u32,
    map: i32,
    script: String,
    acted: u32,
    first: bool,
}
impl Robot {
    pub fn new(frames: u64) -> Robot {
        let patience = std::env::var("FF1_PATIENCE").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
        let seed = std::env::var("FF1_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
        Robot { left: frames, rng: crate::rng::Rng::new(seed), flags: BTreeSet::new(), ever: HashMap::new(), lately: HashMap::new(), seen: HashMap::new(), goal: None, still: 0, at: (0, 0, 0), waiting: (0, String::new()), dull: 0, patience, map: -1, script: String::new(), acted: 0, first: true }
    }
    fn news(&mut self, g: &Game) {
        if g.s.at.map != self.map {
            self.map = g.s.at.map;
            *self.seen.entry(self.map).or_insert(0) += 1;
            println!("[{}] map {} ({}) at {},{}", g.frame, self.map, g.d.s("map", self.map, "map_name"), g.s.at.x, g.s.at.y);
        }
        if g.trace_script != self.script {
            self.script = g.trace_script.clone();
            println!("[{}]   scene {}", g.frame, self.script);
        }
        if g.s.flags != self.flags {
            let new: Vec<String> = g.s.flags.difference(&self.flags).map(|f| format!("+{}:{}", f.0, f.1)).chain(self.flags.difference(&g.s.flags).map(|f| format!("-{}:{}", f.0, f.1))).collect();
            // Chests (5 and up) don't move the story on.
            let story = g.s.flags.symmetric_difference(&self.flags).any(|f| f.0 < 5);
            println!("[{}]   flags {}", g.frame, new.join(" "));
            self.flags = g.s.flags.clone();
            if story {
                self.lately.clear();
                self.seen.clear();
                self.dull = 0;
            }
        }
    }
    /// Everywhere the party can walk from here without setting anything off,
    /// and what it could try from there: steps to it, which way to look.
    fn look_round(g: &mut Game) -> Vec<(Aim, i32, VecDeque<usize>, Option<usize>)> {
        let home = (g.s.at.x, g.s.at.y, g.f.men[0].layer);
        let m = g.map();
        let mut aims = Vec::new();
        let mut from: HashMap<Spot, (Spot, usize)> = HashMap::new();
        let mut dist: HashMap<Spot, i32> = HashMap::from([(home, 0)]);
        let mut done: HashSet<Aim> = HashSet::new();
        let mut line = VecDeque::from([home]);
        let way = |from: &HashMap<Spot, (Spot, usize)>, mut s: Spot| {
            let mut p = VecDeque::new();
            while let Some(&(b, d)) = from.get(&s) {
                p.push_front(d);
                s = b;
            }
            p
        };
        let many = m.walls.iter().filter(|w| !w.is_empty()).count() > 1;
        let map = g.s.at.map;
        let things: Vec<(Aim, i32, i32, bool)> = g.f.ents.iter().filter(|e| matches!(e.obj.kind(), 5 | 6 | 7 | 10 | 11 | 17) && e.obj.i("action_id") >= 2 && e.alpha_to > 0.0).map(|e| (Aim::Act(e.id), e.x.round() as i32, e.y.round() as i32, e.solid)).collect();
        while let Some(s) = line.pop_front() {
            (g.s.at.x, g.s.at.y, g.f.men[0].layer) = s;
            let d0 = dist[&s];
            // Whom could it act on from here, looking each way?
            for (aim, x, y, _) in &things {
                if done.contains(aim) || (x - s.0).abs() + (y - s.1).abs() > 3 || (x != &s.0 && y != &s.1) {
                    continue;
                }
                let old = g.f.men[0].dir;
                for dir in 0..4 {
                    g.f.men[0].dir = dir as u8;
                    if g.ahead().is_some_and(|i| Aim::Act(g.f.ents[i].id) == *aim) {
                        done.insert(*aim);
                        aims.push((*aim, d0, way(&from, s), Some(dir)));
                        break;
                    }
                }
                g.f.men[0].dir = old;
            }
            for dir in 0..4 {
                let to = match g.up_stairs(dir) {
                    Some((a, b)) => (s.0 + DX[a], s.1 + DY[b]),
                    None if matches!(g.can_step(dir), crate::field::Step::Go) => (s.0 + DX[dir], s.1 + DY[dir]),
                    None => continue,
                };
                let Some((x, y)) = m.norm(to.0, to.1) else { continue };
                let mut layer = s.2;
                let mut stop = None;
                for e in &g.f.ents {
                    let k = e.obj.kind();
                    if e.alpha_to <= 0.0 || !matches!(k, 2..=4) || !e.covers(x, y) || many && e.layer != s.2 {
                        continue;
                    }
                    match k {
                        2 if e.alpha_to > 0.0 && !g.s.spent.contains(&(map, e.id)) => stop = Some(Aim::Event(e.obj.i("script_id"))),
                        3 if stop.is_none() => stop = Some(Aim::Exit(e.obj.i("map_id"), e.obj.i("point_id"))),
                        4 => layer = e.obj.i("layer").clamp(0, 2) as u8,
                        _ => {}
                    }
                }
                let next = (x, y, layer);
                if let Some(aim) = stop {
                    if done.insert(aim) {
                        let mut p = way(&from, s);
                        p.push_back(dir);
                        aims.push((aim, d0 + 1, p, None));
                    }
                    continue;
                }
                if !dist.contains_key(&next) {
                    dist.insert(next, d0 + 1);
                    from.insert(next, (s, dir));
                    line.push_back(next);
                }
            }
        }
        (g.s.at.x, g.s.at.y, g.f.men[0].layer) = home;
        aims
    }
    fn choose(&mut self, g: &mut Game) -> bool {
        let map = g.s.at.map;
        let aims = Self::look_round(g);
        let count = aims.len();
        let best = aims.into_iter().min_by_key(|(aim, d, _, _)| {
            let late = self.lately.get(&(map, *aim)).copied().unwrap_or(0);
            let ever = self.ever.get(&(map, *aim)).copied().unwrap_or(0);
            let base = match *aim {
                Aim::Event(_) => 0,
                Aim::Act(_) => 40 + 30 * ever.min(4),
                Aim::Exit(m, _) => 80 + 40 * self.seen.get(&m).copied().unwrap_or(0),
            };
            base + late * 400 + d
        });
        let Some((aim, d, path, look)) = best else {
            println!("[{}] nowhere to go on map {map} from {},{} layer {}", g.frame, g.s.at.x, g.s.at.y, g.f.men[0].layer);
            return false;
        };
        *self.lately.entry((map, aim)).or_insert(0) += 1;
        *self.ever.entry((map, aim)).or_insert(0) += 1;
        self.dull += 1;
        if std::env::var_os("FF1_TRACE").is_some() {
            println!("[{}]     {aim:?} of {count}, {d} steps", g.frame);
        }
        (self.still, self.acted) = (0, 0);
        self.goal = Some(Goal { map, aim, path, look });
        true
    }
    fn stand(&self, g: &Game, why: &str) {
        println!("[{}] STOPPED: {why}; map {} at {},{} layer {}, screen {}, scene {} {}; party {:?}; {} flags", g.frame, g.s.at.map, g.s.at.x, g.s.at.y, g.f.men.first().map_or(0, |m| m.layer), g.screen, g.trace_script, g.at_op, g.s.party.iter().map(|c| c.cid).collect::<Vec<_>>(), self.flags.len());
    }
}
impl Driver for Robot {
    fn no_saves(&self) -> bool {
        true
    }
    fn frame(&mut self, g: &mut Game) -> bool {
        (g.p.hit, g.p.held) = (0, 0);
        if self.first {
            self.first = false;
            for (k, v) in [("undying", 1), ("frail", 1), ("tunes", 0)] {
                g.probe.insert(k, v);
            }
        }
        // A picture of every STOP helps; the frames before it aren't needed.
        g.blind = self.left > 2;
        g.settings.encounters = false;
        g.auto_battle = true;       // each fight's end turns it off
        self.news(g);
        self.left -= 1;
        if g.frame % 3000 == 0 && std::env::var_os("FF1_TRACE").is_some() {
            println!("[{}]     . {} event {} at {},{} still {} {} {} foes {:?}", g.frame, g.screen, g.f.event, g.s.at.x, g.s.at.y, self.still, g.trace_script, g.at_op, g.probe.get("foe_hp"));
        }
        if self.left == 0 {
            self.stand(g, "out of time");
            return false;
        }
        // A chest's message opens on the walking screen itself.
        if g.screen != "walk" || g.f.event {
            self.goal = None;
            // One place in a scene for three minutes of its time: it hangs.
            let now = format!("{} {} {}", g.screen, g.trace_script, g.at_op);
            if now == self.waiting.1 {
                self.waiting.0 += 1;
                // (a fight with talk in it may take longer)
                if self.waiting.0 > if g.at_op.contains("Encount") { 60_000 } else { 10_800 } {
                    self.stand(g, "this scene doesn't go on");
                    return false;
                }
            } else {
                self.waiting = (0, now);
            }
            if g.screen == "title" && self.left % 600 == 0 {
                self.stand(g, "back at the title");
                return false;
            }
            if Test::naming(g, g.frame as u64) || g.frame % 6 != 0 {
                return true;
            }
            // A fight goes by itself; a nudge only if it seems to wait.
            if matches!(g.screen, "command" | "target" | "spells" | "items") && g.probe.contains_key("foe_hp") && g.frame % 900 != 0 {
                return true;
            }
            let k = match g.screen {
                "shop" | "menu" | "items" | "equip" | "status" | "config" | "worldmap" | "pause" | "help" | "abilities" | "spells" | "magicite" => pad::BACK,
                "formation" if g.frame % 12 == 0 => pad::MENU,
                _ if self.rng.range(0, 9) == 0 => pad::DOWN,
                _ => pad::OK,
            };
            Test::press(g, k);
            return true;
        }
        self.waiting = (0, String::new());
        if g.f.men[0].mv.is_some() || g.jump.is_some() {
            return true;
        }
        let at = (g.s.at.map, g.s.at.x, g.s.at.y);
        if let Some(goal) = self.goal.as_mut().filter(|w| w.map == at.0) {
            if at != self.at {
                // A scene or a push moved the party: the way there is void.
                if (at.1 - self.at.1).abs() > 1 || (at.2 - self.at.2).abs() > 1 {
                    goal.path.clear();
                    goal.look = None;
                } else if self.still > 0 {
                    goal.path.pop_front();
                }
                (self.at, self.still) = (at, 0);
            }
            self.still += 1;
            match (goal.path.front(), goal.look) {
                (Some(&dir), _) if self.still < 90 => {
                    g.p.held |= [pad::UP, pad::RIGHT, pad::DOWN, pad::LEFT][dir];
                    return true;
                }
                (None, Some(dir)) if self.acted < 14 => {
                    self.acted += 1;
                    if g.f.men[0].dir as usize != dir {
                        (g.f.men[0].dir, g.s.at.dir) = (dir as u8, dir as u8);
                    } else if self.acted > 3 {
                        self.acted = 14;
                        Test::press(g, pad::OK);
                    }
                    return true;
                }
                _ => {}
            }
        }
        self.goal = None;
        self.at = at;
        // A chocobo leads nowhere the feet don't.
        if g.s.ride == 5 && g.d.is_world(at.0) {
            self.dull += 1;
            Test::press(g, pad::OK);
            return true;
        }
        if self.dull > self.patience {
            self.stand(g, "nothing new happens");
            return false;
        }
        if !self.choose(g) {
            self.dull += 20;
            if self.dull > self.patience {
                self.stand(g, "no way on");
                return false;
            }
        }
        true
    }
}
