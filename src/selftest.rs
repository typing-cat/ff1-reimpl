//! `--screenshot` and `--self-test`: the game plays itself and reports.
use crate::game::Game;
use crate::platform as pad;
use std::path::{Path, PathBuf};

pub trait Driver {
    /// Called after every frame; false ends the program.
    fn frame(&mut self, g: &mut Game) -> bool;
    fn no_saves(&self) -> bool {
        false
    }
}

pub fn save_png(path: &Path, px: &[u32], w: u32, h: u32) -> Result<(), String> {
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    let mut wr = e.write_header().map_err(|e| e.to_string())?;
    let data: Vec<u8> = px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    wr.write_image_data(&data).map_err(|e| e.to_string())
}

pub struct Shot {
    pub path: PathBuf,
    pub frames: u64,
}
impl Driver for Shot {
    fn frame(&mut self, g: &mut Game) -> bool {
        self.frames += 1;
        if self.frames < 120 {
            return true;
        }
        match save_png(&self.path, &g.hi.px, g.hi.w as u32, g.hi.h as u32) {
            Ok(()) => println!("saved {}", self.path.display()),
            Err(e) => eprintln!("could not save {}: {e}", self.path.display()),
        }
        false
    }
    fn no_saves(&self) -> bool {
        true
    }
}

