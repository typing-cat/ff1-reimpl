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
        let bytes = match tries.into_iter().find(|p| p.exists()) {
            Some(p) => std::fs::read(p).ok()?,
            // Some scenes are kept only inside a map's package.json, as
            // base64 ("inline"): FFV's meteor over the world, sc_e_0001_7.
            None => {
                let here = Map::folder(&g.d, map).parent().map(|p| p.join("package.json"));
                let all = std::fs::read_dir(&root).into_iter().flatten().flatten().map(|a| a.path().join("package.json"));
                here.into_iter().chain(all).find_map(|p| inline_script(&p, name))?
            }
        };
        let v: Value = serde_json::from_slice(&bytes).ok()?;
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

impl Game {
    /// The tune the map's own script would start off the Veldt.
    pub fn world_tune(&mut self) -> i32 {
        let map = self.s.at.map;
        let name = self.d.s("map_script", self.d.i("map", map, "script_id"), "script_name").to_string();
        let usual = self.field_music();
        let Some(code) = Code::load(self, &name, map) else { return usual };
        let mut pc = code.ops.iter().position(|o| o.name == "SysCall" && o.s[0] == "獣ヶ原にいる").unwrap_or(code.ops.len());
        for _ in 0..200 {
            let Some(op) = code.ops.get(pc) else { break };
            pc += 1;
            match op.name.as_str() {
                "PlayBGM" => return op.i[0],
                "Jump" => pc = op.i[0] as usize,
                "Exit" => break,
                "Branch" if op.s[1] == "＝" => {
                    let v = if op.s[0] == "ScriptLocalVariable" { 0 } else { i32::from(self.s.flag(category(&op.s[0]), op.i[0])) };
                    if v == op.i[1] {
                        pc = op.i[2] as usize;
                    }
                }
                _ => {}
            }
        }
        usual
    }
}

/// A script written inside a map's package.json under its name.
fn inline_script(p: &std::path::Path, name: &str) -> Option<Vec<u8>> {
    let text = std::fs::read_to_string(p).ok()?;
    // Cheap test before parsing the whole package.
    let key = format!("\"{name}\"");
    if !text.to_lowercase().contains(&key.to_lowercase()) {
        return None;
    }
    let v: Value = serde_json::from_str(&text).ok()?;
    fn find<'a>(v: &'a Value, name: &str) -> Option<&'a str> {
        match v {
            Value::Object(m) => {
                if m.get("name").and_then(|n| n.as_str()).is_some_and(|n| n.eq_ignore_ascii_case(name)) {
                    if let Some(s) = m.get("inline").and_then(|s| s.as_str()) {
                        return Some(s);
                    }
                }
                m.values().find_map(|x| find(x, name))
            }
            Value::Array(a) => a.iter().find_map(|x| find(x, name)),
            _ => None,
        }
    }
    unbase64(find(&v, name)?)
}
fn unbase64(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\n' | b'\r' => continue,
            _ => return None,
        } as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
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
impl Job {
    /// Who walks this route, and the tiles it leads over.
    pub fn stops(&self) -> impl Iterator<Item = (i32, i32, i32)> + '_ {
        let who = self.pups.first().map_or(-1, |p| p.who);
        self.code.ops.iter().filter(|o| o.name == "Route").map(move |o| (who, o.i[0], o.i[1]))
    }
}

fn rgba(i: &[i32; 8]) -> (u32, f32) {
    (0xff000000 | (i[0] as u32 & 255) << 16 | (i[1] as u32 & 255) << 8 | (i[2] as u32 & 255), i[3].clamp(0, 255) as f32 / 255.0)
}
/// Seen from the air everyone moves this much slower: in the original's
/// opening the Red Wings (speed 4) cross 5.3 tiles a second and are still
/// flying north, near tile row 150, when the picture fades to white
/// (anim log 20261222-175641: the camera rises 120 dots every 22.5 frames
/// at 0.062 s a frame).
const BIRD_PACE: f32 = 0.187 / 0.06;
/// How many times faster the darkening and flickers before each attack of the
/// sepia memory play (owner's request; the slash itself keeps its pace).
const BRISK: f32 = 3.0;
/// Seconds per tile for a script's speed number.
pub fn speed(n: i32) -> f32 {
    [0.24, 0.48, 0.12, 0.96, 0.06, 1.92, 0.16, 0.096, 0.08].get(n as usize).copied().unwrap_or(0.24)
}

impl Job {
    /// Whether it leads this person.
    pub fn moves(&self, who: i32) -> bool {
        self.pups.iter().any(|p| p.who == who)
    }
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
    if !g.f.routes.is_empty() {
        let mut routes = std::mem::take(&mut g.f.routes);
        routes.retain_mut(|(j, again)| {
            if j.step(g) {
                return true;
            }
            // Round again from the start.
            for p in &mut j.pups {
                (p.pc, p.done, p.wait) = (0, false, 0.0);
            }
            *again
        });
        routes.append(&mut g.f.routes);
        g.f.routes = routes;
    }
    if g.f.jobs.is_empty() {
        return;
    }
    let mut jobs = std::mem::take(&mut g.f.jobs);
    jobs.retain_mut(|j| j.step(g));
    jobs.append(&mut g.f.jobs);
    g.f.jobs = jobs;
}

