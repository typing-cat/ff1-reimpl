//! Plays the original's event scripts (`sc_*.json`).
use crate::field::{dir_of_bits, Ent, Mv, DX, DY, LEADER};
use crate::game::Game;
use crate::map::Map;
use crate::rules::{KO, STONE};
use serde_json::Value;
use std::rc::Rc;

/// What the caller has to do next.
pub enum Flow {
    Go,
    /// Back to the title screen.
    Title,
    /// A saved game was loaded: start over from its map.
    Reload,
}

pub struct Op {
    pub name: String,
    pub i: [i32; 8],
    pub r: [f32; 8],
    pub s: Vec<String>,
}
pub struct Code {
    pub ops: Vec<Op>,
    anims: Vec<Value>,
}

impl Code {
    pub fn load(g: &Game, name: &str, map: i32) -> Option<Code> {
        let f = format!("{}.json", name.to_lowercase());
        let root = g.d.root.join("map");
        let mut tries = vec![Map::folder(&g.d, map).join(&f), root.join("map_script").join(&f)];
        // Scripts may be named from another map's door.
        if !tries.iter().any(|p| p.exists()) {
            for a in std::fs::read_dir(&root).into_iter().flatten().flatten() {
                for b in std::fs::read_dir(a.path()).into_iter().flatten().flatten() {
                    tries.push(b.path().join(&f));
                }
            }
        }
        let p = tries.into_iter().find(|p| p.exists())?;
        let v: Value = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
        let ops = v["Mnemonics"]
            .as_array()?
            .iter()
            .map(|m| {
                let o = &m["operands"];
                let mut op = Op { name: m["mnemonic"].as_str().unwrap_or("").into(), i: [0; 8], r: [0.0; 8], s: vec![String::new(); 8] };
                for k in 0..8 {
                    op.i[k] = o["iValues"][k].as_f64().unwrap_or(0.0) as i32;
                    op.r[k] = o["rValues"][k].as_f64().unwrap_or(0.0) as f32;
                    op.s[k] = o["sValues"][k].as_str().unwrap_or("").trim().to_string();
                }
                op
            })
            .collect();
        Some(Code { ops, anims: v["Animations"].as_array().cloned().unwrap_or_default() })
    }
}

/// One puppet working through its own lines.
struct Pup {
    who: i32,
    pc: usize,
    wait: f32,
    moving: bool,
    sound: bool,
    done: bool,
}
/// Puppets that carry on while the script goes ahead.
pub struct Job {
    code: Rc<Code>,
    pups: Vec<Pup>,
}

fn rgba(i: &[i32; 8]) -> (u32, f32) {
    (0xff000000 | (i[0] as u32 & 255) << 16 | (i[1] as u32 & 255) << 8 | (i[2] as u32 & 255), i[3].clamp(0, 255) as f32 / 255.0)
}
/// Seconds per tile for a script's speed number.
fn speed(n: i32) -> f32 {
    [0.24, 0.48, 0.12, 0.96, 0.06, 1.92, 0.16].get(n as usize).copied().unwrap_or(0.24)
}

impl Job {
    /// One frame; true while any puppet is still busy.
    fn step(&mut self, g: &mut Game) -> bool {
        let code = self.code.clone();
        let mut busy = false;
        for p in self.pups.iter_mut().filter(|p| !p.done) {
            p.wait -= g.dt;
            if p.moving {
                let still = if p.who == 0 { g.f.jobs_cam_moving } else { g.f.ent(p.who).is_some_and(|e| e.mv.is_some()) };
                if still {
                    busy = true;
                    continue;
                }
                p.moving = false;
            }
            if p.sound {
                if g.mixer().lock().unwrap().se_busy(0) && p.wait > -6.0 {
                    busy = true;
                    continue;
                }
                p.sound = false;
            }
            if p.wait > 0.0 {
                busy = true;
                continue;
            }
            let mut guard = 0;
            while !p.done && p.wait <= 0.0 && !p.moving && !p.sound && guard < 500 {
                guard += 1;
                let Some(op) = code.ops.get(p.pc) else {
                    p.done = true;
                    break;
                };
                p.pc += 1;
                puppet_op(g, p, op, &code);
            }
            busy |= !p.done;
        }
        busy
    }
}

pub fn run_jobs(g: &mut Game) {
    camera_step(g);
    if g.f.jobs.is_empty() {
        return;
    }
    let mut jobs = std::mem::take(&mut g.f.jobs);
    jobs.retain_mut(|j| j.step(g));
    jobs.append(&mut g.f.jobs);
    g.f.jobs = jobs;
}