#[derive(Default)]
struct Step {
    passed: bool,
    detail: String,
}
pub struct Test {
    pub path: PathBuf,
    n: u64,
    start: Option<(i32, i32, i32)>,
    walk_frames: u64,
    moved: Step,
    act: Step,
    hud: Step,
    foe_hp: Option<i32>,
    battles: i32,
    menu_open: u64,
    ok_presses: u32,
    shots: u32,
}
impl Test {
    pub fn new(path: PathBuf) -> Test {
        Test { path, n: 0, start: None, walk_frames: 0, moved: Step::default(), act: Step::default(), hud: Step::default(), foe_hp: None, battles: 0, menu_open: 0, ok_presses: 0, shots: 0 }
    }
    fn write(&self) {
        let step = |n: &str, s: &Step| serde_json::json!({"step": n, "passed": s.passed, "detail": s.detail});
        let v = serde_json::json!({"version": 1, "steps": [step("move", &self.moved), step("act", &self.act), step("hud", &self.hud)]});
        if let Some(d) = self.path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&self.path, serde_json::to_string_pretty(&v).unwrap());
        println!("{}", serde_json::to_string(&v).unwrap());
    }
    pub fn press(g: &mut Game, b: u32) {
        g.p.hit |= b;
        g.p.held |= b;
    }
    /// Through the naming screens: a suggested name for everyone, then
    /// "Done". True while on one of them.
    pub fn naming(g: &mut Game, n: u64) -> bool {
        match g.screen {
            // FFII and FFIII's naming: a suggested name, Done, and OK for
            // the note that asks for the names still missing.
            "party" if !g.probe.contains_key("party_next") => {
                match n % 36 {
                    0 => Self::press(g, pad::AUTO),
                    12 => Self::press(g, pad::MENU),
                    24 => Self::press(g, pad::OK),
                    _ => {}
                }
                true
            }
            "party" => {
                if n % 12 == 0 {
                    let at = g.probe.get("party_sel").copied().unwrap_or(0);
                    match g.probe.get("party_next").copied().unwrap_or(-1) {
                        -1 if at == 8 => Self::press(g, pad::OK),
                        -1 => Self::press(g, pad::MENU),
                        to if to == at => Self::press(g, pad::AUTO),
                        to if to / 4 != at / 4 || at % 2 == 1 => Self::press(g, pad::DOWN),
                        _ => Self::press(g, pad::RIGHT),
                    }
                }
                true
            }
            "confirm" => {
                if n % 12 == 0 {
                    Self::press(g, if g.probe.get("yes") == Some(&1) { pad::OK } else { pad::LEFT });
                }
                true
            }
            "name" => {
                // Done, with the name offered (FFVI names heroes in its story).
                if n % 6 == 0 {
                    Self::press(g, if g.d.game == 6 { pad::MENU } else { pad::BACK });
                }
                true
            }
            _ => false,
        }
    }
}
impl Driver for Test {
    fn no_saves(&self) -> bool {
        true
    }
    fn frame(&mut self, g: &mut Game) -> bool {
        self.n += 1;
        g.p.held = 0;
        g.p.hit = 0;
        let screen = g.screen;
        if std::env::var_os("FF1_TEST_LOG").is_some() && self.n < 3000 {
            eprintln!("{} {} {:?}", self.n, screen, g.probe.get("party_sel"));
        }
        if let Some(dir) = std::env::var_os("FF1_TEST_SHOTS") {
            if self.n % 1000 == 0 {
                let _ = save_png(&Path::new(&dir).join(format!("t{:05}.png", self.n)), &g.hi.px, g.hi.w as u32, g.hi.h as u32);
            }
        }
        if self.n > 40_000 {
            for s in [&mut self.moved, &mut self.act, &mut self.hud] {
                if !s.passed && s.detail.is_empty() {
                    s.detail = format!("did not get this far within 40000 frames (last screen: {screen})");
                }
            }
            self.write();
            return false;
        }
        if Self::naming(g, self.n) {
            return true;
        }
        match screen {
            "title" if self.n % 30 == 0 => Self::press(g, pad::OK),
            "battle" => {
                // For looking at a fight frame by frame: FF1_SHOTS=<folder>.
                if let Some(dir) = std::env::var_os("FF1_SHOTS") {
                    self.shots += 1;
                    if self.shots % 4 == 0 && self.shots < 2400 {
                        let f = Path::new(&dir).join(format!("b{:04}.png", self.shots));
                        let _ = save_png(&f, &g.hi.px, g.hi.w as u32, g.hi.h as u32);
                    }
                }
                if let Some(hp) = g.probe.get("foe_hp").copied() {
                    let first = *self.foe_hp.get_or_insert(hp);
                    if hp < first && !self.act.passed {
                        self.act = Step { passed: true, detail: format!("attacked in battle {}: the enemies' total HP went from {first} to {hp}", self.battles + 1) };
                    }
                }
                if self.n % 10 == 0 {
                    Self::press(g, pad::OK);
                }
            }
            "walk" => {
                if self.foe_hp.is_some() {
                    self.foe_hp = None;
                    self.battles += 1;
                }
                let at = (g.s.at.map, g.s.at.x, g.s.at.y);
                let start = *self.start.get_or_insert(at);
                self.walk_frames += 1;
                if !self.moved.passed && at != start && self.walk_frames > 2 {
                    self.moved = Step { passed: true, detail: format!("holding a direction moved the party from {},{} to {},{} on map {}", start.1, start.2, at.1, at.2, at.0) };
                }
                // A scene's own battle (FFII's Black Knights) may come before
                // any walking: walk until the party has moved all the same.
                if self.act.passed && (self.moved.passed || self.walk_frames > 3000) {
                    if self.menu_open == 0 {
                        Self::press(g, pad::MENU);
                        self.menu_open = self.n;
                    }
                } else {
                    // Back and forth over the plain until monsters come.
                    // First a few steps south, away from the town gate, then side to side.
                    // Where south leads nowhere (FFVI's Narshe sends the
                    // party back up), north instead, until it has moved.
                    let d = if self.walk_frames < 80 {
                        pad::DOWN
                    } else if !self.moved.passed || self.walk_frames < 400 && start.2 > at.2 {
                        pad::UP
                    } else if ((self.walk_frames - 80) / 90) % 2 == 0 {
                        pad::RIGHT
                    } else {
                        pad::LEFT
                    };
                    g.p.held |= d;
                    // Monsters leave a chocobo alone (FFV starts on Boko): get off.
                    if g.s.ride == 5 && self.moved.passed && self.walk_frames % 60 == 0 {
                        g.p.held &= !d;
                        Self::press(g, pad::OK);
                    }
                    if self.walk_frames > 20_000 {
                        self.act.detail = "no battle started while walking".into();
                        self.write();
                        return false;
                    }
                }
            }
            "menu" if self.menu_open > 0 && self.n > self.menu_open + 5 => {
                // What the menu shows must be the party's real numbers.
                let mut bad = Vec::new();
                for (k, c) in g.s.party.iter().enumerate() {
                    let shown = g.shown.iter().find(|s| s.0 == format!("hp{k}")).map(|s| s.1);
                    if shown != Some(c.hp) {
                        bad.push(format!("{} HP shown {:?} but is {}", c.name, shown, c.hp));
                    }
                }
                let gil = g.shown.iter().find(|s| s.0 == "gil").map(|s| s.1);
                if gil != Some(g.s.gil) {
                    bad.push(format!("gil shown {:?} but is {}", gil, g.s.gil));
                }
                self.hud = if bad.is_empty() {
                    Step { passed: true, detail: format!("menu shows {} party members with HP {} and {} gil, matching the game state", g.s.party.len(), g.s.party.iter().map(|c| format!("{}/{}", c.hp, c.mhp)).collect::<Vec<_>>().join(", "), g.s.gil) }
                } else {
                    Step { passed: false, detail: bad.join("; ") }
                };
                self.write();
                return false;
            }
            "menu" | "title" | "party" | "confirm" | "name" => {}
            _ => {
                // Story scenes: keep reading.
                if self.n % 15 == 0 {
                    self.ok_presses += 1;
                    Self::press(g, pad::OK);
                }
            }
        }
        true
    }
}

