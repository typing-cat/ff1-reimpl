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
    /// Into the airship standing there; the next party's turn (FFVI).
    Board,
    Swap,
    /// Out on the Veldt, for Gau (FFVI).
    Veldt,
    /// In the air: go inside the ship (FFVI), fly to an entrance or event.
    Inside,
    Fly(i32, i32),
}
const MEAT: i32 = 24;
/// Who the story asks for: from one flag of FFVI's first set to the next,
/// nobody gets on without them (the Imperial Base's guards look for Terra).
/// They are fetched aboard the airship, where the party is formed anew.
const ASKED_FOR: [(i32, i32, i32); 1] = [(216, 217, 1)];
/// The airship's deck and rooms.
const ABOARD: std::ops::RangeInclusive<i32> = 119..=124;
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
    /// The states of the story's flags so far.
    states: HashSet<u64>,
    /// How often each thing was tried: ever, and since the story moved on.
    ever: HashMap<(i32, Aim), i32>,
    lately: HashMap<(i32, Aim), i32>,
    seen: HashMap<i32, i32>,
    /// The entrances used since the story moved on, and the map before this.
    taken: HashMap<(i32, i32), i32>,
    /// Where it stood on coming in.
    came: (i32, i32),
    /// Frames spent waiting for a door to come free.
    queued: i32,
    from: i32,
    /// How often it acted on each thing looking each way.
    sides: HashMap<(i32, Aim, usize), i32>,
    goal: Option<Goal>,
    /// Frames without a finished step, and on the same order of a scene.
    still: u32,
    at: (i32, i32, i32),
    waiting: (u64, String),
    /// How often each question was answered, and the answer in mind.
    asked: HashMap<String, usize>,
    reply: Option<(String, usize)>,
    /// What it did last: whoever asks is asked again until every answer is given.
    last: Option<(i32, Aim)>,
    dull: u32,
    patience: u32,
    map: i32,
    script: String,
    acted: u32,
    /// How many goals this party has had since it took over.
    turn: u32,
    /// A tour's `via`: the goals to take, in order, and nothing else.
    pub via: Option<VecDeque<String>>,
    stuck: u32,
    /// When it last asked for the next party: that takes a moment.
    swapped: u64,
    /// The doors it has seen on each map.
    doors: HashMap<i32, HashSet<(i32, i32)>>,
    first: bool,
    caught: bool,
    /// Frames to let a landing or take-off finish.
    rest: u32,
    pick: usize,
    /// How often it stood on a piece of firm ground among moving floors.
    stood: HashMap<(i32, (i32, i32)), i32>,
    compass: Option<crate::compass::Compass>,
}
/// A thing's id; many of a map's ladders and signs share the id 0, so those
/// go by where the map has them.
fn tag(e: &crate::field::Ent) -> i32 {
    if e.id != 0 {
        return e.id;
    }
    -(1_000_000 + e.y.round() as i32 * 1000 + e.x.round() as i32)
}