/// The camera is puppet 0: it glides like a person with nothing to draw.
fn camera_step(g: &mut Game) {
    let Some(mut m) = g.f.cam_mv else {
        g.f.jobs_cam_moving = false;
        return;
    };
    let (mut x, mut y) = g.f.cam.unwrap_or_else(|| (g.man().x, g.man().y));
    let d = (g.dt / m.secs).min(m.left);
    x += m.dx * d;
    y += m.dy * d;
    m.left -= d;
    g.f.cam = Some((x, y));
    g.f.cam_mv = (m.left > 0.0001).then_some(m);
    g.f.jobs_cam_moving = g.f.cam_mv.is_some();
}

fn pos_of(g: &mut Game, who: i32) -> (f32, f32) {
    if who == 0 {
        return g.f.cam.unwrap_or_else(|| (g.man().x, g.man().y));
    }
    g.f.ent(who).map_or((0.0, 0.0), |e| (e.x, e.y))
}
fn start_move(g: &mut Game, who: i32, dx: f32, dy: f32, secs: f32, anim: &str) -> bool {
    let left = dx.abs().max(dy.abs());
    if left < 0.01 {
        return false;
    }
    let mv = Mv { dx: dx / left, dy: dy / left, left, secs };
    if who == 0 {
        g.f.cam_mv = Some(mv);
        g.f.jobs_cam_moving = true;
        return true;
    }
    let Some(e) = g.f.ent(who) else { return false };
    e.mv = Some(mv);
    if !anim.is_empty() {
        e.set_anim(anim, -1, 0.0);
    } else if !e.forced || e.anim.starts_with("Walk") || e.anim == "Default" {
        e.forced = false;
        e.dir = if dx.abs() > dy.abs() { if dx > 0.0 { 1 } else { 3 } } else if dy > 0.0 { 2 } else { 0 };
    }
    true
}

/// Scripts may bring their own animations along.
fn own_anim(g: &mut Game, who: i32, name: &str, code: &Code) {
    let Some(e) = g.f.ent(who) else { return };
    let Some(s) = &e.sheet else { return };
    if s.anims.contains_key(name) {
        return;
    }
    for a in &code.anims {
        if a["name"].as_str().map(|s| s.trim()) == Some(name) {
            if let Some((n, a)) = s.parse_anim(a) {
                let mut c = crate::map::Sheet { img: s.img.clone(), rects: s.rects.clone(), anims: Default::default() };
                c.anims.insert(n, a);
                for (k, v) in &s.anims {
                    c.anims.insert(k.clone(), v.copy());
                }
                e.sheet = Some(Rc::new(c));
                return;
            }
        }
    }
}

