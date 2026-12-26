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
/// How far a map effect reaches from its spot when its files don't say: its
/// own camera's orthographic size, mostly 64 (FFVI's Narshe smoke 128).
const FX_REACH: f32 = 64.0;
pub const FAST: f32 = WALK / 2.0;
pub const SHIP: f32 = WALK / 2.0;
pub const AIRSHIP: f32 = WALK / 4.0;
/// Seconds a tile for people who walk by themselves, by the data's number
/// (PropertyNpc.ConvertPropertyToData: 1 is the usual pace, 2, 4 and 8 a half,
/// a quarter and an eighth of it; FFVI's Jidoor measured 0.48 s for 2).
fn own_pace(id: i32) -> f32 {
    crate::script::speed(match id {
        2 => 1,
        4 => 3,
        8 => 5,
        15 => 7,
        26 => 8,
        _ => 0,
    })
}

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

/// A glide of a scene's: over how long, how many dots it rises half way, and
/// the layer it ends on (Puppet.Lerp, MoveLerpInstruction.Update).
#[derive(Clone, Copy)]
pub struct Hop {
    pub t: f32,
    pub secs: f32,
    pub high: f32,
    pub layer: u8,
}

/// Anything with a place and a picture.
#[derive(Clone)]
pub struct Ent {
    pub hop: Option<Hop>,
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
    /// Held on one picture of its animation (CueAnim's number).
    pub cue: Option<usize>,
    pub mv: Option<Mv>,
    pub alpha: f32,
    pub alpha_to: f32,
    pub alpha_step: f32,
    pub alpha_wait: f32,
    pub obj: Obj,
    /// Dots right and down of its tile: some are put between two tiles, and
    /// stay so until a scene places them anew.
    pub nudge: (f32, f32),
    pub solid: bool,
    pub idle: f32,
    pub push: f32,
    pub over: bool,
    /// Placed by a scene where the original's narrower view can't see it:
    /// kept out of ours too until it moves or comes into that view.
    pub offstage: bool,
    /// Just placed: whether it is out of view is decided on the next frame.
    pub fresh: bool,
    /// Tiles walked so far: the walking picture follows the step.
    pub dist: f32,
    /// Seconds spent walking so far (FFVI's walking pictures follow time),
    /// and since the last step ended (one move straight after another
    /// keeps the walking picture).
    pub walk_t: f32,
    pub still: f32,
    /// The machine this one sits in (FFVI's RideVehicleNPC: 6 is Magitek
    /// armor); 0 or 1 on foot.
    pub ride: i32,
    /// Which corner of its route this one walks to (move type 3).
    /// On a set route: on the way back.
    pub back: bool,
    /// How long this person waits before the next step by themselves.
    pub pause: f32,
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
            cue: None,
            mv: None,
            alpha: 1.0,
            alpha_to: 1.0,
            alpha_step: 1000.0,
            alpha_wait: 0.0,
            nudge: (0.0, 0.0),
            obj: Obj::default(),
            solid: false,
            idle: 0.0,
            push: 0.0,
            over: false,
            offstage: false,
            fresh: false,
            dist: 0.0,
            walk_t: 0.0,
            still: 1.0,
            ride: 0,
            back: false,
            pause: 0.0,
            hop: None,
        }
    }
    fn clone_place(&self) -> (f32, f32, u8, u8) {
        (self.x, self.y, self.layer, self.dir)
    }
    /// Whether a trigger, exit, lock or wall lies on a tile: where a scene has
    /// put it by now (FFVI's castle of Figaro surfaces elsewhere).
    pub fn covers(&self, x: i32, y: i32) -> bool {
        self.obj.covers(x - self.tx() + self.obj.x, y - self.ty() + self.obj.y)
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
    /// Dots above the ground, in a hop.
    pub fn lift(&self) -> f32 {
        self.hop.map_or(0.0, |h| {
            let t = (h.t / h.secs).min(1.0);
            4.0 * h.high * (t - t * t)
        })
    }
    fn update(&mut self, dt: f32) {
        self.t += dt * self.pace;
        if let Some(h) = &mut self.hop {
            h.t += dt;
            if h.t >= h.secs {
                self.layer = h.layer;
                self.hop = None;
            }
        }
        if self.alpha_wait > 0.0 {
            self.alpha_wait -= dt;
        } else if self.alpha != self.alpha_to {
            let d = (self.alpha_to - self.alpha).clamp(-self.alpha_step * dt, self.alpha_step * dt);
            self.alpha += d;
        }
        self.still = if self.mv.is_some() { 0.0 } else { self.still + dt };
        if let Some(m) = &mut self.mv {
            let d = (dt / m.secs).min(m.left);
            self.x += m.dx * d;
            self.y += m.dy * d;
            self.dist += d;
            self.walk_t += dt;
            m.left -= d;
            if m.left <= 0.0001 {
                self.x = self.x.round();
                self.y = self.y.round();
                self.dist = self.dist.round();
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
        self.cue = None;
    }
    /// The picture of an animation showing now.
    pub fn pick<'a>(&self, a: &'a crate::map::Anim, t: f32) -> &'a crate::map::Frame {
        match self.cue {
            Some(k) if self.forced && !a.frames.is_empty() => &a.frames[k.min(a.frames.len() - 1)],
            _ => a.frame(t, if self.forced { self.repeat } else { -1 }),
        }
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
/// What the ending's cast name is doing (ED名前 FI, SO, SI, FO; AndYou表示).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EdStep {
    NameIn,
    NameOut,
    FullIn,
    FullOut,
    AndYou,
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
    /// Regions held part of the way through their animation (`CueAnim` 0.5:
    /// the floors that come and go in the Cave to the Sealed Gate).
    pub cued: HashMap<i32, f32>,
    pub show_roof: Option<bool>,
    pub roof: f32,
    pub vars: [i32; 32],
    /// Numbers kept for a whole area (several maps), used by FFV and FFVI.
    pub area_vars: [i32; 32],
    /// FFVI's split parties: the script of a foe that met someone and whom
    /// (a party's number less one; 3 is the end of its route), and the party
    /// played before that fight.
    pub met: Option<(i32, i32)>,
    pub before_fight: usize,
    /// Members whose places in `men` other parties' people hold while a scene
    /// moves those: the place, and the figure's number among the people.
    pub casts: Vec<(usize, i32)>,
    /// What the map does by itself every few seconds: script, seconds left,
    /// seconds in all.
    pub gimmicks: Vec<(&'static str, f32, f32)>,
    /// The floor switch the party stood on before its last step.
    pub on_switch: Option<i32>,
    pub picked: i32,
    pub blanks: Blanks,
    pub title: Option<(String, f32)>,
    pub last_page: Option<(Option<String>, Vec<String>)>,
    /// A message left up while the scene goes on (a script's `Msg` with no
    /// wait), until `MsgClose`: speaker, lines, bare (no window), letters shown.
    pub open_msg: Option<(Option<String>, Vec<String>, bool, f32)>,
    /// Seconds until that message goes by itself, past its scene's end
    /// (0: it goes with the scene).
    pub msg_left: f32,
    /// Steps still to walk before the next fight.
    pub need: i32,
    pub walked: i32,
    pub encounters_wait: bool,
    pub church: Option<usize>,
    pub jobs: Vec<crate::script::Job>,
    /// People walking the map's set routes (AssignMoveRoute), round and
    /// round or once; they never hold a scene up.
    pub routes: Vec<(crate::script::Job, bool)>,
    /// Those who follow the map's drawn lines stand still.
    pub lines_held: bool,
    pub cam_mv: Option<Mv>,
    pub jobs_cam_moving: bool,
    /// Flights queued for the view from the air (FFV's meteor): seconds and
    /// speed of each move, seconds of each turn.
    pub event: bool,
    /// The player may walk and act right now.
    pub free: bool,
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
    /// The view from the air (ChangeView 1), with the map's sky.
    pub bird: bool,
    /// How far the camera has tilted from the air towards the flat map, and
    /// where it is heading (ChangeView with its second number 1).
    pub tilt: f32,
    pub tilt_to: f32,
    /// FFVI's camera over the worlds, and its airship's flight.
    pub fly: crate::flight::Flight,
    /// Changes a scene has lined up for the ship, begun together.
    pub flights: crate::flight::Flight,
    /// A flight along a path of the original's, and seconds into it.
    pub path: Option<(&'static crate::flight::Path, f32)>,
    /// The flight towards the imperial capital: seconds since it began to
    /// rise (none before), and its searchlights.
    pub capital: Option<(Option<f32>, Option<Rc<RefCell<Show>>>)>,
    pub sky: Option<Rc<crate::bird::Sky>>,
    pub sky_dark: bool,
    /// FFVI's march on Narshe: the low camera over a snowfield that goes on,
    /// the skybox picture behind (SysCall スカイボックススクロール：OP).
    pub march: bool,
    /// The opening's staff names over the march: each card's lines with
    /// their colours, and when the scene's fade-in began.
    pub staff: Option<(Vec<Vec<(String, u32)>>, f32)>,
    /// The map drawn in sepia (ScreenEffect 1).
    pub sepia: bool,
    /// Everything in grey (FFVI's monochrome filter: memories and dreams).
    pub mono: bool,
    /// How many times faster the darkening and flickers of an attack in the
    /// sepia memory play, and its waits; 0 or 1 is the usual pace.
    pub brisk: f32,
    /// FFVI's layer scrolls (SysCall レイヤースクロール：*): the far picture
    /// slides by this many pixels a second, and how far it has gone.
    pub far_speed: (f32, f32),
    /// Layers of the map a scene slides (FFVI), and speeds still to come:
    /// in how many seconds, which layer.
    pub slides: [Slide; 4],
    pub slide_plan: Vec<(f32, usize, (f32, f32))>,
    pub far_shift: (f32, f32),
    /// The far picture taken away (背景変更：黒 and the like).
    pub far_hidden: bool,
    /// The effects that fill near pictures, and the sheets they are filmed on.
    pub films: Vec<Option<(Show, gfx::Img)>>,
    /// The one far picture a scene has chosen (遠景２のみ表示).
    pub far_only: Option<u8>,
    /// How wide the mask round the party is opened, where it heads, and how
    /// fast (帝国軍陣地マスク).
    pub hole: (f32, f32, f32),
    /// Near pictures a scene has shown or taken away, in the map's order.
    pub near: [Option<bool>; 3],
    /// Battle windows over the scene (FFVI's frozen esper).
    pub fight_windows: bool,
    /// The corner map and hint hidden during a scene (UI非表示).
    pub no_ui: bool,
    /// The picture sways row by row (セピア中めまい: Terra's dizzy spell).
    pub dizzy: bool,
    /// The command ScreenEffect's four kinds, each 0 to 1: now, going to, by
    /// how much a second. 0 a faint ripple of the rows, 1 sepia, 2 a wave from
    /// one place, 3 a strong ripple with a blur (the game's own presets).
    pub looks: [(f32, f32, f32); 4],
    /// Water settings scenes change over time: layer (-1 all), name, from, to,
    /// seconds, seconds gone.
    pub waters: Vec<(i32, String, f32, f32, f32, f32)>,
    /// The map picture stretched (ChangeMapRenderArea [w, h, seconds]):
    /// the size now, the size it heads for, and how much it moves a second.
    /// Read as a scale about the point zoom_at (estimated).
    pub zoom: Option<((f32, f32), (f32, f32), f32)>,
    pub zoom_at: (f32, f32),
    /// The ending's name over each hero's scene (ED名前*): what it does, whose
    /// it is, and for how long.
    pub ed_name: Option<(EdStep, i32, f32)>,
    /// A hero's face shown in the ending (顔グラ表示).
    pub face: Option<i32>,
    /// The ending's staff roll: this piece's lines and when it began.
    pub roll: Option<(Vec<(String, u32)>, f32)>,
}

pub const LEADER: i32 = -1001;
/// The staff roll's pace: pixels a second and between lines (estimated).
pub const ROLL_SPEED: f32 = 40.0;
pub const ROLL_LINE: f32 = 22.0;
/// How long a piece of the staff roll takes to rise off the top.
pub fn roll_secs(lines: usize) -> f32 {
    (crate::game::H as f32 + lines as f32 * ROLL_LINE + 20.0) / ROLL_SPEED
}

/// The walking picture by the step: a stepping picture, then the standing
/// one (the animation's last), over and over while walking; the standing one
/// while standing. On every other step, starting with the first, FFVI's
/// sheets step with the other foot ("WalkB-S" beside "WalkB"); sheets
/// without those use the one animation throughout (anim logs: the march's
/// WalkB_01, 00, 02, 00 and the guards' WalkL_02, 01, 00, 01).
fn step_frame<'a>(s: &'a Sheet, key: &str, e: &Ent) -> Option<&'a crate::map::Frame> {
    let a = s.anims.get(key)?;
    // FFVI's sheets (the ones with "-S" animations) change picture every
    // 0.15 s of walking, whatever the pace (anim logs: the march's machines
    // 7.3 dots a picture at 0.33 s a tile, Biggs's and Wedge's 10 dots at
    // Narshe's gate, the guards' 9); the other games' every half tile.
    let half = if s.anims.contains_key(&format!("{key}-S")) { (e.walk_t / WALK_PICTURE) as i64 } else { (e.dist * 2.0 + 0.001).floor() as i64 };
    let a = if (half / 2) % 2 == 0 { s.anims.get(&format!("{key}-S")).unwrap_or(a) } else { a };
    let rest = a.frames.last()?;
    let walking = e.mv.is_some() || e.still < 0.05;
    if !walking || half % 2 == 1 {
        return Some(rest);
    }
    Some(a.frames.iter().find(|f| f.rect != rest.rect || f.flip != rest.flip).unwrap_or(&a.frames[0]))
}
/// Seconds each walking picture of FFVI shows (anim logs of the original).
const WALK_PICTURE: f32 = 0.15;
/// The standing picture of a walking animation (its last).
fn rest_frame<'a>(s: &'a Sheet, key: &str) -> Option<&'a crate::map::Frame> {
    s.anims.get(key).or_else(|| s.anims.get("Default"))?.frames.last()
}

/// Where a layer of the map stands off its place and how fast it slides:
/// to the left and downwards, in dots and dots a second.
#[derive(Clone, Copy, Default)]
pub struct Slide {
    pub at: (f32, f32),
    pub v: (f32, f32),
}
/// One step of a layer's move. Ease 0 even, 1 gathering speed, 2 slowing
/// down (cubes).
pub struct Leg {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub secs: f32,
    pub ease: u8,
}
impl Leg {
    pub fn at(&self, t: f32) -> (f32, f32) {
        let k = (t / self.secs).clamp(0.0, 1.0);
        let k = match self.ease {
            1 => k * k * k,
            2 => 1.0 - (1.0 - k).powi(3),
            _ => k,
        };
        (self.from.0 + (self.to.0 - self.from.0) * k, self.from.1 + (self.to.1 - self.from.1) * k)
    }
}
/// How far above their tile's lower edge people stand, by game (read off the
/// originals' `SerialOffset`: feet 5, 4, 4, 6, 6 and 0 dots below its middle).
/// Things stand on the edge itself.
const FEET: [f32; 7] = [0.0, 3.0, 4.0, 4.0, 2.0, 2.0, 8.0];
/// Scenes park people and craft just off the edge of a map until they are
/// needed (the soldiers beside the Red Wings' deck, the airships of the world
/// map); standing there they are not to be seen, even where the map wraps.
fn parked(m: &Map, e: &Ent) -> bool {
    let (x, y) = (e.x.round(), e.y.round());
    // Not a wide, tall thing whose foot is just below the edge: it reaches in
    // (the table of FFVI's ending, map 584).
    let reaches = !m.wrap && e.obj.kind() == 10 && y >= m.h as f32 && y < m.h as f32 + 2.0 && e.sheet.as_ref().is_some_and(|s| s.rects.values().any(|r| r.2 >= 160 && r.3 >= 48));
    e.mv.is_none() && !reaches && (x < 0.0 || y < 0.0 || x >= m.w as f32 || y >= m.h as f32)
}
pub fn gw() -> i32 {
    crate::game::W
}