impl Robot {
    pub fn new(frames: u64) -> Robot {
        let patience = std::env::var("FF1_PATIENCE").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
        let seed = std::env::var("FF1_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
        Robot { left: frames, rng: crate::rng::Rng::new(seed * 2), flags: BTreeSet::new(), states: HashSet::new(), ever: HashMap::new(), lately: HashMap::new(), seen: HashMap::new(), taken: HashMap::new(), came: (-1, -1), queued: 0, from: -1, sides: HashMap::new(), goal: None, still: 0, at: (0, 0, 0), waiting: (0, String::new()), asked: HashMap::new(), reply: None, last: None, dull: 0, patience, map: -1, script: String::new(), acted: 0, turn: 0, via: None, stuck: 0, swapped: 0, doors: HashMap::new(), first: true, caught: true, rest: 0, pick: 0, stood: HashMap::new(), compass: None }
    }
    /// A floor that comes and goes (the Cave to the Sealed Gate): each time it
    /// has changed, on to the firm ground nearest the way out that can be
    /// reached before it changes again.
    fn hop(&mut self, g: &mut Game) {
        let left = g.f.gimmicks.iter().map(|k| k.1).fold(9.0, f32::min);
        if left < 2.6 || left > 2.95 {
            return;
        }
        let home = (g.s.at.x, g.s.at.y);
        let map = g.s.at.map;
        // Where the floor may go: every tile one falls from.
        let falls: HashSet<(i32, i32)> = g.f.ents.iter().filter(|e| e.obj.kind() == 2 && g.d.s("script", e.obj.i("script_id"), "script_name") == "sc_e_0445").map(|e| (e.x.round() as i32, e.y.round() as i32)).collect();
        let outs: Vec<(i32, i32, i32)> = g.f.ents.iter().filter(|e| e.obj.kind() == 3).map(|e| (e.obj.i("map_id"), e.x.round() as i32, e.y.round() as i32)).collect();
        let Some(out) = outs.iter().copied().max_by_key(|o| (self.closer(g, o.0), -self.seen.get(&o.0).copied().unwrap_or(0))) else { return };
        let spread = |g: &mut Game, start: (i32, i32)| {
            let mut from: HashMap<(i32, i32), ((i32, i32), usize, i32)> = HashMap::from([(start, (start, 0, 0))]);
            let mut line = VecDeque::from([start]);
            while let Some(s) = line.pop_front() {
                (g.s.at.x, g.s.at.y) = s;
                for dir in 0..4 {
                    let to = match g.up_stairs(dir) {
                        Some((a, b)) => (s.0 + DX[a], s.1 + DY[b]),
                        None if matches!(g.can_step(dir), crate::field::Step::Go) => (s.0 + DX[dir], s.1 + DY[dir]),
                        None => continue,
                    };
                    let n = from[&s].2 + 1;
                    if !from.contains_key(&to) {
                        from.insert(to, (s, dir, n));
                        line.push_back(to);
                    }
                }
            }
            (g.s.at.x, g.s.at.y) = home;
            from
        };
        let now = spread(g, home);
        // The way out over the whole floor, as if none of it were missing
        // (but 18 and 19 are two neighbours that never lie there together).
        let gaps: Vec<usize> = (0..g.f.ents.len()).filter(|&i| g.f.ents[i].obj.kind() == 5 && g.f.ents[i].solid && g.f.ents[i].sheet.is_none() && !matches!(tag(&g.f.ents[i]), 18 | 19)).collect();
        gaps.iter().for_each(|&i| g.f.ents[i].solid = false);
        let far = spread(g, (out.1, out.2));
        gaps.iter().for_each(|&i| g.f.ents[i].solid = true);
        self.dull += 20;
        *self.stood.entry((map, home)).or_insert(0) += 1;
        let cost = |p: &(i32, i32)| far.get(p).map_or(999, |w| w.2) + 3 * self.stood.get(&(map, *p)).copied().unwrap_or(0);
        let Some(to) = now.iter().filter(|(p, w)| !falls.contains(p) && (w.2 as f32) * 0.28 < left - 0.2).map(|(p, w)| (cost(p), w.2, *p)).min().map(|b| b.2) else { return };
        let mut path = VecDeque::new();
        let mut p = to;
        while p != home {
            path.push_front(now[&p].1);
            p = now[&p].0;
        }
        println!("[{}]     over the floor from {home:?} to {to:?}, {} steps", g.frame, path.len());
        (self.at, self.still) = ((map, home.0, home.1), 0);
        self.goal = (!path.is_empty()).then_some(Goal { map, aim: Aim::Event(-1), path, look: None });
    }
    fn news(&mut self, g: &Game) {
        if g.s.at.map != self.map {
            // (a door counts once it has been gone through, not when a fight
            // on the way to it turned the robot elsewhere)
            if let Some((_, Aim::Exit(m, p))) = self.last.filter(|l| l.0 == self.map) {
                *self.taken.entry((m, p)).or_insert(0) += 1;
            }
            self.from = self.map;
            self.came = (g.s.at.x, g.s.at.y);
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
            // Chests (5 and up) don't move the story on, nor does a flag that
            // goes on and off: only a state never seen before.
            let state = g.s.flags.iter().filter(|f| f.0 < 5).fold(0u64, |a, f| a ^ ((f.0 as u64) << 32 | f.1 as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29).wrapping_mul(0xbf58_476d_1ce4_e5b9));
            let story = self.states.insert(state);
            println!("[{}]   flags {}", g.frame, new.join(" "));
            self.flags = g.s.flags.clone();
            if story {
                self.lately.clear();
                self.seen.clear();
                self.taken.clear();
                self.dull = 0;
            }
        }
    }
    /// What the party could walk to from here, for a tour's `reach`.
    pub fn reach(g: &mut Game) -> String {
        let mut all: Vec<_> = Self::look_round(g, &HashMap::new()).into_iter().map(|a| (a.1, format!("{:?}", a.0))).collect();
        all.sort();
        all.iter().map(|(far, what)| format!(" {what}@{far}")).collect()
    }
    /// Everywhere the party can walk from here without setting anything off,
    /// and what it could try from there: steps to it, which way to look.
    /// It walks over what it has set off since the story moved on (`known`).
    fn look_round(g: &mut Game, known: &HashMap<(i32, Aim), i32>) -> Vec<(Aim, i32, VecDeque<usize>, Option<usize>)> {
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
        let mut things: Vec<(Aim, i32, i32, Option<usize>)> = g.f.ents.iter().filter(|e| matches!(e.obj.kind(), 5 | 6 | 7 | 10 | 11 | 17) && e.obj.i("action_id") >= 2 && e.obj.i("action_id") != 9 && e.alpha_to > 0.0).map(|e| (Aim::Act(tag(e)), e.x.round() as i32, e.y.round() as i32, None)).collect();
        // Who walks a set route is met wherever it leads (the turtles).
        let people: HashMap<i32, usize> = g.f.ents.iter().enumerate().filter(|(_, e)| things.iter().any(|t| t.0 == Aim::Act(tag(e)))).map(|(i, e)| (tag(e), i)).collect();
        things.extend(g.f.routes.iter().flat_map(|r| r.0.stops()).filter_map(|(who, x, y)| Some((Aim::Act(who), x, y, Some(*people.get(&who)?)))));
        let foes: Vec<(i32, i32, i32)> = g.f.ents.iter().filter(|e| e.obj.i("action_id") == 9 && e.alpha_to > 0.0).map(|e| (tag(e), e.x.round() as i32, e.y.round() as i32)).collect();
        let mut sides = HashSet::new();
        let veldt = Self::wants_gau(g) && g.s.items.iter().any(|i| i.0 == MEAT);
        // Ways over tiles that play a scene come last: some push one back
        // (the hands of Kefka's Tower).
        let mut late: VecDeque<(Spot, i32, (Spot, usize))> = VecDeque::new();
        loop {
            if line.is_empty() {
                let Some((n, d, before)) = late.pop_front() else { break };
                if !dist.contains_key(&n) {
                    dist.insert(n, d);
                    from.insert(n, before);
                    line.push_back(n);
                }
                continue;
            }
            let Some(s) = line.pop_front() else { break };
            (g.s.at.x, g.s.at.y, g.f.men[0].layer) = s;
            let d0 = dist[&s];
            // Whom could it act on from here, looking each way?
            for (aim, x, y, walks) in &things {
                if (x - s.0).abs() + (y - s.1).abs() > 3 || (x != &s.0 && y != &s.1) {
                    continue;
                }
                let old = g.f.men[0].dir;
                let stood = walks.map(|i| {
                    let e = &mut g.f.ents[i];
                    let was = (e.x, e.y, e.mv.take());
                    (e.x, e.y) = (*x as f32, *y as f32);
                    (i, was)
                });
                for dir in 0..4 {
                    g.f.men[0].dir = dir as u8;
                    // (from each side once: some answer by where one stands)
                    if !sides.contains(&(*aim, dir)) && g.ahead().is_some_and(|i| Aim::Act(tag(&g.f.ents[i])) == *aim) {
                        sides.insert((*aim, dir));
                        aims.push((*aim, d0, way(&from, s), Some(dir)));
                        break;
                    }
                }
                g.f.men[0].dir = old;
                if let Some((i, was)) = stood {
                    let e = &mut g.f.ents[i];
                    (e.x, e.y, e.mv) = was;
                }
            }
            // Foes on the map are fought by walking into them (the opera's rats).
            for &(id, x, y) in &foes {
                if let Some(dir) = (0..4).find(|&k| (s.0 + DX[k], s.1 + DY[k]) == (x, y)).filter(|_| !done.contains(&Aim::Act(id))) {
                    done.insert(Aim::Act(id));
                    let mut p = way(&from, s);
                    p.push_back(dir);
                    aims.push((Aim::Act(id), d0 + 1, p, None));
                }
            }
            if veldt && d0 >= 5 && g.on_veldt() && done.insert(Aim::Veldt) {
                aims.push((Aim::Veldt, d0, way(&from, s), None));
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
                    if e.alpha_to <= 0.0 || !matches!(k, 2..=4 | 30) || !e.covers(x, y) || many && e.layer != s.2 {
                        continue;
                    }
                    match k {
                        2 if e.alpha_to > 0.0 && !g.s.spent.contains(&(map, e.id)) => stop = Some(Aim::Event(e.obj.i("script_id"))),
                        30 => stop = Some(Aim::Event(e.obj.i("script_id"))),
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
                    if !matches!(aim, Aim::Event(_)) || !known.contains_key(&(map, aim)) {
                        continue;
                    }
                }
                if stop.is_some() {
                    late.push_back((next, d0 + 1, (s, dir)));
                } else if !dist.contains_key(&next) {
                    dist.insert(next, d0 + 1);
                    from.insert(next, (s, dir));
                    line.push_back(next);
                }
            }
        }
        (g.s.at.x, g.s.at.y, g.f.men[0].layer) = home;
        let ship = g.s.airship.filter(|_| g.s.ride <= 1 && !g.s.airship_hidden && (g.s.airship_map == 0 || g.s.airship_map == map) && g.d.is_world(map));
        if let Some((s, d)) = ship.and_then(|(x, y)| dist.iter().find(|(s, _)| (s.0, s.1) == (x, y))) {
            aims.push((Aim::Board, *d, way(&from, *s), Some(2)));
        }
        if g.d.game == 6 && g.s.flag(3, 45) && g.s.next_slot().is_some() {
            aims.push((Aim::Swap, 0, VecDeque::new(), None));
        }
        aims
    }
    fn lacks_someone(g: &Game) -> bool {
        g.d.game == 6 && ASKED_FOR.iter().any(|w| g.s.flag(1, w.0) && !g.s.flag(1, w.1) && !g.s.party.iter().any(|c| c.cid == w.2) && g.s.reserve.iter().any(|c| c.cid == w.2))
    }
    /// Between Mobliz and the Crescent Mountain, with a place free for Gau.
    fn wants_gau(g: &Game) -> bool {
        g.d.game == 6 && g.s.flag(1, 125) && !g.s.flag(1, 126) && g.s.party.len() < 4
    }
    /// How much closer to where the story goes on that map is than this one.
    fn closer(&mut self, g: &Game, map: i32) -> i32 {
        let c = self.compass.get_or_insert_with(|| crate::compass::Compass::new(&g.d));
        // Nothing new the last times: the way on is another one.
        let known = self.seen.get(&map).copied().unwrap_or(0);
        if known > 2 && !(known < 12 && self.doors.get(&map).is_some_and(|d| d.iter().any(|d| !self.taken.contains_key(d)))) {
            return 0;
        }
        let on = |n: i32| g.s.flag(1 + (n / 256) as u8, n % 256);
        // (a side story's flag far ahead of the rest isn't where the story is)
        let top = (0..512).rev().find(|&n| on(n) && (n < 10 || (n - 10..n).filter(|&k| on(k)).count() >= 5)).unwrap_or(-1);
        match (c.far(top, map), c.far(top, g.s.at.map)) {
            (Some(a), Some(b)) => (b - a).clamp(-3, 3),
            (Some(_), None) => 1,
            _ => 0,
        }
    }
    /// In the air: picks an entrance or event of the world and sets the ship
    /// down where one can walk to it. The flight itself is skipped; whether
    /// it may land there and get there on foot is by the game's own rules.
    fn fly(&mut self, g: &mut Game) {
        let map = g.s.at.map;
        let mut to: Vec<(i32, Aim, i32, i32)> = Vec::new();
        let ways: HashMap<i32, i32> = g.f.ents.iter().filter(|e| e.obj.kind() == 3).map(|e| e.obj.i("map_id")).collect::<Vec<_>>().into_iter().map(|m| (m, self.closer(g, m))).collect();
        for e in &g.f.ents {
            let aim = match e.obj.kind() {
                2 if !g.s.spent.contains(&(map, e.id)) => Aim::Event(e.obj.i("script_id")),
                3 => Aim::Exit(e.obj.i("map_id"), e.obj.i("point_id")),
                _ => continue,
            };
            if e.alpha_to <= 0.0 {
                continue;
            }
            let seen = if let Aim::Exit(m, _) = aim { self.seen.get(&m).copied().unwrap_or(0) } else { 0 };
            let (x, y) = (e.tx(), e.ty());
            let late = self.lately.get(&(map, Aim::Fly(x, y))).copied().unwrap_or(0);
            let way = if let Aim::Exit(m, _) = aim { ways.get(&m).copied().unwrap_or(0) } else { 0 };
            to.push((late * 400 - way * 100 + seen * 40 + self.rng.range(0, 60) as i32, aim, x, y));
        }
        to.sort_by_key(|t| t.0);
        self.dull += 1;
        let inside = self.lately.get(&(map, Aim::Inside)).copied().unwrap_or(0) * 200 + 50;
        if g.six_view() && (Self::lacks_someone(g) || to.first().is_none_or(|t| t.0 > inside)) {
            *self.lately.entry((map, Aim::Inside)).or_insert(0) += 1;
            Test::press(g, pad::MENU);
            return;
        }
        let home = (g.s.at.x, g.s.at.y, g.s.ride);
        for (_, aim, x, y) in to.into_iter().take(4) {
            *self.lately.entry((map, Aim::Fly(x, y))).or_insert(0) += 1;
            let m = g.map();
            let mut near: Vec<(i32, i32, i32)> = (-7..=7).flat_map(|a: i32| (-7..=7).map(move |b: i32| (a.abs() + b.abs(), a, b))).filter_map(|(d, a, b)| m.norm(x + a, y + b).map(|(x, y)| (d, x, y))).filter(|c| g.can_land(c.1, c.2)).collect();
            near.sort_unstable();
            for (_, cx, cy) in near.into_iter().step_by(5).take(5) {
                (g.s.at.x, g.s.at.y, g.s.ride) = (cx, cy, 1);
                let there = Self::look_round(g, &HashMap::new()).iter().any(|w| w.0 == aim);
                (g.s.at.x, g.s.at.y, g.s.ride) = home;
                if there {
                    println!("[{}]     flies to {aim:?} at {x},{y}, lands at {cx},{cy}", g.frame);
                    g.put_ship(cx as f32, cy as f32);
                    Test::press(g, if g.six_view() { pad::BACK } else { pad::OK });
                    return;
                }
            }
        }
    }
    /// What a scene leads to: (the story goes on, another map, a new party).
    fn promise(&mut self, g: &Game, script: i32) -> (bool, bool, bool) {
        let name = g.d.s("script", script, "script_name").to_string();
        let c = self.compass.get_or_insert_with(|| crate::compass::Compass::new(&g.d));
        let story = c.sets(g.s.at.map, &name).any(|n| !g.s.flag(1 + (n / 256) as u8, n % 256));
        let (mut away, mut forms) = (false, false);
        let mut names = vec![name];
        let mut k = 0;
        while k < names.len().min(6) {
            if let Some(c) = crate::script::Code::load(g, &names[k], g.s.at.map) {
                for o in &c.ops {
                    away |= o.name == "ChangeMap";
                    forms |= o.s.iter().any(|s| s.starts_with("パーティ編成"));
                    for s in o.s.iter().filter(|s| s.starts_with("sc_e_")) {
                        if !names.contains(s) {
                            names.push(s.clone());
                        }
                    }
                }
            }
            k += 1;
        }
        (story, away, forms)
    }
    fn choose(&mut self, g: &mut Game) -> bool {
        if self.swapped > 0 && g.frame < self.swapped + 40 {
            return true;
        }
        let map = g.s.at.map;
        let mut aims = Self::look_round(g, &self.lately);
        if let Some(list) = &mut self.via {
            let Some(want) = list.pop_front() else {
                let near = Self::reach(g);
                println!("[{}] all done on map {map} at {},{}; in reach:{near}", g.frame, g.s.at.x, g.s.at.y);
                self.left = 1;
                return true;
            };
            let found = aims.into_iter().filter(|a| format!("{:?}", a.0) == want).min_by_key(|a| a.1);
            let Some((aim, _, path, look)) = found else {
                // (a scene may be about to open the way, or to form the parties)
                self.stuck += 1;
                if self.stuck < 900 {
                    list.push_front(want);
                    return true;
                }
                let near = Self::reach(g);
                println!("[{}] no way to {want}; in reach:{near}", g.frame);
                self.left = 1;
                return true;
            };
            self.stuck = 0;
            println!("[{}]     via {want} from {},{} on map {map}", g.frame, g.s.at.x, g.s.at.y);
            if aim == Aim::Swap {
                self.swapped = g.frame;
                Test::press(g, pad::AUTO);
            } else {
                (self.acted, self.still) = (0, 0);
                self.goal = Some(Goal { map, aim, path, look });
            }
            return true;
        }
        // (not out of the Phoenix Cave or Kefka's Tower, back to the airship)
        let out = |n: i32| g.f.ents.iter().find(|e| tag(e) == n).is_some_and(|e| matches!(g.d.s("script", e.obj.i("script_id"), "script_name"), "sc_e_0793" | "sc_e_1098" | "sc_e_1099" | "sc_e_1100"));
        let asks = |n: i32| g.d.game == 6 && g.d.s("script", n, "script_name") == "sc_e_0831";
        aims.retain(|a| !matches!(a.0, Aim::Act(n) if out(n)) && !matches!(a.0, Aim::Event(n) if asks(n)));
        self.doors.entry(map).or_default().extend(aims.iter().filter_map(|a| if let Aim::Exit(m, p) = a.0 { Some((m, p)) } else { None }));
        let leads: HashMap<Aim, (bool, bool, bool)> = aims
            .iter()
            .filter_map(|(aim, ..)| {
                let script = match *aim {
                    Aim::Event(s) => s,
                    Aim::Act(n) => g.f.ents.iter().find(|e| tag(e) == n)?.obj.i("script_id"),
                    _ => return None,
                };
                Some((*aim, self.promise(g, script)))
            })
            .collect();
        let ways: HashMap<i32, i32> = aims.iter().filter_map(|a| if let Aim::Exit(m, _) = a.0 { Some(m) } else { None }).collect::<HashSet<_>>().into_iter().map(|m| (m, self.closer(g, m))).collect();
        let count = aims.len();
        let here: Vec<i32> = g.f.ents.iter().filter(|e| e.obj.kind() == 2 && e.covers(g.s.at.x, g.s.at.y)).map(|e| e.obj.i("script_id")).collect();
        // (now and then it gives a switch up, should the way on need all)
        // (Kefka's Tower: the weights go onto the first two before the next three)
        self.turn += 1;
        let served = g.d.game == 6 && (map == 549 && g.s.flag(2, 227) || map == 565 && (g.s.flag(2, 235) || !g.s.flag(2, 230) || !g.s.flag(2, 231)));
        let long = if self.dull > 1500 { 12 } else { 80 };
        let hold = g.switch_here().is_some() && !served && self.rng.range(0, long) != 0;
        if !hold && self.turn < 30 && aims.len() > 1 {
            aims.retain(|a| a.0 != Aim::Swap);
        }
        // The door it was making for is shut off, by people passing (the
        // thieves on Zozo's stairs): it gives them a while.
        if let Some((_, door @ Aim::Exit(m, p))) = self.last.filter(|l| l.0 == map) {
            if self.queued < 400 && !self.taken.contains_key(&(m, p)) && !aims.iter().any(|a| a.0 == door) {
                self.queued += 1;
                return true;
            }
        }
        self.queued = 0;
        let lacks = Self::lacks_someone(g);
        let best = aims.into_iter().min_by_key(|(aim, d, _, look)| {
            let mut late = self.lately.get(&(map, *aim)).copied().unwrap_or(0);
            if matches!(aim, Aim::Exit(m, p) if !self.taken.contains_key(&(*m, *p))) {
                late = (late - 3).max(0);
            }
            let ever = self.ever.get(&(map, *aim)).copied().unwrap_or(0);
            let base = match *aim {
                // One it stands on mostly leads back where it came from; one
                // that played before may only lead out of town again.
                // (one that sets a floor moving is stepped on every time)
                Aim::Event(e) if matches!(g.d.s("script", e, "script_name"), "sc_e_0443" | "sc_e_0444") => return d - 200,
                Aim::Event(e) => 60 * ever.min(4) + if here.contains(&e) { 300 } else { 0 },
                // The ghost train stops with its first and third lever down
                // and the second up (`sc_e_0214`): right ones stay as they are.
                Aim::Act(n @ (14 | 10 | 6)) if g.d.game == 6 && map == 371 && match n {
                    14 => g.s.flag(1, 120),
                    10 => !g.s.flag(1, 121),
                    _ => g.s.flag(1, 122),
                } => 5000,
                // (Vector's soldiers send one back: better not meet them)
                Aim::Act(n) if ever > 0 && g.f.ents.iter().any(|e| tag(e) == n && e.obj.i("action_id") == 9) => 1500,
                Aim::Act(_) => 40 + 30 * ever.min(4),
                // Where it hasn't come in yet first; back where it just came
                // from last.
                Aim::Exit(m, p) if !self.taken.contains_key(&(m, p)) => 60 + if m != self.from { 0 } else if *d <= 4 && (g.s.at.x - self.came.0).abs() + (g.s.at.y - self.came.1).abs() <= 3 { 240 } else { 40 },
                Aim::Exit(m, p) => 80 + 40 * self.taken.get(&(m, p)).copied().unwrap_or(0) + 10 * self.seen.get(&m).copied().unwrap_or(0).min(6) + if m == self.from { 150 } else { 0 } + if *d <= 2 { 60 } else { 0 },
                Aim::Board => 60,
                // Off a floor switch only as another party: this one holds it.
                Aim::Swap if hold => return -2000,
                Aim::Swap => return 100,
                // There until he is with us.
                Aim::Veldt => return *d,
                _ => 160,
            };
            // To the one who forms the party, through the ship's rooms.
            let fetch = match *aim {
                _ if !lacks || !ABOARD.contains(&map) => 0,
                Aim::Act(_) if leads.get(aim).is_some_and(|l| l.2) => -900,
                Aim::Exit(m, _) if !ABOARD.contains(&m) => 900,
                Aim::Exit(..) => -300,
                _ => 0,
            };
            // From another side than the last times.
            let side = look.map_or(0, |l| self.sides.get(&(map, *aim, l)).copied().unwrap_or(0));
            // What moves the story on first; what leads away like an exit.
            let pull = match leads.get(aim) {
                Some((true, ..)) if late == 0 && ever < 6 => -400,
                Some((false, true, _)) if matches!(aim, Aim::Act(_)) => 60,
                _ => 0,
            } - if let Aim::Exit(m, _) = aim { 100 * ways[m] } else { 0 };
            base + fetch + pull + late * 400 + side * 60 + d
        });
        let Some((aim, d, path, look)) = best else {
            // (a timer brings what comes next, as the air force's attacks)
            if g.s.timer.as_ref().is_some_and(|t| !t.1.is_empty()) {
                return true;
            }
            let near: Vec<String> = g.f.ents.iter().filter(|e| e.id > -1000 && e.alpha_to > 0.0 && (e.x - g.s.at.x as f32).abs() + (e.y - g.s.at.y as f32).abs() <= 1.5).map(|e| format!("{} kind {} layer {} solid {}", e.id, e.obj.kind(), e.layer, e.solid)).collect();
            println!("[{}] nowhere to go on map {map} from {},{} layer {} ride {}; near: {near:?}; ways {:?}; {} things", g.frame, g.s.at.x, g.s.at.y, g.f.men[0].layer, g.s.ride, (0..4).map(|d| (matches!(g.can_step(d), crate::field::Step::Go), g.up_stairs(d))).collect::<Vec<_>>(), g.f.ents.iter().filter(|e| e.id > -1000).count());
            return false;
        };
        if aim == Aim::Swap {
            self.turn = 0;
        }
        self.last = Some((map, aim));
        *self.lately.entry((map, aim)).or_insert(0) += 1;
        *self.ever.entry((map, aim)).or_insert(0) += 1;
        if let Some(l) = look {
            *self.sides.entry((map, aim, l)).or_insert(0) += 1;
        }
        self.dull += 1;
        if std::env::var_os("FF1_TRACE").is_some() {
            println!("[{}]     {aim:?} of {count}, {d} steps from {},{},{}", g.frame, g.s.at.x, g.s.at.y, g.f.men[0].layer);
        }
        (self.still, self.acted) = (0, 0);
        if aim == Aim::Swap {
            Test::press(g, pad::AUTO);
            self.swapped = g.frame;
            return true;
        }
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
            for (k, v) in [("undying", 1), ("frail", 1), ("tunes", 0), ("feed", 1)] {
                g.probe.insert(k, v);
            }
        }
        // A picture of every STOP helps; the frames before it aren't needed.
        g.blind = self.left > 2;
        g.settings.encounters = Self::wants_gau(g) && g.screen == "walk" && g.on_veldt();
        // Dried meat, as if bought where it is sold (Mobliz).
        if Self::wants_gau(g) && g.s.flag(4, 141) && !g.s.items.iter().any(|i| i.0 == MEAT) {
            println!("[{}]     buys dried meat", g.frame);
            g.s.give(MEAT, 1);
        }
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
            // (an exit it was on its way to isn't tried yet)
            if let Some(goal) = self.goal.take().filter(|w| matches!(w.aim, Aim::Exit(..)) && g.d.game == 6 && g.s.flag(3, 47)) {
                self.lately.remove(&(goal.map, goal.aim));
            }
            // One place in a scene for three minutes of its time: it hangs.
            let now = format!("{} {} {}", g.screen, g.trace_script, g.at_op);
            if now == self.waiting.1 {
                self.waiting.0 += 1;
                // (a fight with talk in it may take longer)
                if self.waiting.0 > if g.at_op.contains("Encount") || g.at_op.contains("スタッフロール") || g.screen == "opera" { 60_000 } else { 10_800 } {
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
            // (while the mine's lights come up, OK would count as a try)
            let lights = g.d.game == 6 && g.s.flag(3, 47);
            if lights || Test::naming(g, g.frame as u64) || g.frame % 6 != 0 {
                return true;
            }
            // Asked again, it gives the next answer, later on any.
            if let Some((q, n, at)) = g.question.clone() {
                let mind = match &self.reply {
                    Some((k, a)) if *k == q => *a,
                    _ => {
                        let times = *self.asked.entry(q.clone()).and_modify(|c| *c += 1).or_insert(0);
                        // (off the Floating Continent, back aboard: no)
                        let a = if g.d.game == 6 && q.starts_with("sc_e_0567 ") { 1 } else if times < n { times } else { self.rng.range(0, n as i32 - 1) as usize };
                        println!("[{}]     answers {} of {n} at {q}", g.frame, a + 1);
                        self.reply = Some((q, a));
                        if let Some(k) = self.last.filter(|_| times + 1 < n) {
                            self.lately.remove(&k);
                            self.ever.remove(&k);
                            self.sides.retain(|s, _| (s.0, s.1) != k);
                        }
                        a
                    }
                };
                Test::press(g, if at == mind { pad::OK } else { pad::DOWN });
                return true;
            }
            self.reply = None;
            // A fight goes by itself; a nudge only if it seems to wait.
            if matches!(g.screen, "command" | "target" | "spells" | "items") && g.probe.contains_key("foe_hp") && g.frame % 900 != 0 {
                return true;
            }
            if g.screen != "formation" {
                self.pick = 0;
            }
            let k = match g.screen {
                "shop" | "menu" | "items" | "equip" | "status" | "config" | "worldmap" | "pause" | "help" | "abilities" | "spells" | "magicite" => pad::BACK,
                // Takes four, or three where the scene asks for that, then goes.
                "formation" => {
                    self.pick += 1;
                    if self.pick == 6 && crate::compass::wants_three(&g.d, g.s.at.map, &g.trace_script) {
                        self.pick = 8;
                    }
                    // (with one or two left that takes them back again: one goes)
                    if self.pick > 8 {
                        [pad::OK, pad::MENU][self.pick % 2]
                    } else {
                        [pad::OK, pad::RIGHT, pad::OK, pad::DOWN, pad::OK, pad::LEFT, pad::OK, pad::MENU][(self.pick - 1) % 8]
                    }
                }
                _ if self.rng.range(0, 9) == 0 => pad::DOWN,
                _ => pad::OK,
            };
            Test::press(g, k);
            return true;
        }
        self.waiting = (0, String::new());
        if !g.s.flag(3, 47) {
            self.caught = true;
        }
        // The lights of Narshe's mine: OK as the red one comes to the front.
        if g.d.game == 6 && g.s.flag(3, 47) {
            self.goal = None;
            // As it arrives, not as it leaves.
            let caught = g.light_caught();
            if caught && !self.caught {
                Test::press(g, pad::OK);
            }
            self.caught = caught;
            return true;
        }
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
                    } else if self.acted > 3 && self.still < 1200 && matches!(goal.aim, Aim::Act(n) if g.f.routes.iter().any(|r| r.0.stops().any(|s| s.0 == n)) && g.ahead().is_none_or(|i| tag(&g.f.ents[i]) != n)) {
                        self.acted = 4;
                    } else if self.acted > 3 {
                        self.acted = 14;
                        Test::press(g, pad::OK);
                    }
                    return true;
                }
                // There: the exit or event takes a moment to act.
                (None, None) if self.still < 60 => return true,
                _ => {}
            }
        }
        // Someone stood in the way (the thieves on Zozo's stairs): it hasn't
        // been tried yet, and while they stand there another way is chosen.
        if let Some(goal) = self.goal.take().filter(|w| w.map == at.0 && !w.path.is_empty()) {
            if let Some(n) = self.lately.get_mut(&(goal.map, goal.aim)) {
                *n -= 1;
            }
        }
        self.at = at;
        if self.dull > self.patience {
            self.stand(g, "nothing new happens");
            return false;
        }
        if g.s.ride == 3 && g.d.is_world(at.0) {
            if self.rest > 0 {
                self.rest -= 1;
            } else {
                self.rest = 400;
                self.fly(g);
            }
            return true;
        }
        // A chocobo leads nowhere the feet don't.
        if g.s.ride == 5 && g.d.is_world(at.0) {
            self.dull += 1;
            Test::press(g, pad::OK);
            return true;
        }
        if g.f.gimmicks.iter().any(|k| k.2 >= 3.0) {
            self.hop(g);
            return true;
        }
        // Something will happen if one only stays (the esper on Narshe's cliff).
        if g.s.timer.as_ref().is_some_and(|t| t.0 <= 6.0) {
            return true;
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