fn puppet_op(g: &mut Game, p: &mut Pup, op: &Op, code: &Code) {
    let who = p.who;
    let (i, r) = (&op.i, &op.r);
    match op.name.as_str() {
        "Exit" => p.done = true,
        "Nop" | "Blank" => {}
        "Jump" => p.pc = i[0] as usize,
        "Wait" => p.wait = r[0],
        "Hide" | "Show" => {
            let to = if op.name == "Show" { 1.0 } else { 0.0 };
            if let Some(e) = g.f.ent(who) {
                e.alpha_to = to;
                if r[0] > 0.0 {
                    e.alpha_step = 1.0 / r[0];
                    p.wait = r[0];
                } else {
                    e.alpha = to;
                }
            }
        }
        "SetPos" => {
            let (mut x, mut y) = (i[0] as f32, i[1] as f32);
            if i[3] == 1 {
                let o = pos_of(g, i[4]);
                x += o.0;
                y += o.1;
            }
            if who == 0 {
                g.f.cam = Some((x, y));
                g.f.cam_mv = None;
            } else {
                if let Some(e) = g.f.ent(who) {
                    (e.x, e.y, e.mv) = (x, y, None);
                    if (1..=3).contains(&i[2]) {
                        e.layer = i[2] as u8 - 1;
                    }
                }
                if !op.s[0].is_empty() {
                    own_anim(g, who, &op.s[0], code);
                    if let Some(e) = g.f.ent(who) {
                        face_or_play(e, &op.s[0], 0, 0.0);
                    }
                }
            }
        }
        "Move" => {
            let d = (i[0] & 3) as usize;
            if !op.s[0].is_empty() {
                own_anim(g, who, &op.s[0], code);
            }
            p.moving = start_move(g, who, (DX[d] * i[1]) as f32, (DY[d] * i[1]) as f32, speed(i[2]), &op.s[0]);
        }
        "MoveTo" => {
            let (x, y) = pos_of(g, who);
            let target = match i[1] {
                1 => {
                    let o = pos_of(g, i[2]);
                    (if i[0] == 0 { o.0 } else { o.1 }) + i[3] as f32
                }
                2 => {
                    let c = pos_of(g, 0);
                    if i[0] == 0 {
                        c.0 + (i[2] * 11) as f32
                    } else {
                        c.1 + (i[2] * 9) as f32
                    }
                }
                _ => i[2] as f32,
            };
            let (dx, dy) = if i[0] == 0 { (target - x, 0.0) } else { (0.0, target - y) };
            p.moving = start_move(g, who, dx, dy, speed(i[4]), &op.s[0]);
        }
        "Route" => {
            // Straight there: these are only used on open ground.
            let (x, y) = pos_of(g, who);
            if (x - i[0] as f32).abs() > 0.01 {
                p.moving = start_move(g, who, i[0] as f32 - x, 0.0, speed(i[3]), "");
                p.pc -= 1;
            } else {
                p.moving = start_move(g, who, 0.0, i[1] as f32 - y, speed(i[3]), "");
            }
        }
        "LookAt" => {
            if let Some(e) = g.f.ent(who) {
                e.dir = (i[0] & 3) as u8;
                e.forced = false;
            }
        }
        "Orient" => {
            let (x, y) = pos_of(g, who);
            let o = pos_of(g, if i[0] == 0 { LEADER } else { i[0] });
            let (dx, dy) = (o.0 - x, o.1 - y);
            if let Some(e) = g.f.ent(who) {
                e.dir = if dx.abs() > dy.abs() { if dx > 0.0 { 1 } else { 3 } } else if dy < 0.0 { 0 } else { 2 };
                e.forced = false;
            }
        }
        "PlayAnim" | "CueAnim" => {
            let play = op.name == "PlayAnim";
            own_anim(g, who, &op.s[0], code);
            let Some(e) = g.f.ent(who) else { return };
            let kind = e.obj.kind();
            if kind == 1 || kind == 7 {
                // Doors, bridges and chests swing to their other picture.
                let id = if kind == 1 { e.obj.region() } else { e.obj.i("link_object_id") };
                if g.f.open.insert(id) && play {
                    g.f.opened_at.insert(id, g.time);
                }
                p.wait = if play { 0.2 } else { 0.0 };
                return;
            }
            let name = if op.s[0].is_empty() && !e.fx.is_empty() { "fx" } else { op.s[0].as_str() };
            let repeat = if play { i[1] } else { 0 };
            face_or_play(e, name, if play { repeat.max(-1) } else { 0 }, if play { r[0] } else { 0.0 });
            if e.film.is_some() {
                e.show = None;
                e.forced = true;
                e.alpha = 1.0;
                e.alpha_to = 1.0;
                e.repeat = repeat.max(1);
                p.wait = if play { 1.2 } else { 0.0 };
                return;
            }
            if play && repeat >= 0 {
                e.repeat = repeat.max(1);
                p.wait = e.anim_secs() * repeat.max(1) as f32;
            }
        }
        _ => g_common(g, p, op),
    }
}
/// Standing pictures turn the person; everything else is played.
fn face_or_play(e: &mut Ent, name: &str, repeat: i32, cycle: f32) {
    let known = e.sheet.as_ref().is_some_and(|s| s.anims.contains_key(name));
    let dir = match name {
        "Default" => Some(2),
        "WalkL" => Some(3),
        "WalkR" => Some(1),
        "WalkB" => Some(0),
        _ => None,
    };
    if let Some(d) = dir {
        e.dir = d;
        if repeat >= 0 || name.is_empty() {
            e.forced = false;
            e.cycle = 0.0;
            return;
        }
    }
    if name.is_empty() {
        e.forced = false;
    } else if known || !e.fx.is_empty() {
        e.set_anim(name, repeat, cycle);
    }
}
/// Lines that mean the same for puppets and for the script itself.
fn g_common(g: &mut Game, p: &mut Pup, op: &Op) {
    match op.name.as_str() {
        "PlaySE" => g.se_tag(op.i[0], op.i[2], op.i[1] == -1),
        "StopSE" => g.mixer().lock().unwrap().stop_se(op.i[0], op.r[0]),
        "SyncSE" => {
            p.sound = true;
            p.wait = 0.0;
        }
        "Flash" => g.f.flash = (rgba(&op.i).0, 0.9),
        "Shake" => shake(g, op),
        _ => {}
    }
}
fn shake(g: &mut Game, op: &Op) {
    g.f.shake = if op.i[0] != 0 { (2.0 + op.i[2] as f32 * 1.5, op.i[1] as f32) } else { (0.0, 0.0) };
}

