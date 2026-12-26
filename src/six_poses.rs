//! How FFVI's heroes come into a fight, stand and step
//! (`FF6BattlePlayerAnimatorBase`; MECHANICS, "How FFVI's heroes move").
use super::*;
use crate::gfx::Img;

/// How long who walks in takes, and one picture of the walk.
const WALK_IN: f32 = 0.47;
const WALK: [&str; 4] = ["WalkL_00", "WalkL_01", "WalkL_02", "WalkL_01"];
const STEP: f32 = 0.1;
/// Each hero's own entrance, an effect that moves and poses them
/// (`battle_effect_asset`); Terra and Leo walk in.
fn entrance(cid: i32, opening: u8, turned: bool) -> Option<i32> {
    match cid {
        2..=13 => Some(998 + cid),
        // Umaro's depends on the room there is.
        14 => Some(match (opening, turned) {
            (six_places::BACK, _) | (six_places::SIDE, true) => 1040,
            (six_places::PINCER, false) => 1038,
            (six_places::PINCER, true) => 1039,
            _ => 1012,
        }),
        _ => None,
    }
}
/// A strike (logs of tests/cases/ff6/strike-*): the hop at the foe and its
/// height, how long it takes, how long the hero stays there, and when the
/// damage shows after the hop's beginning.
const HOP: (f32, f32) = (24.0, 8.0);
const HOP_SECS: f32 = 0.125;
const STAY: f32 = 0.54;
const SHOWS: f32 = 1.05;
/// Between a number showing and the next blow of the same attack.
pub(super) const NEXT_BLOW: f32 = 0.15;
/// Before it the hero stands at ease for a moment.
const EASE: f32 = 0.28;
/// From a foe's second flash to its blow.
pub(super) const AIM_SECS: f32 = 0.22;
/// Being hit: the picture stays until the damage shows, the body gives way
/// two dots at first.
const REEL: f32 = 0.95;
const GIVE: (f32, f32) = (2.0, 0.07);