/// Plays back a list of button presses and saves pictures along the way, to
/// look at screens without a window: `FF1_TOUR=<file>`, one order per line.
pub struct Tour {
    /// The story robot, once `story` has handed over to it.
    robot: Option<crate::robot::Robot>,
    orders: std::collections::VecDeque<Vec<String>>,
    wait: u64,
    hold: (u32, u64),
    /// Says where the party stands, in dots, on every frame while holding.
    trace: bool,
    left: u64,
}
impl Tour {
    pub fn new(text: &str) -> Tour {
        let orders = text.lines().map(|l| l.split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|v| !v.is_empty()).collect();
        Tour { robot: None, orders, wait: 0, hold: (0, 0), trace: false, left: 30_000 }
    }
    fn button(n: &str) -> u32 {
        match n {
            "up" => pad::UP,
            "down" => pad::DOWN,
            "left" => pad::LEFT,
            "right" => pad::RIGHT,
            "ok" => pad::OK,
            "back" => pad::BACK,
            "menu" => pad::MENU,
            "x" => pad::AUTO,
            "map" => pad::MAP,
            "lt" => pad::PGUP,
            "rt" => pad::PGDN,
            "pause" => pad::PAUSE,
            "mini" => pad::MINI,
            _ => 0,
        }
    }
}
impl Driver for Tour {
    fn no_saves(&self) -> bool {
        true
    }
    fn frame(&mut self, g: &mut Game) -> bool {
        if let Some(r) = &mut self.robot {
            return r.frame(g);
        }
        (g.p.hit, g.p.held) = (0, 0);
        if crate::trace::on() {
            let map = g.f.map.as_ref().map_or(0, |m| m.id);
            crate::trace::frame(g.frame, g.time, g.screen, map, &g.trace_script, &g.trace_msg, g.f.fade, g.f.wash);
        }
        self.left -= 1;
        if self.left == 0 {
            eprintln!("tour: out of time on screen {} at {:?}", g.screen, self.orders.front());
            return false;
        }
        if self.hold.1 > 0 {
            self.hold.1 -= 1;
            g.p.held = self.hold.0;
            if self.trace {
                let m = &g.f.men[0];
                println!("{:.3} {:.3} {:.3}", m.x * 16.0, m.y * 16.0, m.t);
            }
            return true;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return true;
        }
        let Some(o) = self.orders.pop_front() else { return false };
        // The robot takes these goals one after another, as `reach` names them:
        // `via Event(822) / Swap / Exit(499, 3)`.
        if o[0] == "via" {
            let mut robot = crate::robot::Robot::new(200_000);
            robot.via = Some(o[1..].join(" ").split(" / ").map(|s| s.trim().to_string()).collect());
            self.robot = Some(robot);
            return true;
        }
        if o[0] == "story" {
            self.robot = Some(crate::robot::Robot::new(o.get(1).and_then(|v| v.parse().ok()).unwrap_or(1_000_000)));
            return true;
        }
        let a = |k: usize| o.get(k).map_or("", |s| s.as_str());
        let n = |k: usize| a(k).parse::<i32>().unwrap_or(0);
        match a(0) {
            "wait" => self.wait = n(1) as u64,
            // A frame-by-frame record of what is drawn, laid out like the
            // original's anim logs (tools/compare.py reads both): `log FILE`
            // starts it, `log off` ends it.
            "log" if a(1) == "off" => crate::trace::stop(),
            "log" => crate::trace::start(&o[1..].join(" ")),
            "shot" => {
                let _ = save_png(Path::new(&o[1..].join(" ")), &g.hi.px, g.hi.w as u32, g.hi.h as u32);
            }
            // Two directions can be held at once: `hold up+right 60`.
            "trace" => (self.trace, self.hold) = (true, (a(1).split('+').map(Self::button).sum(), n(2) as u64)),
            "set" => {
                match a(1) {
                    "fast" => g.settings.fast = n(2) != 0,
                    "bgm" => g.settings.bgm = n(2),
                    "se" => g.settings.se = n(2),
                    _ => g.settings.run = n(2) != 0,
                }
                g.volumes();
            }
            "hold" => self.hold = (a(1).split('+').map(Self::button).sum(), n(2) as u64),
            // Everything the party can walk to from where it stands.
            "reach" => println!("reach{}", crate::robot::Robot::reach(g)),
            "where" => println!("at {},{} facing {} on map {}, ride {}, armor {}, layer {}, step {}, ship {:?} kind {} on {} hidden {}", g.s.at.x, g.s.at.y, g.s.at.dir, g.s.at.map, g.s.ride, g.s.armor, g.s.at.layer, g.s.steps, g.s.airship, g.s.airship_kind, g.s.airship_map, g.s.airship_hidden),
            // What stands on the map: number, picture, cell, layer, clearness.
            "ents" => {
                println!("camera {:?}", g.f.cam);
                if let Some(e) = g.ahead().map(|i| &g.f.ents[i]) {
                    println!("ahead {} kind {} sign {} {} {} map {}", e.id, e.obj.kind(), e.obj.i("interactive_icon_type"), e.obj.i("interactive_icon_h_offset"), e.obj.i("interactive_icon_v_offset"), g.s.at.map);
                }
                for e in g.f.ents.iter().chain(&g.f.men) {
                    println!("ent {} asset {} kind {} at {},{} layer {} alpha {} over {} sheet {} anim {:?}", e.id, e.obj.i("asset_id"), e.obj.kind(), e.x, e.y, e.layer, e.alpha, e.over, e.sheet.is_some(), e.anim);
                }
            }
            "ride" => g.s.ride = n(1),
            // The airship (its number in the original's table) stands there.
            "ship" => (g.s.airship_kind, g.s.airship_map, g.s.airship, g.s.airship_hidden) = (n(1) as _, n(2), Some((n(3), n(4))), false),
            // The airship turns towards a thing on the world map.
            "steer" => {
                if let Some(e) = g.f.ents.iter().find(|e| e.id == n(1)) {
                    g.f.fly.heading = (g.s.at.x as f32 - e.x).atan2(g.s.at.y as f32 - e.y).to_degrees().rem_euclid(360.0);
                }
            }
            // The story's flags up to there, one after another.
            "upto" => (0..=n(1)).for_each(|k| {
                g.s.flags.insert((1 + (k / 256) as u8, k % 256));
            }),
            // FFVI's Magitek armour (0 none), and someone joining the party
            // by character number, to try a fight with them.
            "armor" => g.s.armor = n(1),
            // Only the leader fights on (the others wait in reserve).
            "solo" => {
                let rest: Vec<_> = g.s.party.drain(1..).collect();
                g.s.reserve.extend(rest);
            }
            // FFVI: forms N parties (the screens are then answered by the tour).
            "parties" => {
                g.probe.insert("go_parties", n(1));
            }
            // slot N CID ...: FFVI's parties 1 to 3.
            "slot" => {
                let k = n(1).max(1) as usize;
                let cids: Vec<i32> = o[2..].iter().filter_map(|w| w.parse().ok()).collect();
                for &c in &cids {
                    g.s.join(&g.d, c);
                }
                while g.s.slots.len() < k {
                    g.s.slots.push((vec![], None));
                }
                g.s.slots[k - 1].0 = cids.clone();
                if k == 1 {
                    g.s.slot = 1;
                }
                let first = g.s.slots[0].0.clone();
                if !first.is_empty() {
                    g.s.take_party(&g.d, &first);
                    g.rebuild_men();
                }
            }
            "slots" => println!("slot {} of {:?}", g.s.slot, g.s.slots.iter().map(|s| (s.0.clone(), s.1.map(|p| (p.map, p.x, p.y)))).collect::<Vec<_>>()),
            // The party made hard to fell, to watch a fight's scripts play out.
            "strong" => {
                for c in &mut g.s.party {
                    (c.mhp, c.hp, c.vit) = (9999, 9999, 200);
                }
            }
            // Puts the foes at N HP at most, once.
            "foehp" => {
                g.probe.insert("set_foe_hp", n(1));
            }
            // Every blow fells a monster from now on, to get on with a scene.
            "frail" => {
                g.probe.insert("frail", 1);
            }
            // The party can't be worn down; the fight goes by itself.
            // How the fights to come open (FFVI: 1 to 5; 0 by the dice).
            "opening" => {
                g.probe.insert("opening", n(1));
            }
            "undying" => {
                g.probe.insert("undying", n(1).max(1));
            }
            // Scenes don't wait for a moment of the tune.
            "notunes" => {
                g.probe.insert("tunes", 0);
            }
            // Saves in the test's own folder, as a door does.
            "autosave" if g.dirs.saves.starts_with(std::env::temp_dir()) => {
                crate::save::write(&g.dirs.saves.clone(), 0, &g.s);
            }
            "fell" => {
                g.probe.insert("fell", n(1));
            }
            "auto" => g.auto_battle = n(1) != 0,
            // FFVI: owns magicite N and gives it to the leader.
            "esper" => {
                g.s.espers.insert(n(1));
                if let Some(c) = g.s.party.first_mut() {
                    c.esper = n(1);
                }
            }
            // FFVI: the leader wears relic N (armor id) in the first relic
            // place; learns ability N; monster N counts as beaten (Rage).
            // The first member holds this weapon (its row), in hand 0 or 1.
            "wield" => {
                let t = g.d.t("content");
                let id = t.ids.iter().copied().find(|&i| t.i(i, "type_id") == 2 && t.i(i, "type_value") == n(1)).unwrap_or(0);
                if let Some(c) = g.s.party.first_mut() {
                    c.gear[if a(2) == "1" { 1 } else { 0 }] = id;
                }
            }
            "relic" => {
                let t = g.d.t("content");
                let id = t.ids.iter().copied().find(|&i| t.i(i, "type_id") == 3 && t.i(i, "type_value") == n(1)).unwrap_or(0);
                if let Some(c) = g.s.party.first_mut() {
                    c.gear[4] = id;
                }
            }
            "learn" => {
                let who = if a(2).is_empty() { 0 } else { n(2) as usize };
                if let Some(c) = g.s.party.get_mut(who) {
                    c.known.push(n(1));
                }
            }
            "beaten" => *g.s.kills.entry(n(1)).or_insert(0) += 1,
            // FFV: job N is open; member W takes job N; gains N ABP; sets
            // ability (content) N in its next free place.
            "openjob" => {
                g.s.jobs.insert(n(1));
            }
            "job" => {
                let w = if a(2).is_empty() { 0 } else { n(2) as usize };
                g.s.jobs.insert(n(1));
                g.change_job(w, n(1));
                let c = &g.s.party[w];
                let can: Vec<i32> = c.known.iter().copied().filter(|&a| crate::jobs::can_cast(&g.d, c, a)).collect();
                println!("tour: {} is job {} with commands {:?}, can cast {can:?}", c.name, c.job, c.five_commands(&g.d));
            }
            "abp" => {
                let d = &g.d;
                for c in g.s.party.iter_mut() {
                    let got = c.gain_abp(d, n(1));
                    println!("tour: {} job {} abp {} learned {got:?}", c.name, c.job, c.job_abp(c.job));
                }
            }
            "setab" => {
                let w = if a(2).is_empty() { 0 } else { n(2) as usize };
                if let Some(c) = g.s.party.get_mut(w) {
                    c.set.push(n(1));
                    println!("tour: commands now {:?}", c.five_commands(&g.d));
                }
            }
            // Someone leaves the party for now.
            "leave" => {
                let c = n(1);
                g.s.leave(c);
            }
            "join" => {
                let (s, d) = (&mut g.s, &g.d);
                s.join(d, n(1));
            }
            // Marks a step of the story as done (a scenario flag).
            "story" => {
                g.s.flags.insert((1, n(1)));
            }
            // Presses confirm now and then until a screen comes up.
            "until" => {
                if g.screen != a(1) {
                    // Naming goes the self-test's way: suggested names, Done.
                    if a(2) != "quiet" && !Test::naming(g, g.frame as u64) && self.left % 15 == 0 {
                        // Out of a shop, and with the first hero as the party.
                        let k = match g.screen {
                            "shop" => pad::BACK,
                            "formation" if g.frame % 2 == 0 => pad::MENU,
                            _ => pad::OK,
                        };
                        Test::press(g, k);
                    }
                    // `until walk 3600`: gives up after so many frames.
                    if n(2) == 1 {
                        println!("tour: TIMED OUT waiting for {} on screen {} at {}", a(1), g.screen, g.at_op);
                    } else if n(2) > 1 {
                        self.orders.push_front(vec!["until".into(), a(1).into(), (n(2) - 1).to_string()]);
                    } else {
                        self.orders.push_front(o);
                    }
                }
            }
            "pad" => g.p.pad_used = true,
            // Drawing time of the last second.
            "work" => {
                let l = &g.work[g.work.len().saturating_sub(60)..];
                let top = l.iter().copied().fold(0.0, f32::max);
                println!("{}: {:.2} ms on average, {top:.2} at most", a(1), l.iter().sum::<f32>() / l.len().max(1) as f32);
            }
            "gil" => g.s.gil = n(1),
            "give" | "item" => {
                g.s.give(n(1), n(2));
            }
            "flag" => {
                g.probe.insert(if a(1) == "shop" { "go_shop" } else if a(1) == "fight" { "go_fight" } else if a(1) == "boss" { "go_boss" } else { "go_map" }, n(2) * 1000 + n(3));
            }
            // Plays a scene: `scene MAP ENTRANCE AIR SCRIPT` (AIR 1: seen from the air).
            "scene" => g.jump = Some((n(1), n(2), n(3) == 1, a(4).to_string())),
            // The same on the map the party stands on: `script NAME`.
            "script" => g.jump = Some((0, 0, false, a(1).to_string())),
            // Who is in the party, and at which level: `party 2:7 1:5`
            // (character_status ids), as the original's driver does it.
            "party" => {
                let want: Vec<(i32, i32)> = o[1..].iter().map(|w| w.split_once(':').map_or((w.parse().unwrap_or(0), 0), |(c, l)| (c.parse().unwrap_or(0), l.parse().unwrap_or(0)))).collect();
                let cids: Vec<i32> = want.iter().map(|w| w.0).collect();
                g.s.take_party(&g.d, &cids);
                for (c, w) in g.s.party.iter_mut().zip(&want) {
                    c.raise_to(&g.d, w.1, &mut g.rng);
                    println!("party {} {} lv{} hp{} mp{}", c.cid, c.name, c.lv, c.mhp, c.mmp);
                }
            }
            // Puts a thing in one of a member's places: `wear CID CONTENT PLACE`.
            "wear" => {
                let (thing, place) = (n(2), n(3) as usize);
                if let Some(c) = g.s.party.iter_mut().find(|c| c.cid == n(1)) {
                    if place < c.gear.len() {
                        c.gear[place] = thing;
                    }
                }
            }
            "goto" => {
                g.probe.insert("go_map", n(1) * 1000 + n(2));
            }
            "battle" => {
                g.probe.insert("go_fight", n(1) * 1000 + n(2));
            }
            // Stands on a cell of a map: `gotocell MAP X Y [DIR]`.
            "gotocell" => {
                let mut s = g.s.clone();
                (s.at.map, s.at.x, s.at.y, s.at.dir) = (n(1), n(2), n(3), if a(4).is_empty() { s.at.dir } else { crate::field::dir_of_bits(n(4)) });
                s.events.clear();
                g.loading = Some(Box::new(s));
            }
            // Terra knows Trance and has N points for it: `trance N`.
            "trance" => (g.s.trance, g.s.trance_ap) = (true, n(1)),
            // Sets a story flag: `setflag CAT N V` (CAT 1-4 ScenarioFlag, 5 treasure).
            "setflag" => {
                if n(3) != 0 {
                    g.s.flags.insert((n(1) as u8, n(2)));
                } else {
                    g.s.flags.remove(&(n(1) as u8, n(2)));
                }
            }
            // Waits for a screen without pressing anything, at most N frames:
            // `await walk 600`. "battle" is any screen of a fight.
            "await" => {
                let there = g.screen == a(1) || a(1) == "battle" && matches!(g.screen, "command" | "target" | "result");
                let left = if a(2).is_empty() { 1800 } else { n(2) };
                if there {
                    println!("tour: {} after waiting", a(1));
                } else if left <= 0 {
                    println!("tour: TIMED OUT waiting for {} on screen {}", a(1), g.screen);
                } else {
                    self.orders.push_front(vec!["await".into(), a(1).into(), (left - 1).to_string()]);
                }
            }
            "say" => println!("{}", o[1..].join(" ")),
            // Plays a battle effect: number, and who does it to whom (0-4).
            "effect" => {
                g.probe.insert("show_fx", n(1) * 10 + n(2));
                g.probe.insert("fx_on", 1);
            }
            // Plays one of the maps' effects where the party stands.
            "film" => {
                g.f.ents.retain(|e| e.id != -500);
                let mut e = crate::field::Ent::blank(-500);
                g.dress(&mut e, n(1));
                (e.x, e.y, e.forced, e.repeat) = (g.s.at.x as f32, g.s.at.y as f32, true, 1);
                g.f.ents.push(e);
            }
            // Teaches a party member (0-3) a first-level spell.
            "spell" => {
                let c = &mut g.s.party[n(1) as usize];
                c.spells[0][0] = n(2);
                (c.charges[0], c.max_charges[0]) = (3, 3);
            }
            // The next hero to act does this move: `cast MOVE [1]`, 1 to themselves.
            "cast" => {
                g.probe.insert("cast", n(1) * 10 + n(2));
            }
            // Gives someone in a fight a lasting condition.
            "mark" => {
                g.probe.insert("mark", n(1) * 1000 + n(2));
            }
            // Waits for it to end and says how long it took to draw.
            "ends" => {
                if g.probe.get("fx_on") == Some(&1) {
                    self.orders.push_front(o);
                }
            }
            "at" => {
                (g.s.at.x, g.s.at.y) = (n(1), n(2));
                (g.f.men[0].x, g.f.men[0].y) = (n(1) as f32, n(2) as f32);
            }
            b => {
                Test::press(g, Self::button(b));
                self.wait = 8;
            }
        }
        true
    }
}