impl Game {
    /// Runs a script to its end, following it across maps.
    pub fn run_script(&mut self, name: &str, map: i32) -> Flow {
        let mut next = Some((name.to_string(), map));
        while let Some((n, m)) = next.take() {
            let Some(code) = Code::load(self, &n, m) else {
                if std::env::var_os("FF1_TRACE").is_some() {
                    eprintln!("script {n} is missing");
                }
                break;
            };
            if std::env::var_os("FF1_TRACE").is_some() {
                eprintln!("script {n}");
            }
            self.f.event = true;
            self.screen = "event";
            match self.run_code(Rc::new(code)) {
                End::Done => {}
                End::Then(n) => next = Some((n, self.s.at.map)),
                End::Title => return Flow::Title,
                End::Reload => return Flow::Reload,
            }
        }
        self.after_script();
        Flow::Go
    }
    /// Puts camera and party back in order when a scene is over.
    fn after_script(&mut self) {
        self.f.event = false;
        self.f.cam = None;
        self.f.cam_mv = None;
        self.f.shake = (0.0, 0.0);
        let map = self.s.at.map;
        if let Some(e) = self.f.men.first_mut() {
            let m = e.mv.take();
            if let Some(m) = m {
                e.x += m.dx * m.left;
                e.y += m.dy * m.left;
            }
            e.alpha = 1.0;
            e.alpha_to = 1.0;
            e.forced = false;
            let (x, y) = (e.x.round() as i32, e.y.round() as i32);
            if x >= 0 && y >= 0 {
                self.s.at = crate::rules::Place { map, x, y, layer: e.layer, dir: e.dir };
            } else {
                (e.x, e.y) = (self.s.at.x as f32, self.s.at.y as f32);
            }
        }
        for e in self.f.men.iter_mut().skip(1) {
            e.alpha = 0.0;
            e.alpha_to = 0.0;
            e.forced = false;
        }
        if self.f.fade.1 > 0.0 && self.f.fade_to.0 == 1.0 {
            self.fade_in(0.3);
        }
        self.f.wash_to = (0.0, 3.0);
        self.f.show_roof = None;
    }