/// How fast a thrown weapon flies, dots a second, and one quarter turn of it.
const FLIGHT: f32 = 300.0;
const TURN: f32 = 0.05;
/// The arc a blade leaves in the air, by weapon (`WeaponsTrailEffect`).
fn trail(w: i32) -> i32 {
    match w {
        2 | 3 | 6 | 9 | 11..=13 | 16 | 18 | 21 | 23 | 39 | 40 | 42 | 43 | 46..=48 | 75 | 76 => 1117,
        4 | 5 | 10 | 22 | 45 | 66 => 1118,
        7 => 1119,
        8 | 15 | 41 => 1120,
        14 | 17 | 44 => 1121,
        63 | 65 | 77 => 1122,
        19 => 1123,
        20 => 1125,
        24 | 27 => 1126,
        25 | 50 => 1127,
        49 | 51 => 1128,
        26 | 28 | 29 | 52 => 1130,
        64 | 70 | 72 => 1131,
        53 => 1132,
        54 | 58 | 60 => 1133,
        55 => 1134,
        56 | 59 => 1135,
        57 => 1136,
        62 => 1137,
        67 | 68 | 79 | 89 => 1138,
        69 | 90 => 1139,
        81 | 86 | 87 => 1140,
        91 => 1141,
        71 | 82 => 1142,
        74 => 1143,
        80 => 1144,
        _ => 0,
    }
}
/// A weapon drawn somewhere: its picture, turned, and where its corner is.
pub(super) struct Arm {
    img: Img,
    x: i32,
    y: i32,
    flip: bool,
}
impl Arm {
    /// Picture `n` of a weapon's sheet, `turns` quarters round (against the
    /// clock) about the point `at`; `corner` says which of its points that is
    /// (9 lower left, 3 lower right, 2 the middle of the right side, 0 the
    /// middle).
    fn new(s: &Sheet, n: i32, turns: i32, corner: i32, at: (f32, f32), flip: bool) -> Option<Arm> {
        let &(x, y, w, h) = s.rects.get(&format!("Default_{n:02}")).or_else(|| s.rects.get("Default_00"))?;
        let mut img = Img::new(w, h);
        for py in 0..h {
            for px in 0..w {
                img.px[(py * w + px) as usize] = s.img.px[((y + py) * s.img.w + x + px) as usize];
            }
        }
        // The point turned about, from the picture's upper left.
        let mut p = match corner {
            9 => (0, h),
            3 => (w, h),
            0 => (w / 2, h / 2),
            _ => (w, h / 2),
        };
        for _ in 0..turns.rem_euclid(4) {
            let (w, h) = (img.w, img.h);
            let mut to = Img::new(h, w);
            for py in 0..h {
                for px in 0..w {
                    to.px[((w - 1 - px) * h + py) as usize] = img.px[(py * w + px) as usize];
                }
            }
            p = (p.1, w - p.0);
            img = to;
        }
        let left = if flip { img.w - p.0 } else { p.0 };
        Some(Arm { x: at.0.round() as i32 - left, y: at.1.round() as i32 - p.1, img, flip })
    }
    pub(super) fn draw(&self, lo: &mut Img) {
        lo.part(&self.img, 0, 0, self.img.w, self.img.h, self.x, self.y, Opt { flip: self.flip, ..O });
    }
}
/// What a hero strikes with: its row, its sheet, how it is moved
/// (`motion_type`) and its hit effect.
struct Blade {
    row: i32,
    sheet: Option<Rc<Sheet>>,
    kind: i32,
    motion: i32,
    fx: i32,
}
impl Battle {
    /// The picture of someone walking for `t` seconds.
    pub(super) fn six_walk(t: f32) -> &'static str {
        WALK[(t / STEP) as usize % 4]
    }
    /// Who has an entrance of their own isn't there until the walkers are.
    pub(super) fn six_own_way(&self, g: &Game, i: usize) -> Option<i32> {
        let u = &self.units[i];
        let cid = g.s.party.get(u.hero?)?.cid;
        // (in the armour everyone rides in)
        if self.mech.is_some() || !u.up() { None } else { entrance(cid, self.opening, u.turn) }
    }
    /// The heroes with an entrance of their own make it, all at once.
    pub(super) fn six_enter(&mut self, g: &mut Game) {
        let who: Vec<(usize, i32)> = self.heroes().filter_map(|i| self.six_own_way(g, i).map(|e| (i, e))).collect();
        if who.is_empty() {
            return;
        }
        let home: Vec<(i32, i32)> = self.units.iter().map(|u| (u.x, u.y)).collect();
        for &(i, e) in &who {
            self.play(g, i, e, None);
        }
        // (none lasts two seconds)
        let mut t = 0.0;
        while t < 4.0 && self.plays_on(&who) {
            self.draw(g);
            g.end_frame();
            t += g.dt;
            // Whoever is done stands as usual.
            for w in &who {
                if !self.plays_on(&[*w]) {
                    let u = &mut self.units[w.0];
                    ((u.x, u.y), u.pose, u.flip) = (home[w.0], "Default_00", false);
                }
            }
        }
        for (i, _) in who {
            let u = &mut self.units[i];
            ((u.x, u.y), u.pose, u.flip) = (home[i], "Default_00", false);
        }
    }
    /// How a hero stands who isn't doing anything.
    pub(super) fn six_rest(&self, g: &Game, i: usize) -> &'static str {
        // An order given and not yet carried out shows.
        if let (true, Some(h)) = (self.waits.contains(&i), self.units[i].hero) {
            match self.last.get(h) {
                Some(Act::Attack(_)) => return "Ready_00",
                Some(Act::Cast { .. }) => return if (g.time / 0.2) as i32 % 2 == 0 { "SkillReady_00" } else { "SkillReady_01" },
                _ => {}
            }
        }
        "Idle_00"
    }
    /// Victory: once round on the spot in 0.3 s, then cheering.
    pub(super) fn six_cheer(&self, g: &Game) -> Option<&'static str> {
        let t = g.time - self.won.filter(|_| self.six_game && self.mech.is_none())?;
        Some(if t < 0.3 { ["Win_00", "HandsUp_00", "WinR_00", "HandsUpB_00"][((t / 0.075) as usize).min(3)] } else { ["Win_00", "WalkL_01"][((t - 0.3) / 0.4) as usize % 2] })
    }
    /// How far a hero steps out to act: 16 before the front row's place.
    pub(super) fn six_step(&self, i: usize) -> f32 {
        let u = &self.units[i];
        -(16.0 + if u.six.back && !matches!(self.opening, six_places::PINCER | six_places::SIDE) { 11.0 } else { 0.0 }) * u.way()
    }
    /// The weapon in the hand, raised (1) or brought down (2), as
    /// `equipment_asset_posture` places it.
    fn hold(&mut self, g: &Game, i: usize, b: &Blade, shake: i32) {
        self.arms.clear();
        let t = g.d.t("equipment_asset_posture");
        let of = |n: i32| t.ids.iter().copied().find(|&r| t.i(r, "equipment_asset_type_id") == b.kind && t.i(r, "shake_type_id") == n);
        let (Some(s), Some(r)) = (&b.sheet, of(shake).or_else(|| of(1))) else { return };
        let u = &self.units[i];
        let at = (u.x as f32 + u.shift + t.i(r, "x_position") as f32 * u.way(), (u.y - t.i(r, "y_position")) as f32);
        self.arms.extend(Arm::new(s, t.i(r, "start_number"), t.i(r, "rotation") / 90, t.i(r, "position_type"), at, u.turn));
    }
    /// The hit's effect on the target.
    fn hit(&mut self, g: &mut Game, i: usize, t: usize, b: &Blade, h: &Hit) {
        if h.hits > 0 {
            if h.crit {
                self.critical(g, b.fx, i);
            }
            self.spark(g, b.fx, i, t);
            // (a comrade hit by mistake)
            if self.units[t].hero.is_some() && t != i {
                self.units[t].pose = "Damage_00";
            }
        }
    }
    fn arc(&mut self, g: &mut Game, i: usize, b: &Blade) {
        if let Some(e) = g.effect(trail(b.row)) {
            let at = self.spot(&g.d, i);
            self.echoes.push(fx::Show::new(e, (i, self.caster_spot(&g.d, i)), &[(i, at)], self.units[i].turn, g.frame as u32 + 1));
        }
    }
    /// A way of `HOP.0` dots there (or back) in `HOP_SECS`.
    fn hop(&mut self, g: &mut Game, i: usize, out: bool, mut each: impl FnMut(&mut Battle, &Game, f32)) {
        let (home, way) = (self.units[i].y, self.units[i].way());
        let n = 8;
        for k in 1..=n {
            let f = k as f32 / n as f32;
            self.units[i].shift = -HOP.0 * if out { f } else { 1.0 - f } * way;
            self.units[i].y = home - if out { (HOP.1 * 4.0 * f * (1.0 - f)).round() as i32 } else { 0 };
            each(self, g, f);
            self.wait(g, HOP_SECS / n as f32);
        }
    }
    /// Throws `count` pictures of the weapon at `t` and has the hit when the
    /// first arrives; one alone turns and comes back.
    fn fling(&mut self, g: &mut Game, i: usize, t: usize, b: &Blade, h: &Hit, count: i32) {
        let u = &self.units[i];
        let from = (u.x as f32 + u.shift - 8.0 * u.way(), u.y as f32 - 12.0);
        let v = &self.units[t];
        let to = (v.x as f32 + if v.hero.is_none() { v.w as f32 * 0.5 } else { 0.0 }, v.y as f32 - v.h as f32 * 0.5);
        let flip = u.turn;
        let far = ((to.0 - from.0).hypot(to.1 - from.1) / FLIGHT).max(0.05);
        let end = if count == 1 { 2.0 * far } else { far + 0.033 * (count - 1) as f32 };
        let (mut now, mut hit) = (0.0, false);
        while now < end {
            self.arms.clear();
            for k in 0..count {
                let f = (now - 0.033 * k as f32) / far;
                if f < 0.0 || count > 1 && f > 1.0 {
                    continue;
                }
                let (back, f) = (f > 1.0, if f > 1.0 { 2.0 - f } else { f });
                // (an arc of its own each way; its height is `estimated`)
                let lift = if count == 1 { 16.0 * 4.0 * f * (1.0 - f) * if back { -1.0 } else { 1.0 } } else { 0.0 };
                let at = (from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f - lift);
                if let Some(s) = &b.sheet {
                    let (n, turns) = if count == 1 { (0, -((now / TURN) as i32)) } else { (k, 0) };
                    self.arms.extend(Arm::new(s, n, turns, 0, at, flip));
                }
            }
            if now >= far && !hit {
                hit = true;
                self.hit(g, i, t, b, h);
            }
            self.wait(g, 1.0 / 60.0);
            now += 1.0 / 60.0;
        }
        self.arms.clear();
        if !hit {
            self.hit(g, i, t, b, h);
        }
    }
    /// A hero's plain attack on `t` until the damage shows: one hop, all the
    /// blows, and the way back (`UpdateHoppingAttack` and the others).
    pub(super) fn six_strike(&mut self, g: &mut Game, i: usize, t: usize, h: &Hit) {
        let mut blades: Vec<Blade> = Vec::new();
        for row in self.six_arms(g, i) {
            let asset = g.d.i("weapon", row, "battle_equipment_asset_id");
            let name = g.d.s("battle_equipment_asset", asset, "asset_name").to_string();
            blades.push(Blade { row, sheet: g.sheets.get(&name), kind: g.d.i("battle_equipment_asset", asset, "type_id"), motion: g.d.i("battle_equipment_asset", asset, "motion_type"), fx: g.d.i("weapon", row, "battle_effect_asset_id") });
        }
        if blades.is_empty() {
            blades.push(Blade { row: 1, sheet: None, kind: 3, motion: 7, fx: g.d.i("weapon", 1, "battle_effect_asset_id") });
        }
        let (k, count) = self.blow;
        let hand = self.units[i].six.hand.min(blades.len() - 1);
        let b = &blades[hand];
        if k == 0 {
            self.wait(g, EASE);
        }
        let pose = |me: &mut Battle, p: &'static str| me.units[i].pose = p;
        // How long the hit has been there when the hero is home again.
        let mut since;
        if self.units[i].shift != 0.0 {
            // Another blow, on the spot.
            since = self.again(g, i, t, b, h, hand == 1);
        } else if b.motion == 1 {
            pose(self, "RightAttack_00");
            self.hold(g, i, b, 1);
            self.wait(g, 0.1);
            pose(self, "WalkL_02");
            self.hold(g, i, b, 2);
            self.arc(g, i, b);
            self.hit(g, i, t, b, h);
            self.wait(g, 0.1);
            self.arms.clear();
            since = 0.1;
        } else {
            let swings = b.motion == 2;
            if swings {
                self.hit(g, i, t, b, h);
            }
            self.hop(g, i, true, |me, g, f| {
                me.units[i].pose = if swings && f <= 0.5 { "RightAttack_00" } else { "WalkL_02" };
                if swings {
                    me.hold(g, i, b, if f <= 0.5 { 1 } else { 2 });
                }
            });
            self.arms.clear();
            since = 0.0;
            match b.motion {
                2 => {
                    self.arc(g, i, b);
                    self.wait(g, STAY);
                    since = HOP_SECS + STAY;
                }
                3 => {
                    pose(self, "Default_00");
                    self.hold(g, i, b, 1);
                    self.wait(g, 0.03);
                    pose(self, "Default_01");
                    self.hit(g, i, t, b, h);
                    self.wait(g, 0.27);
                    self.arms.clear();
                    self.wait(g, 0.2);
                    since = 0.47;
                }
                4 => self.fling(g, i, t, b, h, 1),
                5 | 6 => {
                    if b.motion == 5 {
                        // (the pictures: `battle_anim_alias_table`)
                        for k in 0..8 {
                            pose(self, ["HandsUp_00", "WinR_00", "HandsUpB_00", "Win_00"][k % 4]);
                            self.wait(g, 0.0625);
                        }
                        pose(self, "WalkL_02");
                    }
                    self.fling(g, i, t, b, h, 3);
                    self.wait(g, 0.2);
                    since = 0.2;
                }
                7 => {
                    self.hit(g, i, t, b, h);
                    for k in 0..20 {
                        pose(self, if k % 2 == 0 { "WalkL_02" } else { "WalkL_00" });
                        self.wait(g, 0.05);
                    }
                    since = 1.0;
                }
                _ => {
                    // Rods, and what flies by its own effect.
                    if b.motion == 8 {
                        self.hold(g, i, b, 1);
                        self.arc(g, i, b);
                    }
                    self.hit(g, i, t, b, h);
                    let stay = if b.motion == 8 { 0.6 } else { 1.0 };
                    self.wait(g, stay);
                    self.arms.clear();
                    since = stay;
                }
            }
        }
        if k + 1 >= count {
            since += if self.units[i].shift != 0.0 { HOP_SECS } else { 0.0 };
            self.six_home(g, i);
        }
        if self.units[i].shift == 0.0 {
            pose(self, "Default_00");
        }
        self.wait(g, (SHOWS - since).max(0.1));
        if self.units[t].hero.is_some() {
            self.units[t].pose = "Default_00";
        }
    }
    fn again(&mut self, g: &mut Game, i: usize, t: usize, b: &Blade, h: &Hit, left: bool) -> f32 {
        self.units[i].pose = if left { "LeftAttack_00" } else { "RightAttack_00" };
        self.hold(g, i, b, 1);
        self.wait(g, 0.2);
        self.units[i].pose = if left { "WalkL_00" } else { "WalkL_02" };
        self.hold(g, i, b, 2);
        self.arc(g, i, b);
        self.hit(g, i, t, b, h);
        self.wait(g, HOP_SECS);
        self.arms.clear();
        HOP_SECS
    }
    /// Back to the hero's own place.
    pub(super) fn six_home(&mut self, g: &mut Game, i: usize) {
        if self.units[i].shift != 0.0 {
            self.hop(g, i, false, |me, _, f| me.units[i].pose = if f <= 0.5 { "WalkL_00" } else { "WalkL_01" });
            self.units[i].pose = "Default_00";
        }
    }
    /// A foe's blow that `t` keeps off, until "Miss" shows: a guard, and
    /// after a moment what stopped it (`guard_icon`: shield, cloak, blade; of
    /// several any, `estimated`).
    pub(super) fn six_guard(&mut self, g: &mut Game, t: usize) {
        let Some(h) = self.units[t].hero.filter(|_| self.mech.is_none() && self.units[t].up()) else { return };
        let icons: Vec<i32> = g.s.party[h].gear.iter().map(|&c| match g.d.kind(c) {
            Kind::Weapon(w) => g.d.i("weapon", w, "guard_icon"),
            Kind::Armor(a) => g.d.i("armor", a, "guard_icon"),
            _ => 0,
        }).filter(|&n| n > 0).collect();
        self.units[t].pose = "WalkL_00";
        self.wait(g, 0.17);
        if !icons.is_empty() {
            let n = icons[g.rng.range(0, icons.len() as i32 - 1) as usize];
            let name = g.d.s("battle_equipment_asset", n, "asset_name").to_string();
            let b = Blade { row: 0, sheet: g.sheets.get(&name), kind: g.d.i("battle_equipment_asset", n, "type_id"), motion: 0, fx: 0 };
            self.hold(g, t, &b, 1);
        }
        self.wait(g, 0.5);
        self.arms.clear();
        self.units[t].pose = "Default_00";
    }
    /// A foe's blow on `t`, until the damage shows.
    pub(super) fn six_reel(&mut self, g: &mut Game, fx: i32, i: usize, t: usize) {
        self.spark(g, fx, i, t);
        let (was, way) = (self.units[t].shift, self.units[t].way());
        let hero = self.units[t].hero.is_some() && self.mech.is_none();
        if hero {
            self.units[t].pose = "Damage_00";
            self.units[t].shift = was + GIVE.0 * way;
        }
        self.wait(g, GIVE.1);
        self.units[t].shift = was;
        self.wait(g, REEL - GIVE.1);
        if hero {
            self.units[t].pose = "Default_00";
        }
    }
}
