//! Walking about: people, doors, chests, ships, steps and encounters.
use crate::data::Kind;
use crate::fx::{self, Effect, Scene, Show};
use crate::game::Game;
use crate::gfx::{self, Opt, O};
use crate::map::{draw_frame, draw_frame_in_trees, read_objs, Map, Obj, Sheet};
use crate::platform as pad;
use crate::rules::{Place, POISON, STONE};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

/// Whether a wall object stops a way of travelling; a wall that names no
/// vehicle stops them all (MECHANICS.md, "Movement and camera").
fn blocks_ride(ids: &str, ride: i32) -> bool {
    let ids = ids.trim();
    ids.is_empty() || ids.split(',').any(|s| s.trim().parse() == Ok(ride))
}
/// Kinds of world-map ground that count as forest (MECHANICS.md, "Movement").
const FOREST: [i32; 2] = [7, 9];
/// Seconds per tile (MECHANICS.md, "Movement").
/// Every speed moves the map by whole dots each frame (1, 2 or 4), so that it
/// glides without stuttering.
pub const WALK: f32 = 16.0 / 60.0;
pub const FAST: f32 = WALK / 2.0;
pub const SHIP: f32 = WALK / 2.0;
pub const AIRSHIP: f32 = WALK / 4.0;
/// Seconds a strolling townsperson takes for one tile (anim logs: 16 dots in
/// about 0.27 s, i.e. one dot a frame).
pub const NPC_STEP: f32 = 16.0 / 60.0;