    fn run_code(&mut self, code: Rc<Code>) -> End {
        let mut pc = 0usize;
        let mut stack: Vec<usize> = Vec::new();
        let mut queue: Vec<(i32, i32, usize)> = Vec::new();
        let mut answer = 0;
        let mut local = [0i32; 32];
        let mut guard = 0u32;
        loop {
            let Some(op) = code.ops.get(pc) else { return End::Done };
            pc += 1;
            guard += 1;
            if guard > 200_000 {
                return End::Done;
            }
            let (i, r) = (&op.i, &op.r);
            match op.name.as_str() {
                "Nop" | "Blank" => {}
                "Exit" => return End::Done,
                "Jump" => pc = i[0] as usize,
                "Call" => {
                    stack.push(pc);
                    pc = i[0] as usize;
                }
                "Return" => match stack.pop() {
                    Some(p) => pc = p,
                    None => return End::Done,
                },
                "Branch" => {
                    let v = match op.s[0].as_str() {
                        "MessageSelection" => answer,
                        "MapLocalVariable" => self.f.vars[(i[0] & 31) as usize],
                        "ScriptLocalVariable" => local[(i[0] & 31) as usize],
                        c => i32::from(self.s.flag(category(c), i[0])),
                    };
                    let w = match op.s[2].as_str() {
                        "imm" | "" => i[1],
                        "MapLocalVariable" => self.f.vars[(i[1] & 31) as usize],
                        "ScriptLocalVariable" => local[(i[1] & 31) as usize],
                        c => i32::from(self.s.flag(category(c), i[1])),
                    };
                    let yes = match op.s[1].as_str() {
                        "≠" | "!=" => v != w,
                        "＞" | ">" => v > w,
                        "＜" | "<" => v < w,
                        "≧" | ">=" => v >= w,
                        "≦" | "<=" => v <= w,
                        _ => v == w,
                    };
                    if yes {
                        pc = i[2] as usize;
                    }
                }
                "Calc" => {
                    let to = if op.s[0] == "MapLocalVariable" { &mut self.f.vars } else { &mut local };
                    to[(i[0] & 31) as usize] = i[1];
                }
                "SetFlag" => {
                    self.s.flags.insert((category(&op.s[0]), i[0]));
                }
                "Wait" => self.wait(r[0]),
                "SetPuppet" => {
                    queue.retain(|q| q.0 != i[0]);
                    queue.push((i[0], i[1], i[2] as usize));
                }
                "ExecPuppet" => {
                    let pups = queue.drain(..).map(|(_, who, pc)| Pup { who, pc, wait: 0.0, moving: false, sound: false, done: false }).collect();
                    let mut job = Job { code: code.clone(), pups };
                    if i[0] != 0 {
                        self.f.jobs.push(job);
                    } else {
                        let mut first = true;
                        while job.step(self) {
                            first = false;
                            self.field_frame();
                            self.end_frame();
                        }
                        let _ = first;
                    }
                }
                "FinishPuppet" => {
                    while !self.f.jobs.is_empty() {
                        self.field_frame();
                        self.end_frame();
                    }
                }
                "Msg" | "MsgFunfare" => {
                    if op.name == "MsgFunfare" {
                        let m = self.mixer();
                        m.lock().unwrap().push();
                        self.music(if i[2] > 0 { i[2] } else { 84 });
                        self.say_key(&op.s[0]);
                        self.unpause_music();
                    } else {
                        let next = code.ops.get(pc).is_some_and(|o| o.name == "Select");
                        let t = self.d.msg(&op.s[0]).to_string();
                        let w = self.d.speaker(&op.s[0]).map(|s| s.to_string());
                        self.say(&t, w.as_deref());
                        if !next {
                            self.f.last_page = None;
                        }
                    }
                }
                "MsgClose" => {}
                "Select" => answer = if self.yes_no() { 0 } else { 1 },
                "FadeOut" => {
                    let (c, a) = rgba(i);
                    self.f.fade.0 = c;
                    let secs = r[0].abs().max(0.01);
                    self.f.fade_to = (if a > 0.0 { a } else { 1.0 }, 1.0 / secs);
                    if r[0] >= 0.0 {
                        self.wait(r[0]);
                        self.f.fade.1 = self.f.fade_to.0;
                    }
                }
                "FadeIn" => {
                    let secs = r[0].abs().max(0.01);
                    if i[..4].iter().any(|&v| v != 0) && self.f.fade.1 > 0.0 {
                        self.f.fade.0 = rgba(i).0;
                    }
                    self.f.fade_to = (0.0, 1.0 / secs);
                    if r[0] >= 0.0 {
                        self.wait(r[0]);
                        self.f.fade.1 = 0.0;
                    }
                }
                "ColorFade" => {
                    let (c, a) = rgba(i);
                    if a > 0.0 {
                        self.f.wash.0 = c;
                    }
                    self.f.wash_to = (a, 1.0 / r[0].abs().max(0.01));
                    if r[0] > 0.0 {
                        self.wait(r[0]);
                    }
                    self.f.wash.1 = a;
                }
                "Flash" => {
                    self.f.flash = (rgba(i).0, 1.0);
                    self.wait(r[0].abs().max(0.05));
                }
                "Shake" => shake(self, op),
                "SetEntities" => self.set_events(&op.s[0]),
                "SetEventSkipMode" | "FreeRes" | "SetVolume" | "SyncAI" => {}
                "ShowHelpAndExit" => self.controls_help(),
                "ChangeView" => {}
                "ShowMapTitle" => self.f.title = Some((self.d.msg(&op.s[0]).to_string(), 0.0)).filter(|t| !t.0.is_empty() && self.d.has_msg(&op.s[0])),
                "HidePlayer" => {
                    if let Some(e) = self.f.ent(LEADER) {
                        (e.alpha, e.alpha_to) = (0.0, 0.0);
                    }
                }
                "HideMob" | "RestoreMob" => {
                    let to = if op.name == "HideMob" { 0.0 } else { 1.0 };
                    for e in self.f.ents.iter_mut().filter(|e| matches!(e.obj.kind(), 6 | 17)) {
                        e.alpha_to = to;
                        e.alpha_step = 1.0 / r[0].max(0.05);
                    }
                }
                "ChangeMap" => {
                    if self.f.fade.1 < 1.0 {
                        self.fade_out(0xff000000, 0.3);
                    }
                    let forced = op.s[0].clone();
                    let title = std::mem::take(&mut self.f.title);
                    self.s.ride = 1;
                    self.enter_map(i[0], i[1]);
                    if self.f.title.is_none() {
                        self.f.title = title;
                    }
                    if forced.is_empty() {
                        self.music(self.field_music());
                        return match self.map_script() {
                            Flow::Go => End::Done,
                            Flow::Title => End::Title,
                            Flow::Reload => End::Reload,
                        };
                    }
                    self.f.title = None;
                    return End::Then(forced);
                }
                "ChangeScript" => {
                    // Plays another script and comes back.
                    if let Some(c) = Code::load(self, &op.s[0], self.s.at.map) {
                        match self.run_code(Rc::new(c)) {
                            End::Done => {}
                            e => return e,
                        }
                    }
                }
                "Encount" | "EncountBoss" => {
                    let bg = if self.s.at.map == 1 { self.d.i("foot_information", self.terrain(), "battle_background_asset_id") } else { 0 };
                    let out = self.fight(i[0], bg, true, op.name == "EncountBoss");
                    if let crate::battle::Outcome::Lost = out {
                        return End::Title;
                    }
                    self.f.fade = (0xff000000, 1.0);
                    self.f.fade_to = (1.0, 1.0);
                    if op.s[0].is_empty() {
                        self.fade_in(0.3);
                    } else {
                        if op.name == "EncountBoss" {
                            for e in self.f.men.iter_mut().take(1) {
                                (e.x, e.y) = (i[1] as f32, i[2] as f32);
                            }
                        }
                        // The following script shows the picture again when it wants to.
                        let has = Code::load(self, &op.s[0], self.s.at.map).is_some_and(|c| c.ops.iter().any(|o| o.name == "FadeIn"));
                        if !has {
                            self.f.fade_to = (0.0, 3.0);
                        }
                        return End::Then(op.s[0].clone());
                    }
                }
                "TreasureBox" => {
                    self.mark_box();
                    let n = i[1].max(1);
                    self.s.give(i[0], n);
                    self.f.blanks.item = self.d.plain_name(i[0]);
                    self.f.blanks.num = n;
                    if i[2] == 0 {
                        self.se(909);
                        self.say_key(if i[0] == 1 { "MSG_OTHER_12" } else { "MSG_OTHER_11" });
                    }
                }
                "GetItem" => {
                    self.mark_box();
                    self.s.give(i[0], i[1].max(1));
                    self.f.blanks.item = self.d.plain_name(i[0]);
                }
                "UseItem" => {
                    self.s.take(i[0], i[1].max(1));
                }
                "SetGilTag" => self.f.blanks.gil = self.d.gil_group(i[0]),
                "RemoveGil" => {
                    let cost = self.d.gil_group(i[0]);
                    let ok = self.s.gil >= cost;
                    if ok {
                        self.s.gil -= cost;
                        self.se(7);
                    }
                    self.f.vars[0] = i32::from(ok);
                }
                "RecoveryHP" | "RecoveryMP" => {
                    let hp = op.name == "RecoveryHP";
                    for c in self.s.party.iter_mut().filter(|c| !c.cond.contains(&KO) && !c.cond.contains(&STONE)) {
                        if hp {
                            c.hp = if i[0] > 0 { (c.hp + i[0]).min(c.mhp) } else { c.mhp };
                        } else {
                            for l in 0..8 {
                                c.charges[l] = if i[0] > 0 { (c.charges[l] + i[0]).min(c.max_charges[l]) } else { c.max_charges[l] };
                            }
                        }
                    }
                    if i[2] != 0 {
                        self.se(934);
                    }
                }
                "RemoveCondition" => {
                    for c in &mut self.s.party {
                        c.cond.retain(|&k| (k == KO || k == STONE) && i[0] != 0);
                        if i[0] == 0 && c.hp == 0 {
                            c.hp = 1;
                        }
                    }
                }
                "AddTelepoCache" => self.s.telepo.push([i[0], i[1], i[2], i[3]]),
                "RemoveTelepoCache" => self.s.telepo.clear(),
                "CastTelepo" => {
                    let t = if i[0] != 0 { self.s.telepo.pop() } else { self.s.telepo.first().copied() };
                    let Some([m, p, ..]) = t else {
                        self.fade_in(0.3);
                        return End::Done;
                    };
                    if i[0] == 0 || m == 1 {
                        self.s.telepo.clear();
                    }
                    if self.f.fade.1 < 1.0 {
                        self.fade_out(0xff000000, 0.3);
                    }
                    return match self.arrive(m, p) {
                        Flow::Go => End::Done,
                        Flow::Title => End::Title,
                        Flow::Reload => End::Reload,
                    };
                }
                "PlayBGM" => self.music_with(i[0], r[0]),
                "StopBGM" => self.mixer().lock().unwrap().stop_music(r[0]),
                "PauseBGM" => {
                    let m = self.mixer();
                    if i[1] != 0 {
                        m.lock().unwrap().push();
                    } else {
                        self.unpause_music();
                    }
                }
                "ReplayBgm" => self.unpause_music(),
                "SyncBGM" => {
                    let mut t = 0.0;
                    while !self.mixer().lock().unwrap().music_done() && t < 9.0 {
                        self.field_frame();
                        self.end_frame();
                        t += self.dt;
                    }
                }
                "PlaySE" => self.se_tag(i[0], i[2], false),
                "StopSE" => self.mixer().lock().unwrap().stop_se(i[0], r[0]),
                "SyncSE" => {
                    let mut t = 0.0;
                    while self.mixer().lock().unwrap().se_busy(0) && t < 5.0 {
                        self.field_frame();
                        self.end_frame();
                        t += self.dt;
                    }
                }
                "AutoSave" => {
                    self.sync_place();
                    self.autosave();
                }
                "OpenSaveWindow" => {
                    self.sync_place();
                    self.save_screen(false);
                }
                "GoToTitle" => return End::Title,
                "SysCall" => {
                    if let Some(e) = self.sys_call(&op.s[0]) {
                        return e;
                    }
                }
                other => {
                    if std::env::var_os("FF1_TRACE").is_some() {
                        eprintln!("not handled: {other}");
                    }
                }
            }
        }
    }
    fn unpause_music(&mut self) {
        let back = self.mixer().lock().unwrap().pop();
        if !back {
            self.mixer().lock().unwrap().stop_music(0.0);
            self.music(self.field_music());
        }
    }
    fn mark_box(&mut self) {
        if self.f.pending_box > 0 {
            self.s.flags.insert((5, self.f.pending_box - 1));
        }
    }
    /// Takes the leader's present spot as the party's place.
    fn sync_place(&mut self) {
        let e = self.man();
        let (x, y, layer, dir) = (e.tx(), e.ty(), e.layer, e.dir);
        if x >= 0 && y >= 0 {
            (self.s.at.x, self.s.at.y, self.s.at.layer, self.s.at.dir) = (x, y, layer, dir);
        }
    }