/// The flag set a route's instruction names, counted from 0 as the original's
/// `DataStorage` does (2 is ScenarioFlag3).
fn route_set(n: i32) -> u8 {
    match n {
        0..=3 => n as u8 + 1,
        4 | 5 => category("TreasureFlag1"),
        _ => category("TreasureFlag3"),
    }
}
/// A map's set route (`route_instruction_N.json` in the map's folder) as
/// puppet lines: 1 walk to a tile, 2 wait, 3 play a picture so many times,
/// 4 show a picture (the walking ones turn the person), 5 appear, 6 vanish,
/// 7 glide to a tile (in a hop, if it has a height) on a layer, 8 a sound,
/// 9 set a flag, 10 wait for one.
fn route_code(g: &Game, id: i32) -> Option<Code> {
    let p = Map::folder(&g.d, g.s.at.map).join(format!("route_instruction_{id}.json"));
    let v: Value = serde_json::from_slice(&std::fs::read(crate::games::resolve(&p)).ok()?).ok()?;
    let mut ops = Vec::new();
    for ins in v["instruction_list"].as_array()? {
        let n = |k: &str| ins[k].as_f64().unwrap_or(0.0);
        let key = ins["animation_key"].as_str().unwrap_or("").to_string();
        let mut op = Op { name: String::new(), i: [0; 8], r: [0.0; 8], s: vec![String::new(); 4] };
        match n("instruction_type") as i32 {
            1 => {
                op.name = "Route".into();
                (op.i[0], op.i[1], op.i[3]) = (n("cellx") as i32, n("celly") as i32, n("speed_id") as i32);
            }
            7 => {
                op.name = "Lerp".into();
                (op.i[0], op.i[1], op.i[2]) = (n("cellx") as i32, n("celly") as i32, n("layer") as i32 + 1);
                (op.r[0], op.r[1]) = (n("duration") as f32, n("jump_height") as f32);
                op.s[0] = key;
            }
            5 | 6 => {
                op.name = if n("instruction_type") == 5.0 { "Show" } else { "Hide" }.into();
                op.r[0] = n("duration") as f32;
            }
            9 | 10 => {
                op.name = if n("instruction_type") == 9.0 { "PutFlag" } else { "AwaitFlag" }.into();
                (op.i[0], op.i[1], op.i[2]) = (n("category") as i32, n("index") as i32, n("value") as i32);
            }
            2 => {
                op.name = "Wait".into();
                op.r[0] = n("delay_sec") as f32;
            }
            3 => {
                op.name = "PlayAnim".into();
                op.s[0] = key;
                op.i[1] = n("loop_cnt") as i32;
            }
            4 => {
                op.name = "CueAnim".into();
                op.s[0] = key;
                op.r[0] = n("frame") as f32;
            }
            8 => {
                op.name = "PlaySE".into();
                op.i[0] = n("se_id") as i32;
            }
            _ => op.name = "Nop".into(),
        }
        ops.push(op);
    }
    Some(Code { ops, anims: Vec::new() })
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

/// Tiles a second of the ship's speeds 0 to 4 (0 and 3 traced in the
/// original; 1, 2 and 4 estimated).
const SHIP_TILES: [f32; 5] = [26.67, 13.33, 13.33, 6.67, 6.67];
/// Tiles a second the mine cart and the Serpent Trench go by (estimated).
const FLIGHT_TILES: f32 = 6.0;
/// How long the capital rises ahead of the airship (at least; the log stops there).
const CAPITAL_SECS: f32 = 26.4;
/// The tag the place's own sound plays under.
pub const ENV_SE: i32 = -7000;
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
    } else if !e.forced || e.anim.starts_with("Walk") || e.anim == "Default" || e.repeat >= 0 || e.cue.is_some() {
        // A pose that has played out (FFV's king nodding) gives way to
        // walking the way he goes; only looping ones carry on.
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
            // A trigger tile hidden by its own scene is spent (one-time).
            if g.f.ents.iter().any(|e| e.id == who && e.obj.kind() == 2) && who > 0 {
                let k = (g.s.at.map, who);
                g.s.spent.retain(|s| *s != k);
                if to == 0.0 {
                    g.s.spent.push(k);
                }
            }
            if let Some(e) = g.f.ent(who) {
                // Seconds to fade, seconds before it begins; the steps that
                // follow don't wait for either.
                e.alpha_to = to;
                e.alpha_step = if r[0] > 0.0 { 1.0 / r[0] } else { 1000.0 };
                e.alpha_wait = r[1].max(0.0);
                if r[0] <= 0.0 && r[1] <= 0.0 {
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
                    (e.x, e.y, e.mv, e.nudge, e.hop) = (x, y, None, (0.0, 0.0), None);
                    if (1..=3).contains(&i[2]) {
                        e.layer = i[2] as u8 - 1;
                    }
                    (e.offstage, e.fresh) = (who < -1000, who < -1000);
                }
                if !op.s[0].is_empty() {
                    own_anim(g, who, &op.s[0], code);
                    if let Some(e) = g.f.ent(who) {
                        face_or_play(e, &op.s[0], 0, 0.0);
                        // The leader and the story actors step onto the
                        // scene when placed in a pose (FFIV's throne room
                        // never shows them otherwise).
                        if who < 0 && (who == LEADER || who > -100 || who < -1000 && g.s.armor > 0) {
                            (e.alpha, e.alpha_to) = (1.0, 1.0);
                        }
                    }
                }
            }
        }
        // Flying puppets of the view from the air move the same way.
        "Move" | "MoveBirdView" => {
            let d = (i[0] & 3) as usize;
            if !op.s[0].is_empty() {
                own_anim(g, who, &op.s[0], code);
            }
            let pace = if g.f.bird { BIRD_PACE } else { 1.0 };
            p.moving = start_move(g, who, (DX[d] * i[1]) as f32, (DY[d] * i[1]) as f32, speed(i[2]) * pace, &op.s[0]);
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
        // A smooth move straight to a spot in a set time, used by the later
        // games' scenes: x, y, then seconds; the name is the picture to show.
        "Lerp" => {
            let (x, y) = pos_of(g, who);
            let (dx, dy) = (i[0] as f32 - x, i[1] as f32 - y);
            let left = dx.abs().max(dy.abs());
            // How high it hops half way, and the layer: going up at once,
            // going down on arrival.
            if let Some(e) = g.f.ent(who).filter(|_| who != 0) {
                let to = if (1..=3).contains(&i[2]) { i[2] as u8 - 1 } else { e.layer };
                if r[0] > 0.0 {
                    e.layer = e.layer.max(to);
                    e.hop = Some(crate::field::Hop { t: 0.0, secs: r[0].max(0.01), high: r[1], layer: to });
                } else {
                    // (at once: the scene may end here, as after Zozo's jumps)
                    (e.layer, e.hop) = (to, None);
                }
            }
            if !op.s[0].is_empty() {
                own_anim(g, who, &op.s[0], code);
            }
            if left > 0.01 {
                p.moving = start_move(g, who, dx, dy, r[0].max(0.01) / left, &op.s[0]);
            } else {
                if let Some(e) = g.f.ent(who).filter(|_| !op.s[0].is_empty()) {
                    e.set_anim(&op.s[0], -1, 0.0);
                }
                p.wait = r[0];
            }
        }
        // Flags in the map's set routes.
        "PutFlag" => {
            let f = (route_set(i[0]), i[1]);
            if i[2] != 0 {
                g.s.flags.insert(f);
            } else {
                g.s.flags.remove(&f);
            }
        }
        "AwaitFlag" if g.s.flag(route_set(i[0]), i[1]) != (i[2] != 0) => {
            p.pc -= 1;
            p.wait = 0.001;
        }
        "AwaitFlag" => {}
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
                g.f.cued.remove(&id);
                if kind == 1 && !play && r[0] > 0.0 && r[0] < 1.0 {
                    let part = if g.f.backward.contains(&id) { 1.0 - r[0] } else { r[0] };
                    g.f.cued.insert(id, part);
                    return;
                }
                if !play && r[0] <= 0.0 {
                    // Cued to its first picture: shut again (a reversed
                    // region's first picture is its toggled one).
                    if g.f.backward.contains(&id) {
                        g.f.open.insert(id);
                    } else {
                        g.f.open.remove(&id);
                    }
                    g.f.opened_at.remove(&id);
                    return;
                }
                if g.f.open.insert(id) && play {
                    g.f.opened_at.insert(id, g.time);
                }
                p.wait = if play { 0.2 } else { 0.0 };
                return;
            }
            let name = if op.s[0].is_empty() && !e.fx.is_empty() { "fx" } else { op.s[0].as_str() };
            let repeat = if play { i[1] } else { 0 };
            face_or_play(e, name, if play { repeat.max(-1) } else { 0 }, if play { r[0] } else { 0.0 });
            if !play && e.forced && e.anim == name.trim() {
                // Cued: held on the numbered picture (FFV's drake sleeps on
                // Body 7 and wakes on Body 0; 'Default' 1 is the standing one).
                e.cue = Some(r[0].max(0.0) as usize);
            }
            if e.film.is_some() {
                e.show = None;
                e.forced = true;
                e.alpha = 1.0;
                e.alpha_to = 1.0;
                e.repeat = repeat.max(1);
                // As long as the effect itself plays (FFIV's slashes in the
                // memory of Mysidia take 0.6 s in the original's logs).
                let secs = e.film.clone().map_or(1.2, crate::fx::Show::running_secs);
                // Looping ones (-1) don't hold the scene up (FFV's meteor).
                p.wait = if play && repeat >= 0 { secs * repeat.max(1) as f32 } else { 0.0 };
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
        "PlayEnvSe" => {
            g.mixer().lock().unwrap().stop_se(ENV_SE, 0.02);
            g.se_tag(op.i[0], ENV_SE, true);
        }
        "StopEnvSe" => g.mixer().lock().unwrap().stop_se(ENV_SE, op.r[0].max(0.3)),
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
        self.trace_script = name.to_string();
        crate::trace::event("script", name);
        let mut next = Some((name.to_string(), map));
        // A scene asked for by a picture-taking run plays instead.
        if let Some((map, at, air, name)) = self.jump.take() {
            // Map 0: the scene plays on the map the party stands on.
            if map > 0 {
                self.enter_map(map, at);
                self.set_bird(air);
            }
            next = Some((name, self.s.at.map));
        }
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
            // FFV's opening (Tycoon, Galuf and Lenna, the meteor) has no skip
            // mark of its own; it may be skipped to Bartz on the world map
            // (sc_e_0001_9), as its scenes set nothing the story needs.
            if self.d.game == 5 {
                if n == "sc_e_0001" {
                    self.skip_to = Some((1, 1000, "sc_e_0001_9".to_string()));
                } else if n == "sc_e_0001_9" {
                    self.skip_to = None;
                }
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
        self.clear_cast();
        self.msg_at = 0;
        self.f.bird = false;
        self.f.cam = None;
        self.f.cam_mv = None;
        self.f.shake = (0.0, 0.0);
        self.f.brisk = 1.0;
        if self.f.msg_left <= 0.0 {
            self.f.open_msg = None;
        }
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
        let traced = std::env::var_os("FF1_TRACE").is_some() || self.probe.contains_key("undying");
        loop {
            let Some(op) = code.ops.get(pc) else { return End::Done };
            // The player chose to skip: on with the scene the script named.
            if self.skipping {
                return self.skip_scene();
            }
            if std::env::var_os("FF1_OPS").is_some() {
                eprintln!("op {pc} {} {:?} at frame {}", op.name, &op.i[..3], self.frame);
            }
            if traced {
                self.at_op = format!("op {pc} {} {:?} {}", op.name, &op.i[..3], op.s[0]);
            }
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
                        "AreaLocalVariable" => self.f.area_vars[(i[0] & 31) as usize],
                        "ScriptLocalVariable" => local[(i[0] & 31) as usize],
                        "ScenarioVariable" => self.s.svars.get(i[0] as usize).copied().unwrap_or(0),
                        c => i32::from(self.s.flag(category(c), i[0])),
                    };
                    let w = match op.s[2].as_str() {
                        "imm" | "" => i[1],
                        "MapLocalVariable" => self.f.vars[(i[1] & 31) as usize],
                        "AreaLocalVariable" => self.f.area_vars[(i[1] & 31) as usize],
                        "ScriptLocalVariable" => local[(i[1] & 31) as usize],
                        "ScenarioVariable" => self.s.svars.get(i[1] as usize).copied().unwrap_or(0),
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
                // Sets a variable, adds to it or takes from it: a number or
                // what another variable holds.
                "Calc" => {
                    let w = match op.s[2].as_str() {
                        "MapLocalVariable" => self.f.vars[(i[1] & 31) as usize],
                        "AreaLocalVariable" => self.f.area_vars[(i[1] & 31) as usize],
                        "ScriptLocalVariable" => local[(i[1] & 31) as usize],
                        "ScenarioVariable" => self.s.svars.get(i[1] as usize).copied().unwrap_or(0),
                        _ => i[1],
                    };
                    let to = match op.s[0].as_str() {
                        "MapLocalVariable" => &mut self.f.vars[(i[0] & 31) as usize],
                        "AreaLocalVariable" => &mut self.f.area_vars[(i[0] & 31) as usize],
                        "ScenarioVariable" => {
                            let k = (i[0] & 255) as usize;
                            if self.s.svars.len() <= k {
                                self.s.svars.resize(k + 1, 0);
                            }
                            &mut self.s.svars[k]
                        }
                        _ => &mut local[(i[0] & 31) as usize],
                    };
                    match op.s[1].as_str() {
                        "＋" => *to += w,
                        "－" => *to -= w,
                        _ => *to = w,
                    }
                }
                "SetFlag" => {
                    self.s.flags.insert((category(&op.s[0]), i[0]));
                }
                "ResetFlag" => {
                    self.s.flags.remove(&(category(&op.s[0]), i[0]));
                }
                // A number from 0 up to (not including) the second value.
                "SetRandomValue" => {
                    let v = self.rng.range(0, (i[1] - 1).max(0));
                    match op.s[0].as_str() {
                        "MapLocalVariable" => self.f.vars[(i[0] & 31) as usize] = v,
                        "AreaLocalVariable" => self.f.area_vars[(i[0] & 31) as usize] = v,
                        _ => local[(i[0] & 31) as usize] = v,
                    }
                }
                // Jump by the way the leader faces: up, right, down, left.
                "BranchByPlayerDirection" => {
                    let d = self.f.men.first().map_or(2, |e| e.dir as usize & 3);
                    pc = i[d] as usize;
                }
                // Jump when a certain person leads the party.
                "BranchByLeader" => {
                    if self.s.party.first().is_some_and(|c| c.cid == i[0]) {
                        pc = i[1] as usize;
                    }
                }
                // Jump when a certain person is (1) or isn't (0) in the party.
                "BranchByCharacter" => {
                    // 1: jump if they are not there; the third number asks for
                    // anyone recruited, not just the party on the map
                    // (External.Branch.BranchByCharacter).
                    let here = self.s.party.iter().chain(self.s.reserve.iter().filter(|c| i[2] == 1 && !self.s.away.contains(&c.cid))).any(|c| c.cid == i[0]);
                    if here != (i[1] == 1) {
                        pc = i[3] as usize;
                    }
                }
                "BranchByNumOfMember" => {
                    let n = self.s.party.len() as i32;
                    let yes = match op.s[0].as_str() {
                        "≠" | "!=" => n != i[1],
                        "＞" | ">" => n > i[1],
                        "＜" | "<" => n < i[1],
                        "≧" | ">=" => n >= i[1],
                        "≦" | "<=" => n <= i[1],
                        _ => n == i[1],
                    };
                    if yes {
                        pc = i[2] as usize;
                    }
                }
                "BranchByEntityActive" => {
                    let on = self.f.ent(i[0]).is_some_and(|e| e.alpha_to > 0.0);
                    if on == (i[1] == 1) {
                        pc = i[2] as usize;
                    }
                }
                // The rebuild plays the remastered music, and in English.
                "BranchByOriginalAudioType" | "JumpIfSpecificLanguage" => {}
                "MsgFinishWait" | "MsgWaitInput" => {}
                "ShowPlayer" => {
                    if let Some(e) = self.f.ent(LEADER) {
                        (e.alpha, e.alpha_to) = (1.0, 1.0);
                    }
                }
                "Tag" => {
                    if op.s[0] == "ITEM_N" {
                        self.f.blanks.item = crate::data::strip(self.d.msg(&op.s[1]));
                    }
                }
                "RemoveItem" => {
                    self.s.take(i[0], i[1].max(1));
                }
                "AddCondition" => {
                    // A condition's type and who.
                    if let Some(k) = self.d.cond_of_type(i[0]) {
                        for c in self.s.meant(i[1]) {
                            c.cond.insert(k);
                            if k == KO() {
                                c.hp = 0;
                            }
                        }
                    }
                }
                "SubtractionHP" => {
                    for c in self.s.party.iter_mut().filter(|c| c.hp > 0) {
                        c.hp = (c.hp - r[0] as i32).max(1);
                    }
                }
                // FFVI: who is in party n (character numbers; -2 an empty seat).
                "OrganizePartySlot" if self.d.game == 6 => {
                    let n = i[0].max(1) as usize;
                    let cids: Vec<i32> = i[1..5].iter().copied().filter(|&c| c > 0).collect();
                    while self.s.slots.len() < n {
                        self.s.slots.push((vec![], None));
                    }
                    self.s.slots[n - 1] = (cids.clone(), None);
                    if self.s.slot == n || self.s.slot == 0 && n == 1 {
                        let (s, d) = (&mut self.s, &self.d);
                        s.take_party(d, &cids);
                        self.rebuild_men();
                    }
                }
                // FFVI: play party n; the second number 1 keeps the party
                // where it stands, 0 goes to where that party was left.
                "ChangePartySlot" if self.d.game == 6 => self.switch_slot(i[0].max(1) as usize, i[1] == 1),
                // FFVI stretches the map picture: to [w, h] in r2 seconds,
                // about the point (r3, r4) given as fractions of the screen
                // (our reading of the numbers; [1, 1, 0] puts it back).
                "ChangeMapRenderArea" => {
                    let now = self.f.zoom.map_or((1.0, 1.0), |z| z.0);
                    let to = (r[0].max(0.0), r[1].max(0.0));
                    let far = (to.0 - now.0).abs().max((to.1 - now.1).abs());
                    let rate = if r[2] > 0.0 { far / r[2] } else { f32::INFINITY };
                    let now = if r[2] > 0.0 { now } else { to };
                    self.f.zoom = Some((now, to, rate));
                    self.f.zoom_at = (r[3].clamp(0.0, 1.0), r[4].clamp(0.0, 1.0));
                }
                "SetTimer" => {
                    self.s.timer = Some((r[0], op.s[0].clone()));
                    (self.s.timer_hidden, self.s.timer_held) = (i[0] == 1, false);
                    // Stands still in fights; runs on in scenes.
                    self.s.timer_ways = (i[1] == 1, i[3] == 1);
                }
                "FinishTimer" | "ResetTimer" => self.s.timer = None,
                "InvalidateTelepo" => self.s.telepo.clear(),
                "Wait" => self.wait(r[0] / self.f.brisk.max(1.0)),
                // Someone set walking a route of the map's: who, which, and
                // 1 to go round it again and again.
                "AssignMoveRoute" => {
                    self.f.routes.retain(|r| r.0.pups.first().is_none_or(|p| p.who != i[0]));
                    if let Some(c) = route_code(self, i[1]) {
                        let pups = vec![Pup { who: i[0], pc: 0, wait: 0.0, moving: false, sound: false, done: false }];
                        self.f.routes.push((Job { code: Rc::new(c), pups }, i[2] == 1));
                    }
                }
                "SetPuppet" => {
                    queue.retain(|q| q.0 != i[0]);
                    queue.push((i[0], i[1], i[2] as usize));
                }
                "ExecPuppet" => {
                    let pups: Vec<Pup> = queue.drain(..).map(|(_, who, pc)| Pup { who, pc, wait: 0.0, moving: false, sound: false, done: false }).collect();
                    // Story actors (-N: character asset N) are made when first used.
                    for p in &pups {
                        if (-99..=-1).contains(&p.who) && self.f.ent(p.who).is_none() {
                            self.spawn_actor(p.who);
                        }
                    }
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
                    while !self.f.jobs.is_empty() && !self.skipping {
                        self.field_frame();
                        self.end_frame();
                    }
                }
                "Msg" | "MsgFunfare" => {
                    self.trace_msg = op.s[0].clone();
                    crate::trace::event("msg", &op.s[0]);
                    if op.name == "MsgFunfare" {
                        let m = self.mixer();
                        m.lock().unwrap().push();
                        let tune = if i[2] > 0 { i[2] } else if self.d.game == 1 { 84 } else { 0 };
                        if tune > 0 {
                            self.music(tune);
                        }
                        self.say_key(&op.s[0]);
                        self.unpause_music();
                    } else {
                        let next = code.ops.get(pc).is_some_and(|o| o.name == "Select");
                        let t = self.d.msg(&op.s[0]).to_string();
                        let w = self.d.speaker(&op.s[0]).map(|s| s.to_string());
                        // First number 3: no window (FFVI's narration). The time:
                        // 0 waits for the button; below 0 the message stays up while
                        // the scene goes on, until MsgClose; above 0 it closes by
                        // itself after that many seconds.
                        let bare = i[0] == 3;
                        self.msg_at = i[1].clamp(0, 2);
                        self.f.msg_left = 0.0;
                        if r[0] < 0.0 {
                            let page = self.pages(&t).into_iter().next().unwrap_or_default();
                            self.f.open_msg = Some((w, page, bare, 0.0));
                        } else if r[0] > 0.0 {
                            // The words carry their own timing: each part up to
                            // <AUTO_P> is a page of its own, shown for its
                            // <WAITnn> (hex). Fitted to FFVI's opening in the
                            // original (driver, 2026-12-23): WAIT08 2.4 s,
                            // WAIT10 4.2 s, WAIT18 6.2 s. Parts without a wait
                            // stay as long as their words take to read.
                            let parts: Vec<&str> = t.split("<AUTO_P>").filter(|p| !p.replace("\\n", "").trim().is_empty()).collect();
                            let mut total = 0.0;
                            let n_parts = parts.len();
                            for (k, part) in parts.into_iter().enumerate() {
                                let wait = part.find("<WAIT").and_then(|a| u32::from_str_radix(part[a + 5..].split('>').next().unwrap_or(""), 16).ok()).unwrap_or(0);
                                let n = part.chars().filter(|c| *c != '\n').count() as f32;
                                let mut secs = if bare {
                                    0.0
                                } else if wait > 0 && wait < 0xff {
                                    0.45 + 0.24 * wait as f32
                                } else {
                                    (1.2 + 0.065 * n).clamp(2.4, 6.4)
                                };
                                // The last page holds until the script's own time.
                                if k + 1 == n_parts {
                                    secs = secs.max(r[0] - total);
                                }
                                total += secs;
                                let page = self.pages(part).into_iter().next().unwrap_or_default();
                                self.f.open_msg = Some((w.clone(), page, bare, 0.0));
                                self.wait(secs);
                            }
                            if n_parts == 0 {
                                self.wait(r[0]);
                            }
                            self.f.open_msg = None;
                        } else {
                            self.answers_next = next;
                            self.say_as(&t, w.as_deref(), bare);
                            self.answers_next = false;
                        }
                        if !next {
                            self.f.last_page = None;
                        }
                    }
                }
                "MsgClose" => self.f.open_msg = None,
                "Select" => {
                    // FFVI's questions bring their own answers, two to six.
                    let words: Vec<String> = op.s.iter().filter(|s| self.d.has_msg(s)).map(|s| self.fill_text(self.d.msg(s))).collect();
                    self.question = Some((format!("{} {pc}", self.trace_script), words.len().max(2), 0));
                    // (the third number: the answer first pointed at)
                    answer = self.pick_answer(&words, i[2].max(0) as usize) as i32;
                    self.question = None;
                }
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
                    // In the sepia memory (FFIV's raid on Mysidia) the darkening,
                    // flickers and light coming back around each attack play
                    // BRISK times faster than the script says (owner's request);
                    // the slashes and those who move keep their own pace.
                    if (self.f.sepia || self.f.looks[1].1 > 0.0) && a > 0.0 {
                        self.f.brisk = BRISK;
                    }
                    let secs = r[0] / self.f.brisk.max(1.0);
                    self.f.wash_to = (a, 1.0 / secs.abs().max(0.01));
                    if secs > 0.0 {
                        self.wait(secs);
                    }
                    self.f.wash.1 = a;
                    if a <= 0.0 {
                        self.f.brisk = 1.0;
                    }
                }
                "Flash" => {
                    self.f.flash = (rgba(i).0, 1.0);
                    self.wait(r[0].abs().max(0.05));
                }
                "Shake" => {
                    // The attack itself (it starts with the shaking) keeps its pace.
                    self.f.brisk = 1.0;
                    shake(self, op);
                }
                "SetEntities" => self.set_events(&op.s[0]),
                // The view from the air flies by itself (FFVI's scenes):
                // moves, turns and climbs are lined up, then begun together.
                // A first number 1 gives where the change starts from.
                "AddAirShipMoveTask" => {
                    let pace = SHIP_TILES[(i[0].max(0) as usize).min(4)];
                    self.f.flights.go = Some((r[0].max(0.0), r[1] * pace, r[2] * pace));
                }
                "AddAirShipRotateChangeTask" => {
                    let from = if i[0] == 1 { r[2] } else { self.f.fly.heading };
                    self.f.flights.turn = Some((0.0, r[0].max(0.0), from, from + r[1]));
                }
                "AddAirshipUpDownMoveTask" => {
                    let from = if i[0] == 1 { r[2] / 2.0 } else { self.f.fly.rise };
                    self.f.flights.lift = Some((0.0, r[0].max(0.0), from, r[1] / 2.0));
                }
                "AddAirShipFlightAltitudeChangeTask" => {
                    let from = if i[0] == 1 { r[2] } else { self.f.fly.alt };
                    self.f.flights.climb = Some((0.0, r[0].max(0.0), from, r[1]));
                }
                "StartAirShipAutoManipulate" => {
                    // Begun together; the scene goes on and waits by itself.
                    let new = std::mem::take(&mut self.f.flights);
                    let f = &mut self.f.fly;
                    f.turn = new.turn.or(f.turn);
                    f.climb = new.climb.or(f.climb);
                    f.lift = new.lift.or(f.lift);
                    f.go = new.go.or(f.go);
                }
                // The scene from here may be skipped, to that map, entrance
                // and script; 0 ends it.
                "SetEventSkipMode" => self.skip_to = (i[0] > 0 && !op.s[0].is_empty()).then(|| (i[0], i[1], op.s[0].clone())),
                "FreeRes" | "SetVolume" | "SyncAI" => {}
                "ShowHelpAndExit" => self.controls_help(),
                // The second number 1 tilts the camera there over a moment
                // (the landing at Baron); a time after it is waited for.
                "ChangeView" => {
                    let air = i[0] == 1;
                    if std::env::var_os("FF1_TRACE").is_some() {
                        eprintln!("change view {:?} at frame {}", &i[..2], self.frame);
                    }
                    if i[1] == 1 && air != (self.f.bird && self.f.tilt_to < 1.0) {
                        if air {
                            self.set_bird(true);
                            self.f.tilt = 1.0;
                        } else {
                            self.f.tilt_to = 1.0;
                        }
                    } else if i[1] != 1 {
                        self.set_bird(air);
                        self.f.fly.up = if air { 1.0 } else { 0.0 };
                    }
                    // FFVI's march on Narshe looks so from the first picture.
                    if air && code.ops.iter().any(|o| o.name == "SysCall" && o.s[0] == "スカイボックススクロール：OP") {
                        self.march();
                    }
                    if r[0] > 0.0 {
                        self.wait(r[0]);
                    }
                }
                // Which effect (see `Field::looks`); the second number is 0 to
                // begin and 1 to end it, in r0 seconds.  Sepia tones the map
                // and leaves the people in colour (FFIV's memory of the raid
                // on Mysidia, FFVI's Locke remembering Rachel).
                "ScreenEffect" => {
                    let l = &mut self.f.looks[(i[0] & 3) as usize];
                    l.1 = if i[1] == 0 { 1.0 } else { 0.0 };
                    if i[0] == 2 {
                        // The wave starts at its strongest and dies away.
                        *l = (1.0, 0.0, 1.0);
                    }
                    l.2 = if r[0] > 0.0 { 1.0 / r[0] } else if i[0] == 2 { 1.0 } else { f32::INFINITY };
                    if r[0] <= 0.0 && i[0] != 2 {
                        l.0 = l.1;
                    }
                }
                // A setting of the map's water, from r0 to r1 in r2 seconds.
                "Water" => {
                    let name = op.s[0].clone();
                    self.f.waters.retain(|w| w.0 != i[0] || w.1 != name);
                    self.f.waters.push((i[0], name, r[0], r[1], r[2], 0.0));
                }
                // The area, the place, or "area – place" (MSG_LOCATION_STICK).
                "ShowMapTitle" => {
                    let names: Vec<&str> = op.s[..2].iter().filter(|s| self.d.has_msg(s)).map(|s| self.d.msg(s)).filter(|s| !s.is_empty()).collect();
                    self.f.title = Some((names.join(" – "), 0.0)).filter(|t| !t.0.is_empty());
                }
                "HidePlayer" => {
                    if let Some(e) = self.f.ent(LEADER) {
                        (e.alpha, e.alpha_to) = (0.0, 0.0);
                    }
                }
                "HideMob" | "RestoreMob" => {
                    let to = if op.name == "HideMob" { 0.0 } else { 1.0 };
                    // (up to five who stay in sight)
                    for e in self.f.ents.iter_mut().filter(|e| matches!(e.obj.kind(), 6 | 17) && (e.id == 0 || !i[..5].contains(&e.id))) {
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
                    // The fifth number keeps the party on its chocobo (FFV:
                    // Bartz rides Boko into the meteor site).
                    let keep = i[4] == 1 && self.s.ride == 5;
                    self.s.ride = 1;
                    self.enter_map(i[0], i[1]);
                    if keep {
                        self.s.ride = 5;
                    }
                    if self.f.title.is_none() {
                        self.f.title = title;
                    }
                    // The third number brings the scene onto a world map seen
                    // from the air (FFIV's flight home to Baron); ChangeView 0
                    // ends it as usual.
                    if i[2] == 1 && self.f.map.as_ref().is_some_and(|m| m.wrap) {
                        self.set_bird(true);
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
                    // Plays another script; 1: and comes back.
                    if let Some(c) = Code::load(self, &op.s[0], self.s.at.map) {
                        match self.run_code(Rc::new(c)) {
                            End::Done => {}
                            e => return e,
                        }
                    }
                    // 0: in place of this one.
                    if i[0] == 0 {
                        return End::Done;
                    }
                }
                "Encount" | "EncountBoss" => {
                    let bg = if self.d.is_world(self.s.at.map) { self.d.i("foot_information", self.terrain(), "battle_background_asset_id") } else { 0 };
                    // A lost fight ends the game, unless the script that
                    // follows asks how it went (FFVI: the story goes on).
                    let asks = !op.s[0].is_empty() && Code::load(self, &op.s[0], self.s.at.map).is_some_and(|c| c.ops.iter().any(|o| o.name == "SysCall" && o.s[0] == "戦闘結果取得"));
                    self.may_lose = asks;
                    // One of up to four line-ups.
                    let mut line = i[0];
                    if op.name == "Encount" {
                        let any: Vec<i32> = i[..4].iter().copied().filter(|&p| p > 0).collect();
                        if any.len() > 1 {
                            line = any[self.rng.range(0, any.len() as i32 - 1) as usize];
                        }
                    }
                    let out = self.fight(line, bg, true, op.name == "EncountBoss");
                    self.may_lose = false;
                    self.battle_result = match out {
                        crate::battle::Outcome::Won => 1,
                        crate::battle::Outcome::Lost => 2,
                        crate::battle::Outcome::Fled => 3,
                    };
                    if let (crate::battle::Outcome::Lost, false) = (out, asks) {
                        return End::Title;
                    }
                    self.f.fade = (0xff000000, 1.0);
                    self.f.fade_to = (1.0, 1.0);
                    if op.s[0].is_empty() {
                        self.fade_in(0.3);
                    } else {
                        // Where the party stands afterwards; 0,0: where it
                        // is (FFVI's dragons that roam; estimated).
                        if op.name == "EncountBoss" && (i[1], i[2]) != (0, 0) {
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
                        let key = self.d.found_key(i[0] == 1).to_string();
                        self.say_key(&key);
                    }
                }
                "GetItem" => {
                    self.mark_box();
                    // FFVI's magicite goes with the espers, not the bag.
                    if let crate::data::Kind::Esper(n) = self.d.kind(i[0]) {
                        self.s.espers.insert(n);
                    } else {
                        self.s.give(i[0], i[1].max(1));
                    }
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
                // Amount (0: all), with the fallen, with the petrified, (MP)
                // points instead of charges, who: `External.Misc`.
                "RecoveryHP" | "RecoveryMP" => {
                    let hp = op.name == "RecoveryHP";
                    let charges = matches!(self.d.game, 1 | 3);
                    for c in self.s.meant(i[4]) {
                        if c.cond.contains(&KO()) && i[1] == 0 || c.cond.contains(&STONE()) && i[2] == 0 {
                            continue;
                        }
                        let more = |now: i32, most: i32| if i[0] > 0 { (now + i[0]).min(most) } else { most };
                        if hp {
                            c.cond.remove(&KO());
                            c.hp = more(c.hp, c.mhp);
                        } else if charges {
                            for l in 0..8 {
                                c.charges[l] = more(c.charges[l], c.max_charges[l]);
                            }
                        } else {
                            c.mp = more(c.mp, c.mmp);
                        }
                    }
                }
                // A condition's type (0: all of them) and who.
                "RemoveCondition" => {
                    let types = self.d.t("condition");
                    for c in self.s.meant(i[1]) {
                        c.cond.retain(|&k| i[0] != 0 && types.i(k, "condition_type") != i[0]);
                        if c.hp == 0 && !c.cond.contains(&KO()) {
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
                    if i[0] == 0 || self.d.is_world(m) {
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
                "PlayBGM" => {
                    // A place to start from: from the top again even if it
                    // is playing (the place itself isn't sought).
                    if r[1] > 0.0 {
                        self.mixer().lock().unwrap().music_id = 0;
                    }
                    self.music_with(i[0], r[0]);
                }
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
                // Waits until the tune has played this many seconds (FFVI's
                // opera and ending are cut to the music).  Without sound the
                // same time passes on the scene's own clock.
                "WaitBgmTiming" => {
                    let mx = self.mixer();
                    let played = move || {
                        let m = mx.lock().unwrap();
                        m.played as f32 / m.rate.max(1) as f32
                    };
                    let p0 = played();
                    let mut t = 0.0;
                    loop {
                        // The sound card's count when it plays, else the
                        // time since the tune began.
                        let p = played();
                        let heard = if p > p0 || t < 0.25 && p > 0.0 { p } else { self.time - self.music_began };
                        if heard >= r[0] || t > r[0] || self.probe.contains_key("tunes") {
                            break;
                        }
                        self.field_frame();
                        self.end_frame();
                        t += self.dt;
                    }
                }
                // Music and sounds are read when played; nothing to make ready.
                "ReadyBGM" | "LoadSE" => {}
                // i1 1 holds the place's sound, 0 lets it go on.
                "PauseEnvSe" => self.mixer().lock().unwrap().hold = (i[1] == 1).then_some(ENV_SE),
                // The colour round the map, red, green, blue.
                "BackdropColor" => {
                    if let Some(m) = &self.f.map {
                        m.backdrop.store(0xff000000 | (i[0].clamp(0, 255) as u32) << 16 | (i[1].clamp(0, 255) as u32) << 8 | i[2].clamp(0, 255) as u32, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                "SyncBGM" => {
                    let mut t = 0.0;
                    while !self.mixer().lock().unwrap().music_done() && t < 9.0 {
                        self.field_frame();
                        self.end_frame();
                        t += self.dt;
                    }
                }
                // Scenes seen from the air start on their music alone: the
                // shared field set's engine drone (the propeller) is not heard
                // over the Red Wings in the original's opening.  Their own
                // sounds, like FFI's thunder, still play.
                "PlaySE" if self.f.bird && self.d.s("se_asset", i[0], "se_name") == "ff0_field" => {}
                "PlaySE" => self.se_tag(i[0], i[2], false),
                "StopSE" => self.mixer().lock().unwrap().stop_se(i[0], r[0]),
                // The place's own sound (FFVI's wind on the cliff), round and
                // round at the sound's own volume until StopEnvSe.
                "PlayEnvSe" => {
                    self.mixer().lock().unwrap().stop_se(ENV_SE, 0.02);
                    self.se_tag(i[0], ENV_SE, true);
                }
                "StopEnvSe" => self.mixer().lock().unwrap().stop_se(ENV_SE, r[0].max(0.3)),
                // FFV: the tune at a speed [speed, seconds] (1.4 as the
                // Ronka ruins fall; 1 again); the place's sound at a pitch
                // (0.5).
                "PitchBGM" => self.mixer().lock().unwrap().music_pitch = if r[0] > 0.0 { r[0] } else { 1.0 },
                "PitchEnvSe" => self.mixer().lock().unwrap().pitch_se(ENV_SE, if r[0] > 0.0 { r[0] } else { 1.0 }),
                // FFV: [kind, x, y]: the floor there hurts now; whoever
                // stands on it takes the damage floor's harm (`tile_damage`
                // row 1, 50 HP; estimated reading of the pyramid's traps).
                "ExecDamageFloor" => {
                    if (self.s.at.x, self.s.at.y) == (i[1], i[2]) {
                        let n = self.d.i("tile_damage", 1, "damage_value").max(1);
                        for c in self.s.party.iter_mut().filter(|c| c.alive()) {
                            c.hp = (c.hp - n).max(1);
                        }
                        self.f.flash = (0xffff0000, 0.3);
                    }
                }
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
                "GoToTitle" => {
                    if let Some(s) = self.loading.take() {
                        self.s = *s;
                        return End::Reload;
                    }
                    return End::Title;
                }
                // A vehicle put on the world map: transportation id, map,
                // x, y. Only FFV's chocobo is followed so far (type 11).
                // Type 11 is FFV's Boko, 9 the other games' chocobos (FFV's
                // black one, which flies, apart).
                "SetVehicle" if matches!((self.d.i("transportation", op.i[0], "type_id"), self.d.game), (11, _) | (9, 1..=4 | 6)) => {
                    self.s.mount = op.i[0];
                    self.s.chocobo = Some((op.i[2], op.i[3]));
                    self.s.chocobo_map = op.i[1];
                    self.load_vehicles();
                }
                // FFVI's airships (type 8): where one is parked on a world map.
                "SetVehicle" if self.d.game == 6 && matches!(op.i[0], 4 | 5) => {
                    self.s.set_vehicle = op.i[0];
                    self.s.airship_kind = op.i[0];
                    self.s.airship = Some((op.i[2], op.i[3]));
                    self.s.airship_map = op.i[1];
                    self.load_vehicles();
                }
                "SetVehicle" => self.s.set_vehicle = op.i[0],
                // FFVI: the airship the party is aboard (4 Blackjack, 5 Falcon).
                "OnTheVehicle" if self.d.game == 6 => {
                    self.s.airship_kind = op.i[0];
                    self.load_vehicles();
                }
                "SwitchVehicleActive" => self.s.airship_hidden = op.i[0] == 0,
                "ChangeGpsData" => self.s.gps = op.i[0],
                // Whether the leader's touch scripts run (0 off, 1 on) while
                // the airship scenes play; ours run the scenes' own scripts
                // regardless, so this changes nothing here.
                "ChangeScriptAtOnTrigger" => {}
                // The chocobo's rider-only poses (FFVI): ours draws the rider
                // and the bird as one.
                "SetAnimOnlyJockey" | "ResetAnimOnlyJockey" => {}
                // The chocobo is left behind for good ("Boko, wait here").
                "LoseVehicle" if op.i[0] == self.s.mount && self.s.mount > 0 => {
                    self.s.mount = 0;
                    self.s.chocobo = None;
                    if self.s.ride == 5 {
                        self.s.ride = 1;
                    }
                }
                // FFVI: the airship is gone until a scene sets it out again
                // (Gau's joining only borrows it for a look at the land).
                "LoseVehicle" if self.d.game == 6 && matches!(op.i[0], 4 | 5) => {
                    self.s.airship = None;
                    self.s.airship_hidden = false;
                }
                // The machine the party walks in is given up (FFVI's opening
                // gives it up and takes it again at Narshe's gate).
                "LoseVehicle" => {
                    if op.i[0] == self.s.armor {
                        self.s.armor = 0;
                    }
                }
                // Party members climb into the same machine (FFVI: Biggs
                // and Wedge in their Magitek armor beside Terra).
                "RideVehicleNPC" => {
                    let kind = self.d.i("transportation", op.i[0], "type_id");
                    // FFVI's chocobos seat people and the party on any map.
                    let bird = kind == 9 && self.d.game == 6;
                    let armor = kind == 12;
                    if bird {
                        self.load_ride(op.i[0]);
                    }
                    if op.i[1] < -1000 && bird {
                        (self.s.mount, self.s.ride) = (op.i[0], 5);
                    } else if op.i[1] < -1000 && armor {
                        self.s.armor = op.i[0];
                        // Seated only: Biggs and Wedge show once a SetPos
                        // places them (the original never shows them at
                        // their resting spot on the cliff).
                        self.load_vehicles();
                    } else if op.i[1] < -1000 && op.i[0] == 1 {
                        // Transportation 1 is on foot: out of the machine.
                        self.s.armor = 0;
                    } else if op.i[1] != 0 {
                        // People of the map climb in too: Biggs and Wedge
                        // beside Terra at Narshe's gate ("The esper's gotta be
                        // here"), drawn in their machines like the party.
                        if armor {
                            let asset = self.d.i("transportation", op.i[0], "asset_id");
                            let name = self.d.s("field_character_asset", asset, "asset_name").to_string();
                            self.sheets.get(&name);
                        }
                        let id = op.i[1];
                        // Story actors (-N: character asset N) are made here
                        // if no scene has used them yet; they stay unseen.
                        if (-99..=-1).contains(&id) && self.f.ent(id).is_none() {
                            self.spawn_actor(id);
                        }
                        if let Some(e) = self.f.ent(id) {
                            e.ride = if armor || bird { op.i[0] } else { 0 };
                        }
                    }
                }
                // The last fight's end, into the script's variable 0.
                // Who leads the party just spoken to, by character number.
                "SysCall" if op.s[0] == "RTS：他パーティと会話" => local[0] = self.party_ahead(),
                "SysCall" if op.s[0] == "獣ヶ原にいる" => local[0] = self.on_veldt() as i32,
                "SysCall" if op.s[0] == "戦闘結果取得" => local[0] = self.battle_result,
                "SysCall" if op.s[0] == "光の道判定" => {
                    local[0] = self.light_caught() as i32;
                    if std::env::var_os("FF1_TRACE").is_some() {
                        let m = &self.f.men[0];
                        println!("[{}]     light {:?}, party {},{} facing {}: {}", self.frame, self.f.ents.iter().find(|e| e.id == 16).map(|e| (e.x, e.y)), m.x, m.y, m.dir, local[0]);
                    }
                }
                "SysCall" if op.s[0].starts_with("光の道ポリライン") => self.f.lines_held = op.s[0].ends_with("停止"),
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
    /// Lets the player name a hero (FFVI's name entry in the story).
    fn rename(&mut self, cid: i32) {
        let t = self.d.t("character_default_name");
        let def = t.ids.iter().find(|&&i| t.i(i, "character_id") == cid).map(|&i| crate::data::strip(self.d.msg(t.s(i, "mes_id_name")))).unwrap_or_else(|| self.s.name_of(&self.d, cid));
        let ideas: Vec<String> = (1..=60).map(|n| self.d.msg(&format!("MSG_NAME_LIST_{n:02}")).to_string()).filter(|s| !s.starts_with("MSG_")).collect();
        let screen = self.screen;
        // Back keeps the name offered: a name must be given.
        let name = self.name_entry(&def, &ideas).filter(|n| !n.trim().is_empty()).unwrap_or(def);
        self.screen = screen;
        for c in self.s.party.iter_mut().chain(self.s.reserve.iter_mut()).filter(|c| c.cid == cid) {
            c.name = name.clone();
        }
    }
    /// The Rename Card: one of the party, offered the name they have.
    pub fn rename_someone(&mut self) -> bool {
        let Some(k) = self.pick_member(0, None) else { return false };
        let (cid, now) = (self.s.party[k].cid, self.s.party[k].name.clone());
        self.rename(cid);
        if self.s.party[k].name.trim().is_empty() {
            self.s.party[k].name = now;
        }
        true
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
    /// Leaves a skipped scene: everything of it stops, and the scene its
    /// script named goes on from its map and entrance.
    fn skip_scene(&mut self) -> End {
        self.skipping = false;
        let Some((map, at, script)) = self.skip_to.take() else { return End::Done };
        self.f.jobs.clear();
        self.f.open_msg = None;
        self.f.staff = None;
        self.mixer().lock().unwrap().stop_se(ENV_SE, 0.3);
        if self.f.fade.1 < 1.0 {
            self.fade_out(0xff000000, 0.3);
        }
        self.s.ride = 1;
        self.enter_map(map, at);
        self.f.title = None;
        End::Then(script)
    }
    /// FFVI's march on Narshe: the low camera, Narshe's skybox picture.
    fn march(&mut self) {
        if !self.f.march {
            self.f.sky = crate::bird::Sky::backdrop(&self.d.root.join("map").join("sky"), "nalshe_op").map(Rc::new);
            (self.f.bird, self.f.march, self.f.tilt, self.f.tilt_to) = (true, true, 0.0, 0.0);
        }
    }
    /// One of the scripts' own calls, made from elsewhere.
    pub fn call(&mut self, name: &str) {
        let _ = self.sys_call(name);
    }
    /// FFVI's "layer scroll" calls.
    fn slide_layers(&mut self, what: &str) {
        use crate::field::Leg;
        let set = |s: &mut Self, on: &[usize], at: Option<(f32, f32)>, v: Option<(f32, f32)>| {
            s.f.slide_plan.clear();
            for &n in on {
                s.f.slides[n].at = at.unwrap_or(s.f.slides[n].at);
                s.f.slides[n].v = v.unwrap_or(s.f.slides[n].v);
            }
        };
        let plan = |s: &mut Self, n: usize, first: (f32, f32), then: &[(f32, (f32, f32))]| {
            set(s, &[n], None, Some(first));
            s.f.slide_plan = then.iter().map(|&(t, v)| (t, n, v)).collect();
        };
        match what {
            "停車準備" => set(self, &[0, 1], Some((-400.0, 0.0)), None),
            "停車" => self.slide_legs(&[0, 1], &[Leg { from: (-450.0, 0.0), to: (224.0, 0.0), secs: 12.8, ease: 2 }], &[]),
            "停車中" => set(self, &[0, 1], Some((224.0, 0.0)), None),
            "発車" => {
                // How the first step gathers speed is estimated.
                let leg = |a: f32, b: f32, secs: f32, ease: u8| Leg { from: (a * 16.0, 0.0), to: (b * 16.0, 0.0), secs, ease };
                let legs = [leg(14.0, 15.0, 2.56, 1), leg(15.0, 20.0, 4.0, 0), leg(20.0, 23.0, 1.6, 0), leg(23.0, 26.0, 1.4, 0), leg(26.0, 32.0, 1.4, 0), leg(32.0, 38.0, 1.2, 0)];
                let words = [(3.56, "E0214_03_372_a_06"), (4.61, ""), (7.61, "E0214_03_372_a_07"), (8.56, ""), (8.66, "E0214_03_372_a_08"), (9.71, "")];
                self.slide_legs(&[0, 1], &legs, &words);
                set(self, &[0, 1], None, Some((96.0, 0.0)));
            }
            "中断30450" => set(self, &[0, 1], Some((2000.0, 0.0)), Some((0.0, 0.0))),
            "中断30440_1" => set(self, &[0, 3], Some((-300.0, 0.0)), None),
            "切り離し" => {
                self.slide_legs(&[0, 3], &[Leg { from: (0.0, 0.0), to: (-170.0, 0.0), secs: 6.0, ease: 1 }], &[]);
                set(self, &[0, 3], Some((-320.0, 0.0)), None);
            }
            "砂漠" => set(self, &[0], None, Some((48.0, 0.0))),
            "砂漠停止" => set(self, &[0], None, Some((0.0, 0.0))),
            "フィガロ城" => set(self, &[0], None, Some((0.0, -32.0))),
            "EV" => set(self, &[0, 1, 2], None, Some((0.0, -48.0))),
            "バレンの滝１" => set(self, &[1, 2], None, Some((0.0, 25.0))),
            "バレンの滝２" => set(self, &[1, 2], None, Some((0.0, 60.0))),
            "バレンの滝停止" => set(self, &[1, 2], None, Some((0.0, 0.0))),
            "ブラックジャック１" => set(self, &[0], None, Some((8.0, 32.0))),
            "ブラックジャック２" => set(self, &[0], None, Some((8.0, 60.0))),
            "魔大陸出現" => plan(self, 0, (-16.0, -32.0), &[(1.9, (-2.0, 0.0)), (2.6, (0.0, -32.0))]),
            "モブリズの村崩落" => plan(self, 1, (0.0, 64.0), &[(0.8, (0.0, 2.0)), (1.05, (0.0, 16.0))]),
            "魔大陸脱出地割れ" => plan(self, 0, (-32.0, 0.0), &[(0.8, (-4.0, 0.0)), (1.2, (64.0, 0.0)), (1.6, (-8.0, 0.0))]),
            "魔大陸脱出レテ川" => plan(self, 2, (-32.0, 0.0), &[(0.35, (-10.0, 0.0))]),
            "魔大陸脱出コルツ山" => set(self, &[0], Some((0.0, -100.0)), Some((0.0, -28.0))),
            w if w.contains("初期化") => set(self, &[2], Some((0.0, -128.0)), None),
            w if w.contains("落とす") => self.slide_legs(&[2], &[Leg { from: (0.0, -128.0), to: (0.0, 0.0), secs: 0.35, ease: 0 }], &[]),
            w if w.contains("上げる") => self.slide_legs(&[2], &[Leg { from: (0.0, 0.0), to: (0.0, -128.0), secs: 1.4, ease: 0 }], &[]),
            _ => {}
        }
    }
    /// Moves layers step by step while the scene waits; words come up over it
    /// at their times ("" takes them away).
    fn slide_legs(&mut self, on: &[usize], legs: &[crate::field::Leg], words: &[(f32, &str)]) {
        self.f.slide_plan.clear();
        let mut words = words.iter().peekable();
        let mut gone = 0.0;
        for l in legs {
            let mut t = 0.0;
            loop {
                for &n in on {
                    self.f.slides[n].at = l.at(t);
                }
                while let Some((_, key)) = words.next_if(|w| w.0 <= gone + t) {
                    self.f.open_msg = (!key.is_empty()).then(|| {
                        let text = self.d.msg(key).to_string();
                        let page = self.pages(&text).into_iter().next().unwrap_or_default();
                        (self.d.speaker(key).map(|s| s.to_string()), page, false, 0.0)
                    });
                }
                if t >= l.secs {
                    break;
                }
                let step = 0.03f32.min(l.secs - t).max(0.001);
                self.wait(step);
                t += step.max(self.dt * 0.999);
            }
            gone += l.secs;
        }
    }
    fn sys_call(&mut self, name: &str) -> Option<End> {
        if self.d.game == 5 {
            if let Some(e) = self.five_sys_call(name) {
                return e;
            }
        }
        // Back on their feet after a lost fight the story goes on from
        // ("revive if wiped out", "revive everyone knocked out"): 1 HP.
        if name == "全滅してたら蘇生" || name == "戦闘不能キャラを全て蘇生" {
            let all = name == "戦闘不能キャラを全て蘇生" || self.s.party.iter().all(|c| !c.alive());
            if all {
                for c in self.s.party.iter_mut().filter(|c| !c.alive()) {
                    c.revive(1);
                }
            }
            return None;
        }
        // "Name entry: <hero>" (FFVI names its heroes as they appear: Terra
        // at Arvis's house, Locke, Edgar ...).  The game's default name is
        // offered; a name must be given.
        if let Some(who) = name.strip_prefix("名前入力：").or_else(|| name.strip_prefix("名前入力:")) {
            if let Some(cid) = self.d.ja_names.iter().filter(|(_, n)| who.contains(n.as_str())).max_by_key(|(_, n)| n.chars().count()).map(|p| p.0) {
                self.rename(cid);
            }
            return None;
        }
        // Someone joins or leaves the party (FFII, FFIV, FFV, FFVI). The
        // request names them in Japanese; FFIII's companions only walk along.
        let joins = name.contains("加入");
        if (joins || name.contains("離脱") || name.starts_with("控えに移動")) && !name.contains("同行者") {
            // FFVI's groups and doubles: the ten moogles of the defence, the
            // two ghosts (both nameless), the Mog who chooses a scenario.
            let several: &[i32] = match name.split('：').nth(1) {
                _ if self.d.game != 6 => &[],
                Some("モーグリたち") => &[19, 20, 21, 22, 23, 24, 25, 26, 27, 28],
                Some("ゆうれい-１") => &[17],
                Some("ゆうれい-２") => &[18],
                Some("モグ（ナルシェSIM）") => &[29],
                _ => &[],
            };
            if !several.is_empty() {
                for &cid in several {
                    if joins {
                        self.s.join(&self.d, cid);
                    } else {
                        self.s.leave(cid);
                    }
                }
                self.rebuild_men();
                return None;
            }
            let who = self.d.ja_names.iter().filter(|(_, n)| name.contains(n.as_str())).max_by_key(|(_, n)| n.chars().count()).map(|p| p.0);
            if let Some(cid) = who {
                if joins {
                    self.s.join(&self.d, cid);
                } else {
                    self.s.leave(cid);
                    // FFII puts the leaver's gear in the bag: after the Black
                    // Knights, Leon's Broadsword, Buckler and Leather Armor
                    // are there (original, Altair).
                    if self.d.game == 2 {
                        if let Some(c) = self.s.reserve.iter_mut().find(|c| c.cid == cid) {
                            let mut gear: Vec<i32> = std::mem::take(&mut c.gear).into_iter().filter(|&g| g > 0).collect();
                            // Weapons first, then the rest, as the original lists them.
                            gear.sort_by_key(|&g| !matches!(self.d.kind(g), crate::data::Kind::Weapon(_)));
                            for g in gear {
                                self.s.give(g, 1);
                            }
                        }
                    }
                }
                self.rebuild_men();
                return None;
            }
        }
        // "Open the shop: <place>" (FFVI's Figaro Castle, South Figaro and
        // Mobliz after the fall, the Phantom Train, the lone peddler).  The
        // names are tied to their goods in the original's code; these are the
        // product groups no shop on the maps uses, matched by what they sell
        // and by their prices (Edgar leading halves Figaro's).
        if let Some(place) = name.strip_prefix("ショップを開く:").or_else(|| name.strip_prefix("ショップを開く：")) {
            if let Some(group) = six_shop(place) {
                self.shop(group, "", "");
            }
            return None;
        }
        // "Form a party" (FFVI), one, two or three.
        if name.starts_with("パーティ編成") && self.d.game == 6 {
            let n = if name.contains('３') { 3 } else if name.contains('２') { 2 } else { 1 };
            if n > 1 {
                self.form_parties(n);
            } else {
                // (`OrganizeEnterOperaParty`: Celes and Locke go in any case)
                self.party_select(if name.contains("オペラ") { &[7, 2] } else { &[] });
            }
            self.rebuild_men();
            return None;
        }
        // "RTS: switch the party being played" (the field's party key runs
        // sc_sht_corps, which calls this between a fade out and in).
        // The fight belongs to the party the foe met, whose number is in the
        // map's variable 0; afterwards the one played before goes on.
        if name == "RTS：エンカウントパーティ切替" {
            self.f.before_fight = self.s.slot.max(1);
            let n = self.f.vars[0] as usize + 1;
            if n != self.s.slot.max(1) && self.s.slots.get(n - 1).is_some_and(|s| !s.0.is_empty()) {
                self.switch_slot(n, false);
            }
            return None;
        }
        if name == "RTS：エンカウント前パーティ復元" {
            let n = std::mem::take(&mut self.f.before_fight);
            if n > 0 && n != self.s.slot {
                // Where a scene put the beaten party is where it stays.
                if let Some(e) = self.f.men.first() {
                    (self.s.at.x, self.s.at.y, self.s.at.layer, self.s.at.dir) = (e.tx(), e.ty(), e.layer, e.dir);
                }
                self.switch_slot(n, false);
            }
            return None;
        }
        if name == "RTS：操作パーティ切替" {
            if let Some(n) = self.s.next_slot() {
                self.switch_slot(n, false);
            }
            return None;
        }
        // "Get on the vehicle: Magitek armor" (FFVI's opening).
        if name.starts_with("乗り物に乗る") && name.contains("魔導アーマー") {
            let v = self.s.set_vehicle;
            self.s.armor = if self.d.i("transportation", v, "type_id") == 12 { v } else { 6 };
            self.load_vehicles();
            return None;
        }
        if name.starts_with("乗り物から降りる") {
            self.s.armor = 0;
            if self.s.ride == 5 {
                self.s.ride = 1;
                // The rider steps out on foot again (FFV hides him while
                // Boko stands in his place, then makes him jump off).
                if let Some(e) = self.f.ent(-1001) {
                    (e.alpha, e.alpha_to) = (1.0, 1.0);
                }
                // FFVI's runs off home once left.
                if self.d.game == 6 {
                    self.s.chocobo = None;
                }
            }
            if self.d.game == 6 && self.s.ride == 3 {
                self.leave_ship();
            }
            return None;
        }
        // The leader shows on the bird by riding it.
        if name == "リーダーがチョコボに乗る" {
            return None;
        }
        // FFVI's airships: on board in the view from the air, and off again
        // where it then waits.
        if self.d.game == 6 && name.starts_with("乗り物に乗る") && ["ブラックジャック", "ファルコン", "トランスティナ", "鳥"].iter().any(|n| name.contains(n)) {
            // Esper Terra and the bird that carries the letter fly likewise.
            self.s.flown = if name.contains("ティナ") { 7 } else if name.contains("鳥") { 8 } else { 0 };
            if self.s.flown == 0 {
                self.s.airship_kind = if name.contains("ファルコン") { 5 } else { 4 };
                // Flown once: from now on the wheel leaves the ship where it
                // waits, and asks where to go (`tests/cases/ff6/wheel.toml`).
                self.s.flags.insert((category("TreasureFlag4"), 131 + self.s.airship_kind));
            }
            self.load_vehicles();
            if self.d.is_world(self.s.at.map) {
                (self.s.ride, self.f.air) = (3, 1.0);
                if self.f.bird {
                    self.f.fly.up = 1.0;
                }
            }
            return None;
        }
        // "Get on the vehicle: chocobo" (FFV, Bartz on Boko at the start).
        if name.starts_with("乗り物に乗る") && name.contains("チョコボ") && self.s.chocobo.is_some() {
            self.s.ride = 5;
            // It stands where the scene put it; its rider is there too.
            if let Some((x, y)) = self.s.chocobo.filter(|_| self.d.game == 6 && self.s.chocobo_map == self.s.at.map) {
                (self.s.at.x, self.s.at.y) = (x, y);
                if let Some(e) = self.f.men.first_mut() {
                    (e.x, e.y) = (x as f32, y as f32);
                }
            }
            return None;
        }
        match name {
            "MapEntryRoofControl" => self.f.show_roof = None,
            "タイマー一時停止" => self.s.timer_held = true,
            // "Change script on time-out" (no numbers): the countdown's own
            // script takes over once it reaches zero, which the field
            // already does each frame, in battle too.
            "時間切れでスクリプト変更" => {}
            "タイマー一時停止解除" => self.s.timer_held = false,
            "モノクロフィルターかける" => self.f.mono = true,
            "モノクロフィルターはずす" => self.f.mono = false,
            "荒れた海" => self.f.rough = true,
            "通常の海" => self.f.rough = false,
            // The sky of the view from the air: storm clouds, or the usual.
            // FFVI's march on Narshe under the opening's staff roll: the
            // low camera, Narshe's skybox picture, and the scene holds while
            // the walkers go on (their Lerps take 117 s).
            "スカイボックススクロール：帝国へ" => {
                if let Some(c) = &mut self.f.capital {
                    c.0 = Some(0.0);
                }
                self.wait(CAPITAL_SECS);
            }
            "スカイボックススクロール：OP" => {
                self.march();
                let cards = read_staff(&self.d.root.join("message").join("op_staff.txt"));
                if !cards.is_empty() {
                    self.f.staff = Some((cards, self.time));
                }
                while !self.f.jobs.is_empty() && !self.skipping {
                    self.field_frame();
                    self.end_frame();
                }
            }
            "暗雲スカイボックス" | "通常スカイボックス" => {
                self.f.sky_dark = name == "暗雲スカイボックス";
                self.f.sky = None;
                if self.f.bird {
                    self.set_bird(true);
                }
            }
            "砂嵐表示" => {
                if self.sheets.sand.is_none() {
                    self.sheets.sand = crate::gfx::Img::load(&self.dirs.data.join("map").join("far").join("bg_near_sandstorm.png"));
                }
                self.f.storm_to = 1.0;
            }
            "砂嵐非表示" => self.f.storm_to = 0.0,
            // FFVI slides layers of the map itself: the ghost train, the
            // clouds under the deck, the falls. Places, speeds and times
            // are the original's (Current.LayerScroll*, Scroll*, *PhantomTrain);
            // it holds the scene while a move lasts.
            n if n.starts_with("レイヤースクロール：") => self.slide_layers(&n["レイヤースクロール：".len()..]),
            "全レイヤーのスクロールリセット" => {
                self.f.slides = Default::default();
                self.f.slide_plan.clear();
                self.f.far_speed = (0.0, 0.0);
                self.f.far_shift = (0.0, 0.0);
            }
            n if n.starts_with("背景変更：") => self.f.far_hidden = n.contains("黒") || n.ends_with("FO"),
            n if n.starts_with("瓦礫の塔頂上背景変更：") => self.f.far_hidden = n.contains("消去") || n.ends_with("フェードアウト"),
            "カメラターゲット変更：カメラ" => {
                let (cx, cy) = self.f.cam.unwrap_or_else(|| self.f.men.first().map_or((0.0, 0.0), |e| (e.x, e.y)));
                self.f.cam = Some((cx, cy));
            }
            "カメラターゲット変更：プレイヤー" => self.f.cam = None,
            "UI非表示" => self.f.no_ui = true,
            "ミニマップ表示" => self.f.no_ui = false,
            "セピア中めまい開始" | "セピア中めまい再生中" => self.f.dizzy = true,
            "セピア中めまい終了" => self.f.dizzy = false,
            "タイルカラー変更：白色" => {
                self.f.wash = (0xffffffff, 0.6);
                self.f.wash_to = (0.6, 0.0);
            }
            "タイルカラー変更：原色" => {
                self.f.wash = (0xffffffff, 0.0);
                self.f.wash_to = (0.0, 0.0);
            }
            // FFVI's ending: each hero's name fades or slides in and out,
            // faces of those who join late, and the staff roll in seven
            // pieces, each played and then waited for.
            n if n.starts_with("ED名前") => {
                let who = self.d.ja_names.iter().filter(|(_, j)| n.contains(j.as_str())).max_by_key(|(_, j)| j.chars().count()).map(|p| p.0);
                let step = match n.get("ED名前".len().."ED名前".len() + 2) {
                    Some("FI") => Some(crate::field::EdStep::NameIn),
                    Some("SO") => Some(crate::field::EdStep::NameOut),
                    Some("SI") => Some(crate::field::EdStep::FullIn),
                    Some("FO") => Some(crate::field::EdStep::FullOut),
                    _ => None,
                };
                self.f.ed_name = step.zip(who).map(|(s, c)| (s, c, 0.0));
            }
            n if n.starts_with("顔グラ表示") => {
                self.f.face = n.strip_prefix("顔グラ表示：").and_then(|w| self.d.ja_names.iter().find(|(_, j)| w.contains(j.as_str())).map(|p| p.0));
            }
            n if n.starts_with("スタッフロール再生：") => {
                let k: usize = n["スタッフロール再生：".len()..].chars().filter_map(|c| c.to_digit(10).or_else(|| "０１２３４５６７８９".chars().position(|d| d == c).map(|d| d as u32))).fold(0, |a, d| a * 10 + d as usize);
                let parts = read_roll(&self.d.root.join("message").join("roll"), 7);
                if let Some(lines) = parts.get(k.max(1) - 1).filter(|l| !l.is_empty()) {
                    self.f.roll = Some((lines.clone(), self.time));
                }
            }
            "スタッフロール終了待ち" => {
                while self.f.roll.is_some() && !self.skipping {
                    self.field_frame();
                    self.end_frame();
                }
                self.f.roll = None;
            }
            n if n.starts_with("スタッフロール") || n == "ED上下マスクのみ終了" => {}
            // The mine cart and the Serpent Trench ride along paths kept in
            // the game's code, in the view from the air; ours flies on ahead
            // for the time the rides take (estimated), and the airship's
            // flights to a destination likewise.
            n if n.starts_with("飛空艇目的地移動：") => {
                let to = n.trim_start_matches("飛空艇目的地移動：");
                if let Some(p) = crate::flight_paths::path(to) {
                    self.f.path = Some((p, 0.0));
                    while self.f.path.is_some() {
                        self.field_frame();
                        self.end_frame();
                    }
                }
            }
            n if n.starts_with("トロッコ移動：") || n.starts_with("蛇の道移動：") => {
                let secs = if n.starts_with("トロッコ") { 8.0 } else { 16.0 };
                let tiles = secs * FLIGHT_TILES;
                self.f.cam_mv = Some(Mv { dx: 0.0, dy: -1.0, left: tiles, secs: secs / tiles });
                if !n.starts_with("トロッコ") {
                    self.wait(secs);
                }
            }
            "トロッコ移動終了待" => {
                let left = self.f.cam_mv.as_ref().map_or(0.0, |m| m.left * m.secs);
                self.wait(left);
            }
            // Cid's health on the island (ScenarioVariable 2): the seconds
            // left on the timer. The care script feeds him fish between the
            // two checks; 29 or less and he dies, over 255 and he is well.
            // Away on the world map the clock stands still.
            // (Current.CheckHpAtCidTimer, CheckTimerAtCidTimer, ...)
            "シドタイマー：HPチェック" | "シドタイマー：一時停止" => {
                let left = self.s.timer.as_ref().map_or(0, |t| t.0 as i32);
                if self.s.svars.len() < 3 {
                    self.s.svars.resize(3, 0);
                }
                // (A save loaded outside: the clock stands already, and what
                // is left of it was noted before.)
                if !(name.ends_with("停止") && self.s.timer.is_none()) {
                    self.s.svars[2] = left;
                }
                if name.ends_with("停止") {
                    self.s.timer = None;
                }
            }
            "シドタイマー：タイマーチェック" | "シドタイマー：再開" => {
                let left = self.s.svars.get(2).copied().unwrap_or(0);
                if name.ends_with("再開") && self.s.timer.is_some() {
                    // Still running (a save loaded in the house).
                } else if (30..=255).contains(&left) || name.ends_with("再開") && left != 0 {
                    self.s.timer = Some((left as f32, String::new()));
                    (self.s.timer_hidden, self.s.timer_held, self.s.timer_ways) = (true, false, (true, false));
                } else if !name.ends_with("再開") {
                    self.s.timer = None;
                }
            }
            // Shadow's wait on the Floating Continent: the countdown itself
            // is the script's SetTimer; whether Shadow is waited for is told
            // by the flags the scripts set, so nothing more is kept here.
            "シャドウタイマー設定" | "シャドウタイマー解除" => {}
            // The opera: the performance itself. Its part is given in the
            // map's variable 7, which then tells whether it failed.
            "オペラアセット再生開始" => {
                let failed = self.opera(self.f.vars[7]);
                self.f.vars[7] = i32::from(failed);
            }
            n if n.starts_with("オペラ") => {}
            // FFVI: everyone's (or the reserve's) equipment back into the
            // bag, and the strongest put on everyone.
            "全員の装備を外す" | "控えメンバーの装備を外す" => {
                let all = name == "全員の装備を外す";
                let mut back = Vec::new();
                let members = self.s.reserve.iter_mut().chain(if all { Some(self.s.party.iter_mut()) } else { None }.into_iter().flatten());
                for c in members {
                    for g in c.gear.iter_mut().filter(|g| **g != 0) {
                        back.push(std::mem::take(g));
                    }
                }
                for g in back {
                    self.s.give(g, 1);
                }
            }
            "最強装備" => {
                for k in 0..self.s.party.len() {
                    let (s, d) = (&mut self.s, &self.d);
                    s.equip_best(d, k);
                }
            }
            "マップUI全て表示" => self.f.no_ui = false,
            // The ship waits in the air while the party is inside it.
            "バードビュー情報を保存" => {
                let at = self.f.men.first().map_or((self.s.at.x as f32, self.s.at.y as f32), |e| (e.x, e.y));
                self.s.hangs = Some((self.s.at.map, at.0, at.1, self.f.fly.heading, self.f.fly.alt));
            }
            "バードビュー情報を設定" => {
                if let Some((_, x, y, heading, alt)) = self.s.hangs.take().filter(|h| h.0 == self.s.at.map) {
                    (self.f.fly.heading, self.f.fly.alt) = (heading, alt);
                    self.put_ship(x, y);
                }
            }
            // The words said last go by themselves while the party walks on
            // (FFVI's "hurry it up"): their <WAIT04>, by the fitted times.
            "一定時間後メッセージ消去" => self.f.msg_left = 0.45 + 0.24 * 4.0,
            // The cliff flashes with the ground, which the tile colour does.
            n if n.starts_with("ラストバトルの崖カラー変更") => {}
            "タイマー表示" => self.s.timer_hidden = false,
            n if n.contains("遠景") && (n.ends_with("のみ表示") || n.ends_with("遠景４スクロール")) => {
                self.f.far_hidden = false;
                self.f.far_only = "１２３４".chars().position(|c| n.contains(c)).map(|i| i as u8 + 1);
                if n == "ファルコン号遠景４スクロール" {
                    self.f.far_speed = (192.0, 0.0);
                }
            }
            "魔大陸遠景１フェードアウト" => self.f.far_hidden = true,
            // "Wait for a key or the tune's end": OK goes on at once.
            // The last save is offered; the scene then goes to it or to the title.
            "謎の幻獣戦バトルUI初期化" => {}
            "謎の幻獣戦バトルUI表示" => self.f.fight_windows = true,
            "謎の幻獣戦バトルUI非表示" => self.f.fight_windows = false,
            // Ours switches parties by itself (field.rs) and plays no demo
            // before the title.
            "RTS：マップスクリプト実行" | "現在マップのBGM再生" | "アドバタイズデモからタイトル遷移" => {}
            "AndYou表示" => self.f.ed_name = Some((crate::field::EdStep::AndYou, 0, 0.0)),
            "コンティニュー表示" => self.loading = self.offer_last_save().map(Box::new),
            "キー入力、BGM再生終了待ち" => {
                let until = self.time + 30.0;
                while !self.skipping && self.time < until && !self.hit(crate::platform::OK) {
                    self.field_frame();
                    self.end_frame();
                }
            }
            // Fixed routines with nothing to show in ours: the opera's and
            // the field's leader swaps and party placement, the back-row
            // placing of the last battle's line-up, the bestiary, the demo
            // flag, the airship landing's own show, the bird view's saved
            // settings, smoke following, the map manager and the ending's
            // stand-in copies of the heroes.
            "パペット入れ替え：解除" => self.end_cast(),
            n if n.starts_with("パペット入れ替え：") && self.d.game == 6 => {
                // "２", "３" name the party, "先頭" its leader alone and
                // "先頭以外" the others; the tower's "NPC" kinds are the
                // leaders' stand-ins. The fight's party (バトルパーティ) is
                // the one being played already; the opera's cast stays.
                let leads = n.contains("先頭") && !n.contains("以外");
                let picks: Vec<(usize, usize, usize)> = if n.contains("２・３") {
                    vec![(1, 2, 0), (2, 3, 0)]
                } else if let Some(p) = if n.contains("スロット２") { Some(2) } else if n.contains("スロット３") { Some(3) } else { None } {
                    (if n.contains("以外") { 1 } else { 0 }..if leads { 1 } else { 4 }).map(|k| (k, p, k)).collect()
                } else {
                    vec![]
                };
                self.swap_cast(&picks);
                // Two story figures stand in for those leaders as they drop
                // on Kefka's Tower (sc_e_0966_4): -16 and -15.
                if n.contains("２・３") {
                    self.dress_stand_ins();
                }
            }
            n if n.starts_with("パーティ配置：") && self.d.game == 6 => self.place_parties(&n["パーティ配置：".len()..]),
            n if n.starts_with("パペット入れ替え") || n.starts_with("パーティ配置") || n == "後列配置" => {}
            "後列配置：バナン" => {
                if let Some(c) = self.s.party.iter_mut().find(|c| c.cid == 15) {
                    c.back = true;
                }
            }
            // The best gear for one who joins with nothing on.
            "最強装備：ティナ" | "最強装備：エドガー" => {
                let cid = if name.ends_with("ティナ") { 1 } else { 4 };
                if let Some(k) = self.s.party.iter().position(|c| c.cid == cid) {
                    let (s, d) = (&mut self.s, &self.d);
                    s.equip_best(d, k);
                }
            }
            // Cyan's dream teaches him every Bushido, Duncan Sabin's last Blitz.
            "アビリティ習得：必殺剣" => self.learn_all(3, 124..=131),
            "アビリティ習得：夢幻闘舞" => self.learn_all(6, 139..=139),
            // Terra may use Trance from here on: its command waits for state 56.
            "コマンド追加：トランス" => self.s.trance = true,
            // Cyan's dream: one member goes on alone and finds the others.
            "夢のダンジョン：分離" => {
                let cids: Vec<i32> = self.s.party.iter().map(|c| c.cid).collect();
                self.s.slots = vec![(cids[..1].to_vec(), None), (cids.get(1).copied().into_iter().collect(), None), (cids.get(2..).unwrap_or(&[]).to_vec(), None)];
                self.s.slot = 1;
                let (s, d) = (&mut self.s, &self.d);
                s.take_party(d, &cids[..1]);
                self.rebuild_men();
            }
            "夢のダンジョン：１人目合流" | "夢のダンジョン：２人目合流" => {
                let n = if name.contains('１') { 1 } else { 2 };
                if let Some(slot) = self.s.slots.get_mut(n) {
                    let more = std::mem::take(&mut slot.0);
                    let mut cids: Vec<i32> = self.s.party.iter().map(|c| c.cid).collect();
                    cids.extend(more);
                    let (s, d) = (&mut self.s, &self.d);
                    s.take_party(d, &cids);
                    s.slots[0].0 = cids;
                    if n == 2 {
                        s.slots.clear();
                        s.slot = 0;
                    }
                    self.rebuild_men();
                }
            }
            "コロシアム開始" => {
                if self.coliseum() {
                    return Some(End::Then("sc_e_0676_1".to_string()));
                }
            }
            // After the fight everyone is well again.
            "コロシアム回復" => {
                for c in &mut self.s.party {
                    c.cond.clear();
                    (c.hp, c.mp) = (c.mhp, c.mmp);
                }
            }
            // The Rename Card, used from the bag: whom, then the new name.
            "リネームカード" => {
                self.rename_someone();
            }
            // Nothing to show or keep in ours: the bestiary counts what is
            // fought, a lost defence plays its own scene, and the rest is
            // housekeeping of the original's engine.
            n if ["図鑑登録：", "ゲームオーバー設定：", "Entity更新状態：", "宝箱リセット：", "甲板で常時爆発：", "バトルデータ復元："].iter().any(|p| n.starts_with(p)) => {}
            "図鑑登録" | "ゲームオーバー設定" | "アドバタイズデモフラグを設定" | "Entity更新状態" | "宝箱リセット" | "GPSの対象をプレイヤーに" | "GPSの対象をブラックジャック号に" | "甲板で常時爆発" | "飛空艇着陸時演出開始" | "ダリルの墓" | "夢のダンジョン" | "幻獣界フィルターをかける" | "ラストバトルの崖カラー変更" | "芝居のセリフ練習メッセージ表示" | "バトルデータ復元" | "コマンド追加" | "アビリティ習得" => {}
            n if n.starts_with("煙エフェクト追従") || n.starts_with("非同期マップマネージャー") || n.starts_with("エンディング用") => {}
            // FFV's Guardian Tree: its crown with a hole round the party takes
            // the place of the whole one; its shadow goes.
            "長老の木近景：マスクあり" => {
                self.show_near(2, true);
                self.show_near(3, false);
            }
            "デスゲイズ配置" => self.place_deathgaze(),
            "長老の木影非表示" => self.show_near(1, false),
            // The tents' roofs open round the party in 0.35 s, and close.
            n if n.starts_with("帝国軍陣地マスク") => {
                let to = if n.ends_with("なし") || n.ends_with("縮小") { 0.0 } else { 1.0 };
                let slow = n.ends_with("拡大") || n.ends_with("縮小");
                self.f.hole = (if slow { self.f.hole.0 } else { to }, to, 1.0 / 0.35);
            }
            // FFV: a crystal hands out a job.
            n if n.starts_with("ジョブ開放：") => self.open_job(&n["ジョブ開放：".len()..]),
            // FFV's memories in sepia (100 uses); the "not under the black
            // colour fade" kind is the same picture here.
            n if n.starts_with("特殊セピア設定") || n.starts_with("特殊セピア(") => self.f.sepia = true,
            "特殊セピア解除" => self.f.sepia = false,
            // Known and left out: the near layer (we draw no near
            // pictures), the path of light in the dream, Owzer's painting
            // puzzle and the like, and status effect sparkles on the map.
            "近景１：表示" | "霧を表示" => self.show_near(1, true),
            "霧を非表示に" | "フェードアウト：霧" => self.show_near(1, false),
            n if n.starts_with("瓦礫の塔頂上近景変更") => self.show_near(1, !n.contains("消去")),
            n if n.starts_with("近景１") || n == "瓦礫の塔近景１スクロール" => {}
            // Something of the map's that goes on by itself every few seconds:
            // the floors that come and go in the Cave to the Sealed Gate, the
            // doors of Owzer's mansion (`Current.SetGimmickTimer...`).
            "ギミック開始：sc_e_0443" => self.f.start_gimmick("sc_e_0443_t", 3.0),
            "ギミック開始：sc_e_0444" => self.f.start_gimmick("sc_e_0444_t", 3.0),
            "ギミック開始：アウザーの館" => self.f.start_gimmick("sc_e_1063_t", 1.0),
            "ギミック解除：sc_e_0443" => self.f.gimmicks.retain(|g| g.0 != "sc_e_0443_t"),
            "ギミック解除：sc_e_0444" => self.f.gimmicks.retain(|g| g.0 != "sc_e_0444_t"),
            "ギミック解除：アウザーの館" => self.f.gimmicks.retain(|g| g.0 != "sc_e_1063_t"),
            n if n.starts_with("光の道") || n.starts_with("ギミック") || n == "状態異常エフェクト" => {}
            "屋根(開く)" => {
                self.f.show_roof = Some(false);
                self.f.roof = 0.0;
            }
            "教会：人数確認" => {
                let dead: Vec<usize> = (0..self.s.party.len()).filter(|&i| self.s.party[i].cond.contains(&KO()) || self.s.party[i].cond.contains(&STONE())).collect();
                self.f.vars[0] = dead.len().min(2) as i32;
                self.f.church = dead.first().copied();
                self.f.blanks.who = dead.first().map_or(String::new(), |&i| self.s.party[i].name.clone());
            }
            "教会：対象選択" => {
                let dead: Vec<usize> = (0..self.s.party.len()).filter(|&i| self.s.party[i].cond.contains(&KO()) || self.s.party[i].cond.contains(&STONE())).collect();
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
            // FFV's shops opened by a person rather than a counter, tied to
            // their goods in the original's code: Tule's (the same goods as
            // its counters, groups 1 and 16), Karnak's cut-price stalls (4
            // and 19: Karnak's goods for less, one at a time) and the Great
            // Trench's (14 and 28, which no counter sells).  Matched by
            // what they sell (estimated).
            "トゥールの村：武器屋" => self.shop(1, "", ""),
            "トゥールの村：防具屋" => self.shop(16, "", ""),
            "カルナック：武器屋" => self.shop(4, "", ""),
            "カルナック：防具屋" => self.shop(19, "", ""),
            "大海溝：武器屋" => self.shop(14, "", ""),
            "大海溝：防具屋" => self.shop(28, "", ""),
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
            // FFII's opening lines, "OP①：…" to "OP⑩：…", in the order of its story text.
            // FFIII's prologue and the lines after the first crystal: longer
            // lines, each left up for about seven seconds (estimated from the
            // original's opening, recorded 2026-12-23).
            n if self.d.game == 3 && (n.starts_with("PRL：") || n.starts_with("OP：")) => {
                let keys: &[&str] = match n.trim_start_matches("PRL：").trim_start_matches("OP：") {
                    "そのグルガン族の男は…" => &["E0001_00_999_a_01"],
                    "世界の光の源である…" => &["E0001_00_999_a_02"],
                    "これから訪れるものに…" => &["E0001_00_999_a_03"],
                    "それはとてつもなく…" => &["E0001_00_999_a_04"],
                    "４つの魂が…" => &["E0001_00_999_a_05"],
                    "４人の少年たちは…" => &["E0001_00_999_a_06"],
                    "大地震でクリスタルが…" => &["E0001_00_999_a_07"],
                    "４人は探検気分…" => &["E0001_00_999_a_08"],
                    "４人は光の中で…" => &["E0008_00_155_a_08"],
                    "さあ、闇を振り払い…" => &["E0008_00_155_a_09"],
                    "クリスタルの光を…" => &["E0008_00_155_a_10", "E0008_00_155_a_11"],
                    _ => &[],
                };
                for k in keys {
                    let t = self.d.msg(k).to_string();
                    self.caption_for(&t, 7.0);
                }
            }
            n if self.d.game == 2 && n.starts_with("OP") => {
                const KEYS: [&str; 10] = [
                    "E0001_00_999_a_01",
                    "E0001_01_014_a_01",
                    "E0001_01_014_a_02",
                    "E0001_01_014_a_03",
                    "E0001_01_014_a_04",
                    "E0001_02_043_a_01",
                    "E0001_02_043_a_02",
                    "E0001_02_001_a_03",
                    "E0001_02_001_a_04",
                    "E0001_02_001_a_05",
                ];
                if let Some(k) = n.chars().nth(2).and_then(|c| "①②③④⑤⑥⑦⑧⑨⑩".chars().position(|d| d == c)) {
                    let t = self.d.msg(KEYS[k]).to_string();
                    self.caption(&t);
                }
            }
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
            _ => {
                if std::env::var_os("FF1_TRACE").is_some() {
                    eprintln!("not handled: SysCall {name}");
                }
            }
        }
        None
    }
    /// A centred line over the scene that fades in and out by itself.
    pub fn caption(&mut self, text: &str) {
        self.caption_for(text, 2.6);
    }
    /// The same, left up for `show` seconds in all.
    pub fn caption_for(&mut self, text: &str, show: f32) {
        let lines = crate::gfx::wrap(text, 560);
        let mut t = 0.0f32;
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

/// FFVI's shops opened by name: their product group.
impl Game {
    /// FFV's own SysCalls (docs/ff5/SCRIPTS.md); None when the name isn't one.
    fn five_sys_call(&mut self, name: &str) -> Option<Option<End>> {
        match name {
            // The escape countdowns' tune goes faster (Karnak, the Ronka
            // ruins): the speed PitchBGM gives the same moment, 1.4.
            "BGMテンポアップ設定" => self.mixer().lock().unwrap().music_pitch = 1.4,
            "BGMテンポアップ解除" => self.mixer().lock().unwrap().music_pitch = 1.0,
            // Exdeath's castle: one of 16 doors' worth of places, at random.
            "エクスデス城ルーレット" => self.f.vars[0] = self.rng.range(0, 15),
            // Whether the Beastmaster holds a caught Cornago (monster 97,
            // MSG_MON_NAME_97), traded for the Cornago Jar.
            "コルナゴを捕まえてるか" => self.f.vars[0] = i32::from(self.s.caught == 97),
            "コルナゴ消費" => self.s.caught = 0,
            // The ending keeps who stood in the last fight and brings them
            // back after the credits.
            "パーティ保存" => self.s.kept_party = self.s.party.iter().map(|c| c.cid).collect(),
            "パーティ復元" => {
                let cids = self.s.kept_party.clone();
                if !cids.is_empty() {
                    let d = &self.d;
                    self.s.take_party(d, &cids);
                    self.rebuild_men();
                }
            }
            "UIを非表示にする" => self.f.no_ui = true,
            // The ending's scene for who is still standing after Neo
            // Exdeath: sc_e_0162_14 when all four are, otherwise one of
            // b-o by who fell (their lines 33-36: Bartz, Lenna, Faris,
            // Krile; read from which lines each scene has).
            "エンディングスクリプト分岐" => {
                let fell: Vec<i32> = [1, 2, 4, 5].iter().enumerate().filter(|(_, &cid)| self.s.party.iter().any(|c| c.cid == cid && !c.alive())).map(|(k, _)| 33 + k as i32).collect();
                let table: [(&str, &[i32]); 15] = [
                    ("", &[]), ("b_", &[33, 36]), ("c_", &[33, 35]), ("d_", &[33, 34]), ("e_", &[33]),
                    ("f_", &[33, 34, 36]), ("g_", &[33, 35, 36]), ("h_", &[36]), ("i_", &[34, 35, 36]), ("j_", &[35, 36]),
                    ("k_", &[35]), ("l_", &[34, 36]), ("m_", &[34, 35]), ("n_", &[34]), ("o_", &[33, 34, 35]),
                ];
                let tag = table.iter().find(|t| t.1 == fell.as_slice()).map_or("", |t| t.0);
                if let Some(c) = Code::load(self, &format!("sc_e_0162_{tag}14"), self.s.at.map) {
                    return Some(match self.run_code(Rc::new(c)) {
                        End::Done => None,
                        e => Some(e),
                    });
                }
            }
            n if n.starts_with("操作キャラ変更") => {
                let who = self.d.ja_names.iter().filter(|(_, j)| n.contains(j.as_str())).max_by_key(|(_, j)| j.chars().count()).map(|p| p.0);
                if let Some(k) = who.and_then(|cid| self.s.party.iter().position(|c| c.cid == cid)) {
                    let c = self.s.party.remove(k);
                    self.s.party.insert(0, c);
                    self.rebuild_men();
                }
            }
            // Known and left out, with nothing of their own to show in
            // ours: the PR's tutorial pages, the Moore forest's elder tree
            // close-up and shadow, the ending's camera offsets and its
            // epilogue page, the flying fortress's explosions, the Jachol
            // cave and pyramid floor gimmicks' own layers, the old man's
            // picture in Lix.
            n if n.starts_with("チュートリアル") || n.starts_with("エンディングオフセット") || n.starts_with("空中要塞爆発") || n.starts_with("ジャコールのギミック") || n.starts_with("ピラミッド") => {}
            "物知り爺さん表示" | "エピローグメッセージ" | "ギルガメ抽選" => {}
            _ => return None,
        }
        Some(None)
    }
}

fn six_shop(place: &str) -> Option<i32> {
    let edgar = place.contains("エドガー先頭");
    if place.starts_with("フィガロ城") {
        let left = place.ends_with("_左");
        let stage = if place.contains("崩壊後") { 2 } else if place.contains("城移動可能後") { 1 } else { 0 };
        let groups = [[(1, 2), (83, 84)], [(22, 23), (85, 86)], [(68, 69), (87, 88)]];
        let (l, r) = groups[stage][edgar as usize];
        return Some(if left { l } else { r });
    }
    let kind = |w, a, r, i| {
        if place.contains("武器屋") {
            Some(w)
        } else if place.contains("防具屋") {
            Some(a)
        } else if place.contains("アクセサリー屋") {
            Some(r)
        } else if place.contains("道具屋") {
            Some(i)
        } else {
            None
        }
    };
    if place.starts_with("サウスフィガロ") {
        return if edgar { kind(89, 90, 91, 92) } else { kind(64, 65, 66, 67) };
    }
    if place.starts_with("モブリズ") {
        return kind(10, 11, 12, 9);
    }
    match place {
        "魔列車" => Some(13),
        "一軒家_行商" => Some(8),
        _ => None,
    }
}

/// The opening's staff cards (`op_staff.txt`): each line a card, its text
/// with `<color="#rrggbb">` and `<b>` marks and `\n` between lines.
fn read_staff(path: &std::path::Path) -> Vec<Vec<(String, u32)>> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    // The last card is empty: nothing shows while it would.
    text.lines().filter_map(|row| row.split_once('\t')).map(|(_, body)| staff_lines(body)).collect()
}

/// One staff entry's lines with their colours (<color="#rrggbb"> tags,
/// \n between lines; other tags such as <b> are dropped).
fn staff_lines(body: &str) -> Vec<(String, u32)> {
    let mut lines: Vec<(String, u32)> = vec![(String::new(), 0xffffffff)];
    let (mut colour, mut stack) = (0xffffffffu32, vec![]);
    let mut rest = body.trim_end();
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("\\n") {
            lines.push((String::new(), colour));
            rest = r;
        } else if rest.starts_with('<') {
            let end = rest.find('>').unwrap_or(rest.len() - 1);
            let tag = &rest[1..end];
            if let Some(hex) = tag.strip_prefix("color=\"#").map(|h| h.trim_end_matches('"')) {
                stack.push(colour);
                colour = 0xff000000 | u32::from_str_radix(hex, 16).unwrap_or(0xffffff);
            } else if tag == "/color" {
                colour = stack.pop().unwrap_or(0xffffffff);
            }
            rest = &rest[end + 1..];
        } else {
            let ch = rest.chars().next().unwrap();
            let last = lines.last_mut().unwrap();
            if last.0.is_empty() {
                last.1 = colour;
            }
            last.0.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    lines.retain(|l| !l.0.trim().is_empty());
    lines
}

/// The ending's staff roll, as the game's pages list it (message/roll):
/// every page's names in order, blank lines where a page has STUFF_SIGN,
/// shared out over the `parts` pieces the ending plays one by one.  The
/// pages' columns and logos are left out; the names run in one column.
pub fn read_roll(dir: &std::path::Path, parts: usize) -> Vec<Vec<(String, u32)>> {
    let Ok(names) = std::fs::read_to_string(dir.join("stuff_ja.txt")) else { return vec![] };
    let names: std::collections::HashMap<&str, &str> = names.lines().filter_map(|l| l.split_once('\t')).collect();
    let mut pages: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .map(|r| r.flatten().map(|e| e.path()).filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.as_bytes().first().is_some_and(u8::is_ascii_digit))).collect())
        .unwrap_or_default();
    pages.sort();
    let mut out = vec![vec![]; parts.max(1)];
    let n = pages.len().max(1);
    for (k, p) in pages.iter().enumerate() {
        let part = &mut out[k * parts.max(1) / n];
        let Ok(text) = std::fs::read_to_string(p) else { continue };
        let mut rest = text.as_str();
        while let Some(i) = rest.find("\"STUFF_") {
            let tail = &rest[i + 1..];
            let end = tail.find('"').unwrap_or(tail.len());
            let id = &tail[..end];
            match names.get(id) {
                Some(body) if id != "STUFF_SIGN" => part.extend(staff_lines(body)),
                _ => part.push((String::new(), 0)),
            }
            rest = &tail[end..];
        }
        part.extend([(String::new(), 0), (String::new(), 0)]);
    }
    out
}

impl Game {
    /// FFVI: leaves the party being played where it stands and takes up
    /// party `n` (where it was left, unless `stay`).
    /// Someone learns a run of abilities at once.
    fn learn_all(&mut self, cid: i32, abilities: std::ops::RangeInclusive<i32>) {
        if let Some(c) = self.s.party.iter_mut().chain(&mut self.s.reserve).find(|c| c.cid == cid) {
            for a in abilities {
                if !c.known.contains(&a) {
                    c.known.push(a);
                }
            }
        }
    }
    pub fn switch_slot(&mut self, n: usize, stay: bool) {
        self.s.store_slot();
        while self.s.slots.len() < n {
            self.s.slots.push((vec![], None));
        }
        // One takes the other's place: nobody stays behind (Celes would bar
        // the way out of her dressing room).  Only parties that a scene has
        // placed, and that the player switches between, stand about.
        if stay {
            if let Some(s) = self.s.slot.checked_sub(1).and_then(|k| self.s.slots.get_mut(k)) {
                s.1 = None;
            }
        }
        self.s.slot = n;
        let (cids, at) = self.s.slots[n - 1].clone();
        if !cids.is_empty() {
            let (s, d) = (&mut self.s, &self.d);
            s.take_party(d, &cids);
        }
        match at {
            // On the same map only the party's own place changes.
            Some(at) if !stay && at.map == self.s.at.map && !self.f.men.is_empty() => {
                self.s.at = at;
                let e = &mut self.f.men[0];
                (e.x, e.y, e.layer, e.dir, e.mv) = (at.x as f32, at.y as f32, at.layer, at.dir, None);
            }
            Some(at) if !stay && at != self.s.at => {
                let m = match &self.f.map {
                    Some(m) if m.id == at.map => m.clone(),
                    _ => match crate::map::Map::load(&self.d, at.map) {
                        Ok(m) => std::rc::Rc::new(m),
                        Err(_) => return,
                    },
                };
                // The sets of the map left stay behind with it.
                if m.id != self.s.at.map {
                    self.s.events.clear();
                }
                self.put_on_map(m, at);
            }
            _ => {}
        }
        self.rebuild_men();
    }
}