/// The places on a map whose tiles change with an event: doors, bridges,
/// floors that come and go.
struct Regions<'a> {
    of: &'a HashMap<(i32, i32), i32>,
    open: &'a HashSet<i32>,
    backward: &'a HashSet<i32>,
    opened_at: &'a HashMap<i32, f32>,
    cued: &'a HashMap<i32, f32>,
    now: f32,
}
impl Regions<'_> {
    /// How far the tile at `p` is into its animation: milliseconds, `HELD`
    /// and below for the part of the whole it is held at, -1 for no region.
    fn ms(&self, p: (i32, i32)) -> i32 {
        let Some(r) = self.of.get(&p) else { return -1 };
        if let Some(part) = self.cued.get(r) {
            return crate::map::HELD - (part * 1_000_000.0).round() as i32;
        }
        let back = self.backward.contains(r);
        if self.open.contains(r) == back {
            0
        } else if back {
            1_000_000
        } else {
            self.opened_at.get(r).map_or(1_000_000, |t| ((self.now - t) * 1000.0) as i32 + 1)
        }
    }
}
impl Field {
    fn regions(&self, now: f32) -> Regions<'_> {
        Regions { of: &self.region_of, open: &self.open, backward: &self.backward, opened_at: &self.opened_at, cued: &self.cued, now }
    }
    pub fn start_gimmick(&mut self, script: &'static str, secs: f32) {
        if !self.gimmicks.iter().any(|g| g.0 == script) {
            self.gimmicks.push((script, secs, secs));
        }
    }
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
        let c = self.s.party.get(who)?;
        let (cid, job) = (c.cid, c.job);
        self.member_field_sheet(cid, job)
    }
    /// A story actor: entity -N wears character asset N (FFIV and on).
    pub fn spawn_actor(&mut self, id: i32) {
        let fid = self.d.i("character_asset", -id, "field_character_asset_id");
        let name = self.d.s("field_character_asset", fid, "asset_name").to_string();
        if name.is_empty() {
            return;
        }
        let mut e = Ent::blank(id);
        e.sheet = self.sheets.get(&name);
        let m = self.man();
        (e.x, e.y, e.layer, e.dir) = (m.x, m.y, m.layer, m.dir);
        (e.alpha, e.alpha_to) = (0.0, 0.0);
        self.f.ents.push(e);
    }
    pub fn job_sheet(&mut self, job: i32) -> Option<Rc<Sheet>> {
        self.member_field_sheet(1, job)
    }
    /// FFVI: the clothes Locke took in South Figaro, a merchant's or a
    /// soldier's (ScenarioFlag1 52 and 53, until `sc_e_0077` clears them).
    pub fn disguise(&self, cid: i32) -> Option<&'static str> {
        match cid {
            2 if self.d.game == 6 && self.s.flag(1, 52) => Some("ff6_p025"),
            2 if self.d.game == 6 && self.s.flag(1, 53) => Some("ff6_p021_c01"),
            _ => None,
        }
    }
    pub fn member_field_sheet(&mut self, cid: i32, job: i32) -> Option<Rc<Sheet>> {
        if let Some(s) = self.disguise(cid).and_then(|p| self.sheets.get(&format!("mo_{p}"))) {
            return Some(s);
        }
        let fid = self.d.char_asset(cid, job).map_or(job, |i| self.d.i("character_asset", i, "field_character_asset_id"));
        let name = self.d.s("field_character_asset", fid, "asset_name").to_string();
        self.sheets.get(&name)
    }

    /// Loads a map and stands the party on one of its entry points.
    pub fn enter_map(&mut self, map: i32, point: i32) {
        // Off the world on a chocobo: it waits at the entrance.
        let (from, to) = (self.d.is_world(self.s.at.map), self.d.is_world(map));
        if self.s.ride == 5 && !to && from {
            self.s.chocobo = Some((self.s.at.x, self.s.at.y));
            self.s.chocobo_map = self.s.at.map;
            self.s.ride = 1;
        }
        // Inside the airship: it waits where it was flown.
        if self.s.ride == 3 && !to && from {
            self.leave_ship();
        }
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
        } else if to {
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
        // An area's own numbers last until its area is left: FFVI's mine cart
        // and Serpent Trench tell with them which stretch they are on.
        let area = |g: &Self, id: i32| g.d.i("map", id, "area_id");
        let same_area = self.f.map.as_ref().is_some_and(|o| area(self, o.id) == area(self, at.map));
        let area_vars = if same_area { self.f.area_vars } else { Default::default() };
        self.s.at = at;
        let title = self.f.title.take();
        let fade = self.f.fade;
        let blanks = std::mem::take(&mut self.f.blanks);
        let walked = if new { 0 } else { self.f.walked };
        if new {
            (0..3).for_each(|n| m.tune_water(n, None, 0));
        }
        self.f = Field { map: Some(m.clone()), title, fade, blanks, walked, need: 0, area_vars, hole: (1.0, 1.0, 0.0), ..Field::default() };
        self.f.fade_to = (fade.1, 1000.0);
        // Still aboard the airship: the view from it from the start.
        if self.s.ride == 3 {
            (self.f.fly.up, self.f.fly.up_to, self.f.fly.alt) = (1.0, 1.0, 1.0);
        }
        self.roll_steps();
        self.load_vehicles();
        if m.world {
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
    /// Switches a set of the map's people and things on. Sets add up until the
    /// map is left (`FieldController.SetEventEntityGroup`; tried in the
    /// originals of FFI and FFV): what should go, a scene hides itself. A set
    /// that is on already shows again whom it hid, where they stand.
    pub fn set_events(&mut self, name: &str) {
        let m = self.map();
        let o = read_objs(&m.dir.join(format!("{}.json", name.to_lowercase())));
        let ids: Vec<i32> = o.iter().map(|o| o.i("entity_id")).collect();
        // Its triggers are live again.
        let here = self.s.at.map;
        self.s.spent.retain(|s| s.0 != here || !ids.contains(&s.1));
        if self.s.events.iter().any(|n| n == name) {
            for e in self.f.ents.iter_mut().filter(|e| e.id != 0 && ids.contains(&e.id)) {
                (e.alpha, e.alpha_to) = (1.0, 1.0);
            }
            return;
        }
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
                    if o.kind() == 6 && o.i("asset_id") == 0 && o.i("entity_id") > 0 {
                        // No picture of its own: the hero who leads (FFV's
                        // Bartz by the campfire, FFVI's fallen Terra).
                        e.sheet = self.leader_sheet(0);
                    }
                    if e.sheet.is_some() {
                        e.nudge = o.off;
                    }
                    e.solid = o.i("collision") != 0 || matches!(o.kind(), 6 | 17) && !o.no("collision");
                    e.pause = route_wait(o.i("move_interval_id")) * self.rng.range(80, 120) as f32 / 100.0;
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
        self.show_parties();
        self.field_update();
        self.show_field();
    }
    fn show_field(&mut self) {
        self.draw_field();
        self.draw_staff();
        self.draw_ending();
        if self.f.fight_windows {
            crate::battle::windows_only(self);
        }
        self.skip_sign();
        if let Some((who, lines, bare, shown)) = self.f.open_msg.take() {
            self.draw_message_as(who.as_deref(), &lines, shown as usize, bare);
            self.f.open_msg = Some((who, lines, bare, shown + 1.5));
            if self.f.msg_left > 0.0 {
                self.f.msg_left -= self.dt;
                if self.f.msg_left <= 0.0 {
                    self.f.open_msg = None;
                }
            }
        }
        if self.screen == "walk" && !self.f.event && !self.f.no_ui && self.f.fade.1 <= 0.0 {
            self.hud();
        }
        if let Some((t, _)) = self.s.timer.as_ref().filter(|_| !self.s.timer_hidden) {
            let s = t.max(0.0) as i32;
            let txt = format!("{:02}:{:02}", s / 60, s % 60);
            self.hi.window(crate::game::W - 120, 12, 108, 36);
            self.hi.text_c(crate::game::W - 66, 22, &txt, crate::gfx::WHITE);
        }
    }
    pub fn field_update(&mut self) {
        let dt = self.dt;
        // A countdown that runs on through scenes; its script waits for
        // the party to be free again.
        if self.f.event && self.s.timer_ways.1 && !self.s.timer_held {
            if let Some((t, _)) = self.s.timer.as_mut() {
                *t = (*t - dt).max(0.0);
            }
        }
        crate::script::run_jobs(self);
        self.fly_on(dt);
        for e in self.f.ents.iter_mut().chain(self.f.men.iter_mut()) {
            e.update(dt);
        }
        // A party member placed (SetPos) is drawn as offstage_y says until
        // it stands where offstage_y changes nothing, or unless the
        // original's view saw it where it was placed (decided once the
        // scene's camera has been placed too).
        // In a scene, whoever walks out past the original's view and stops
        // there is out of sight again (FFVI's party leaving the cliff: their
        // heads would stay in our taller view's lowest rows).
        if self.f.event {
            let (_, cy) = self.camera();
            let h = self.lo.h as f32;
            let spare = (h - 180.0) / 2.0;
            for e in self.f.men.iter_mut().filter(|e| !e.offstage && e.mv.is_none() && e.alpha > 0.0) {
                let y = e.y * 16.0 - cy as f32;
                if y - 24.0 >= h - spare || y + 16.0 <= spare {
                    e.offstage = true;
                }
            }
        }
        if self.f.men.iter().any(|e| e.offstage) {
            let (_, cy) = self.camera();
            let h = self.lo.h as f32;
            let spare = (h - 180.0) / 2.0;
            for e in self.f.men.iter_mut().filter(|e| e.offstage) {
                let y = e.y * 16.0 - cy as f32;
                let seen = y - 24.0 < h - spare && y + 16.0 > spare;
                if (offstage_y(y, self.lo.h) - y).abs() < 0.01 || seen && e.fresh {
                    e.offstage = false;
                }
                e.fresh = false;
            }
        }
        self.play_effects();
        if let Some(e) = &mut self.f.ed_name {
            e.2 += self.dt;
        }
        if self.f.roll.as_ref().is_some_and(|r| self.time - r.1 > roll_secs(r.0.len())) {
            self.f.roll = None;
        }
        let toward = |v: &mut (u32, f32), to: (f32, f32)| {
            let d = (to.0 - v.1).clamp(-to.1 * dt, to.1 * dt);
            v.1 += d;
        };
        let (a, b) = (self.f.fade_to, self.f.wash_to);
        toward(&mut self.f.fade, a);
        toward(&mut self.f.wash, b);
        self.f.storm += (self.f.storm_to - self.f.storm).clamp(-dt * 2.0, dt * 2.0);
        let h = &mut self.f.hole;
        h.0 += (h.1 - h.0).clamp(-h.2 * dt, h.2 * dt);
        for s in &mut self.f.slides {
            (s.at.0, s.at.1) = (s.at.0 + s.v.0 * dt, s.at.1 + s.v.1 * dt);
        }
        for (left, n, v) in &mut self.f.slide_plan {
            *left -= dt;
            if *left <= 0.0 {
                self.f.slides[*n].v = *v;
            }
        }
        self.f.slide_plan.retain(|p| p.0 > 0.0);
        self.f.far_shift.0 += self.f.far_speed.0 * dt;
        self.f.far_shift.1 += self.f.far_speed.1 * dt;
        for l in &mut self.f.looks {
            let step = l.2 * self.dt;
            l.0 += (l.1 - l.0).clamp(-step, step);
        }
        self.tune_water();
        if let Some((now, to, rate)) = &mut self.f.zoom {
            let step = |v: &mut f32, t: f32| *v += (t - *v).clamp(-*rate * dt, *rate * dt);
            step(&mut now.0, to.0);
            step(&mut now.1, to.1);
            if *now == (1.0, 1.0) && *to == (1.0, 1.0) {
                self.f.zoom = None;
            }
        }
        let step = dt / crate::bird::TILT_SECS;
        self.f.tilt += (self.f.tilt_to - self.f.tilt).clamp(-step, step);
        // Tilted all the way down the map is the flat one again.
        if self.f.bird && self.f.tilt_to >= 1.0 && self.f.tilt >= 1.0 {
            (self.f.bird, self.f.tilt, self.f.tilt_to) = (false, 0.0, 0.0);
        }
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
    /// People who walk by themselves: some stroll about inside their own area
    /// (move type 2), some follow a line drawn on the map (3). Each step is
    /// followed by the data's pause, 0.8 to 1.2 times as long. Type 1 stays put.
    fn wander(&mut self) {
        let Some(m) = self.f.map.clone() else { return };
        for i in 0..self.f.ents.len() {
            let e = &self.f.ents[i];
            let kind = e.obj.i("move_type");
            if e.mv.is_some() || !matches!(kind, 2 | 3) || !matches!(e.obj.kind(), 6 | 17) || e.alpha_to <= 0.0 || self.f.met.is_some() {
                continue;
            }
            // Someone a scene has set walking goes that way only.
            if self.f.routes.iter().any(|r| r.0.moves(e.id)) {
                continue;
            }
            self.f.ents[i].idle += self.dt;
            if self.f.ents[i].idle < self.f.ents[i].pause {
                continue;
            }
            if if kind == 3 { !self.f.lines_held && self.follow_route(&m, i) } else { self.stroll(&m, i) } {
                let wait = route_wait(self.f.ents[i].obj.i("move_interval_id"));
                self.f.ents[i].idle = 0.0;
                self.f.ents[i].pause = wait * self.rng.range(80, 120) as f32 / 100.0;
            }
        }
    }
    /// A step to a free tile beside, inside the person's area; false if none
    /// is free.
    fn stroll(&mut self, m: &Map, i: usize) -> bool {
        let e = &self.f.ents[i];
        let (at, layer, area) = ((e.tx(), e.ty()), e.layer, e.obj.i("link_object_id"));
        // Their area is on the map, or among the scene's own objects
        // (FFIV's prisoners in Baron's cells, set with the jail's entities).
        let mut ways: Vec<usize> = (0..4)
            .filter(|&d| {
                let (x, y) = (at.0 + DX[d], at.1 + DY[d]);
                m.objs.iter().chain(self.f.ents.iter().map(|e| &e.obj)).any(|o| o.kind() == 13 && o.i("object_id") == area && o.covers(x, y))
                    && !m.wall(x, y, layer)
                    && !self.someone_at(x, y, i as i32)
                    && !self.f.men[0].at(x, y)
                    && !m.objs.iter().any(|o| matches!(o.kind(), 3 | 4 | 8 | 2) && o.covers(x, y))
            })
            .collect();
        if ways.is_empty() {
            return false;
        }
        let d = ways.swap_remove(self.rng.range(0, ways.len() as i32 - 1) as usize);
        let e = &mut self.f.ents[i];
        e.dir = d as u8;
        e.go(d, 1.0, own_pace(e.obj.i("move_speed_id")));
        true
    }
    /// The next tile of a person's route: round and round a closed line, there
    /// and back along an open one.  A foe (action 9) that comes upon a party,
    /// or in a defence to the end of the route, starts its script.
    fn follow_route(&mut self, m: &Map, i: usize) -> bool {
        let e = &self.f.ents[i];
        let is_line = |o: &Obj| o.kind() == 14 && o.i("object_id") == e.obj.i("link_object_id");
        // A scene may have moved the line (the lights in Narshe's mine).
        let line = self.f.ents.iter().find(|l| is_line(&l.obj)).map(|l| (&l.obj, l.tx() - l.obj.x, l.ty() - l.obj.y)).or_else(|| m.objs.iter().find(|o| is_line(o)).map(|o| (o, 0, 0)));
        let Some((line, sx, sy)) = line else { return false };
        let tiles = line.tiles();
        let (x, y, script) = (e.tx(), e.ty(), e.obj.i("script_id"));
        let foe = e.obj.i("action_id") == 9;
        // (Vector's soldiers go up and down lines of the same kind)
        let defence = self.s.flag(3, 41);
        let mut back = e.back;
        let n = tiles.len();
        let next = match tiles.iter().position(|t| (t.0 + sx, t.1 + sy) == (x, y)) {
            None => 0,
            Some(k) if line.ring => (k + 1) % n,
            Some(k) if !back && k + 1 >= n && foe && defence => {
                self.f.met = Some((script, 3));
                return true;
            }
            Some(k) => {
                back = if back { k > 0 } else { k + 1 >= n };
                if back { k.saturating_sub(1) } else { (k + 1).min(n - 1) }
            }
        };
        let Some(&(tx, ty)) = tiles.get(next) else { return false };
        let (dx, dy) = (tx + sx - x, ty + sy - y);
        if (dx, dy) == (0, 0) {
            return false;
        }
        let d = match (dx, dy) {
            (_, 1..) => 2,
            (_, ..=-1) => 0,
            (1.., _) => 1,
            _ => 3,
        };
        let (nx, ny) = (x + DX[d], y + DY[d]);
        let party = self.party_at(nx, ny);
        let e = &self.f.ents[i];
        let taken = e.solid && (party.is_some() || self.someone_at(nx, ny, i as i32));
        let e = &mut self.f.ents[i];
        e.back = back;
        if !e.obj.no("turn_around") {
            e.dir = d as u8;
        }
        if let (Some(p), true) = (party, foe) {
            self.f.met = Some((script, p as i32 - 1));
        } else if !taken {
            e.go(d, 1.0, own_pace(e.obj.i("move_speed_id")));
        }
        !taken
    }
    /// FFVI's lights in Narshe's mine, caught with OK: whether the red one is
    /// on the tile ahead, half a tile off at most (Current.CheckShineRoute).
    pub fn light_caught(&self) -> bool {
        let man = self.man();
        let (dx, dy) = (DX[man.dir as usize] as f32, DY[man.dir as usize] as f32);
        self.f.ents.iter().find(|e| e.id == 16).is_some_and(|e| {
            let (ax, ay) = (e.x - man.x - dx, e.y - man.y - dy);
            if dx == 0.0 { ay == 0.0 && ax.abs() <= 0.5 } else { ax == 0.0 && ay.abs() <= 0.5 }
        })
    }
    /// The number of the party (from 1) that stands on a tile.
    fn party_at(&self, x: i32, y: i32) -> Option<usize> {
        if self.f.men.first().is_some_and(|m| m.at(x, y)) {
            return Some(self.s.slot.max(1));
        }
        self.f.ents.iter().find(|e| (PARTY - 9..PARTY).contains(&e.id) && e.at(x, y)).map(|e| (PARTY - e.id) as usize)
    }
    /// A scene's "member k" (-1001 and on) means someone of another party for
    /// a while: `picks` gives the place in `men`, the party and the member.
    /// Everyone stays on the map as a figure of their own.
    pub fn swap_cast(&mut self, picks: &[(usize, usize, usize)]) {
        self.end_cast();
        self.s.store_slot();
        let from = self.f.men[0].clone_place();
        for &(place, slot, member) in picks {
            let id = CAST - (slot * 10 + member) as i32;
            let mut e = match self.f.ents.iter().position(|e| e.id == id) {
                Some(k) => self.f.ents.remove(k),
                None => {
                    let mut e = Ent::blank(id);
                    (e.x, e.y, e.layer, e.dir) = from;
                    (e.alpha, e.alpha_to) = (0.0, 0.0);
                    if let Some(&cid) = self.s.slots.get(slot - 1).and_then(|s| s.0.get(member)) {
                        let job = self.job_of(cid);
                        e.sheet = self.member_field_sheet(cid, job);
                    }
                    e
                }
            };
            e.id = LEADER - place as i32;
            let mut own = std::mem::replace(&mut self.f.men[place], e);
            own.id = CAST - place as i32;
            self.f.ents.push(own);
            self.f.casts.push((place, id));
        }
    }
    /// The party's own people are "member k" again.
    pub fn end_cast(&mut self) {
        for (place, id) in std::mem::take(&mut self.f.casts) {
            let Some(k) = self.f.ents.iter().position(|e| e.id == CAST - place as i32) else { continue };
            let mut own = self.f.ents.remove(k);
            own.id = LEADER - place as i32;
            let mut e = std::mem::replace(&mut self.f.men[place], own);
            e.id = id;
            self.f.ents.push(e);
        }
    }
    /// The leaders of parties 2 and 3 as the story figures -16 and -15.
    pub fn dress_stand_ins(&mut self) {
        for (id, slot) in [(-16, 2), (-15, 3)] {
            let Some(cid) = self.s.slots.get(slot - 1).and_then(|s| s.0.first().copied()) else { continue };
            if self.f.ent(id).is_none() {
                self.spawn_actor(id);
            }
            let job = self.job_of(cid);
            let sheet = self.member_field_sheet(cid, job);
            if let Some(e) = self.f.ent(id) {
                e.sheet = sheet;
            }
        }
    }
    /// The scene is over: the other parties' people leave the map.
    pub fn clear_cast(&mut self) {
        self.end_cast();
        self.f.ents.retain(|e| !(CAST - 99..=CAST).contains(&e.id));
    }
    /// FFVI's party placement: where the scene left each other party's leader,
    /// or beside the way to Terra (13, 14) and (15, 14) in the moogles'
    /// defence (seen in the original), else where the party itself stands.
    pub fn place_parties(&mut self, what: &str) {
        let m = self.f.men[0].clone_place();
        let map = self.s.at.map;
        let here = crate::rules::Place { map, x: m.0.round() as i32, y: m.1.round() as i32, layer: m.2, dir: m.3 };
        self.s.slot = self.s.slot.max(1);
        for n in 1..=self.s.slots.len() {
            if n == self.s.slot {
                continue;
            }
            let mut at = here;
            if let Some(e) = self.f.ents.iter().find(|e| e.id == CAST - 10 * n as i32) {
                (at.x, at.y, at.layer, at.dir) = (e.tx(), e.ty(), e.layer, e.dir);
                if what == "瓦礫の塔" {
                    // Where their stand-ins came down.
                    if let Some(e) = self.f.ents.iter().find(|e| e.id == [-16, -15][(n - 2) & 1]) {
                        (at.x, at.y, at.layer, at.dir) = (e.tx(), e.ty(), here.layer, 2);
                    }
                }
            } else if what == "ティナ防衛戦" {
                (at.x, at.y) = (if n == 2 { 13 } else { 15 }, 14);
            }
            self.s.slots[n - 1].1 = Some(at);
        }
        self.s.at = here;
        self.s.store_slot();
    }
    /// The leader's character number of the waiting party faced; 0 for none.
    pub fn party_ahead(&self) -> i32 {
        let d = self.man().dir as usize & 3;
        let n = self.party_at(self.s.at.x + DX[d], self.s.at.y + DY[d]);
        n.and_then(|n| self.s.slots.get(n - 1)).and_then(|s| s.0.first().copied()).unwrap_or(0)
    }
    fn job_of(&self, cid: i32) -> i32 {
        self.s.reserve.iter().chain(&self.s.party).find(|c| c.cid == cid).map_or_else(|| self.d.i("character_status", cid, "job_id"), |c| c.job)
    }
    /// FFVI: the parties not being played stand where they were left; talking
    /// to one plays sc_party.
    fn show_parties(&mut self) {
        if self.d.game != 6 || self.s.slots.len() < 2 {
            return;
        }
        for n in 1..=self.s.slots.len() {
            let id = PARTY - n as i32;
            let (cids, at) = self.s.slots[n - 1].clone();
            let here = at.filter(|a| n != self.s.slot && !cids.is_empty() && a.map == self.s.at.map);
            let have = self.f.ents.iter().position(|e| e.id == id);
            // Not twice: while a scene has their people out, those are seen.
            let here = here.filter(|_| !self.f.ents.iter().any(|e| e.id == CAST - 10 * n as i32));
            match (here, have) {
                (Some(at), None) => {
                    let mut e = Ent::blank(id);
                    (e.x, e.y, e.layer, e.dir, e.solid) = (at.x as f32, at.y as f32, at.layer, at.dir, true);
                    let job = self.job_of(cids[0]);
                    e.sheet = self.member_field_sheet(cids[0], job);
                    let script = self.d.t("script").ids.iter().copied().find(|&k| self.d.s("script", k, "script_name") == "sc_party");
                    e.obj = Obj::person(2, script.unwrap_or(0));
                    self.f.ents.push(e);
                }
                (None, Some(k)) => {
                    self.f.ents.remove(k);
                }
                _ => {}
            }
        }
    }
    fn someone_at(&self, x: i32, y: i32, not: i32) -> bool {
        let lay = self.f.men.first().map_or(2, |m| m.layer);
        let walls = &self.map().walls;
        let one = walls.iter().filter(|w| !w.is_empty()).count() < 2;
        // On the rafters (upper walls alone) those down on the stage aren't
        // in the way.
        let rafters = one && !walls[2].is_empty();
        self.f.ents.iter().enumerate().any(|(i, e)| {
            let met = e.layer == lay || one && !(rafters && e.layer == 0 && e.obj.kind() == 6);
            i as i32 != not && e.solid && e.at(x, y) && (not >= 0 || met)
        })
    }
    pub fn camera(&self) -> (i32, i32) {
        // The view stays with the party's own leader while a scene moves others.
        let own = self.f.casts.iter().any(|c| c.0 == 0).then(|| self.f.ents.iter().find(|e| e.id == CAST)).flatten();
        let (x, y) = self.f.cam.unwrap_or_else(|| own.or(self.f.men.first()).map_or((0.0, 0.0), |m| (m.x, m.y)));
        let (mut cx, mut cy) = ((x * 16.0).round() as i32 + 8 - self.lo.w / 2, (y * 16.0).round() as i32 + 8 - self.lo.h / 2);
        // FFVI looks one tile above whoever it follows (read off its camera;
        // the other five games look straight at them).
        if self.d.game == 6 {
            cy -= 16;
        }
        // The view stops at the edges of a place, and the party walks on alone.
        if let Some(m) = self.f.map.as_ref().filter(|m| !m.wrap) {
            let stop = |c: i32, from: i32, spare: i32| from * 16 + if spare <= 0 { spare / 2 } else { (c - from * 16).clamp(0, spare) };
            let (l, t, w, h) = m.range;
            (cx, cy) = (stop(cx, l, w * 16 - self.lo.w), stop(cy, t, h * 16 - self.lo.h));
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
        let march = self.f.march;
        for (i, e) in self.f.ents.iter_mut().enumerate() {
            let Some(film) = &e.film else { continue };
            let (mut x, mut y) = (e.x * 16.0 - cx as f32, e.y * 16.0 - cy as f32);
            if let Some((w, h)) = size {
                x = (x + w / 2.0).rem_euclid(w) - w / 2.0;
                y = (y + h / 2.0).rem_euclid(h) - h / 2.0;
            }
            let r = film.reach.max(64.0);
            let near = e.on_screen() || march || ((-r..self.lo.w as f32 + r).contains(&x) && (-r..self.lo.h as f32 + r).contains(&y));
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
        self.film_near();
    }
    /// Films the effects that lie over the whole map as near pictures.
    fn film_near(&mut self) {
        let Some(m) = self.f.map.clone() else { return };
        if !m.near.iter().any(|n| n.film > 0) {
            return;
        }
        if self.f.films.is_empty() {
            let here = fx::Spot::default();
            let mut store = self.fx.lock().unwrap();
            self.f.films = m
                .near
                .iter()
                .map(|n| {
                    let fx = (n.film > 0).then(|| store.get(self.d.s("mapobject", n.film, "asset_name")))??;
                    let mut show = Show::new(fx, (0, here), &[(0, here)], false, self.frame as u32);
                    // Mist is there already when the party arrives.
                    (0..80).for_each(|_| _ = show.step(0.1));
                    Some((show, gfx::Img::new(512, 512)))
                })
                .collect();
        }
        let mut films = std::mem::take(&mut self.f.films);
        let mut scene = fx::Scene { sheet: true, ..Default::default() };
        for (i, f) in films.iter_mut().enumerate() {
            let (Some((show, sheet)), true) = (f, self.near_on(&m, i)) else { continue };
            show.step(self.dt);
            show.scene(0, &mut scene);
            for v in &mut scene.v {
                (v.x, v.y) = (v.x + 256.0 - fx::MIDDLE.0, v.y + 256.0 - fx::MIDDLE.1);
            }
            sheet.px.fill(0);
            crate::fx_paint::paint(&scene, sheet, None);
        }
        self.f.films = films;
    }
    /// Whether one of the map's near pictures shows now.
    fn near_on(&self, m: &crate::map::Map, i: usize) -> bool {
        self.f.near.get(i).copied().flatten().unwrap_or(m.near[i].on)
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
        let (cx, cy) = (cx + (self.lo.w - lo.zone_w()) / 2, cy + (self.lo.h - lo.h) / 2);
        let Some(e) = self.f.men.first().filter(|e| e.alpha > 0.0) else { return };
        let (x, y) = (e.x * 16.0 - cx as f32, e.y * 16.0 - cy as f32);
        if self.s.ride != 1 && (self.d.is_world(self.s.at.map) || self.s.ride == 5) {
            self.draw_ride(lo, e, x, y);
        } else {
            self.draw_ent(lo, e, x, y, O);
        }
    }
    pub fn draw_field(&mut self) {
        if self.blind {
            return;
        }
        if self.f.map.is_none() {
            self.hi.clear(0xff000000);
            return;
        }
        self.paint_field();
        self.lo.double_to(&mut self.hi);
        if let Some((t, at)) = self.f.title.clone() {
            // Titles can name a hero by tag ("(CECIL)'s Quarters").
            let t = self.fill_text(&t);
            let w = gfx::text_w(&t) + 60;
            if at > 0.2 {
                self.hi.window((gw() - w) / 2, 40, w, 42);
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
    /// FFVI shows its worlds through a tilted camera, on foot and in the air.
    pub fn six_view(&self) -> bool {
        self.d.game == 6 && !self.f.march && (self.f.bird || self.f.map.as_ref().is_some_and(|m| m.world))
    }
    /// The ship's own movement and the camera's, one frame.
    fn fly_on(&mut self, dt: f32) {
        if !self.six_view() {
            return;
        }
        if self.f.sky.is_none() {
            let on = self.f.bird;
            self.set_bird(on);
            self.f.bird = on;
        }
        if let Some((t, show)) = &mut self.f.capital {
            if let Some(s) = show {
                s.borrow_mut().step(dt);
            }
            if let (Some(t), Some(sky)) = (t.as_mut(), self.f.sky.as_mut()) {
                *t += dt;
                Rc::make_mut(sky).risen = Some(crate::bird::CAPITAL.0 + crate::bird::CAPITAL.1 * *t);
            }
        }
        let aboard = self.s.ride == 3;
        self.f.fly.up_to = if self.f.bird || aboard { 1.0 } else { 0.0 };
        if self.f.fly.up <= 0.0 && self.f.fly.up_to <= 0.0 {
            self.f.fly = crate::flight::Flight::default();
        }
        if let Some((path, t)) = &mut self.f.path {
            *t += dt;
            let (at, done) = (path.at(*t), *t >= path.secs());
            let f = &mut self.f.fly;
            let (turn, climb) = (at.2 - f.heading, at.3 - f.alt);
            (f.heading, f.alt, f.rise) = (at.2, at.3, at.4);
            f.lean(true, if turn.abs() > 4.0 * dt { turn } else { 0.0 }, if climb.abs() > 0.05 * dt { climb } else { 0.0 }, dt);
            if done {
                self.f.path = None;
            }
            self.put_ship(at.0, at.1);
        }
        let (dx, dy) = self.f.fly.step(dt);
        if (dx, dy) != (0.0, 0.0) {
            if let Some(c) = &mut self.f.cam {
                *c = (c.0 + dx, c.1 + dy);
            }
            let at = self.f.men.first().map_or((0.0, 0.0), |e| (e.x, e.y));
            self.put_ship(at.0 + dx, at.1 + dy);
        }
    }
    /// Off the airship, which waits here; esper Terra and the bird don't.
    pub fn leave_ship(&mut self) {
        if std::mem::take(&mut self.s.flown) == 0 {
            self.s.airship = Some((self.s.at.x, self.s.at.y));
            self.s.airship_map = self.s.at.map;
        }
        (self.s.ride, self.f.air) = (1, 0.0);
    }
    /// Has the ship, and the party in it, at a place on the map in tiles.
    pub fn put_ship(&mut self, x: f32, y: f32) {
        let Some(m) = self.f.map.clone() else { return };
        let (w, h) = (m.w as f32, m.h as f32);
        let (x, y) = if m.wrap { (x.rem_euclid(w), y.rem_euclid(h)) } else { (x, y) };
        if let Some(e) = self.f.men.first_mut() {
            (e.x, e.y, e.mv) = (x, y, None);
        }
        if let Some((tx, ty)) = m.norm(x.round() as i32, y.round() as i32) {
            (self.s.at.x, self.s.at.y) = (tx, ty);
        }
    }
    /// The world as FFVI shows it: ground and sky, then everyone on it, far
    /// ones first, and the ship over its shadow.
    fn paint_six(&mut self, m: &Map) {
        let ms = (self.time * 1000.0) as u32;
        self.reveal_passage(m);
        let mut lo = std::mem::replace(&mut self.lo, gfx::Img::new(0, 0));
        let lens = self.f.fly.lens();
        let up = self.f.fly.up;
        let man = self.f.men.first().map_or((0.0, 0.0), |e| (e.x, e.y));
        let ahead = self.f.fly.ahead();
        let out = if self.f.cam.is_some() { 0.0 } else { crate::flight::BEHIND * up };
        let north = crate::flight::AFOOT * (1.0 - up);
        let at = self.f.cam.unwrap_or(man);
        let mut at = (at.0 * 16.0 + 8.0 + ahead.0 * out, at.1 * 16.0 + 8.0 + ahead.1 * out - north);
        if self.f.shake.0 > 0.0 {
            let k = (self.time * 40.0).sin() * self.f.shake.0;
            if self.f.shake.1 > 0.0 { at.0 += k } else { at.1 += k }
        }
        let regions = self.f.regions(self.time);
        let open = |x: i32, y: i32| m.norm(x, y).map_or(-1, |p| regions.ms(p));
        lens.paint(&mut lo, m, self.f.sky.as_deref(), at, ms, self.time, self.f.rough, &open);
        if self.f.looks[1].0 > 0.0 || self.f.sepia {
            let plain = lo.px.clone();
            crate::gfx::sepia(&mut lo);
            if !self.f.sepia && self.f.looks[1].0 < 1.0 {
                crate::gfx::mix_in(&mut lo, &plain, 1.0 - self.f.looks[1].0);
            }
        }
        if self.f.wash.1 > 0.0 {
            lo.fade(self.f.wash.0, self.f.wash.1);
        }
        self.searchlights(&mut lo, &lens);
        let (w, h) = ((m.w * 16) as f32, (m.h * 16) as f32);
        let spot = |x: f32, y: f32| {
            let (mut dx, mut dy) = (x * 16.0 + 8.0 - at.0, y * 16.0 + 8.0 - at.1);
            if m.wrap {
                dx = (dx + w / 2.0).rem_euclid(w) - w / 2.0;
                dy = (dy + h / 2.0).rem_euclid(h) - h / 2.0;
            }
            (dx, dy)
        };
        // Where figures stand in their tile, from its middle.
        let stand = 8.0 + (crate::flight::FEET - crate::flight::AFOOT - 8.0) * (1.0 - up);
        let aboard = self.s.ride == 3;
        let mut v: Vec<(f32, bool, &Ent)> = Vec::new();
        for (e, man) in self.f.ents.iter().map(|e| (e, false)).chain(self.f.men.iter().rev().map(|e| (e, true))) {
            if e.alpha <= 0.0 || e.on_screen() || !man && parked(m, e) || man && aboard {
                continue;
            }
            // From the air only the figures made for that view are seen.
            if self.f.bird && !man && e.obj.kind() != 5 && e.obj.i("birdview_puppet") == 0 {
                continue;
            }
            let (dx, dy) = spot(e.x, e.y);
            v.push((lens.depth(dx, dy), man, e));
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let here = |w: i32| w == 0 || w == m.id;
        let airship = self.s.airship.filter(|_| !self.s.airship_hidden && here(self.s.airship_map));
        let chocobo = self.s.chocobo.filter(|_| here(self.s.chocobo_map));
        for (ride, p) in [(4, self.s.ship), (3, airship), (5, chocobo)] {
            if let (Some((x, y)), true) = (p, self.s.ride != ride) {
                let (dx, dy) = spot(x as f32, y as f32);
                if let Some((sx, sy, _)) = lens.project(dx, dy + stand, 0.0, lo.w) {
                    let mut e = Ent::blank(0);
                    e.dir = 3;
                    let air = if ride == 3 { self.f.air } else { 0.0 };
                    self.draw_vehicle(&mut lo, ride, &e, (sx - 8.0).round(), (sy - 16.0).round(), air);
                }
            }
        }
        for (_, man, e) in v {
            let (dx, dy) = spot(e.x, e.y);
            let wide = if m.world && e.obj.w > 1 { (e.obj.w - 1) as f32 * 8.0 } else { 0.0 };
            let flies = e.obj.i("birdview_puppet") != 0;
            let foot = if flies { 0.0 } else { stand };
            let Some((sx, sy, k)) = lens.project(dx + wide, dy + foot, 0.0, lo.w) else { continue };
            if sx < -80.0 || sx > lo.w as f32 + 80.0 || sy < -80.0 || sy > lo.h as f32 + 80.0 {
                continue;
            }
            let o = Opt { alpha: (e.alpha * 256.0) as u32, ..O };
            if !flies && ((k - 1.0).abs() < 0.15 || e.sheet.is_none()) {
                let (x, y) = ((sx - 8.0).round(), (sy - 16.0).round());
                if man && e.id == LEADER && self.s.ride != 1 {
                    self.draw_ride(&mut lo, e, x, y);
                } else {
                    self.draw_ent(&mut lo, e, x, y, o);
                }
                continue;
            }
            let Some(s) = &e.sheet else { continue };
            let key = if e.forced && s.anims.contains_key(&e.anim) { e.anim.as_str() } else { e.facing() };
            let Some(a) = s.anims.get(key).or_else(|| s.anims.get("Default")).or_else(|| s.anims.values().next()) else { continue };
            let f = e.pick(a, e.t);
            let (rx, ry, rw, rh) = f.rect;
            let (fw, fh) = ((rw as f32 * k).round() as i32, (rh as f32 * k).round() as i32);
            if flies {
                if let Some(&sh) = s.rects.get("Shadow_01") {
                    shadow(&mut lo, &lens, &s.img, sh, (dx, dy));
                }
                let Some((sx, sy, _)) = lens.project(dx, dy, self.f.fly.hangs().max(12.0), lo.w) else { continue };
                lo.stretch(&s.img, rx, ry, rw, rh, (sx - fw as f32 / 2.0).round() as i32, (sy - fh as f32 / 2.0).round() as i32, fw, fh, Opt { flip: f.flip, ..o });
            } else {
                lo.stretch(&s.img, rx, ry, rw, rh, (sx - fw as f32 / 2.0 + f.ox * k).round() as i32, (sy - fh as f32 - f.oy * k).round() as i32, fw, fh, Opt { flip: f.flip, alpha: (o.alpha as f32 * f.alpha) as u32, ..o });
            }
        }
        if aboard {
            self.draw_ship(&mut lo, &lens, spot(man.0, man.1));
        }
        if self.f.mono {
            crate::gfx::grey(&mut lo);
        }
        if self.f.looks[3].0 > 0.0 {
            crate::gfx::ripple(&mut lo, self.time, self.f.looks[3].0);
        }
        if self.f.dizzy {
            crate::gfx::sway(&mut lo, self.time);
        }
        if let Some((now, _, _)) = self.f.zoom {
            crate::gfx::stretch(&mut lo, now.0, now.1, self.f.zoom_at);
        }
        self.lo = lo;
    }
    /// The capital's searchlights, over the sky only.
    fn searchlights(&self, lo: &mut gfx::Img, lens: &crate::flight::Lens) {
        let Some((t, Some(show))) = &self.f.capital else { return };
        let mut scene = Scene::default();
        show.borrow().scene(0, &mut scene);
        // Filmed 512 dots square and shown 477 wide, sinking with the sky.
        let k = 476.9 / 512.0;
        let v = crate::bird::LIGHTS.0 + crate::bird::LIGHTS.1 * t.unwrap_or(0.0);
        for p in &mut scene.v {
            p.x = (p.x - fx::MIDDLE.0) * k + lo.w as f32 / 2.0;
            p.y = (p.y - fx::MIDDLE.1) * k + 135.3 + v * 476.9;
        }
        let from = (lens.horizon().clamp(0, lo.h) * lo.w) as usize;
        let ground = lo.px[from..].to_vec();
        crate::fx_paint::paint(&scene, lo, Some(&mut Vec::new()));
        lo.px[from..].copy_from_slice(&ground);
    }
    /// The ship from behind: it looks up, down and into its turns.
    fn draw_ship(&self, lo: &mut gfx::Img, lens: &crate::flight::Lens, (dx, dy): (f32, f32)) {
        let asset = self.d.i("transportation", self.transport(3), "asset_id");
        let Some(s) = self.sheets.peek(self.d.s("field_character_asset", asset, "asset_name")) else { return };
        let fly = &self.f.fly;
        if let Some(&sh) = s.rects.get("Shadow_01").or_else(|| s.rects.get("Shadow_00")) {
            shadow(lo, lens, &s.img, sh, (dx, dy));
        }
        let side = fly.bank.abs() > 2.0;
        let key = match (fly.look, side) {
            (l, true) if l < -6.0 => "LookUpL",
            (l, false) if l < -6.0 => "LookUp",
            (l, true) if l > 6.0 => "LookDownL",
            (l, false) if l > 6.0 => "LookDown",
            (_, true) => "LookLeft",
            _ => "Default",
        };
        let n = (self.time * 10.0) as i32 & 1;
        let Some(&(rx, ry, rw, rh)) = s.rects.get(&format!("{key}_{n:02}")).or_else(|| s.rects.get(&format!("Default_{n:02}"))).or_else(|| s.rects.get("Default_00")) else { return };
        let Some((sx, sy, k)) = lens.project(dx, dy, fly.hangs(), lo.w) else { return };
        let (w, h) = ((rw as f32 * k).round() as i32, (rh as f32 * k).round() as i32);
        lo.stretch(&s.img, rx, ry, rw, rh, (sx - w as f32 / 2.0).round() as i32, (sy - h as f32 / 2.0).round() as i32, w, h, Opt { flip: fly.bank < 0.0 && side, ..O });
    }
    /// Turns the view from the air on or off; the sky is the map's own.
    pub fn set_bird(&mut self, on: bool) {
        self.f.bird = on;
        (self.f.tilt, self.f.tilt_to) = (0.0, 0.0);
        if on && self.f.sky.is_none() {
            let Some(m) = self.f.map.clone() else { return };
            let name = m.dir.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            let skies = self.d.root.join("map").join("sky");
            if name.eq_ignore_ascii_case("map_10010_1") {
                self.f.sky = crate::bird::Sky::capital(&skies).map(Rc::new);
                let film = self.fx.lock().unwrap().get("ef_ff6_e_017");
                let here = fx::Spot::default();
                self.f.capital = Some((None, film.map(|f| Rc::new(RefCell::new(Show::new(f, (0, here), &[(0, here)], false, 1))))));
            } else {
                self.f.sky = crate::bird::Sky::load(&skies, &name, self.f.sky_dark).map(Rc::new);
            }
        }
    }
    /// The map seen from the air: ground and sky, then whoever is about,
    /// farther ones first; those that fly (birdview puppets) float above
    /// their shadows.
    fn paint_bird(&mut self, m: &Map) {
        let at = self.f.cam.unwrap_or_else(|| self.f.men.first().map_or((0.0, 0.0), |e| (e.x, e.y)));
        let at = (at.0 * 16.0 + 8.0, at.1 * 16.0 + 8.0);
        let ms = (self.time * 1000.0) as u32;
        self.reveal_passage(&m);
        let mut lo = std::mem::replace(&mut self.lo, gfx::Img::new(0, 0));
        let view = if self.f.march { crate::bird::View::march() } else { crate::bird::View::new(self.f.tilt) };
        // Changing grounds (the mountain opened to the underworld) as on the flat map.
        let regions = self.f.regions(self.time);
        let open = |x: i32, y: i32| m.norm(x, y).map_or(-1, |p| regions.ms(p));
        crate::bird::paint(&mut lo, &view, m, self.f.sky.as_deref(), at, ms, self.time, self.f.rough, &open);
        // Tilting down, flyers come down to the ground and to their size on the flat map.
        let low = 1.0 - view.tilt();
        let (w, h) = ((m.w * 16) as f32, (m.h * 16) as f32);
        let mut v: Vec<(f32, &Ent)> = Vec::new();
        // Only the flyers made for this view, the party and the buildings
        // that stand on the map (castles, towers) are seen from up here.
        let march = self.f.march;
        let shown = |e: &&Ent| e.alpha > 0.0 && !e.on_screen() && e.sheet.is_some() && (e.id < -1000 || e.obj.kind() == 5 || e.obj.i("birdview_puppet") != 0 && !parked(m, e));
        for e in self.f.ents.iter().chain(self.f.men.iter()).filter(shown) {
            let (mut dx, mut dy) = (e.x * 16.0 + 8.0 - at.0, e.y * 16.0 + 8.0 - at.1);
            if m.wrap {
                dx = (dx + w / 2.0).rem_euclid(w) - w / 2.0;
                dy = (dy + h / 2.0).rem_euclid(h) - h / 2.0;
            }
            v.push((dy, e));
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, e) in v {
            let (mut dx, mut dy) = (e.x * 16.0 + 8.0 - at.0, e.y * 16.0 + 8.0 - at.1);
            if m.wrap {
                dx = (dx + w / 2.0).rem_euclid(w) - w / 2.0;
                dy = (dy + h / 2.0).rem_euclid(h) - h / 2.0;
            }
            let Some((sx, sy, k)) = view.project(dx, dy, lo.w) else { continue };
            let Some(s) = &e.sheet else { continue };
            // The march's walkers keep to the ground.
            let flies = e.obj.i("birdview_puppet") != 0 && !march;
            let size = k * if flies { 1.0 - (1.0 - crate::bird::FLYER_SIZE) * low } else if march { crate::bird::MARCH_SIZE } else { 1.0 };
            let o = Opt { alpha: (e.alpha * 256.0) as u32, ..O };
            if flies {
                if let Some(&(rx, ry, rw, rh)) = s.rects.get("Shadow_01") {
                    let (sw, sh) = ((rw as f32 * size).round() as i32, (rh as f32 * size).round() as i32);
                    // The flat map shows no shadows under them.
                    lo.stretch(&s.img, rx, ry, rw, rh, (sx - sw as f32 / 2.0).round() as i32, (sy - sh as f32 / 2.0).round() as i32, sw, sh, Opt { alpha: (o.alpha as f32 / 2.0 * low) as u32, ..O });
                }
            }
            let key = if e.forced && s.anims.contains_key(&e.anim) { e.anim.as_str() } else { e.facing() };
            let Some(a) = s.anims.get(key).or_else(|| s.anims.get("Default")).or_else(|| s.anims.values().next()) else { continue };
            let f = e.pick(a, e.t);
            let (rx, ry, rw, rh) = f.rect;
            let (fw, fh) = ((rw as f32 * size).round() as i32, (rh as f32 * size).round() as i32);
            let lift = if flies { crate::bird::FLIGHT * k * low } else { 0.0 };
            // Flyers are centred on their spot in the air; walkers stand on theirs.
            let foot = if flies { fh as f32 / 2.0 } else { fh as f32 };
            let (mut x, mut y) = (sx - fw as f32 / 2.0 + f.ox * size, sy - foot - lift - f.oy * size);
            // Tilting down, everyone moves over to where the flat map stands
            // them (feet on the tile's lower edge, castles in the middle of the
            // ground they cover), so nothing jumps when the flat map takes over.
            let e_ = view.tilt();
            if e_ > 0.0 {
                let wide = if m.world && e.obj.w > 1 { (e.obj.w - 1) as f32 * 8.0 } else { 0.0 };
                if let Some((fx_, fy_, _)) = view.project(dx + wide, dy + 8.0, lo.w) {
                    let (x1, y1) = (fx_ - fw as f32 / 2.0 + f.ox * size, fy_ - fh as f32 - f.oy * size);
                    (x, y) = (x + (x1 - x) * e_, y + (y1 - y) * e_);
                }
            }
            lo.stretch(&s.img, rx, ry, rw, rh, x.round() as i32, y.round() as i32, fw, fh, Opt { flip: f.flip, alpha: (o.alpha as f32 * f.alpha) as u32, ..o });
        }
        // The falling snow of the march lies over the whole view: its film
        // (128 dots across) stretched to the screen's width.
        if march {
            for e in self.f.ents.iter().filter(|e| e.film.is_some() && e.obj.i("birdview_puppet") != 0 && e.alpha > 0.0) {
                let Some(show) = e.show.as_ref() else { continue };
                let mut scene = Scene::default();
                show.borrow().scene(0, &mut scene);
                let k = lo.w as f32 / (2.0 * FX_REACH);
                for v in &mut scene.v {
                    v.x = (v.x - fx::MIDDLE.0) * k + lo.w as f32 / 2.0;
                    v.y = (v.y - fx::MIDDLE.1) * k + lo.h as f32 / 2.0;
                    v.c[3] *= e.alpha;
                }
                crate::fx_paint::paint_veiled(&scene, &mut lo);
            }
        }
        if self.f.wash.1 > 0.0 {
            lo.fade(self.f.wash.0, self.f.wash.1);
        }
        self.lo = lo;
    }
    /// The opening's staff names, one card at a time, centred near the top
    /// of the original's view. Timed on the original (driver, 2026-12-23):
    /// the first card 10.8 s after the fade-in begins, a new one every 4.8 s,
    /// each fading in and out over 0.6 s; role over name, bold.
    fn draw_staff(&mut self) {
        let Some((cards, start)) = &self.f.staff else { return };
        let t = self.time - start - 10.8;
        if t < 0.0 {
            return;
        }
        let k = (t / 4.8) as usize;
        let Some(card) = cards.get(k) else { return };
        let local = t - k as f32 * 4.8;
        let a = (local / 0.6).min((4.8 - local) / 0.6).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let card = card.clone();
        let top = (crate::game::H - 360) / 2 + 34;
        for (i, (line, c)) in card.iter().enumerate() {
            let col = ((a * 255.0) as u32) << 24 | (c & 0xffffff);
            let x = (crate::game::W - gfx::text_w_k(line, gfx::MEDIUM)) / 2;
            let y = top + i as i32 * 16;
            // Bold: drawn twice, a dot apart.
            self.hi.text_m(x, y, line, col);
            self.hi.text_m(x + 1, y, line, col);
        }
    }
    /// The ending's pieces over the scene: a hero's face and name, and the
    /// staff roll rising from the bottom (sizes and pace estimated).
    /// The ending's cast: the hero's name with "as" under it fades in and
    /// sinks away, the full name rises and fades ("And You" just stands).
    /// Sizes, places and speeds from the original's `ending_scroll_message`
    /// and `EndingScrollMessageController` (1080 lines there, 480 here).
    fn draw_ed_name(&mut self, step: EdStep, cid: i32, t: f32) {
        let k = crate::game::H as f32 / 1080.0;
        let w = crate::game::W;
        let y = |up: f32| crate::game::H - (up * k).round() as i32;
        // 60 x 3 lines a second, 0.3 of the light a second.
        let moved = t * 180.0;
        let (sink, light) = match step {
            EdStep::NameIn => (0.0, (t * 0.3).min(1.0)),
            EdStep::NameOut if moved >= 270.0 => return,
            EdStep::NameOut => (moved, 1.0),
            EdStep::FullIn => ((276.0 - moved).max(0.0), 1.0),
            EdStep::FullOut => (0.0, (1.0 - t * 0.3).max(0.0)),
            EdStep::AndYou => (0.0, 1.0),
        };
        if light <= 0.0 {
            return;
        }
        let floor = y(54.0);
        let put = |g: &mut Game, name: &str, up: f32| {
            let Some(p) = g.art(name, 310, 44) else { return false };
            let top = y(up - sink) - 22;
            let h = (floor - top).clamp(0, 44);
            if h > 0 {
                g.hi.part(&p, 0, 0, 310, h, (w - 310) / 2, top, gfx::Opt { alpha: (light * 256.0) as u32, ..gfx::O });
            }
            true
        };
        match step {
            EdStep::NameIn | EdStep::NameOut => {
                put(self, "ending/ending_text_01", 264.0);
                let name = self.s.name_of(&self.d, cid);
                let col = ((light * 255.0) as u32) << 24 | 0xffffff;
                let x = (w - gfx::text_w_k(&name, gfx::MEDIUM)) / 2;
                let top = y(302.0 - sink) - 10;
                if top + 20 < floor {
                    self.hi.text_m(x, top, &name, col);
                    self.hi.text_m(x + 1, top, &name, col);
                }
            }
            EdStep::AndYou => {
                put(self, "ending/ending_text_02", 120.0);
            }
            _ => {
                let n = format!("ending/ending_name_p{cid:03}");
                let _ = put(self, &format!("{n}_en"), 264.0) || put(self, &n, 264.0);
            }
        }
    }
    fn draw_ending(&mut self) {
        let (w, h) = (crate::game::W, crate::game::H);
        if let Some(cid) = self.f.face {
            self.face(cid, (w - 96) / 2, h / 2 - 130, 96);
        }
        if let Some((step, cid, t)) = self.f.ed_name {
            self.draw_ed_name(step, cid, t);
        }
        if let Some((lines, start)) = &self.f.roll {
            let rise = (self.time - start) * ROLL_SPEED;
            let lines = lines.clone();
            for (i, (line, c)) in lines.iter().enumerate() {
                let y = h as f32 + i as f32 * ROLL_LINE - rise;
                if line.is_empty() || y < -20.0 || y > h as f32 {
                    continue;
                }
                let x = (w - gfx::text_w_k(line, gfx::MEDIUM)) / 2;
                self.hi.text_m(x, y as i32, line, *c);
            }
        }
    }
    /// Which hidden passage the party leader stands in, for the map to show.
    fn reveal_passage(&self, m: &Map) {
        let p = self.f.men.first().map_or(0, |e| m.passage_at(e.x.round() as i32, e.y.round() as i32));
        m.reveal.store(p, std::sync::atomic::Ordering::Relaxed);
    }
    fn paint_field(&mut self) {
        let Some(m) = self.f.map.clone() else { return };
        if self.six_view() {
            return self.paint_six(&m);
        }
        if self.f.bird {
            return self.paint_bird(&m);
        }
        let (cx, cy) = self.camera();
        let ms = (self.time * 1000.0) as u32;
        let mut lo = std::mem::replace(&mut self.lo, gfx::Img::new(0, 0));
        self.reveal_passage(&m);
        let (hidden, only) = (self.f.far_hidden, self.f.far_only);
        m.draw_far(&mut lo, cx, cy, self.time, self.f.rough, self.f.far_shift, &|p| !hidden && only.map_or(p.on, |n| n == p.n));
        let regions = self.f.regions(self.time);
        let open = |x: i32, y: i32| m.norm(x, y).map_or(-1, |p| regions.ms(p));
        let wash = self.f.wash;
        let toned = if self.f.sepia { 1.0 } else { self.f.looks[1].0 };
        if toned > 0.0 {
            // The map alone, toned, then everyone on it in colour.
            for n in 0..4 {
                m.draw_slid(&mut lo, n, cx, cy, ms, &open, &self.f.slides[n]);
            }
            if toned < 1.0 {
                let plain = lo.px.clone();
                crate::gfx::sepia(&mut lo);
                crate::gfx::mix_in(&mut lo, &plain, 1.0 - toned);
            } else {
                crate::gfx::sepia(&mut lo);
            }
            if wash.1 > 0.0 {
                lo.fade(wash.0, wash.1);
            }
            for layer in [0, 1, 2, 9] {
                self.draw_ents(&mut lo, cx, cy, layer);
            }
            self.lo = lo;
            return;
        }
        // A colour wash (ColorFade) tints the map only: in FFII's opening the
        // fires and people stay bright on the darkened, then red, village.
        let washed = |lo: &mut gfx::Img, draw: &dyn Fn(&mut gfx::Img)| {
            if wash.1 > 0.0 {
                let before = lo.clone();
                draw(lo);
                lo.fade_changed(&before, wash.0, wash.1);
            } else {
                draw(lo);
            }
        };
        m.draw_slid(&mut lo, 0, cx, cy, ms, &open, &self.f.slides[0]);
        m.draw_passages(&mut lo, 2, cx, cy, ms, true);
        m.draw_passages(&mut lo, 3, cx, cy, ms, true);
        if wash.1 > 0.0 {
            lo.fade(wash.0, wash.1);
        }
        self.draw_ents(&mut lo, cx, cy, 0);
        let mut heads = Vec::new();
        self.heads(&lo, cx, cy, 0, &mut heads);
        washed(&mut lo, &|l| m.draw_slid(l, 1, cx, cy, ms, &open, &self.f.slides[1]));
        heads.retain(|&(at, _)| !m.solid_dot(1, at as i32 % lo.w + cx, at as i32 / lo.w + cy, ms, &open, &self.f.slides[1]));
        put_back(&mut lo, &heads);
        self.draw_ents(&mut lo, cx, cy, 1);
        if self.f.roof >= 1.0 {
            // Heads stand out over the tiles above that aren't wholly solid.
            let over = |lo: &mut gfx::Img, heads: &mut Vec<(usize, u32)>, n: usize| {
                heads.retain(|&(at, _)| !m.solid_dot(n, at as i32 % lo.w + cx, at as i32 / lo.w + cy, ms, &open, &self.f.slides[n]));
                put_back(lo, heads);
            };
            self.heads(&lo, cx, cy, 1, &mut heads);
            washed(&mut lo, &|l| m.draw_slid(l, 2, cx, cy, ms, &open, &self.f.slides[2]));
            over(&mut lo, &mut heads, 2);
            self.draw_ents(&mut lo, cx, cy, 2);
            self.heads(&lo, cx, cy, 2, &mut heads);
            washed(&mut lo, &|l| m.draw_slid(l, 3, cx, cy, ms, &open, &self.f.slides[3]));
            over(&mut lo, &mut heads, 3);
        } else if self.f.roof > 0.0 {
            let mut up = lo.clone();
            washed(&mut up, &|l| {
                m.draw_slid(l, 2, cx, cy, ms, &open, &self.f.slides[2]);
                m.draw_slid(l, 3, cx, cy, ms, &open, &self.f.slides[3]);
            });
            let a = (self.f.roof * 256.0) as u32;
            lo.part(&up, 0, 0, up.w, up.h, 0, 0, Opt { alpha: a, ..O });
        }
        if self.f.roof < 1.0 {
            washed(&mut lo, &|l| {
                m.draw_passages(l, 2, cx, cy, ms, false);
                m.draw_passages(l, 3, cx, cy, ms, false);
            });
        }
        self.draw_ents(&mut lo, cx, cy, 9);
        if self.f.storm > 0.0 {
            washed(&mut lo, &|l| self.draw_storm(l));
        }
        let mid = ((lo.w / 2 - 8) as f32, (lo.h / 2 - 8) as f32);
        for e in self.f.ents.iter().filter(|e| e.on_screen()) {
            self.draw_ent(&mut lo, e, mid.0, mid.1, O);
        }
        for (i, n) in m.near.iter().enumerate() {
            if self.near_on(&m, i) {
                let e = self.f.men.first().map_or((0.0, 0.0), |e| (e.x, e.y));
                // The middle of the light goes with the feet (FFV), in FFVI 18
                // dots over the tile's middle (measured, maps 328 and 539).
                let up = if self.d.game == 6 { 18.0 } else { FEET[usize::from(self.d.game).min(6)] };
                let at = (e.0 * 16.0 + 8.0 - cx as f32, e.1 * 16.0 + 8.0 - up - cy as f32);
                m.draw_pane(&mut lo, n, cx, cy, self.time, (0.0, 0.0), Some((at, self.f.hole.0)), self.f.films.get(i).and_then(|f| Some(&f.as_ref()?.1)));
            }
        }
        self.draw_sign(&mut lo, cx, cy);
        if self.f.mono {
            crate::gfx::grey(&mut lo);
        }
        if self.f.looks[3].0 > 0.0 {
            crate::gfx::ripple(&mut lo, self.time, self.f.looks[3].0);
        }
        if self.f.dizzy {
            crate::gfx::sway(&mut lo, self.time);
        }
        if let Some((now, _, _)) = self.f.zoom {
            crate::gfx::stretch(&mut lo, now.0, now.1, self.f.zoom_at);
        }
        self.lo = lo;
    }
    /// Shows or takes away one of the map's near pictures.
    pub fn show_near(&mut self, n: u8, on: bool) {
        let Some(m) = &self.f.map else { return };
        for (i, _) in m.near.iter().enumerate().filter(|x| x.1.n == n) {
            if let Some(k) = self.f.near.get_mut(i) {
                *k = Some(on);
            }
        }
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
            if !m.world {
                self.paper_map(&m);
            } else {
                let s = self.f.small.get_or_insert_with(|| m.small(132));
                let (x, y) = (gw() - 18 - s.img.w, 18);
                self.hi.blit(&s.img, x, y);
                let (px, py) = s.spot(self.s.at.x, self.s.at.y, s.img.w, s.img.h);
                let (px, py) = (x + px, y + py);
                // Aboard FFVI's airship it points where that heads.
                let dir = if self.s.ride == 3 && self.six_view() { [0u8, 3, 2, 1][(self.f.fly.heading / 90.0).round() as usize % 4] } else { self.f.men[0].dir };
                self.hi.tri(px, py, 6, dir, 0xff400808);
                self.hi.tri(px, py, 5, dir, 0xffff2020);
            }
        }
        let t = self.d.msg("MSG_SYSTEM_CS_0_036").to_string();
        let x = gw() - 20 - gfx::text_w(&t);
        // In flight the way down stands below it (FFVI: "Disembark").
        let up = if self.s.ride == 3 && self.six_view() { 24 } else { 0 };
        self.hi.text(x, 444 - up, &t, gfx::WHITE);
        self.key_cap(crate::ui::Key::Pause, x - 34, 441 - up);
        if up > 0 {
            let t = self.d.msg("MSG_SYSTEM_435").to_string();
            let x = x.min(gw() - 20 - gfx::text_w(&t));
            // Measured out of sight first: a keyboard's cap is wider.
            let w = self.key_cap(crate::ui::Key::Back, -400, 441);
            self.hi.text(x, 444, &t, gfx::WHITE);
            self.key_cap(crate::ui::Key::Back, x - 13 - w, 441);
        }
    }
    /// Draws the people of one layer from back to front; 9 = those above all.
    /// Who stands on a layer, in drawing order, and where in the picture.
    fn placed(&self, lo: &gfx::Img, cx: i32, cy: i32, layer: u8) -> Vec<(&Ent, bool, f32, f32)> {
        let m = self.f.map.as_ref().unwrap();
        // Effects in rooms one can't see into stay below the roof.
        let hidden = |e: &Ent| e.layer == 0 && self.f.roof >= 1.0;
        let v: Vec<(&Ent, bool)> = self.f.ents.iter().map(|e| (e, false)).chain(self.f.men.iter().rev().map(|e| (e, true))).filter(|(e, _)| e.alpha > 0.0 && !e.on_screen() && if e.over && !(e.film.is_some() && hidden(e)) { layer == 9 } else { e.layer == layer && layer != 9 }).collect();
        // On the same row, later pieces of one figure go below earlier ones
        // (FFV's wind drake: head over body over shadow).
        // Pieces of one figure (effects sharing a picture, side by side)
        // sort together, half a row behind the highest piece: FFV's king
        // climbs onto the wind drake's back and rides it in front.
        let piece = |e: &Ent| e.obj.kind() == 10 && e.sheet.is_some();
        let row = |e: &Ent, man: bool| {
            if man || !piece(e) {
                return e.y;
            }
            let id = e.obj.i("asset_id");
            v.iter().filter(|(o, m)| !m && piece(o) && o.obj.i("asset_id") == id && (o.x - e.x).abs() < 1.0 && (o.y - e.y).abs() <= 2.0).map(|(o, _)| o.y).fold(e.y, f32::min) - 0.5
        };
        let mut v: Vec<(usize, f32, (&Ent, bool))> = v.iter().enumerate().map(|(i, &(e, m))| (i, row(e, m), (e, m))).collect();
        v.sort_by(|(i, ya, a), (j, yb, b)| ya.total_cmp(yb).then(a.1.cmp(&b.1)).then(if a.1 { i.cmp(j) } else { j.cmp(i) }));
        let mut out = Vec::with_capacity(v.len());
        for (_, _, (e, man)) in v {
            if !man && parked(m, e) {
                continue;
            }
            let (mut x, mut y) = (e.x * 16.0 - cx as f32, e.y * 16.0 - cy as f32);
            if e.obj.w > 1 && e.sheet.is_some() {
                // Castles and the like stand in the middle of the ground they cover.
                x += (e.obj.w - 1) as f32 * 8.0;
            }
            (x, y) = (x + e.nudge.0, y + e.nudge.1);
            if man || e.id < 0 || matches!(e.obj.kind(), 6 | 17) {
                y -= FEET[usize::from(self.d.game).min(6)];
            }
            if m.wrap {
                let (w, h) = ((m.w * 16) as f32, (m.h * 16) as f32);
                x = (x + w / 2.0).rem_euclid(w) - w / 2.0;
                y = (y + h / 2.0).rem_euclid(h) - h / 2.0;
            }
            // Pictures stand on their lower edge and can be as tall as the view.
            let far = if e.id > 0 && e.sheet.is_some() { 256.0 } else { 64.0 };
            if x < -far || y < -64.0 || x > lo.w as f32 + far || y > lo.h as f32 + far {
                continue;
            }
            out.push((e, man, x, y));
        }
        out
    }
    /// The dots where the head of someone on this layer shows, with their
    /// colour. The original draws people in two parts, and the upper one (all
    /// but the lowest rows of the picture) comes after the nearly solid tiles
    /// of the layers above: a head before the desk or the chair's back behind
    /// it.  Dots kept from lower layers go where someone here covers them.
    fn heads(&self, lo: &gfx::Img, cx: i32, cy: i32, layer: u8, dots: &mut Vec<(usize, u32)>) {
        let m = self.f.map.as_ref().unwrap();
        for (e, man, x, y) in self.placed(lo, cx, cy, layer) {
            let Some(s) = &e.sheet else { continue };
            let person = man || matches!(e.obj.kind(), 6 | 17);
            let rides = e.ride > 0 || man && (self.s.ride != 1 || self.s.armor > 0);
            if e.offstage || e.film.is_some() || rides {
                continue;
            }
            let Some(f) = self.frame_of(e, s) else { continue };
            let (rx, ry, w, h) = f.rect;
            if rx < 0 || ry < 0 || rx + w > s.img.w || ry + h > s.img.h {
                continue;
            }
            let px = (x + f.ox).round() as i32 + (16 - w) / 2 + lo.ox;
            let py = (y - e.lift() - f.oy).round() as i32 + 16 - h;
            let head = if person { h - m.body_rows(self.d.game, h) } else { 0 };
            let here = (py * lo.w, (py + h) * lo.w);
            // Whoever stands in front covers the heads behind.
            dots.retain(|&(at, _)| {
                let (at, (a, b)) = (at as i32, here);
                if at < a || at >= b {
                    return true;
                }
                let (dx, dy) = (at % lo.w - px, at / lo.w - py);
                dx < 0 || dx >= w || {
                    let sx = if f.flip { w - 1 - dx } else { dx };
                    s.img.px[((ry + dy) * s.img.w + rx + sx) as usize] >> 24 == 0
                }
            });
            for dy in (-py).max(0)..head.min(lo.h - py) {
                for dx in (-px).max(0)..w.min(lo.w - px) {
                    let sx = if f.flip { w - 1 - dx } else { dx };
                    if s.img.px[((ry + dy) * s.img.w + rx + sx) as usize] >> 24 != 0 {
                        let at = ((py + dy) * lo.w + px + dx) as usize;
                        dots.push((at, lo.px[at]));
                    }
                }
            }
        }
    }
    fn draw_ents(&self, lo: &mut gfx::Img, cx: i32, cy: i32, layer: u8) {
        let m = self.f.map.as_ref().unwrap();
        for (e, man, x, y) in self.placed(lo, cx, cy, layer) {
            let o = Opt { alpha: (e.alpha * 256.0) as u32, ..O };
            if man && e.id == LEADER && self.s.ride != 1 && (m.world || self.s.ride == 5) {
                self.draw_ride(lo, e, x, y);
                continue;
            }
            self.draw_ent(lo, e, x, y, o);
        }
        if layer == 2 && m.world {
            // The ship and the airship wait where they were left.
            let here = |w: i32| w == 0 || w == m.id;
            let airship = self.s.airship.filter(|_| !self.s.airship_hidden && here(self.s.airship_map));
            let chocobo = self.s.chocobo.filter(|_| here(self.s.chocobo_map));
            for (ride, p) in [(4, self.s.ship), (3, airship), (5, chocobo)] {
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
    /// The picture of the machine the party walks in, if any.
    fn armor_sheet(&self) -> Option<&Sheet> {
        let asset = self.d.i("transportation", self.s.armor, "asset_id");
        self.sheets.peek(self.d.s("field_character_asset", asset, "asset_name"))
    }
    /// Reads the pictures of the party's machine and the chocobo, if any.
    pub fn load_vehicles(&mut self) {
        for t in [self.s.armor, self.s.mount, self.s.airship_kind, self.s.flown] {
            self.load_ride(t);
        }
    }
    /// Reads the pictures of a machine or a chocobo someone rides.
    pub fn load_ride(&mut self, t: i32) {
        if t > 0 {
            let asset = self.d.i("transportation", t, "asset_id");
            let name = self.d.s("field_character_asset", asset, "asset_name").to_string();
            self.sheets.get(&name);
            if let Some(n) = name.strip_suffix("_c00") {
                self.sheets.get(&format!("{n}_c01"));
                self.sheets.get(&format!("{n}_c02"));
            }
        }
    }
    /// The game's own number (table `transportation`) of a way of travel.
    fn transport(&self, ride: i32) -> i32 {
        match ride {
            5 => self.s.mount,
            // FFVI's airships are 4 and 5, not 3.
            3 if self.s.flown > 0 => self.s.flown,
            3 if self.s.airship_kind > 0 => self.s.airship_kind,
            r => r,
        }
    }
    /// The two halves of a chocobo with a rider: the bird, and what of it
    /// lies in front of the rider (FFVI's c01 and c02).
    fn bird_sheets(&self, ride: i32) -> Option<(&Sheet, &Sheet)> {
        if self.d.i("transportation", ride, "type_id") != 9 {
            return None;
        }
        let asset = self.d.i("transportation", ride, "asset_id");
        let n = self.d.s("field_character_asset", asset, "asset_name").strip_suffix("_c00")?;
        Some((self.sheets.peek(&format!("{n}_c01"))?, self.sheets.peek(&format!("{n}_c02"))?))
    }
    fn draw_ride(&self, lo: &mut gfx::Img, e: &Ent, x: f32, y: f32) {
        if self.s.ride == 5 && self.bird_sheets(self.s.mount).is_some() {
            return self.draw_ent(lo, e, x, y, O);
        }
        self.draw_vehicle(lo, self.s.ride, e, x, y, self.f.air);
    }
    fn draw_vehicle(&self, lo: &mut gfx::Img, ride: i32, e: &Ent, x: f32, y: f32, air: f32) {
        let ride = self.transport(ride);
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
                // wipe out others; only as large as it has to be. The original
                // films each map effect with a camera of its own onto a
                // 128x128 picture (ortho size 64), so nothing of it reaches
                // farther than 64 dots from its spot.
                let (cx, cy) = (x + e.obj.off.0 + 8.0, y + e.obj.off.1 + 8.0);
                let reach = e.film.as_ref().map_or(0.0, |f| f.reach);
                let reach = if reach > 0.0 { reach } else { FX_REACH };
                let at = [at[0].max(cx - reach), at[1].max(cy - reach), at[2].min(cx + reach), at[3].min(cy + reach)];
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
        // In a hop the feet leave their shadow (the original's shadow_mo).
        let up = e.lift();
        if up.abs() >= 1.0 && (e.id < 0 || matches!(e.obj.kind(), 6 | 17)) {
            let (px, py) = (x.round() as i32, y.round() as i32);
            for (dx, w, dy) in [(5, 6, 14), (4, 8, 15)] {
                lo.fill(px + dx, py + dy, w, 1, 0x80000000);
            }
        }
        let y = y - up;
        // Placed out of the original's 320×180 view: our view is taller, so
        // what waits just below (or above) the original's edge would show.
        // Until first wholly in, such a figure is drawn as far out again as
        // our extra rows, coming in over the last tiles: it enters at our
        // edge as it enters at the original's (FFVI's riders below the cliff).
        if e.offstage {
            let y = offstage_y(y, lo.h);
            if y - 40.0 > lo.h as f32 || y + 16.0 < 0.0 {
                return;
            }
            self.draw_sheet(lo, e, s, x, y, o);
            return;
        }
        self.draw_sheet(lo, e, s, x, y, o);
    }
    /// The picture someone shows now.
    fn frame_of<'a>(&self, e: &Ent, s: &'a Sheet) -> Option<&'a crate::map::Frame> {
        let key = if e.forced && s.anims.contains_key(&e.anim) { e.anim.as_str() } else { e.facing() };
        let Some(a) = s.anims.get(key).or_else(|| s.anims.get("Default")).or_else(|| s.anims.values().next()) else { return None };
        let speed = if e.forced && e.cycle > 0.0 { a.cycle / e.cycle } else { 1.0 };
        let man = e.id < -1000;
        // Walkers change their picture with the step itself (anim logs of
        // the original): a stepping picture for the first half of each tile,
        // the standing one for the other half and while standing; FFVI
        // steps with the other foot on every second tile (its "-S"
        // animations), starting with that one. The party stands on the
        // standing picture, and in FFVI everyone (no one with a walking pair
        // steps in place there); elsewhere those whose data says so (`idling`,
        // and all of move type 1) step in place.
        let stands = man || matches!(e.obj.kind(), 6 | 17) && e.obj.i("move_type") != 1 && e.obj.i("idling") == 0;
        let stepper = !e.forced && (stands || e.mv.is_some() || (self.d.game == 6 && s.anims.contains_key("WalkB-S")));
        Some(match stepper.then(|| step_frame(s, key, e)).flatten() {
            Some(f) => f,
            None => {
                let t = if man && e.mv.is_none() && !e.forced { 0.0 } else { e.t * speed };
                e.pick(a, t)
            }
        })
    }
    fn draw_sheet(&self, lo: &mut gfx::Img, e: &Ent, s: &Sheet, x: f32, y: f32, o: Opt) {
        let man = e.id < -1000;
        let Some(f) = self.frame_of(e, s) else { return };
        let ride = if man && self.s.ride == 5 { self.s.mount } else if man { self.s.armor } else { e.ride };
        if let Some((bird, front)) = self.bird_sheets(ride) {
            // On a chocobo: the bird, the rider's upper part 13 dots up, then
            // the bird's front in the same picture (frame log of the guards in
            // Figaro Castle: FieldRideOnEntity, RideOnCharacterVisual,
            // OverlayVisual).  The rider keeps still, whatever the bird does.
            let k = if bird.anims.contains_key(e.facing()) { e.facing() } else { "Default" };
            let Some(af) = step_frame(bird, k, e).or_else(|| rest_frame(bird, k)) else { return };
            draw_frame(lo, bird, af, x, y, o);
            self.trace_frame(e, "chocobo", af, x, y, o.alpha);
            let rf = rest_frame(s, e.facing()).unwrap_or(f);
            let (rx, ry, w, h) = rf.rect;
            let px = (x + rf.ox).round() as i32 + (16 - w) / 2;
            let py = (y - rf.oy).round() as i32 + 16 - h - 13;
            lo.part(&s.img, rx, ry, w, (h - 8).max(0), px, py, Opt { flip: rf.flip != o.flip, alpha: (o.alpha as f32 * rf.alpha) as u32, ..o });
            self.trace_rect(e, "rider", rf, (px, py, w, h - 8), o.alpha);
            if let Some(ff) = step_frame(front, k, e).or_else(|| rest_frame(front, k)) {
                draw_frame(lo, front, ff, x, y, o);
            }
            return;
        }
        let arm = (ride > 0 && self.d.i("transportation", ride, "type_id") == 12).then(|| self.ride_sheet(ride)).flatten();
        if let Some(arm) = arm {
            // In Magitek armor: the machine, then the rider 14 dots up with
            // the lowest 8 rows inside it (matched dot for dot against the
            // original at Narshe). The rider shows its back while the machine
            // walks away, a riding picture in step with it sideways, and its
            // standing picture facing down (anim logs of the original's
            // march: RideOnCharacterVisual WalkB_00, RideL_00/01).
            let k = if arm.anims.contains_key(e.facing()) { e.facing() } else { "Default" };
            if let Some(af) = step_frame(arm, k, e) {
                draw_frame(lo, arm, af, x, y, o);
                self.trace_frame(e, "armor", af, x, y, o.alpha);
            }
            let side = matches!(e.dir & 3, 1 | 3);
            let rf = if e.forced {
                f
            } else if let Some(r) = s.anims.get(if e.dir & 3 == 1 { "RideR" } else { "RideL" }).filter(|r| side && r.frames.len() >= 2) {
                let half = (e.walk_t / WALK_PICTURE) as i64;
                &r.frames[if (e.mv.is_some() || e.still < 0.05) && half % 2 == 0 { 0 } else { 1 }]
            } else {
                rest_frame(s, e.facing()).unwrap_or(f)
            };
            let (rx, ry, w, h) = rf.rect;
            let px = (x + rf.ox).round() as i32 + (16 - w) / 2;
            let py = (y - rf.oy).round() as i32 + 16 - h - 14;
            lo.part(&s.img, rx, ry, w, (h - 8).max(0), px, py, Opt { flip: rf.flip != o.flip, alpha: (o.alpha as f32 * rf.alpha) as u32, ..o });
            self.trace_rect(e, "rider", rf, (px, py, w, h - 8), o.alpha);
        } else if man && self.in_trees(e) {
            draw_frame_in_trees(lo, s, f, x, y, o);
            self.trace_frame(e, "body", f, x, y, o.alpha);
        } else {
            draw_frame(lo, s, f, x, y, o);
            self.trace_frame(e, "body", f, x, y, o.alpha);
        }
        if man && self.s.party.get((LEADER - e.id) as usize).is_some_and(|c| c.cond.contains(&STONE())) {
            draw_frame(lo, s, f, x, y, Opt { tint: (0xff808080, 200), ..o });
        }
    }
    /// Lays the scenes' water settings over the map's own.
    fn tune_water(&mut self) {
        if self.f.waters.is_empty() {
            return;
        }
        let Some(m) = self.f.map.clone() else { return };
        for w in &mut self.f.waters {
            w.5 += self.dt;
        }
        for n in 0..3 {
            let (mut look, mut up) = (m.look(n), 0.0);
            for (layer, name, a, b, secs, t) in &self.f.waters {
                if *layer == -1 || *layer == n as i32 {
                    let k = if *secs > 0.0 { (t / secs).min(1.0) } else { 1.0 };
                    let v = a + (b - a) * k;
                    if name == "_WaterOffsetY" {
                        up = v;
                    } else if let Some(l) = &mut look {
                        l.set(name, v);
                    }
                }
            }
            m.tune_water(n, look, up.round() as i32);
        }
    }
    /// The picture of a machine someone rides, by its transportation number.
    fn ride_sheet(&self, ride: i32) -> Option<&Sheet> {
        let asset = self.d.i("transportation", ride, "asset_id");
        self.sheets.peek(self.d.s("field_character_asset", asset, "asset_name"))
    }
    /// Notes a figure drawn as `draw_frame` places it, for the frame log.
    fn trace_frame(&self, e: &Ent, part: &str, f: &crate::map::Frame, x: f32, y: f32, alpha: u32) {
        if crate::trace::on() {
            let (_, _, w, h) = f.rect;
            let px = (x + f.ox).round() as i32 + (16 - w) / 2;
            let py = (y - f.oy).round() as i32 + 16 - h;
            self.trace_rect(e, part, f, (px, py, w, h), alpha);
        }
    }
    fn trace_rect(&self, e: &Ent, part: &str, f: &crate::map::Frame, r: (i32, i32, i32, i32), alpha: u32) {
        if crate::trace::on() {
            let who = if e.id == LEADER { "player" } else if e.id < -1000 { "man" } else { "npc" };
            crate::trace::spr(e.id, &format!("{who}/{part}"), &f.name, r, (e.x * 16.0, e.y * 16.0), alpha as f32 / 256.0 * f.alpha, e.layer, f.flip);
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
        let Some(m) = self.f.map.as_ref().filter(|m| m.world) else { return false };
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
    pub fn can_step(&self, dir: usize) -> Step {
        self.can_step_from((self.s.at.x, self.s.at.y), dir)
    }
    /// Whether the party, standing on a tile, could step off it one way.
    fn can_step_from(&self, from: (i32, i32), dir: usize) -> Step {
        let m = self.map();
        let Some((nx, ny)) = m.norm(from.0 + DX[dir], from.1 + DY[dir]) else { return Step::No };
        if m.world {
            let t = m.terrain_at(nx, ny);
            let free = |r: i32| !m.blocked_for(nx, ny, r) && !self.gate_closed(from, (nx, ny), r, dir);
            // What each way of travel may cross and where it may be left.
            let over = |r: i32| self.d.i("transportation_group", self.d.i("transportation", self.transport(r), "transportation_group_id"), &type_col(t)) == 1;
            let landing = |r: i32| self.d.i("landing_group", self.d.i("transportation", self.transport(r), "landing_group_id"), &type_col2(t)) == 1;
            return match self.s.ride {
                3 if self.d.game == 1 || over(3) => Step::Go,
                3 => Step::No,
                // The chocobo goes where its group of ground allows, and
                // never where a ship or the party alone couldn't land.
                5 => {
                    // Edges shut to walkers alone stay open to it (FFV's
                    // meteor lets Boko onto its trail, not Bartz on foot).
                    let open = !m.blocked_for(nx, ny, 1) && !self.gate_closed(from, (nx, ny), 5, dir);
                    if open && over(5) && !self.someone_at(nx, ny, -1) {
                        Step::Go
                    } else {
                        Step::No
                    }
                }
                4 => {
                    if free(4) && over(4) {
                        Step::Go
                    } else if landing(4) {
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
                    } else if self.s.chocobo == Some((nx, ny)) && (self.s.chocobo_map == 0 || self.s.chocobo_map == m.id) && self.s.ride == 1 {
                        Step::Ride(5)
                    } else if free(1) && over(1) && !self.someone_at(nx, ny, -1) {
                        if self.s.ride == 2 {
                            Step::Ride(1)
                        } else {
                            Step::Go
                        }
                    } else if self.s.canoe && free(2) && over(2) {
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
        if m.step_blocked(from.0, from.1, dir, self.man().layer) || self.someone_at(nx, ny, -1) || self.edge_shut(from, (nx, ny), dir) {
            return Step::No;
        }
        Step::Go
    }
    /// Walls a scene adds in towns and dungeons (object kind 19): FFVI's
    /// Magitek armor keeps to Narshe's lane, over the guards' ambushes
    /// (ev_e_0003, "魔導アーマー時コリジョン"); fires and fallen walls close
    /// ways.  Kinds 0 and 1 close the whole tile, the others the sides
    /// `edge` names; a list of ways of travel limits whom they stop (none:
    /// everyone).
    fn edge_shut(&self, from: (i32, i32), to: (i32, i32), dir: usize) -> bool {
        let layer = self.man().layer;
        let many = self.map().walls.iter().filter(|w| !w.is_empty()).count() > 1;
        let ride = if self.s.armor > 0 { self.s.armor } else if self.s.ride == 5 && self.s.mount > 0 { self.s.mount } else { 1 };
        // A whole closed tile only keeps people out; one standing on it
        // (put there by a scene) can still leave.
        let shut = |x: i32, y: i32, side: usize, whole: bool| {
            self.f.ents.iter().any(|e| {
                let t = e.obj.i("collision_type") as u8;
                e.obj.kind() == 19
                    && e.alpha_to > 0.0
                    && (e.layer == layer || !many)
                    && e.covers(x, y)
                    && blocks_ride(e.obj.s("target_transportation_ids"), ride)
                    && if t <= 1 { whole } else { crate::map::edge(t, side) }
            })
        };
        shut(to.0, to.1, (dir + 2) % 4, true) || shut(from.0, from.1, dir, false)
    }
    /// Castle sides and the canal: edges closed to some ways of travel.
    fn gate_closed(&self, from: (i32, i32), to: (i32, i32), ride: i32, dir: usize) -> bool {
        // The map's lists name the chocobo by its own number (FFV's Boko is 3).
        let ride = if ride == 5 && self.s.mount > 0 { self.s.mount } else { ride };
        let shut = |x: i32, y: i32, side: usize| {
            self.f.ents.iter().any(|e| {
                e.obj.kind() == 19
                    && e.alpha_to > 0.0
                    && e.covers(x, y)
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
        let marks = |x: i32, y: i32| [4, 8].map(|k| self.f.ents.iter().any(|e| e.obj.kind() == k && e.covers(x, y)));
        let there = marks(to.0, to.1);
        [(side, rise), (rise, side)].iter().all(|&(a, b)| {
            let Some(mid) = m.norm(at.0 + DX[a], at.1 + DY[a]) else { return false };
            let passed = marks(mid.0, mid.1);
            goes(at, a) && goes(mid, b) && (0..2).all(|k| !passed[k] || there[k])
        })
    }
    /// The slant a step takes where it runs onto slanting stairs, if the way
    /// is free.
    pub fn up_stairs(&self, dir: usize) -> Option<(usize, usize)> {
        let (m, at, layer) = (self.map(), (self.s.at.x, self.s.at.y), self.man().layer);
        if m.world {
            return None;
        }
        let (s, r) = m.stairs(at.0, at.1, dir, layer)?;
        let to = (at.0 + DX[s], at.1 + DY[r]);
        (!m.wall(to.0, to.1, layer) && !self.someone_at(to.0, to.1, -1)).then_some((s, r))
    }
    /// Which way to go when two arrows are held and the slant is closed:
    /// along the wall, the way the party was already going if both are open.
    fn along(&self, side: usize, rise: usize) -> usize {
        let open = |d: usize| matches!(self.can_step(d), Step::Go) || self.up_stairs(d).is_some();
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
                self.f.free = true;
                self.field_frame();
                self.f.free = false;
                self.end_frame();
            }
            if let Some(s) = self.loading.take() {
                self.s = *s;
                return Flow::Reload;
            }
            // A scene asked for by a self-test plays now.
            if self.jump.is_some() {
                let map = self.s.at.map;
                match self.run_script("", map) {
                    Flow::Go => continue,
                    f => return f,
                }
            }
            // A scene's countdown: at zero its script plays.
            if let Some((t, s)) = self.s.timer.as_mut().filter(|_| !self.s.timer_held) {
                *t -= self.dt;
                if *t <= 0.0 {
                    let s = s.clone();
                    self.s.timer = None;
                    let map = self.s.at.map;
                    if s.is_empty() {
                        continue;
                    }
                    match self.run_script(&s, map) {
                        Flow::Go => continue,
                        f => return f,
                    }
                }
            }
            for g in &mut self.f.gimmicks {
                g.1 -= self.dt;
            }
            if self.f.men[0].mv.is_some() {
                continue;
            }
            if let Some(g) = self.f.gimmicks.iter_mut().find(|g| g.1 <= 0.0) {
                g.1 += g.2;
                let name = g.0;
                match self.gimmick(name) {
                    Flow::Go => continue,
                    f => return f,
                }
            }
            if let Some((script, whom)) = self.f.met.take() {
                self.f.vars[0] = whom;
                let name = self.d.s("script", script, "script_name").to_string();
                let map = self.s.at.map;
                match self.run_script(&name, map) {
                    Flow::Go => continue,
                    f => return f,
                }
            }
            // Shortcuts used only when pictures of a screen are wanted.
            if let Some(n) = self.probe.remove("go_parties") {
                self.form_parties(n as usize);
                self.rebuild_men();
                continue;
            }
            if let Some(n) = self.probe.remove("go_shop") {
                self.shop(n / 1000, "", "");
                continue;
            }
            if let Some(n) = self.probe.remove("go_fight") {
                let boss = self.probe.remove("go_boss").is_some();
                if self.fight(n / 1000, n % 1000, false, boss) == crate::battle::Outcome::Lost {
                    return Flow::Title;
                }
                if let Some(s) = self.after_fight.take() {
                    let map = self.s.at.map;
                    match self.run_script(&s, map) {
                        Flow::Go => {}
                        f => return f,
                    }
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
            if self.hit(pad::WALKRUN) && !self.d.is_world(self.s.at.map) {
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
            // FFVI in flight: the menu button goes inside the ship (the
            // pause menu has the main menu too).
            if self.hit(pad::MENU) && self.s.ride == 3 && self.s.flown == 0 && self.six_view() {
                let name = if self.s.airship_kind == 5 { "sc_e_FAinboard" } else { "sc_e_BJinboard" };
                match self.run_script(name, self.s.at.map) {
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
            // FFVI with two or three parties: the party key plays the next
            // one, as the original's sc_sht_corps and sc_sht_corps_after do.
            if self.d.game == 6 && self.s.flag(3, 45) && self.s.next_slot().is_some() && self.hit(pad::AUTO) {
                // Their own steps: fade out, switch, the map's music, fade in.
                if let Some(n) = self.s.next_slot() {
                    let map = self.s.at.map;
                    self.fade_out(0xff000000, 0.35);
                    self.switch_slot(n, false);
                    self.music(self.field_music());
                    if self.s.at.map != map {
                        if let f @ (Flow::Title | Flow::Reload) = self.map_script() {
                            return f;
                        }
                    }
                    self.fade_in(0.35);
                }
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
            if self.s.ride == 3 && self.six_view() {
                match self.fly_by_hand() {
                    Flow::Go => {}
                    f => return f,
                }
                continue;
            }
            if self.hit(pad::OK) {
                match self.act() {
                    Flow::Go => {}
                    f => return f,
                }
                continue;
            }
            // Surrounded by the lights of Narshe's mine nobody walks.
            if self.d.game == 6 && self.s.flag(3, 47) {
                self.f.men[0].t = 0.0;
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
    /// FFVI's airship under the player's hand: OK goes ahead, left and right
    /// turn it, down climbs and up sinks (as the original), BACK lands.
    fn fly_by_hand(&mut self) -> crate::script::Flow {
        if self.hit(pad::BACK) {
            return self.act();
        }
        let way = |g: &Self, a: u32, b: u32| f32::from(g.held(a) as u8) - f32::from(g.held(b) as u8);
        let (left, higher) = (way(self, pad::LEFT, pad::RIGHT), way(self, pad::DOWN, pad::UP));
        let ahead = self.held(pad::OK);
        let dt = self.dt;
        let (dx, dy) = self.f.fly.steer(left, higher, ahead, dt);
        if ahead {
            let at = self.f.men.first().map_or((0.0, 0.0), |e| (e.x, e.y));
            let cell = (self.s.at.x, self.s.at.y);
            self.put_ship(at.0 + dx, at.1 + dy);
            if cell != (self.s.at.x, self.s.at.y) {
                return self.met_in_the_sky(self.transport(3));
            }
        }
        crate::script::Flow::Go
    }
    /// Shows the name of a quick setting in the place of the map's title.
    fn tell(&mut self, key: &str) {
        self.move_sound();
        self.f.title = Some((self.d.msg(key).to_string(), 0.0));
    }
    pub fn field_music(&self) -> i32 {
        match self.s.ride {
            r @ 3..=5 if self.d.is_world(self.s.at.map) && self.d.i("transportation", self.transport(r), "bgm_id") > 0 => self.d.i("transportation", self.transport(r), "bgm_id"),
            _ => self.d.i("map", self.s.at.map, "bgm_id"),
        }
    }
    pub fn step_secs(&self) -> f32 {
        match self.s.ride {
            3 => AIRSHIP,
            4 => SHIP,
            // The chocobo runs about twice as fast as walking (original FFV:
            // 11 tiles in 1.5 s held).
            5 => FAST,
            _ => {
                let usual = if self.settings.fast { FAST } else { WALK };
                // FFVI's Sprint Shoes: twice the walking speed.
                // FFV's Sprint (the Thief's own, or set): the same.
                let sprint = self.s.party.iter().any(|c| c.wears(&self.d, crate::rules::relic::SPRINT_SHOES) > 0)
                    || self.s.party.first().is_some_and(|c| c.has_support(&self.d, crate::jobs::sup::SPRINT));
                let hurry = !self.d.is_world(self.s.at.map) && self.held(pad::BACK) != self.settings.run || sprint;
                if hurry { usual / 2.0 } else { usual }
            }
        }
    }
    /// One step; on a slant `dir` is the sideways half (and the way the party
    /// faces) and `rise` the up or down half.
    fn walk(&mut self, dir: usize, rise: Option<usize>) -> crate::script::Flow {
        use crate::script::Flow;
        let (dir, rise) = match rise {
            None => self.up_stairs(dir).map_or((dir, None), |(s, r)| (s, Some(r))),
            r => (dir, r),
        };
        let (x, y) = (self.s.at.x + DX[dir], self.s.at.y + DY[dir] + rise.map_or(0, |r| DY[r]));
        self.f.men[0].dir = dir as u8;
        self.f.men[0].forced = false;
        self.s.at.dir = dir as u8;
        let step = if rise.is_some() { Step::Go } else { self.can_step(dir) };
        if let Step::No = step {
            self.f.men[0].t = 0.0;
            // Walking into a foe of the split-party fights starts it too.
            if let Some(e) = self.f.ents.iter().find(|e| e.obj.i("action_id") == 9 && e.at(x, y)) {
                self.f.met = Some((e.obj.i("script_id"), self.s.slot.max(1) as i32 - 1));
                return Flow::Go;
            }
            self.push_aside(x, y, dir);
            return Flow::Go;
        }
        self.f.on_switch = self.switch_here();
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
    /// People in the way step aside when leaned on; only those who walk
    /// about by themselves (FFIV's guard at Baron's treasure room stays put).
    fn push_aside(&mut self, x: i32, y: i32, dir: usize) {
        let walks = |e: &Ent| e.obj.i("move_type") != 0 && e.obj.i("move_interval_id") != 0;
        let Some(i) = self.f.ents.iter().position(|e| e.solid && e.at(x, y) && e.obj.kind() == 6 && e.obj.i("pushed") != 0 && walks(e) && e.mv.is_none()) else { return };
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
    /// Plays what the map does by itself, and then whatever now lies under the
    /// party (`Current.ExecFootScriptFromGimmmick`: the floor is gone).
    fn gimmick(&mut self, name: &str) -> crate::script::Flow {
        let map = self.s.at.map;
        let timer = self.s.timer.take();
        // (its script would set a timer for its next turn: ours comes round by itself)
        let flow = self.run_script(name, map);
        self.s.timer = timer;
        if !matches!(flow, crate::script::Flow::Go) || self.s.at.map != map {
            return flow;
        }
        let (x, y, layer) = (self.s.at.x, self.s.at.y, self.man().layer);
        let foot = self.f.ents.iter().find(|e| e.obj.kind() == 2 && e.alpha_to > 0.0 && e.layer == layer && !self.s.spent.contains(&(map, e.id)) && e.covers(x, y)).map(|e| e.obj.i("script_id"));
        match foot {
            Some(s) => {
                let name = self.d.s("script", s, "script_name").to_string();
                self.run_script(&name, map)
            }
            None => flow,
        }
    }
    /// The floor switch under the party (type 30: Phoenix Cave, Kefka's Tower).
    pub fn switch_here(&self) -> Option<i32> {
        let many = self.map().walls.iter().filter(|w| !w.is_empty()).count() > 1;
        let on = |e: &&Ent| e.obj.kind() == 30 && e.alpha_to > 0.0 && (e.layer == self.man().layer || !many) && e.covers(self.s.at.x, self.s.at.y);
        self.f.ents.iter().find(on).map(|e| e.id)
    }
    /// A floor switch plays one scene as a party steps on it and another as
    /// it steps off. A party that waits on one keeps it down.
    fn switches(&mut self) -> Option<crate::script::Flow> {
        let (before, now) = (self.f.on_switch.take(), self.switch_here());
        if before == now {
            return None;
        }
        let map = self.s.at.map;
        let mut done = None;
        for (id, key) in [(before, "leave_script_id"), (now, "script_id")] {
            let Some(e) = id.and_then(|id| self.f.ents.iter().find(|e| e.id == id && e.obj.kind() == 30)) else { continue };
            let name = self.d.s("script", e.obj.i(key), "script_name").to_string();
            if name.is_empty() || name == "None" {
                continue;
            }
            let flow = self.run_script(&name, map);
            let over = !matches!(flow, crate::script::Flow::Go) || self.s.at.map != map;
            done = Some(flow);
            if over {
                break;
            }
        }
        done
    }
    fn stepped(&mut self) -> crate::script::Flow {
        let (x, y, map) = (self.s.at.x, self.s.at.y, self.s.at.map);
        self.s.steps += 1;
        if self.s.ride != 3 {
            let mut hurt = false;
            for c in &mut self.s.party {
                if c.cond.contains(&POISON()) && c.hp > 1 {
                    c.hp -= 1;
                    hurt = true;
                }
                // FFVI's Tintinnabulum: a little HP back with each step
                // (estimated: 1/32 of the maximum).
                if c.wears(&self.d, crate::rules::relic::TINTINNABULUM) > 0 && c.alive() {
                    c.hp = (c.hp + (c.mhp / 32).max(1)).min(c.mhp);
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
            if let Some(flow) = self.switches() {
                return flow;
            }
            // Events a scene has hidden don't fire (one-time triggers).
            let map_id = self.s.at.map;
            let spent = &self.s.spent;
            let here: Vec<Obj> = self.f.ents.iter().filter(|e| e.alpha_to > 0.0 && (e.obj.kind() != 2 || !spent.contains(&(map_id, e.id)))).filter(|e| matches!(e.obj.kind(), 2 | 3 | 4 | 8) && e.covers(x, y)).map(|e| e.obj.on(e.layer)).collect();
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
            // An event on a door's tile goes first: it takes the party
            // through itself (FFIV's Cecil's door leads to his room with the
            // offer to rest, sc_e_0005_2).
            // Some events wait for one way of travel: FFV's "Boko, wait here"
            // only for the chocobo (an empty list means any).
            let mount = self.s.mount;
            let ride = self.s.ride;
            let fits = |o: &Obj| {
                let ids = o.s("target_transportation_ids");
                let ids = ids.trim();
                let has = |n: i32| ids.split(',').any(|s| s.trim().parse() == Ok(n));
                ids.is_empty() || if ride == 5 { has(mount) } else if ride == 1 { has(1) } else { true }
            };
            if let Some(o) = here.iter().find(|o| o.kind() == 2 && (o.layer == layer || !many) && fits(o)) {
                let name = self.d.s("script", o.i("script_id"), "script_name").to_string();
                if !name.is_empty() && name != "None" {
                    return self.run_script(&name, map);
                }
            }
            if let Some((m, p, e)) = go {
                return self.travel(m, p, e);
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
        self.veldt_music();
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
        if self.d.is_world(map) {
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

    /// FFVI: on foot on the Veldt (footings 31 and 32).
    pub fn on_veldt(&self) -> bool {
        self.d.game == 6 && self.s.ride == 1 && self.map().world && matches!(self.terrain(), 31 | 32)
    }
    /// The Veldt has its own tune (18); off it the world's is back.
    fn veldt_music(&mut self) {
        if self.d.game != 6 || !self.map().world || self.s.ride != 1 {
            return;
        }
        let playing = self.mixer().lock().unwrap().music_id;
        if self.on_veldt() {
            if playing != 18 {
                self.music(18);
            }
        } else if playing == 18 {
            let tune = self.world_tune();
            self.music(tune);
        }
    }
    /// The Veldt's fights: each comes from the next group of formations met
    /// before, one of them at random.
    fn veldt_party(&mut self) -> Option<i32> {
        let next = self.s.veldt_at + 1;
        let mut groups: Vec<(i32, Vec<i32>)> = self
            .d
            .misc_rows("beast_field_encount_table")
            .map(|g| {
                let met = g["party_table"].as_array().into_iter().flatten().filter(|p| self.s.veldt.contains(&(p["flag_index"].as_i64().unwrap_or(-1) as i32)));
                (g["group_id"].as_i64().unwrap_or(0) as i32, met.map(|p| p["monster_party_id"].as_i64().unwrap_or(0) as i32).collect::<Vec<i32>>())
            })
            .filter(|g| !g.1.is_empty())
            .collect();
        groups.sort_by_key(|g| g.0);
        let (at, list) = groups.iter().find(|g| g.0 >= next).or(groups.first())?.clone();
        self.s.veldt_at = at;
        Some(list[self.rng.range(0, list.len() as i32 - 1) as usize])
    }
    /// A formation met anywhere can be met on the Veldt from then on.
    pub fn met(&mut self, party: i32) {
        let same = |v: &serde_json::Value| v.as_i64() == Some(party as i64);
        let new: Vec<i32> = self
            .d
            .misc_rows("beast_field_encount_table")
            .flat_map(|g| g["party_table"].as_array().into_iter().flatten())
            .filter(|p| same(&p["encount_target_party_id"]) || p["encount_target_other_ids"].as_array().into_iter().flatten().any(same))
            .filter_map(|p| p["flag_index"].as_i64().map(|k| k as i32))
            .collect();
        self.s.veldt.extend(new);
    }
    fn encounter(&mut self) -> crate::script::Flow {
        use crate::script::Flow;
        if !self.settings.encounters || self.f.need <= 0 || self.s.ride == 3 || self.s.ride == 5 {
            return Flow::Go;
        }
        // Areas a scene keeps free of battles (object kind 23,
        // "NonEncountArea": FFVI's Narshe before the world falls, whose
        // own encounters are the World of Ruin's).
        let (x, y) = (self.s.at.x, self.s.at.y);
        if self.f.ents.iter().any(|e| e.obj.kind() == 23 && e.covers(x, y)) {
            return Flow::Go;
        }
        let map = self.s.at.map;
        let m = self.map();
        let (set, sub, bg) = if m.world {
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
        // FFVI's Molulu's Charm keeps random battles away; the Ward Bangle
        // halves how often they come (SNES rule, estimated).
        let wears = |r: i32| self.s.party.iter().any(|c| c.wears(&self.d, r) > 0);
        if wears(crate::rules::relic::MOLULUS_CHARM) {
            return Flow::Go;
        }
        let sub = if wears(crate::rules::relic::WARD_BANGLE) { sub / 2 } else { sub };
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
        let party = self.on_veldt().then(|| self.veldt_party()).flatten().unwrap_or(party);
        match self.fight(party, bg, false, false) {
            crate::battle::Outcome::Lost => Flow::Title,
            _ => {
                self.f.fade = (0xff000000, 1.0);
                // A scene the fight has led to (Gau's first joining).
                if let Some(s) = self.after_fight.take() {
                    let map = self.s.at.map;
                    return self.run_script(&s, map);
                }
                self.fade_in(0.3);
                Flow::Go
            }
        }
    }

    // ---- the action button ---------------------------------------------
    /// Whom or what OK would act on.
    pub fn ahead(&self) -> Option<usize> {
        let dir = self.man().dir as usize;
        let layer = self.man().layer;
        let (mut x, mut y) = (self.s.at.x + DX[dir], self.s.at.y + DY[dir]);
        // Talking across a counter, or through bars: from inside a relay
        // area, or facing one, the words reach past what is in between
        // (FFIV's Baron jail: the relay covers the corridor, the prisoners
        // stand a row beyond the bars).
        let relay = |x: i32, y: i32| self.f.ents.iter().any(|e| e.obj.kind() == 16 && e.covers(x, y)) || self.map().objs.iter().any(|o| o.kind() == 16 && o.covers(x, y));
        let someone = |x: i32, y: i32| self.f.ents.iter().any(|e| (e.obj.i("action_id") > 3 && e.obj.kind() != 16 || e.obj.i("action_id") >= 2 && matches!(e.obj.kind(), 6 | 17)) && e.alpha_to > 0.0 && e.at(x, y));
        let from_relay = relay(self.s.at.x, self.s.at.y);
        for k in 0..2 {
            if (relay(x, y) || from_relay && k == 0) && !someone(x, y) {
                x += DX[dir];
                y += DY[dir];
            }
        }
        let many = self.map().walls.iter().filter(|w| !w.is_empty()).count() > 1;
        let bit = [4, 8, 1, 2][dir];
        let hit = |e: &Ent, x: i32, y: i32| matches!(e.obj.kind(), 5 | 6 | 7 | 10 | 11 | 17) && e.obj.i("action_id") >= 2 && e.alpha_to > 0.0 && e.at(x, y) && (e.layer == layer || !many || e.obj.i("all_layers") != 0);
        let i = self.f.ents.iter().position(|e| hit(e, x, y)).or_else(|| self.f.ents.iter().position(|e| (!e.solid || e.obj.kind() == 5) && hit(e, self.s.at.x, self.s.at.y)));
        let e = &self.f.ents[i?];
        let want = e.obj.i("accept_action_direction");
        if want != 0 && want != 15 && e.solid && want & bit == 0 && want & (1 << dir) == 0 {
            return None;
        }
        i
    }
    /// The sign over whom or what OK would act on: which picture, how many
    /// pictures it has and how long each stays, from the map's data.
    fn draw_sign(&self, lo: &mut gfx::Img, cx: i32, cy: i32) {
        if !self.f.free || self.f.men[0].mv.is_some() {
            return;
        }
        let Some(e) = self.ahead().map(|i| &self.f.ents[i]) else { return };
        let person = matches!(e.obj.kind(), 6 | 17);
        let (n, steps, rate): (usize, &[i32], f32) = match e.obj.i("interactive_icon_type") {
            0 if !person => return,
            0 | 1 => (0, &[0, 1, 2, 3], 3.0),
            2 => (1, &[0, 1], 2.0),
            3 => (2, &[0, 1], 2.0),
            7 => (4, &[0, 1, 2], 3.0),
            8 => (5, &[6, 6, 7, 0, 1, 2, 3, 4, 5, 6, 5, 6], 11.0),
            _ => (3, &[6, 6, 7, 0, 1, 2, 3, 4, 5, 6, 5, 6], 11.0),
        };
        let Some(Some(p)) = self.signs.get(n) else { return };
        let k = steps[(self.time * rate) as usize % steps.len()];
        let x = (e.x * 16.0) as i32 - cx + 7 + e.obj.i("interactive_icon_h_offset");
        // FFI to FFV give people an offset of 12 too but don't use it (seen in
        // all five).
        let up = if person && self.d.game != 6 { 0 } else { e.obj.i("interactive_icon_v_offset") };
        let y = (e.y * 16.0) as i32 - cy - 12 - up;
        lo.part(p, k * 17, 0, 17, 15, x, y, O);
    }
    fn act(&mut self) -> crate::script::Flow {
        use crate::script::Flow;
        if self.d.is_world(self.s.at.map) {
            match self.s.ride {
                3 => {
                    self.land();
                    return Flow::Go;
                }
                // Off the chocobo: it waits where it was left.
                // FFVI has a scene for it: the rider jumps down, the bird cries
                // and runs off.
                5 if self.d.game == 6 => {
                    let map = self.s.at.map;
                    let flow = self.run_script("sc_e_cnlanding", map);
                    self.s.ride = 1;
                    let tune = self.field_music();
                    self.music(tune);
                    return flow;
                }
                5 => {
                    self.s.chocobo = Some((self.s.at.x, self.s.at.y));
                    self.s.chocobo_map = self.s.at.map;
                    self.s.ride = 1;
                    let tune = self.field_music();
                    self.music(tune);
                    return Flow::Go;
                }
                _ if self.s.airship == Some((self.s.at.x, self.s.at.y)) && !self.s.airship_hidden && (self.s.airship_map == 0 || self.s.airship_map == self.s.at.map) => {
                    self.se(941);
                    if self.six_view() {
                        // As sc_e_BJtakeoff: the ship rises without anyone in
                        // sight, then the view swings down from overhead.
                        self.f.men.iter_mut().for_each(|e| (e.alpha, e.alpha_to) = (0.0, 0.0));
                        self.f.fade.0 = 0xff000000;
                        while self.f.air < 1.0 {
                            self.f.air = (self.f.air + self.dt * 1.5).min(1.0);
                            if self.f.air > 0.4 {
                                self.f.fade_to = (1.0, 1.0 / 0.35);
                            }
                            self.field_frame();
                            self.end_frame();
                        }
                        self.fade_out(0xff000000, 0.05);
                        self.s.ride = 3;
                        (self.f.fly.up, self.f.fly.up_to, self.f.fly.tip, self.f.fly.alt) = (1.0, 1.0, 1.0, 0.0);
                        if let Some(e) = self.f.men.first_mut() {
                            (e.alpha, e.alpha_to) = (1.0, 1.0);
                        }
                        let tune = self.field_music();
                        self.music(tune);
                        // (sc_e_FAtakeoff does this for the Falcon)
                        if self.transport(3) == 5 && !self.s.flag(2, 216) {
                            self.set_events("ev_e_0964");
                            self.place_deathgaze();
                        }
                        self.swing(0.0);
                        return Flow::Go;
                    }
                    self.s.ride = 3;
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
        let Some(i) = self.ahead() else { return Flow::Go };
        let dir = self.man().dir as usize;
        let o = self.f.ents[i].obj.clone();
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
        // The box's own words, else the game's usual ones (FFI names a
        // gil message on some item boxes, which it doesn't show).
        let gil = matches!(self.d.kind(c), Kind::Gil);
        let own = o.s("message_key");
        let key = if !own.is_empty() && own != "None" && (gil || own != "MSG_OTHER_12") { own.to_string() } else { self.d.found_key(gil).to_string() };
        self.say_key(&key);
        Flow::Go
    }
    /// Whether the airship may come down on a tile: by its ground, and clear
    /// of entrances and events.
    pub fn can_land(&self, x: i32, y: i32) -> bool {
        let t = self.map().terrain_at(x, y);
        self.d.i("landing_group", self.d.i("transportation", self.transport(3), "landing_group_id"), &type_col2(t)) == 1 && !self.f.ents.iter().any(|e| matches!(e.obj.kind(), 3 | 2) && e.covers(x, y))
    }
    fn land(&mut self) {
        let here = (self.s.at.x, self.s.at.y);
        if !self.can_land(here.0, here.1) {
            self.no_sound();
            return;
        }
        if self.six_view() {
            // As sc_e_BJlanding: it sinks, the view swings overhead into the
            // dark, and on foot again the ship comes down beside the party.
            while self.f.fly.alt > 0.0 {
                self.f.fly.alt = (self.f.fly.alt - crate::flight::SINK * self.dt).max(0.0);
                self.field_frame();
                self.end_frame();
            }
            self.put_ship(here.0 as f32, here.1 as f32);
            self.swing(1.0);
            self.leave_ship();
            self.f.fly = crate::flight::Flight::default();
            self.f.men.iter_mut().for_each(|e| (e.alpha, e.alpha_to) = (0.0, 0.0));
            self.f.air = 1.0;
            self.f.fade_to = (0.0, 1.0 / 0.7);
            while self.f.air > 0.0 || self.f.fade.1 > 0.0 {
                self.f.air = (self.f.air - self.dt * 1.5).max(0.0);
                self.field_frame();
                self.end_frame();
            }
            if let Some(e) = self.f.men.first_mut() {
                (e.alpha, e.alpha_to, e.dir) = (1.0, 1.0, 2);
            }
            let tune = self.field_music();
            self.music(tune);
            return;
        }
        while self.f.air > 0.0 {
            self.f.air = (self.f.air - self.dt * 1.5).max(0.0);
            self.field_frame();
            self.end_frame();
        }
        self.s.airship = Some(here);
        self.s.airship_map = self.s.at.map;
        self.s.ride = 1;
    }
    /// The second in which FFVI's view swings overhead into the dark (1), or
    /// out of it to the horizon (0).
    fn swing(&mut self, to: f32) {
        self.f.fade.0 = 0xff000000;
        let mut t = 0.0;
        while t < 1.0 {
            t = (t + self.dt).min(1.0);
            self.f.fly.tip = if to > 0.0 { t } else { 1.0 - t };
            if to > 0.0 && t > 0.3 {
                self.f.fade_to = (1.0, 1.0 / 0.7);
            } else if to <= 0.0 {
                self.f.fade_to = (0.0, 1.0 / 0.7);
            }
            self.field_frame();
            self.end_frame();
        }
        if to > 0.0 {
            self.fade_out(0xff000000, 0.01);
        }
    }
    pub fn rebuild_men(&mut self) {
        self.end_cast();
        for i in 0..self.f.men.len() {
            self.f.men[i].sheet = self.leader_sheet(i);
        }
    }
}

/// A flyer's shadow, lying on the ground.
fn shadow(lo: &mut gfx::Img, lens: &crate::flight::Lens, s: &gfx::Img, (rx, ry, rw, rh): (i32, i32, i32, i32), (dx, dy): (f32, f32)) {
    let u = lens.depth(dx, dy);
    let (Some((x, y, k)), Some(a), Some(b)) = (lens.project(dx, dy, 0.0, lo.w), lens.place(u + 4.0, 0.0, 0.0, lo.w), lens.place(u - 4.0, 0.0, 0.0, lo.w)) else { return };
    let (w, h) = ((rw as f32 * k).round() as i32, ((b.1 - a.1) * rh as f32 / 8.0).round() as i32);
    lo.stretch(s, rx, ry, rw, rh, (x - w as f32 / 2.0).round() as i32, (y - h as f32 / 2.0).round() as i32, w, h, Opt { alpha: 140, ..O });
}
pub enum Step {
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

/// FFVI's waiting parties are people with these numbers, less the party's own.
pub const PARTY: i32 = -3000;
/// Other parties' people out in a scene: less ten times the party's number and
/// the member's (party 0: the played party's own, while swapped out).
const CAST: i32 = -4000;
/// Seconds between two steps of someone who walks about, by move_interval_id.
fn route_wait(id: i32) -> f32 {
    match id {
        1 => 3.15,
        2 => 1.575,
        3 => 6.3,
        4 => 9.45,
        5 => 0.1,
        6 => 0.2,
        _ => 0.0,
    }
}
/// Over how many dots a figure placed out of the original's view comes in to
/// where it really stands.
const ENTER_RAMP: f32 = 96.0;
/// Where a figure placed out of the original's 180-row view is drawn in our
/// taller one (`h` rows), given its tile's top row `y`: at the original's edge
/// it is at ours, and within ENTER_RAMP dots inside it is where it stands.
pub fn offstage_y(y: f32, h: i32) -> f32 {
    let spare = (h - 180) as f32 / 2.0;
    if spare <= 0.0 {
        return y;
    }
    let (top, bottom) = (spare, h as f32 - spare);
    // The figure's top (with a rider, 24 dots above its tile) at the lower
    // edge; its feet (the tile's foot) at the upper edge.
    let low = bottom + 24.0;
    let high = top - 16.0;
    if y > low - ENTER_RAMP {
        let k = (spare + ENTER_RAMP) / ENTER_RAMP;
        if y >= low {
            return y + spare;
        }
        return low + spare - (low - y) * k;
    }
    if y < high + ENTER_RAMP {
        let k = (spare + ENTER_RAMP) / ENTER_RAMP;
        if y <= high {
            return y - spare;
        }
        return high - spare + (y - high) * k;
    }
    y
}

/// Lays kept dots over the picture again.
fn put_back(lo: &mut gfx::Img, dots: &[(usize, u32)]) {
    for &(at, c) in dots {
        lo.px[at] = c;
    }
}