    /// Special requests of the scripts, by their original (Japanese) names.
    fn sys_call(&mut self, name: &str) -> Option<End> {
        match name {
            "MapEntryRoofControl" => self.f.show_roof = None,
            "荒れた海" => self.f.rough = true,
            "通常の海" => self.f.rough = false,
            "砂嵐表示" => {
                if self.sheets.sand.is_none() {
                    self.sheets.sand = crate::gfx::Img::load(&self.dirs.data.join("map").join("far").join("bg_near_sandstorm.png"));
                }
                self.f.storm_to = 1.0;
            }
            "砂嵐非表示" => self.f.storm_to = 0.0,
            "屋根(開く)" => {
                self.f.show_roof = Some(false);
                self.f.roof = 0.0;
            }
            "教会：人数確認" => {
                let dead: Vec<usize> = (0..self.s.party.len()).filter(|&i| self.s.party[i].cond.contains(&KO) || self.s.party[i].cond.contains(&STONE)).collect();
                self.f.vars[0] = dead.len().min(2) as i32;
                self.f.church = dead.first().copied();
                self.f.blanks.who = dead.first().map_or(String::new(), |&i| self.s.party[i].name.clone());
            }
            "教会：対象選択" => {
                let dead: Vec<usize> = (0..self.s.party.len()).filter(|&i| self.s.party[i].cond.contains(&KO) || self.s.party[i].cond.contains(&STONE)).collect();
                let names: Vec<String> = dead.iter().map(|&i| self.s.party[i].name.clone()).collect();
                let t = self.d.msg("MSG_MAP0A01_07").to_string();
                self.say(&t, None);
                match self.choose(420, 120, 190, &names, 0, &mut |g| g.field_frame()) {
                    Some(k) => {
                        self.f.church = Some(dead[k]);
                        self.f.blanks.who = names[k].clone();
                    }
                    None => return Some(End::Done),
                }
            }
            "教会：蘇生" => {
                if let Some(c) = self.f.church.and_then(|i| self.s.party.get_mut(i)) {
                    c.cond.clear();
                    c.hp = c.mhp;
                }
            }
            "船の入手" => self.s.ship = Some((203, 146)),
            "カヌーの入手" => {
                self.s.canoe = true;
                self.s.give(58, 0);
            }
            "飛行船の入手" => {
                self.s.airship = Some((212, 234));
            }
            "クラスチェンジ" => {
                for c in &mut self.s.party {
                    c.job = crate::rules::promoted(c.job);
                }
                self.rebuild_men();
            }
            "妖精の瓶ショップ" => self.shop(37, "", ""),
            "キャラバンショップ" => self.shop(38, "", ""),
            "キー入力待ち" => {
                while !self.hit(crate::platform::OK) {
                    self.field_frame();
                    self.end_frame();
                }
            }
            "展望台を覗く" => self.look_out(),
            "エンディングメッセージ" => self.story_page(&["MSG_EPL_01", "MSG_EPL_02", "MSG_EPL_03", "MSG_EPL_04", "MSG_EPL_05", "MSG_EPL_06", "MSG_EPL_07", "MSG_EPL_08", "MSG_EPL_09", "MSG_EPL_10"]),
            "エンディング：謝辞" | "スタッフロールメッセージ" => {}
            "プロローグメッセージ" => self.prologue(),
            n if n.contains("オープニングメッセージ") => {
                let k = n.chars().last().and_then(|c| "１２３４５６７８".chars().position(|d| d == c)).unwrap_or(0);
                // The second one is used twice; its other showing is the raging sea.
                let key = match k {
                    1 if self.f.vars[30] == 1 => "MSG_OP_07",
                    1 => {
                        self.f.vars[30] = 1;
                        "MSG_OP_02"
                    }
                    0 => "MSG_OP_01",
                    3 => "MSG_OP_08",
                    4 => "MSG_OP_03",
                    5 => "MSG_OP_04",
                    6 => "MSG_OP_05",
                    _ => "MSG_OP_06",
                };
                let t = self.d.msg(key).to_string();
                self.caption(&t);
            }
            _ => {}
        }
        None
    }
    /// A centred line over the scene that fades in and out by itself.
    pub fn caption(&mut self, text: &str) {
        let lines = crate::gfx::wrap(text, 560);
        let mut t = 0.0f32;
        let show = 2.6;
        while t < show {
            self.field_frame();
            let a = (t / 0.4).min((show - t) / 0.4).clamp(0.0, 1.0);
            // Bare text in the middle of the picture; it fades by being mixed in.
            let y0 = 234 - lines.len() as i32 * 13;
            let ink = ((a * 255.0) as u32) << 24;
            if a > 0.0 {
                for (n, l) in lines.iter().enumerate() {
                    let (x, y) = (320 - crate::gfx::text_w(l) / 2, y0 + n as i32 * 26);
                    for (dx, dy) in [(-1, 0), (0, -1), (1, 1), (2, 2)] {
                        self.hi.text_on(x + dx, y + dy, l, ink | 0x181820, 2, 0x01000000);
                    }
                    self.hi.text_on(x, y, l, ink | 0xffffff, 2, 0x01000000);
                }
            }
            self.end_frame();
            t += self.dt;
            if self.hit(crate::platform::OK) && t > 0.4 {
                t = t.max(show - 0.4);
            }
        }
    }
    fn story_page(&mut self, keys: &[&str]) {
        for k in keys {
            if self.d.has_msg(k) {
                let t = self.d.msg(k).replace("<P>", "\n");
                self.caption(&t);
            }
        }
    }
    fn prologue(&mut self) {
        // The chapter card after the bridge: the game's name over the valley.
        let logo = crate::gfx::Img::load(&self.dirs.data.join("ui").join("titlelogoimage_en.png")).map(|l| l.scaled(520, 520 * l.h / l.w));
        let mut t = 0.0;
        while t < 4.5 {
            self.field_frame();
            if let Some(l) = &logo {
                let a = ((t - 0.5f32) / 1.0).min(4.5 - t).clamp(0.0, 1.0);
                self.hi.part(l, 0, 0, l.w, l.h, 320 - l.w / 2, 200 - l.h / 2, crate::gfx::Opt { alpha: (a * 256.0) as u32, ..crate::gfx::O });
            }
            self.end_frame();
            t += self.dt;
        }
    }
    fn look_out(&mut self) {
        let mut t = 0.0;
        while t < 12.0 && !self.hit(crate::platform::OK) {
            self.field_frame();
            self.end_frame();
            t += self.dt;
        }
    }
}

enum End {
    Done,
    Then(String),
    Title,
    Reload,
}

pub fn category(s: &str) -> u8 {
    match s {
        "ScenarioFlag1" => 1,
        "ScenarioFlag2" => 2,
        "ScenarioFlag3" => 3,
        "ScenarioFlag4" => 4,
        "TreasureFlag1" | "TreasureFlag2" => 5,
        _ => 6,
    }
}
#[allow(dead_code)]
pub fn bits(b: i32) -> u8 {
    dir_of_bits(b)
}