/// Directions are numbered 0 up, 1 right, 2 down, 3 left.
pub const DX: [i32; 4] = [0, 1, 0, -1];
pub const DY: [i32; 4] = [-1, 0, 1, 0];
pub fn dir_of_bits(b: i32) -> u8 {
    match b {
        1 => 0,
        2 => 1,
        8 => 3,
        _ => 2,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Mv {
    pub dx: f32,
    pub dy: f32,
    pub left: f32,
    pub secs: f32,
}

/// Anything with a place and a picture.
#[derive(Clone)]
pub struct Ent {
    pub id: i32,
    pub x: f32,
    pub y: f32,
    pub layer: u8,
    pub dir: u8,
    pub sheet: Option<Rc<Sheet>>,
    /// An effect in place of a picture: "lasting" ones always play, "spark"
    /// ones when the story calls for them.
    pub fx: &'static str,
    pub film: Option<Arc<Effect>>,
    pub show: Option<Rc<RefCell<Show>>>,
    pub anim: String,
    /// Extra walking picture set by a script instead of the direction.
    pub forced: bool,
    pub t: f32,
    /// How fast the picture moves: more than 1 when hurrying.
    pub pace: f32,
    pub repeat: i32,
    pub cycle: f32,
    pub mv: Option<Mv>,
    pub alpha: f32,
    pub alpha_to: f32,
    pub alpha_step: f32,
    pub obj: Obj,
    pub solid: bool,
    pub idle: f32,
    pub push: f32,
    pub over: bool,
}
impl Ent {
    pub fn blank(id: i32) -> Ent {
        Ent {
            id,
            x: 0.0,
            y: 0.0,
            layer: 2,
            dir: 2,
            sheet: None,
            fx: "",
            film: None,
            show: None,
            anim: String::new(),
            forced: false,
            t: 0.0,
            pace: 1.0,
            repeat: 0,
            cycle: 0.0,
            mv: None,
            alpha: 1.0,
            alpha_to: 1.0,
            alpha_step: 1000.0,
            obj: Obj::default(),
            solid: false,
            idle: 0.0,
            push: 0.0,
            over: false,
        }
    }
    pub fn tx(&self) -> i32 {
        self.x.round() as i32
    }
    pub fn ty(&self) -> i32 {
        self.y.round() as i32
    }
    pub fn at(&self, x: i32, y: i32) -> bool {
        if self.alpha_to <= 0.0 {
            return false;
        }
        match self.mv {
            // While walking both tiles are taken.
            Some(m) => (self.tx() == x && self.ty() == y) || ((self.x + m.dx * m.left).round() as i32 == x && (self.y + m.dy * m.left).round() as i32 == y),
            None => self.tx() == x && self.ty() == y,
        }
    }
    pub fn go(&mut self, dir: usize, tiles: f32, secs: f32) {
        self.mv = Some(Mv { dx: DX[dir] as f32, dy: DY[dir] as f32, left: tiles, secs });
    }
    /// A slanting step: one tile sideways and one up or down together, in the
    /// time of a straight one, which keeps both ways on whole dots.
    pub fn go_slant(&mut self, side: usize, rise: usize, secs: f32) {
        self.mv = Some(Mv { dx: DX[side] as f32, dy: DY[rise] as f32, left: 1.0, secs });
    }
    fn update(&mut self, dt: f32) {
        self.t += dt * self.pace;
        if self.alpha != self.alpha_to {
            let d = (self.alpha_to - self.alpha).clamp(-self.alpha_step * dt, self.alpha_step * dt);
            self.alpha += d;
        }
        if let Some(m) = &mut self.mv {
            let d = (dt / m.secs).min(m.left);
            self.x += m.dx * d;
            self.y += m.dy * d;
            m.left -= d;
            if m.left <= 0.0001 {
                self.x = self.x.round();
                self.y = self.y.round();
                self.mv = None;
            }
        }
    }
    pub fn set_anim(&mut self, name: &str, repeat: i32, cycle: f32) {
        self.anim = name.trim().to_string();
        self.forced = !name.is_empty();
        self.t = 0.0;
        self.repeat = repeat;
        self.cycle = cycle;
    }
    pub fn anim_secs(&self) -> f32 {
        if self.cycle > 0.0 {
            return self.cycle;
        }
        self.sheet.as_ref().and_then(|s| s.anims.get(&self.anim)).map_or(0.0, |a| a.cycle)
    }
    /// An effect that belongs to the screen, not to a place on the map.
    fn on_screen(&self) -> bool {
        self.film.is_some() && self.obj.i("screen") != 0
    }
    /// Picture name for the way this one faces.
    fn facing(&self) -> &'static str {
        ["WalkB", "WalkR", "Default", "WalkL"][self.dir as usize & 3]
    }
}

#[derive(Default, Clone)]
pub struct Blanks {
    pub gil: i32,
    pub who: String,
    pub item: String,
    pub num: i32,
}

/// The map now being walked and everything showing on it.
#[derive(Default)]
pub struct Field {
    pub map: Option<Rc<Map>>,
    pub ents: Vec<Ent>,
    /// The party; the first is the one that walks.
    pub men: Vec<Ent>,
    pub cam: Option<(f32, f32)>,
    /// Screen colour and strength, and where it is heading.
    pub fade: (u32, f32),
    pub fade_to: (f32, f32),
    pub wash: (u32, f32),
    pub wash_to: (f32, f32),
    pub flash: (u32, f32),
    pub shake: (f32, f32),
    pub open: HashSet<i32>,
    pub region_of: HashMap<(i32, i32), i32>,
    /// Areas whose pictures run from last to first: shut is the last one.
    pub backward: HashSet<i32>,
    /// When an area began to change, if it was seen doing so.
    pub opened_at: HashMap<i32, f32>,
    pub show_roof: Option<bool>,
    pub roof: f32,
    pub vars: [i32; 32],
    pub picked: i32,
    pub blanks: Blanks,
    pub title: Option<(String, f32)>,
    pub last_page: Option<(Option<String>, Vec<String>)>,
    /// Steps still to walk before the next fight.
    pub need: i32,
    pub walked: i32,
    pub encounters_wait: bool,
    pub church: Option<usize>,
    pub jobs: Vec<crate::script::Job>,
    pub cam_mv: Option<Mv>,
    pub jobs_cam_moving: bool,
    pub event: bool,
    pub air: f32,
    pub busy_steps: i32,
    /// The last picture of a step has just been shown.
    pub fresh: bool,
    /// Buttons pressed during a step, answered when it ends.
    pub asked: u32,
    pub leaving: bool,
    pub pending_box: i32,
    /// Dark, quick waves, and sand blowing over the picture (opening scene).
    pub rough: bool,
    pub storm: f32,
    pub storm_to: f32,
    /// The small map, made when a map is entered.
    pub small: Option<crate::map::Small>,
    pub chart: Option<crate::minimap::Chart>,
}

pub const LEADER: i32 = -1001;
fn gw() -> i32 {
    crate::game::W
}

impl Field {
    pub fn ent(&mut self, id: i32) -> Option<&mut Ent> {
        if id < -1000 {
            return self.men.get_mut((-1001 - id) as usize);
        }
        self.ents.iter_mut().find(|e| e.id == id)
    }
}

impl Game {
    pub fn map(&self) -> Rc<Map> {
        self.f.map.clone().expect("a map is loaded")
    }
    pub fn man(&self) -> &Ent {
        &self.f.men[0]
    }

    /// The picture of the party member who leads.
    pub fn leader_sheet(&mut self, who: usize) -> Option<Rc<Sheet>> {
        let job = self.s.party.get(who)?.job;
        self.job_sheet(job)
    }
    pub fn job_sheet(&mut self, job: i32) -> Option<Rc<Sheet>> {
        let t = self.d.t("character_asset");
        let fid = t.ids.iter().copied().find(|&i| t.i(i, "job_id") == job && t.i(i, "character_id") == 1).map_or(job, |i| t.i(i, "field_character_asset_id"));
        let name = self.d.s("field_character_asset", fid, "asset_name").to_string();
        self.sheets.get(&name)
    }

    /// Loads a map and stands the party on one of its entry points.
    pub fn enter_map(&mut self, map: i32, point: i32) {
        let m = match &self.f.map {
            Some(m) if m.id == map => m.clone(),
            _ => Rc::new(Map::load(&self.d, map).unwrap_or_else(|e| panic!("{e}"))),
        };
        let (mut x, mut y, mut dir, mut layer) = (m.w / 2, m.h / 2, 2, 2);
        let found = m.objs.iter().find(|o| o.kind() == 0 && o.name.starts_with("PointIn") && o.i("object_id") == point).or_else(|| m.objs.iter().find(|o| o.kind() == 0 && o.i("object_id") == point && point != 0));
        if let Some(o) = found {
            (x, y, layer) = (o.x, o.y, o.layer);
            dir = dir_of_bits(o.i("direction"));
            if o.i("title_type") > 0 {
                let t = self.d.msg(o.s("title_id")).to_string();
                self.f.title = Some((t, 0.0)).filter(|t| !t.0.is_empty() && t.0 != "None");
            }
        } else if map == 1 {
            (x, y) = self.world_exit(point).unwrap_or((145, 157));
        }
        self.s.events.clear();
        self.put_on_map(m, Place { map, x, y, layer, dir });
    }
    fn world_exit(&self, _point: i32) -> Option<(i32, i32)> {
        None
    }
    pub fn put_on_map(&mut self, m: Rc<Map>, at: Place) {
        let new = self.s.at.map != at.map || self.f.men.is_empty();
        self.s.at = at;
        let title = self.f.title.take();
        let fade = self.f.fade;
        let blanks = std::mem::take(&mut self.f.blanks);
        let walked = if new { 0 } else { self.f.walked };
        self.f = Field { map: Some(m.clone()), title, fade, blanks, walked, need: 0, ..Field::default() };
        self.f.fade_to = (fade.1, 1000.0);
        self.roll_steps();
        if m.id == 1 {
            // The canoe, the airship and the ship are drawn from these.
            for ride in 2..=4 {
                let asset = self.d.i("transportation", ride, "asset_id");
                let name = self.d.s("field_character_asset", asset, "asset_name").to_string();
                self.sheets.get(&name);
            }
        }
        for who in 0..4 {
            let mut e = Ent::blank(LEADER - who as i32);
            (e.x, e.y, e.layer, e.dir) = (at.x as f32, at.y as f32, at.layer, at.dir);
            e.sheet = self.leader_sheet(who);
            if who > 0 {
                (e.alpha, e.alpha_to) = (0.0, 0.0);
            }
            self.f.men.push(e);
        }
        for o in m.objs.iter().filter(|o| o.kind() == 1) {
            for y in o.y..o.y + o.h.max(1) {
                for x in o.x..o.x + o.w.max(1) {
                    self.f.region_of.insert((x, y), o.region());
                    if o.i("reverse") != 0 {
                        self.f.backward.insert(o.region());
                    }
                }
            }
        }
        for o in m.objs.iter().filter(|o| o.kind() == 7) {
            if self.box_open(o) {
                self.f.open.insert(o.i("link_object_id"));
            }
        }
        self.f.roof = if at.layer == 0 { 0.0 } else { 1.0 };
        let objs = m.objs.clone();
        self.add_ents(&objs);
        let rt: Vec<(i32, i32)> = {
            let t = self.d.t("resident_mapobject");
            t.ids.iter().map(|&i| (t.i(i, "entity_id"), t.i(i, "mapobject_id"))).collect()
        };
        for (id, asset) in rt {
            let mut e = Ent::blank(id);
            (e.x, e.y, e.alpha, e.alpha_to) = (-99.0, -99.0, 0.0, 0.0);
            self.dress(&mut e, asset);
            self.f.ents.push(e);
        }
        for n in self.s.events.clone() {
            let o = read_objs(&m.dir.join(format!("{}.json", n.to_lowercase())));
            self.add_ents(&o);
        }
    }
    /// Swaps the story people standing on this map.
    pub fn set_events(&mut self, name: &str) {
        let m = self.map();
        let old: Vec<String> = std::mem::take(&mut self.s.events);
        for n in old {
            let ids: Vec<i32> = read_objs(&m.dir.join(format!("{}.json", n.to_lowercase()))).iter().map(|o| o.i("entity_id")).collect();
            self.f.ents.retain(|e| !ids.contains(&e.id) || e.id == 0);
        }
        let o = read_objs(&m.dir.join(format!("{}.json", name.to_lowercase())));
        let ids: Vec<i32> = o.iter().map(|o| o.i("entity_id")).collect();
        self.f.ents.retain(|e| !ids.contains(&e.id) || e.id == 0);
        self.add_ents(&o);
        self.s.events.push(name.to_string());
        // Event layers can bring their own triggers with them.
        for o in o.iter().filter(|o| o.kind() == 1) {
            for y in o.y..o.y + o.h.max(1) {
                for x in o.x..o.x + o.w.max(1) {
                    self.f.region_of.insert((x, y), o.region());
                    if o.i("reverse") != 0 {
                        self.f.backward.insert(o.region());
                    }
                }
            }
        }
        for o in o.iter().filter(|o| o.kind() == 7) {
            if self.box_open(o) {
                self.f.open.insert(o.i("link_object_id"));
            }
        }
    }
    pub fn dress(&mut self, e: &mut Ent, asset: i32) {
        let n = self.d.s("mapobject", asset, "asset_name").to_string();
        if n.starts_with("ef_") {
            e.fx = if e.obj.i("play_on_awake") != 0 { "lasting" } else { "spark" };
            e.film = self.fx.lock().unwrap().get(&n.to_lowercase());
            e.show = None;
        } else {
            e.sheet = self.sheets.get(&n);
        }
    }
    fn add_ents(&mut self, objs: &[Obj]) {
        for o in objs {
            // Doors, exits and the like stay part of the map; the rest can act.
            let mut e = Ent::blank(o.i("entity_id"));
            (e.x, e.y, e.layer, e.dir) = (o.x as f32, o.y as f32, o.layer, dir_of_bits(o.i("direction")));
            e.obj = o.clone();
            match o.kind() {
                5 | 6 | 7 | 10 | 11 | 17 => {
                    self.dress(&mut e, o.i("asset_id"));
                    e.solid = o.i("collision") != 0 || matches!(o.kind(), 6 | 17);
                    e.idle = self.rng.range(0, 100) as f32 / 40.0;
                    e.over = o.i("front") != 0;
                    e.repeat = -1;
                }
                _ => {}
            }
            self.f.ents.push(e);
        }
    }
    pub fn box_open(&self, o: &Obj) -> bool {
        self.s.flag(5, o.i("flag_id"))
    }

    // ---- showing ------------------------------------------------------
    /// Moves everything on for one frame and draws the map into `hi`.
    pub fn field_frame(&mut self) {
        self.field_update();
        self.show_field();
    }
    fn show_field(&mut self) {
        self.draw_field();
        if self.screen == "walk" && !self.f.event && self.f.fade.1 <= 0.0 {
            self.hud();
        }
    }
    pub fn field_update(&mut self) {
        let dt = self.dt;
        crate::script::run_jobs(self);
        for e in self.f.ents.iter_mut().chain(self.f.men.iter_mut()) {
            e.update(dt);
        }
        self.play_effects();
        let toward = |v: &mut (u32, f32), to: (f32, f32)| {
            let d = (to.0 - v.1).clamp(-to.1 * dt, to.1 * dt);
            v.1 += d;
        };
        let (a, b) = (self.f.fade_to, self.f.wash_to);
        toward(&mut self.f.fade, a);
        toward(&mut self.f.wash, b);
        self.f.storm += (self.f.storm_to - self.f.storm).clamp(-dt * 2.0, dt * 2.0);
        self.f.flash.1 = (self.f.flash.1 - dt * 4.0).max(0.0);
        let inside = self.f.show_roof.map_or(self.f.men.first().is_some_and(|m| m.layer == 0), |r| !r);
        let to = if inside { 0.0 } else { 1.0 };
        self.f.roof += (to - self.f.roof).clamp(-dt * 6.0, dt * 6.0);
        if let Some(t) = &mut self.f.title {
            t.1 += dt;
            if t.1 > 2.8 {
                self.f.title = None;
            }
        }
        if !self.f.event {
            self.wander();
        }
    }
    /// People stroll about inside their own area.
    fn wander(&mut self) {
        let Some(m) = self.f.map.clone() else { return };
        for i in 0..self.f.ents.len() {
            let e = &self.f.ents[i];
            if e.mv.is_some() || e.obj.i("move_type") == 0 || !matches!(e.obj.kind(), 6 | 17) {
                continue;
            }
            let wait = match e.obj.i("move_interval_id") {
                1 => 3.15,
                2 => 1.575,
                3 => 6.3,
                4 => 9.45,
                _ => continue,
            };
            self.f.ents[i].idle += self.dt;
            if self.f.ents[i].idle < wait {
                continue;
            }
            self.f.ents[i].idle = 0.0;
            let d = self.rng.range(0, 3) as usize;
            let e = &self.f.ents[i];
            let (x, y, layer, area) = (e.tx() + DX[d], e.ty() + DY[d], e.layer, e.obj.i("link_object_id"));
            let inside = m.objs.iter().filter(|o| o.kind() == 13 && o.i("object_id") == area).any(|o| o.covers(x, y));
            self.f.ents[i].dir = d as u8;
            if inside && !m.wall(x, y, layer) && !self.someone_at(x, y, i as i32) && !self.f.men[0].at(x, y) && !m.objs.iter().any(|o| matches!(o.kind(), 3 | 4 | 8 | 2) && o.covers(x, y)) {
                // A tile in 16 frames, as the townspeople of the anim logs walk.
                self.f.ents[i].go(d, 1.0, NPC_STEP);
            }
        }
    }
    fn someone_at(&self, x: i32, y: i32, not: i32) -> bool {
        let lay = self.f.men.first().map_or(2, |m| m.layer);
        self.f.ents.iter().enumerate().any(|(i, e)| i as i32 != not && e.solid && e.at(x, y) && (not >= 0 || e.layer == lay || self.map().walls.iter().filter(|w| !w.is_empty()).count() < 2))
    }
    pub fn camera(&self) -> (i32, i32) {
        let (x, y) = self.f.cam.unwrap_or_else(|| self.f.men.first().map_or((0.0, 0.0), |m| (m.x, m.y)));
        let (mut cx, mut cy) = ((x * 16.0).round() as i32 + 8 - self.lo.w / 2, (y * 16.0).round() as i32 + 8 - self.lo.h / 2);
        // The view stops at the edges of a place, and the party walks on alone.
        if let Some(m) = self.f.map.as_ref().filter(|m| !m.wrap) {
            let stop = |c: i32, spare: i32| if spare <= 0 { spare / 2 } else { c.clamp(0, spare) };
            (cx, cy) = (stop(cx, m.w * 16 - self.lo.w), stop(cy, m.h * 16 - self.lo.h));
        }
        if self.f.shake.0 > 0.0 {
            let a = self.f.shake.0;
            let k = (self.time * 40.0).sin() * a;
            if self.f.shake.1 > 0.0 {
                cx += k as i32;
            } else {
                cy += k as i32;
            }
        }
        (cx, cy)
    }
    /// Keeps the effects that are in view going.
    fn play_effects(&mut self) {
        let (dt, seed) = (self.dt, self.frame as u32);
        let (cx, cy) = self.camera();
        let size = self.f.map.as_ref().filter(|m| m.wrap).map(|m| ((m.w * 16) as f32, (m.h * 16) as f32));
        for (i, e) in self.f.ents.iter_mut().enumerate() {
            let Some(film) = &e.film else { continue };
            let (mut x, mut y) = (e.x * 16.0 - cx as f32, e.y * 16.0 - cy as f32);
            if let Some((w, h)) = size {
                x = (x + w / 2.0).rem_euclid(w) - w / 2.0;
                y = (y + h / 2.0).rem_euclid(h) - h / 2.0;
            }
            let near = e.on_screen() || ((-64.0..384.0).contains(&x) && (-64.0..304.0).contains(&y));
            if !near || e.alpha <= 0.0 || (e.fx == "spark" && !e.forced) {
                continue;
            }
            let here = fx::Spot { x: 0.0, y: 0.0, w: 0.0, h: 0.0, ..fx::Spot::default() };
            let show = e.show.get_or_insert_with(|| Rc::new(RefCell::new(Show::new(film.clone(), (0, here), &[(0, here)], false, seed.wrapping_mul(31) + i as u32))));
            let on = show.borrow_mut().step(dt);
            if !on && e.fx == "spark" && e.repeat > 0 {
                e.forced = false;
            }
        }
    }
    /// The field as it looks right now, `w` by `h` dots around the same middle,
    /// with or without the party.
    pub fn field_shot(&mut self, w: i32, h: i32, party: bool) -> gfx::Img {
        let keep = std::mem::replace(&mut self.lo, gfx::Img::new(w, h));
        self.lo.clear(0xff000000);
        let men = if party { vec![] } else { std::mem::take(&mut self.f.men) };
        if !party {
            // The view stays where the party is.
            let cam = self.f.cam;
            self.f.cam = cam.or(men.first().map(|m| (m.x, m.y)));
            self.paint_field();
            self.f.cam = cam;
            self.f.men = men;
        } else {
            self.paint_field();
        }
        std::mem::replace(&mut self.lo, keep)
    }
    /// The party's figure alone, on foot or in whatever it rides.
    pub fn draw_leader(&self, lo: &mut gfx::Img) {
        let (cx, cy) = self.camera();
        // The same middle, whatever the size of the picture.
        let (cx, cy) = (cx + (self.lo.w - lo.w) / 2, cy + (self.lo.h - lo.h) / 2);
        let Some(e) = self.f.men.first().filter(|e| e.alpha > 0.0) else { return };
        let (x, y) = (e.x * 16.0 - cx as f32, e.y * 16.0 - cy as f32);
        if self.s.ride != 1 && self.s.at.map == 1 {
            self.draw_ride(lo, e, x, y);
        } else {
            self.draw_ent(lo, e, x, y, O);
        }
    }
    pub fn draw_field(&mut self) {
        if self.f.map.is_none() {
            self.hi.clear(0xff000000);
            return;
        }
        self.paint_field();
        self.lo.double_to(&mut self.hi);
        if let Some((t, at)) = self.f.title.clone() {
            let w = gfx::text_w(&t) + 60;
            if at > 0.2 {
                self.hi.window((640 - w) / 2, 40, w, 42);
                self.hi.text_c(320, 54, &t, gfx::WHITE);
            }
        }
        if self.f.flash.1 > 0.0 {
            self.hi.fade(self.f.flash.0, self.f.flash.1);
        }
        if self.f.fade.1 > 0.0 {
            self.hi.fade(self.f.fade.0, self.f.fade.1);
        }
    }
    fn paint_field(&mut self) {
        let Some(m) = self.f.map.clone() else { return };
        let (cx, cy) = self.camera();
        let ms = (self.time * 1000.0) as u32;
        let mut lo = std::mem::replace(&mut self.lo, gfx::Img::new(0, 0));
        m.draw_far(&mut lo, cx, cy, self.time, self.f.rough);
        let (open_set, regions, backward, began, now) = (&self.f.open, &self.f.region_of, &self.f.backward, &self.f.opened_at, self.time);
        let open = |x: i32, y: i32| match m.norm(x, y).and_then(|p| regions.get(&p)) {
            None => -1,
            Some(r) if open_set.contains(r) == backward.contains(r) => 0,
            Some(r) if backward.contains(r) => 1_000_000,
            Some(r) => began.get(r).map_or(1_000_000, |t| ((now - t) * 1000.0) as i32 + 1),
        };
        m.draw_layer(&mut lo, 0, cx, cy, ms, &open);
        if m.id != 1 {
            self.draw_ents(&mut lo, cx, cy, 0);
        }
        m.draw_layer(&mut lo, 1, cx, cy, ms, &open);
        self.draw_ents(&mut lo, cx, cy, 1);
        if self.f.roof >= 1.0 {
            m.draw_layer(&mut lo, 2, cx, cy, ms, &open);
            self.draw_ents(&mut lo, cx, cy, 2);
            m.draw_layer(&mut lo, 3, cx, cy, ms, &open);
        } else if self.f.roof > 0.0 {
            let mut up = lo.clone();
            m.draw_layer(&mut up, 2, cx, cy, ms, &open);
            m.draw_layer(&mut up, 3, cx, cy, ms, &open);
            let a = (self.f.roof * 256.0) as u32;
            lo.part(&up, 0, 0, up.w, up.h, 0, 0, Opt { alpha: a, ..O });
        }
        self.draw_ents(&mut lo, cx, cy, 9);
        if self.f.storm > 0.0 {
            self.draw_storm(&mut lo);
        }
        if self.f.wash.1 > 0.0 {
            lo.fade(self.f.wash.0, self.f.wash.1);
        }
        for e in self.f.ents.iter().filter(|e| e.on_screen()) {
            self.draw_ent(&mut lo, e, 152.0, 112.0, O);
        }
        self.lo = lo;
    }
    /// Two sheets of blown sand pass over the picture at different speeds.
    fn draw_storm(&self, lo: &mut gfx::Img) {
        let Some(s) = self.sheets.sand.as_ref() else { return };
        for (vx, vy, a) in [(150.0, 46.0, 150.0), (260.0, 82.0, 100.0)] {
            let (ox, oy) = ((self.time * vx) as i32 % s.w, (self.time * vy) as i32 % s.h);
            let mut y = oy - s.h;
            while y < lo.h {
                let mut x = ox - s.w;
                while x < lo.w {
                    lo.part(s, 0, 0, s.w, s.h, x, y, Opt { alpha: (self.f.storm * a) as u32, ..O });
                    x += s.w;
                }
                y += s.h;
            }
        }
    }
    /// The map on paper in the corner of towns and caves.
    fn paper_map(&mut self, m: &Map) {
        use crate::minimap::{Chart, Paper, Signs};
        if self.paper.is_none() {
            let d = self.dirs.data.join("effect");
            self.paper = Paper::small(&d).map(|p| (p, Signs::load(&d)));
        }
        let Some((paper, signs)) = &self.paper else { return };
        let c = self.f.chart.get_or_insert_with(|| Chart::small(m));
        let e = &self.f.men[0];
        let at = (e.x * 16.0 + 8.0, e.y * 16.0 + 8.0);
        c.show(&mut self.hi, paper, signs, m, (gw() - 18 - paper.side(), 18), at, Some(e.dir));
    }
    /// The small map and the hint in the corner, while walking about.
    fn hud(&mut self) {
        if self.settings.minimap && self.s.ride != 0 {
            let m = self.map();
            if m.id != 1 {
                self.paper_map(&m);
            } else {
                let s = self.f.small.get_or_insert_with(|| m.small(132));
                let (x, y) = (gw() - 18 - s.img.w, 18);
                self.hi.blit(&s.img, x, y);
                let (px, py) = s.spot(self.s.at.x, self.s.at.y, s.img.w, s.img.h);
                let (px, py) = (x + px, y + py);
                self.hi.tri(px, py, 6, self.f.men[0].dir, 0xff400808);
                self.hi.tri(px, py, 5, self.f.men[0].dir, 0xffff2020);
            }
        }
        let t = self.d.msg("MSG_SYSTEM_CS_0_036").to_string();
        let x = gw() - 20 - gfx::text_w(&t);
        self.hi.text(x, 444, &t, gfx::WHITE);
        self.key_cap(crate::ui::Key::Pause, x - 34, 441);
    }
    /// Draws the people of one layer from back to front; 9 = those above all.
    fn draw_ents(&self, lo: &mut gfx::Img, cx: i32, cy: i32, layer: u8) {
        let m = self.f.map.as_ref().unwrap();
        // Effects in rooms one can't see into stay below the roof.
        let hidden = |e: &Ent| e.layer == 0 && self.f.roof >= 1.0;
        let mut v: Vec<(&Ent, bool)> = self.f.ents.iter().map(|e| (e, false)).chain(self.f.men.iter().rev().map(|e| (e, true))).filter(|(e, _)| e.alpha > 0.0 && !e.on_screen() && if e.over && !(e.film.is_some() && hidden(e)) { layer == 9 } else { e.layer == layer && layer != 9 }).collect();
        v.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        for (e, man) in v {
            let (mut x, mut y) = (e.x * 16.0 - cx as f32, e.y * 16.0 - cy as f32);
            if m.id == 1 && e.obj.w > 1 {
                // Castles and the like stand in the middle of the ground they cover.
                x += (e.obj.w - 1) as f32 * 8.0;
            }
            if m.wrap {
                let (w, h) = ((m.w * 16) as f32, (m.h * 16) as f32);
                x = (x + w / 2.0).rem_euclid(w) - w / 2.0;
                y = (y + h / 2.0).rem_euclid(h) - h / 2.0;
            }
            if x < -64.0 || y < -64.0 || x > lo.w as f32 + 64.0 || y > lo.h as f32 + 64.0 {
                continue;
            }
            let o = Opt { alpha: (e.alpha * 256.0) as u32, ..O };
            if man && e.id == LEADER && self.s.ride != 1 && m.id == 1 {
                self.draw_ride(lo, e, x, y);
                continue;
            }
            self.draw_ent(lo, e, x, y, o);
        }
        if layer == 2 && m.id == 1 {
            // The ship and the airship wait where they were left.
            for (ride, p) in [(4, self.s.ship), (3, self.s.airship)] {
                if let (Some((sx, sy)), true) = (p, self.s.ride != ride) {
                    let mut e = Ent::blank(0);
                    (e.x, e.y, e.dir) = (sx as f32, sy as f32, 3);
                    let (w, h) = (m.w * 16, m.h * 16);
                    let x = (sx * 16 - cx + w / 2).rem_euclid(w) - w / 2;
                    let y = (sy * 16 - cy + h / 2).rem_euclid(h) - h / 2;
                    self.draw_vehicle(lo, ride, &e, x as f32, y as f32, 0.0);
                }
            }
        }
    }
    fn draw_ride(&self, lo: &mut gfx::Img, e: &Ent, x: f32, y: f32) {
        self.draw_vehicle(lo, self.s.ride, e, x, y, self.f.air);
    }
    fn draw_vehicle(&self, lo: &mut gfx::Img, ride: i32, e: &Ent, x: f32, y: f32, air: f32) {
        let asset = self.d.i("transportation", ride, "asset_id");
        let name = self.d.s("field_character_asset", asset, "asset_name");
        let Some(s) = self.sheets.peek(name) else { return };
        let key = ["WalkB", "WalkR", "Default", "WalkL"][e.dir as usize & 3];
        let Some(a) = s.anims.get(key).or_else(|| s.anims.get("Default")) else { return };
        if air > 0.0 {
            if let Some(sh) = s.rects.get("Shadow_00") {
                lo.part(&s.img, sh.0, sh.1, sh.2, sh.3, x as i32 + (16 - sh.2) / 2, y as i32 + 16 - sh.3, Opt { alpha: 140, ..O });
            } else {
                lo.fill(x as i32 + 2, y as i32 + 10, 12, 4, 0x60000000);
            }
        }
        draw_frame(lo, s, a.frame(self.time, -1), x, y - air * 24.0, O);
    }
    fn draw_ent(&self, lo: &mut gfx::Img, e: &Ent, x: f32, y: f32, o: Opt) {
        match e.fx {
            "lasting" | "spark" => {
                let Some(show) = e.show.as_ref().filter(|_| e.alpha > 0.0) else { return };
                let mut scene = Scene::default();
                show.borrow().scene(0, &mut scene);
                let (dx, dy) = (x + e.obj.off.0 + 8.0 - fx::MIDDLE.0, y + e.obj.off.1 + 8.0 - fx::MIDDLE.1);
                let mut at = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
                for v in &mut scene.v {
                    v.x += dx;
                    v.y += dy;
                    v.c[3] *= e.alpha;
                    at = [at[0].min(v.x), at[1].min(v.y), at[2].max(v.x), at[3].max(v.y)];
                }
                // Painted on a sheet of its own first, as parts of an effect can
                // wipe out others; only as large as it has to be.
                let (x0, y0) = (at[0].max(0.0) as i32, at[1].max(0.0) as i32);
                let (x1, y1) = (at[2].min(lo.w as f32).ceil() as i32, at[3].min(lo.h as f32).ceil() as i32);
                if x1 <= x0 || y1 <= y0 {
                    return;
                }
                for v in &mut scene.v {
                    v.x -= x0 as f32;
                    v.y -= y0 as f32;
                }
                let mut spot = gfx::Img::new(x1 - x0, y1 - y0);
                let rows = |y: i32| ((y0 + y) * lo.w + x0) as usize..((y0 + y) * lo.w + x1) as usize;
                for (y, r) in spot.px.chunks_mut((x1 - x0) as usize).enumerate() {
                    r.copy_from_slice(&lo.px[rows(y as i32)]);
                }
                crate::fx_paint::paint(&scene, &mut spot, Some(&mut Vec::new()));
                for (y, r) in spot.px.chunks((x1 - x0) as usize).enumerate() {
                    let at = rows(y as i32);
                    lo.px[at].copy_from_slice(r);
                }
                return;
            }
            _ => {}
        }
        let Some(s) = &e.sheet else { return };
        let key = if e.forced && s.anims.contains_key(&e.anim) { e.anim.as_str() } else { e.facing() };
        let Some(a) = s.anims.get(key).or_else(|| s.anims.get("Default")).or_else(|| s.anims.values().next()) else { return };
        let speed = if e.forced && e.cycle > 0.0 { a.cycle / e.cycle } else { 1.0 };
        let man = e.id < -1000;
        // The party and people who stroll about change their walking picture
        // with the step itself (anim logs of the original): the first picture
        // of the pair for the first half of each tile, the second for the
        // other half and while standing. People who stay put step in place.
        let stroller = man || (e.obj.i("move_type") != 0 && matches!(e.obj.kind(), 6 | 17));
        let f = if stroller && !e.forced && a.frames.len() == 2 {
            let first = e.mv.is_some_and(|m| m.left - (m.left - 0.0001).floor() > 0.5);
            &a.frames[if first { 0 } else { 1 }]
        } else {
            let t = if man && e.mv.is_none() && !e.forced { 0.0 } else { e.t * speed };
            a.frame(t, if e.forced { e.repeat } else { -1 })
        };
        if man && self.in_trees(e) {
            draw_frame_in_trees(lo, s, f, x, y, o);
        } else {
            draw_frame(lo, s, f, x, y, o);
        }
        if man && self.s.party.get((LEADER - e.id) as usize).is_some_and(|c| c.cond.contains(&STONE)) {
            draw_frame(lo, s, f, x, y, Opt { tint: (0xff808080, 200), ..o });
        }
    }

    // ---- steps ----------------------------------------------------------
    fn roll_steps(&mut self) {
        let (a, b) = (self.d.i("map", self.s.at.map, "required_steps_min"), self.d.i("map", self.s.at.map, "required_steps_max"));
        self.f.need = self.rng.range(a, b);
        self.f.walked = 0;
    }
    /// Whether a walker of the party is in a forest of the world map, where
    /// the lower part of its figure shows through the trees.
    fn in_trees(&self, e: &Ent) -> bool {
        let Some(m) = self.f.map.as_ref().filter(|m| m.id == 1) else { return false };
        if self.s.ride != 1 {
            return false;
        }
        let Some((x, y)) = m.norm(e.x.round() as i32, e.y.round() as i32) else { return false };
        FOREST.contains(&m.terrain_at(x, y))
    }
    /// What sort of ground the party stands on (world map only).
    pub fn terrain(&self) -> i32 {
        self.map().terrain_at(self.s.at.x, self.s.at.y)
    }
    fn can_step(&self, dir: usize) -> Step {
        self.can_step_from((self.s.at.x, self.s.at.y), dir)
    }
    /// Whether the party, standing on a tile, could step off it one way.
    fn can_step_from(&self, from: (i32, i32), dir: usize) -> Step {
        let m = self.map();
        let Some((nx, ny)) = m.norm(from.0 + DX[dir], from.1 + DY[dir]) else { return Step::No };
        if m.id == 1 {
            let t = m.terrain_at(nx, ny);
            let free = |r: i32| !m.blocked_for(nx, ny, r) && !self.gate_closed(from, (nx, ny), r, dir);
            return match self.s.ride {
                3 => Step::Go,
                4 => {
                    if free(4) && self.d.i("transportation_group", 4, &type_col(t)) == 1 {
                        Step::Go
                    } else if self.d.i("landing_group", 2, &type_col2(t)) == 1 {
                        if t == 10 {
                            if self.s.canoe {
                                Step::Ride(2)
                            } else {
                                Step::No
                            }
                        } else {
                            Step::Ride(1)
                        }
                    } else {
                        Step::No
                    }
                }
                _ => {
                    if self.s.ship == Some((nx, ny)) {
                        Step::Ride(4)
                    } else if free(1) && self.d.i("transportation_group", 1, &type_col(t)) == 1 && !self.someone_at(nx, ny, -1) {
                        if self.s.ride == 2 {
                            Step::Ride(1)
                        } else {
                            Step::Go
                        }
                    } else if self.s.canoe && free(2) && self.d.i("transportation_group", 2, &type_col(t)) == 1 {
                        if self.s.ride == 1 {
                            Step::Ride(2)
                        } else {
                            Step::Go
                        }
                    } else {
                        Step::No
                    }
                }
            };
        }
        if m.step_blocked(from.0, from.1, dir, self.man().layer) || self.someone_at(nx, ny, -1) {
            return Step::No;
        }
        Step::Go
    }
    /// Castle sides and the canal: edges closed to some ways of travel.
    fn gate_closed(&self, from: (i32, i32), to: (i32, i32), ride: i32, dir: usize) -> bool {
        let shut = |x: i32, y: i32, side: usize| {
            self.f.ents.iter().any(|e| {
                e.obj.kind() == 19
                    && e.obj.covers(x, y)
                    && blocks_ride(e.obj.s("target_transportation_ids"), ride)
                    && crate::map::edge(e.obj.i("collision_type") as u8, side)
            })
        };
        shut(to.0, to.1, (dir + 2) % 4) || shut(from.0, from.1, dir)
    }
    /// Whether the party can cut across to the tile diagonally ahead.  Both
    /// ways round the corner must be open, so nobody slips between two walls,
    /// past a person, or changes vehicle on the slant.
    fn can_slant(&self, side: usize, rise: usize) -> bool {
        let at = (self.s.at.x, self.s.at.y);
        let m = self.map();
        let goes = |from: (i32, i32), dir: usize| matches!(self.can_step_from(from, dir), Step::Go);
        let Some(to) = m.norm(at.0 + DX[side], at.1 + DY[rise]) else { return false };
        // Doorways and the ends of bridges only work when stepped on.
        let marks = |x: i32, y: i32| [4, 8].map(|k| self.f.ents.iter().any(|e| e.obj.kind() == k && e.obj.covers(x, y)));
        let there = marks(to.0, to.1);
        [(side, rise), (rise, side)].iter().all(|&(a, b)| {
            let Some(mid) = m.norm(at.0 + DX[a], at.1 + DY[a]) else { return false };
            let passed = marks(mid.0, mid.1);
            goes(at, a) && goes(mid, b) && (0..2).all(|k| !passed[k] || there[k])
        })
    }
    /// Which way to go when two arrows are held and the slant is closed:
    /// along the wall, the way the party was already going if both are open.
    fn along(&self, side: usize, rise: usize) -> usize {
        let open = |d: usize| matches!(self.can_step(d), Step::Go);
        match (open(side), open(rise)) {
            (true, true) if self.s.at.dir as usize == rise => rise,
            (false, true) => rise,
            _ => side,
        }
    }

    /// One step of the field loop.  Returns false when the title is wanted.
    pub fn field_loop(&mut self) -> crate::script::Flow {
        use crate::script::Flow;
        loop {
            self.f.event = false;
            let map_music = self.field_music();
            self.music(map_music);
            self.screen = "walk";
            if std::mem::take(&mut self.f.fresh) {
                self.p.hit |= std::mem::take(&mut self.f.asked);
            } else {
                self.field_frame();
                self.end_frame();
            }
            if self.f.men[0].mv.is_some() {
                continue;
            }
            // Shortcuts used only when pictures of a screen are wanted.
            if let Some(n) = self.probe.remove("go_shop") {
                self.shop(n / 1000, "", "");
                continue;
            }
            if let Some(n) = self.probe.remove("go_fight") {
                let boss = self.probe.remove("go_boss").is_some();
                if self.fight(n / 1000, n % 1000, false, boss) == crate::battle::Outcome::Lost {
                    return Flow::Title;
                }
                self.f.fade_to = (0.0, 4.0);
                continue;
            }
            if let Some(n) = self.probe.remove("go_map") {
                match self.travel(n / 1000, n % 1000, 0) {
                    Flow::Go => continue,
                    f => return f,
                }
            }
            if self.hit(pad::MINI) {
                self.settings.minimap = !self.settings.minimap;
                self.move_sound();
            }
            // Hurrying is for towns and dungeons only.
            if self.hit(pad::WALKRUN) && self.s.at.map != 1 {
                self.settings.run = !self.settings.run;
                let n = if self.settings.run { 21 } else { 22 };
                self.tell(&format!("MSG_SYSTEM_CS_0_{n:03}"));
            }
            if self.hit(pad::FIGHTS) {
                self.settings.encounters = !self.settings.encounters;
                let n = if self.settings.encounters { 19 } else { 20 };
                self.tell(&format!("MSG_SYSTEM_CS_0_{n:03}"));
            }
            if self.hit(pad::PAUSE) {
                // The original opens its menus with the same "choice" sound as
                // any other selection.
                self.move_sound();
                match self.pause_menu() {
                    Flow::Go => {}
                    f => return f,
                }
                continue;
            }
            if self.hit(pad::MENU) {
                self.move_sound();
                match self.main_menu() {
                    Flow::Go => {}
                    f => return f,
                }
                continue;
            }
            if self.hit(pad::MAP) {
                self.world_view();
                continue;
            }
            if self.hit(pad::PGUP) || self.hit(pad::PGDN) {
                // Another member takes the lead.
                let n = self.s.party.len();
                if self.hit(pad::PGUP) {
                    self.s.party.rotate_left(1);
                } else {
                    self.s.party.rotate_right(1);
                }
                for i in 0..n {
                    self.f.men[i].sheet = self.leader_sheet(i);
                }
                self.move_sound();
                continue;
            }
            if self.hit(pad::OK) {
                match self.act() {
                    Flow::Go => {}
                    f => return f,
                }
                continue;
            }
            let pick = |a: (u32, usize), b: (u32, usize)| [a, b].into_iter().find(|w| self.held(w.0)).map(|w| w.1);
            let rise = pick((pad::UP, 0), (pad::DOWN, 2));
            let side = pick((pad::RIGHT, 1), (pad::LEFT, 3));
            let (dir, slant) = match (side, rise) {
                (Some(s), Some(r)) if self.can_slant(s, r) => (s, Some(r)),
                (Some(s), Some(r)) => (self.along(s, r), None),
                (Some(d), None) | (None, Some(d)) => (d, None),
                (None, None) => {
                    self.f.men[0].t = 0.0;
                    continue;
                }
            };
            match self.walk(dir, slant) {
                Flow::Go => {}
                f => return f,
            }
        }
    }
    /// Shows the name of a quick setting in the place of the map's title.
    fn tell(&mut self, key: &str) {
        self.move_sound();
        self.f.title = Some((self.d.msg(key).to_string(), 0.0));
    }
    pub fn field_music(&self) -> i32 {
        match self.s.ride {
            3 | 4 if self.s.at.map == 1 => self.d.i("transportation", self.s.ride, "bgm_id"),
            _ => self.d.i("map", self.s.at.map, "bgm_id"),
        }
    }
    pub fn step_secs(&self) -> f32 {
        match self.s.ride {
            3 => AIRSHIP,
            4 => SHIP,
            _ => {
                let usual = if self.settings.fast { FAST } else { WALK };
                let hurry = self.s.at.map != 1 && self.held(pad::BACK) != self.settings.run;
                if hurry { usual / 2.0 } else { usual }
            }
        }
    }
    /// One step; on a slant `dir` is the sideways half (and the way the party
    /// faces) and `rise` the up or down half.
    fn walk(&mut self, dir: usize, rise: Option<usize>) -> crate::script::Flow {
        use crate::script::Flow;
        let (x, y) = (self.s.at.x + DX[dir], self.s.at.y + DY[dir] + rise.map_or(0, |r| DY[r]));
        self.f.men[0].dir = dir as u8;
        self.f.men[0].forced = false;
        self.s.at.dir = dir as u8;
        let step = if rise.is_some() { Step::Go } else { self.can_step(dir) };
        if let Step::No = step {
            self.f.men[0].t = 0.0;
            self.push_aside(x, y, dir);
            return Flow::Go;
        }
        let secs = self.step_secs();
        let from = (self.s.at.x, self.s.at.y);
        if let Step::Ride(r) = step {
            if r == 4 {
                self.se(38);
            }
            if self.s.ride == 4 {
                self.s.ship = Some(from);
            }
            self.s.ride = r;
        }
        self.f.busy_steps = 2;
        match rise {
            Some(r) => self.f.men[0].go_slant(dir, r, secs),
            None => self.f.men[0].go(dir, 1.0, secs),
        }
        // The legs keep up with the ground.
        self.f.men[0].pace = (WALK / secs).clamp(1.0, 3.0);
        self.f.asked = 0;
        loop {
            self.field_update();
            if self.f.men[0].mv.is_none() {
                break;
            }
            self.show_field();
            self.end_frame();
            self.f.asked |= self.p.hit;
        }
        self.f.men[0].pace = 1.0;
        self.f.busy_steps -= 1;
        let m = self.map();
        let (nx, ny) = m.norm(x, y).unwrap_or((x, y));
        (self.s.at.x, self.s.at.y) = (nx, ny);
        (self.f.men[0].x, self.f.men[0].y) = (nx as f32, ny as f32);
        let shown = self.frame;
        let r = self.stepped();
        // The step's last picture leads straight into the next step.
        if matches!(r, Flow::Go) && self.frame == shown {
            self.show_field();
            self.end_frame();
            self.f.asked |= self.p.hit;
            self.f.fresh = true;
        }
        r
    }
    /// People in the way step aside when leaned on.
    fn push_aside(&mut self, x: i32, y: i32, dir: usize) {
        let Some(i) = self.f.ents.iter().position(|e| e.solid && e.at(x, y) && e.obj.kind() == 6 && e.obj.i("pushed") != 0 && e.mv.is_none()) else { return };
        self.f.ents[i].push += self.dt;
        if self.f.ents[i].push < 0.5 {
            return;
        }
        self.f.ents[i].push = 0.0;
        let (layer, m) = (self.f.ents[i].layer, self.map());
        for d in [dir, (dir + 1) % 4, (dir + 3) % 4] {
            let (nx, ny) = (x + DX[d], y + DY[d]);
            if !m.wall(nx, ny, layer) && !self.someone_at(nx, ny, i as i32) && !m.objs.iter().any(|o| matches!(o.kind(), 2 | 3 | 4) && o.covers(nx, ny)) {
                self.f.ents[i].go(d, 1.0, 0.24);
                return;
            }
        }
    }

    /// Everything that can happen after a finished step.
    fn stepped(&mut self) -> crate::script::Flow {
        let (x, y, map) = (self.s.at.x, self.s.at.y, self.s.at.map);
        self.s.steps += 1;
        if self.s.ride != 3 {
            let mut hurt = false;
            for c in &mut self.s.party {
                if c.cond.contains(&POISON) && c.hp > 1 {
                    c.hp -= 1;
                    hurt = true;
                }
            }
            if hurt && self.s.steps % 4 == 0 {
                self.f.flash = (0xff60c060, 0.25);
                self.se(912);
            }
        }
        if self.s.ride != 3 {
            // Ground that hurts, doors, stairs, exits and events.
            let layer = self.man().layer;
            let here: Vec<Obj> = self.f.ents.iter().map(|e| &e.obj).filter(|o| matches!(o.kind(), 2 | 3 | 4 | 8) && o.covers(x, y)).cloned().collect();
            // Doors of one-way regions fall shut behind the party.
            let mut go: Option<(i32, i32, i32)> = None;
            let many = self.map().walls.iter().filter(|w| !w.is_empty()).count() > 1;
            for o in here.iter().filter(|o| o.layer == layer || !many) {
                match o.kind() {
                    8 => {
                        let link = o.i("link_object_id");
                        if self.f.open.insert(link) {
                            self.se(o.i("se_id"));
                            self.wait(0.12);
                        }
                    }
                    4 => {
                        let l = o.i("layer").clamp(0, 2) as u8;
                        self.f.men[0].layer = l;
                        self.s.at.layer = l;
                        if l != 0 {
                            self.close_doors(x, y);
                        }
                    }
                    3 => go = Some((o.i("map_id"), o.i("point_id"), o.i("entity_id"))),
                    _ => {}
                }
            }
            if let Some((m, p, e)) = go {
                return self.travel(m, p, e);
            }
            if let Some(o) = here.iter().find(|o| o.kind() == 2 && (o.layer == layer || !many)) {
                let name = self.d.s("script", o.i("script_id"), "script_name").to_string();
                if !name.is_empty() && name != "None" {
                    return self.run_script(&name, map);
                }
            }
            if self.map().hurts(x, y) {
                self.se(5);
                self.f.flash = (0xffff4030, 0.3);
                for c in &mut self.s.party {
                    if c.hp > 1 {
                        c.hp -= 1;
                    }
                }
            }
        }
        self.encounter()
    }
    fn close_doors(&mut self, x: i32, y: i32) {
        let m = self.map();
        let shut: Vec<i32> = m.objs.iter().filter(|o| o.kind() == 1 && o.i("reverse") != 0 && !o.covers(x, y)).map(|o| o.region()).collect();
        let before = self.f.open.len();
        self.f.open.retain(|o| !shut.contains(o));
        // Doors fall shut without a sound: their map entries name none.
        let _ = before;
    }
    /// The usual way through a door: fade, load, arrive, run the map's script.
    pub fn travel(&mut self, map: i32, point: i32, gate: i32) -> crate::script::Flow {
        // No sound of its own: doors play the one their map entry names, and
        // map scripts play any others themselves.
        self.fade_out(0xff000000, 0.25);
        self.remember_way(map, point, gate);
        self.arrive(map, point)
    }
    /// Teleport and Exit retrace the stairs taken since leaving the world.
    fn remember_way(&mut self, map: i32, point: i32, gate: i32) {
        if map == 1 {
            self.s.telepo.clear();
            return;
        }
        let here = self.s.at.map;
        if let Some(p) = self.s.telepo.iter().position(|t| t[0] == map) {
            self.s.telepo.truncate(p);
            return;
        }
        // The map tells which entry point belongs to the stairs just taken.
        let m = self.map();
        let point_of = |id: i32| m.objs.iter().find(|o| o.kind() == 0 && o.i("entity_id") == id).map(|o| o.i("object_id"));
        let back = m.objs.iter().find(|o| o.kind() == 20 && o.i("goto_entity_id") == gate).and_then(|o| point_of(o.i("pointin_entity_id")));
        let Some(back) = back else { return };
        self.s.telepo.push([here, back, map, point]);
    }
    /// Puts the party on a map whose screen is still dark, then shows it.
    pub fn arrive(&mut self, map: i32, point: i32) -> crate::script::Flow {
        self.s.ride = 1;
        self.enter_map(map, point);
        self.music(self.field_music());
        self.autosave();
        let r = self.map_script();
        if let crate::script::Flow::Go = r {
            if self.f.fade.1 > 0.0 {
                self.fade_in(0.25);
            }
        }
        r
    }
    pub fn map_script(&mut self) -> crate::script::Flow {
        let map = self.s.at.map;
        let n = self.d.s("map_script", self.d.i("map", map, "script_id"), "script_name").to_string();
        if n.is_empty() || n == "None" {
            return crate::script::Flow::Go;
        }
        self.run_script(&n, map)
    }
    pub fn fade_out(&mut self, color: u32, secs: f32) {
        self.f.fade.0 = color;
        self.f.fade_to = (1.0, 1.0 / secs.max(0.01));
        while self.f.fade.1 < 1.0 {
            self.field_frame();
            self.end_frame();
        }
    }
    pub fn fade_in(&mut self, secs: f32) {
        self.f.fade_to = (0.0, 1.0 / secs.max(0.01));
        while self.f.fade.1 > 0.0 {
            self.field_frame();
            self.end_frame();
        }
    }

    fn encounter(&mut self) -> crate::script::Flow {
        use crate::script::Flow;
        if !self.settings.encounters || self.f.need <= 0 || self.s.ride == 3 {
            return Flow::Go;
        }
        let map = self.s.at.map;
        let m = self.map();
        let (set, sub, bg) = if map == 1 {
            let t = self.terrain();
            let cell = m.idx(self.s.at.x, self.s.at.y).and_then(|i| m.encounter_cells.get(i)).copied().unwrap_or(0);
            let row = self.d.t("encount_area").find("encount_area_grid_number", cell).unwrap_or(0);
            let f = self.d.t("foot_information").find("type_id", t).unwrap_or(0);
            (self.d.i("encount_area", row, &format!("foot{t:02}_monster_set")), self.d.i("foot_information", f, "subtract_steps"), self.d.i("foot_information", f, "battle_background_asset_id"))
        } else {
            (self.d.i("map", map, "monster_set_id"), self.d.i("map", map, "subtract_steps"), 0)
        };
        if set <= 0 {
            return Flow::Go;
        }
        self.f.walked += sub;
        if self.f.walked < self.f.need {
            return Flow::Go;
        }
        self.roll_steps();
        let t = self.d.t("monster_set");
        let cols: Vec<(i32, i32)> = (1..=20).map(|n| (t.i(set, &format!("monster_set{n}")), t.i(set, &format!("monster_set{n}_rate")))).filter(|p| p.0 > 0).collect();
        if cols.is_empty() {
            return Flow::Go;
        }
        let rates: Vec<i32> = cols.iter().map(|c| c.1).collect();
        let party = cols[self.rng.weighted(&rates)].0;
        match self.fight(party, bg, false, false) {
            crate::battle::Outcome::Lost => Flow::Title,
            _ => {
                self.f.fade = (0xff000000, 1.0);
                self.fade_in(0.3);
                Flow::Go
            }
        }
    }

    // ---- the action button ---------------------------------------------
    fn act(&mut self) -> crate::script::Flow {
        use crate::script::Flow;
        if self.s.at.map == 1 {
            match self.s.ride {
                3 => {
                    self.land();
                    return Flow::Go;
                }
                _ if self.s.airship == Some((self.s.at.x, self.s.at.y)) => {
                    self.s.ride = 3;
                    self.se(941);
                    while self.f.air < 1.0 {
                        self.f.air = (self.f.air + self.dt * 1.5).min(1.0);
                        self.field_frame();
                        self.end_frame();
                    }
                    return Flow::Go;
                }
                _ => {}
            }
        }
        let dir = self.man().dir as usize;
        let layer = self.man().layer;
        let (mut x, mut y) = (self.s.at.x + DX[dir], self.s.at.y + DY[dir]);
        // Talking across a counter.
        for _ in 0..2 {
            if self.f.ents.iter().any(|e| e.obj.kind() == 16 && e.obj.covers(x, y)) && !self.f.ents.iter().any(|e| e.obj.i("action_id") > 3 && e.alpha_to > 0.0 && e.at(x, y) && e.obj.kind() != 16) {
                x += DX[dir];
                y += DY[dir];
            }
        }
        let many = self.map().walls.iter().filter(|w| !w.is_empty()).count() > 1;
        let bit = [4, 8, 1, 2][dir];
        let hit = |e: &Ent, x: i32, y: i32| matches!(e.obj.kind(), 5 | 6 | 7 | 10 | 11 | 17) && e.obj.i("action_id") >= 2 && e.alpha_to > 0.0 && e.at(x, y) && (e.layer == layer || !many);
        let i = self.f.ents.iter().position(|e| hit(e, x, y)).or_else(|| self.f.ents.iter().position(|e| !e.solid && hit(e, self.s.at.x, self.s.at.y)));
        let Some(i) = i else { return Flow::Go };
        let e = &self.f.ents[i];
        let want = e.obj.i("accept_action_direction");
        if want != 0 && want != 15 && e.solid && want & bit == 0 && want & (1 << dir) == 0 {
            return Flow::Go;
        }
        let o = e.obj.clone();
        if matches!(o.kind(), 6 | 17) && o.i("idling") == 0 {
            self.f.ents[i].dir = ((dir + 2) % 4) as u8;
        }
        self.f.event = true;
        let script = self.d.s("script", o.i("script_id"), "script_name").to_string();
        let r = match o.i("action_id") {
            6 => self.open_box(&o, &script),
            8 => {
                self.shop(o.i("product_group_id"), o.s("message_key"), o.s("close_message_key"));
                Flow::Go
            }
            7 => {
                self.save_point();
                Flow::Go
            }
            2 if !script.is_empty() && script != "None" => {
                let map = self.s.at.map;
                self.run_script(&script, map)
            }
            _ if !o.s("message_key").is_empty() && o.s("message_key") != "None" => {
                self.say_key(o.s("message_key"));
                Flow::Go
            }
            _ if !script.is_empty() && script != "None" => {
                let map = self.s.at.map;
                self.run_script(&script, map)
            }
            _ => Flow::Go,
        };
        if let (Some(e), Flow::Go) = (self.f.ents.iter_mut().find(|e| e.obj.id == o.id && e.obj.name == o.name && matches!(e.obj.kind(), 6 | 17)), &r) {
            e.dir = dir_of_bits(o.i("direction"));
        }
        r
    }
    fn open_box(&mut self, o: &Obj, script: &str) -> crate::script::Flow {
        use crate::script::Flow;
        if self.box_open(o) {
            self.say_key("MSG_OTHER_14");
            return Flow::Go;
        }
        let link = o.i("link_object_id");
        if !script.is_empty() && script != "None" {
            self.f.pending_box = o.i("flag_id") + 1;
            self.f.blanks.item = self.d.plain_name(o.i("content_id"));
            let map = self.s.at.map;
            let r = self.run_script(script, map);
            if matches!(r, Flow::Go) && self.s.flag(5, o.i("flag_id")) {
                self.f.open.insert(link);
            }
            self.f.pending_box = 0;
            return r;
        }
        let (c, n) = (o.i("content_id"), o.i("content_num").max(1));
        if !self.s.give(c, n) {
            self.say_key("MSG_OTHER_13");
            return Flow::Go;
        }
        self.s.flags.insert((5, o.i("flag_id")));
        self.f.open.insert(link);
        self.se(if o.i("se_id") > 0 { o.i("se_id") } else { 909 });
        self.wait(0.25);
        self.f.blanks.item = self.d.plain_name(c);
        self.f.blanks.num = n;
        let key = match self.d.kind(c) {
            Kind::Gil => "MSG_OTHER_12",
            _ if !o.s("message_key").is_empty() && o.s("message_key") != "MSG_OTHER_12" => o.s("message_key"),
            _ => "MSG_OTHER_11",
        };
        self.say_key(key);
        Flow::Go
    }
    fn land(&mut self) {
        let t = self.terrain();
        let here = (self.s.at.x, self.s.at.y);
        if self.d.i("landing_group", 1, &type_col2(t)) != 1 || self.f.ents.iter().any(|e| matches!(e.obj.kind(), 3 | 2) && e.obj.covers(here.0, here.1)) {
            self.no_sound();
            return;
        }
        while self.f.air > 0.0 {
            self.f.air = (self.f.air - self.dt * 1.5).max(0.0);
            self.field_frame();
            self.end_frame();
        }
        self.s.airship = Some(here);
        self.s.ride = 1;
    }
    pub fn rebuild_men(&mut self) {
        for i in 0..self.f.men.len() {
            self.f.men[i].sheet = self.leader_sheet(i);
        }
    }
}

enum Step {
    No,
    Go,
    Ride(i32),
}
/// Column names of the two terrain tables.
pub fn type_col(t: i32) -> String {
    if t <= 3 {
        format!("type{t}")
    } else {
        format!("type_{t}")
    }
}
fn type_col2(t: i32) -> String {
    type_col(t)
}
