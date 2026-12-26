//! FFVI's orders that ask for more than a name: Blitz's buttons, Slot's
//! reels, dances on their ground, moves that draw another move, and the
//! Coliseum hero's own mind.  Read from the original's code
//! (`BattleInfomationController`, `SlotInfomationData`, `BattleSlotController`,
//! `ActSelectDance`, `DanceActFunction`, `BattleFunction46`,
//! `ActSelectColosseum`); MECHANICS.md, "FFVI's orders".
use super::*;

/// The failed Blitz, and what it says.
pub(super) const BLITZ_FAILED: i32 = 255;
const BLITZ_WRONG: &str = "MSG_SYSTEM_064";
/// A step gone wrong ("Stumbled!").
const STUMBLE: i32 = 262;
/// One of the dances' steps, to know their kind by.
const STEP: i32 = 172;
const STUMBLED: &str = "MSG_SYSTEM_007";
/// The first dance, the effect it brings its ground with, and how far the
/// steps on strange ground (`ability_random_group`) lie behind those at home.
const FIRST_DANCE: i32 = 164;
const FIRST_GROUND: i32 = 1013;
const ABROAD: i32 = 36;
/// The ground each of the eight dances brings (`DanceActFunction`).
const GROUNDS: [i32; 8] = [1, 4, 3, 44, 12, 36, 11, 19];
/// Fights on these grounds keep their picture whatever is danced.
const FIXED_GROUNDS: [i32; 7] = [38, 49, 8, 42, 33, 14, 50];
/// `learning.csv`: a dance learned by winning on its ground, by Mog's job.
const BY_GROUND: i32 = 3;
/// `ability.type_id` of the slot machine's wins, and Bahamut, who is one.
const SLOT_WIN: i32 = 613;
const BAHAMUT: i32 = 112;

const L: u32 = pad::PGUP;
const R: u32 = pad::PGDN;
const N: u32 = pad::UP;
const E: u32 = pad::RIGHT;
const S: u32 = pad::DOWN;
const W: u32 = pad::LEFT;
/// The buttons of Blitz 132 to 139 (`JobInfomationData`).
const BLITZES: [&[u32]; 8] = [
    &[W, E, W],
    &[S, S | W, W],
    &[R, L, S, N],
    &[W, S | W, S, S | E, E],
    &[R, L, R, L, S, N],
    &[N, N | E, E, S | E, S, S | W, W],
    &[R, L, N, S, E, W],
    &[W, N | W, N, N | E, E, S | E, S, S | W, W],
];

/// The symbols: diamond, chocobo, bar, airship, Bahamut, seven.
const PICTURES: [(u8, &str); 6] = [(b'D', "diamond"), (b'C', "chocobo"), (b'B', "bar"), (b'A', "airship"), (b'H', "bahamut"), (b'7', "seven")];
/// The reels, which turn from the last symbol to the first.
const REELS: [&[u8; 16]; 3] = [b"7CDACDBDHCDADBAH", b"7CHDACHDCABDCABD", b"7HACBDCAHDCABDCD"];
/// Seconds for a symbol to pass.
const TURN: f32 = 0.071;
/// How far a reel looks ahead for the symbol wanted.
const LOOK: usize = 5;
/// One in how many times the second and third reel help, by symbol.
const HELP: [(u8, [i32; 2]); 6] = [(b'D', [1, 1]), (b'C', [1, 1]), (b'B', [256, 2]), (b'A', [256, 2]), (b'H', [64, 4]), (b'7', [8, 32])];
/// What auto-battle draws from: move and weight.
const DRAWN: [(i32, i32); 8] = [(213, 31_250), (210, 25_000), (211, 18_750), (212, 9_375), (214, 6_250), (215, 6_055), (BAHAMUT, 3_125), (216, 195)];

/// What three symbols win.
fn win(s: [u8; 3]) -> i32 {
    match &s {
        b"DDD" => 213,
        b"CCC" => 211,
        b"BBB" => 214,
        b"AAA" => 212,
        b"HHH" => BAHAMUT,
        b"777" => 216,
        b"77B" => 215,
        _ => 210,
    }
}
/// The reel's place `n` symbols on from `at`.
fn on(at: usize, n: usize) -> usize {
    (at + 16 - n % 16) % 16
}
/// Whether a move is for the user's own side.
fn for_own(g: &Game, ab: i32) -> bool {
    matches!(g.d.i("ability", ab, "battle_renge_id"), 1 | 2 | 5 | 12)
}
/// An arrow, or the letter of a shoulder button, in a 24-dot square.
fn button(g: &mut Game, b: u32, x: i32, y: i32, c: u32) {
    if b & (L | R) != 0 {
        return g.hi.text_c(x + 12, y + 4, if b == L { "L" } else { "R" }, c);
    }
    let dx = i32::from(b & E != 0) - i32::from(b & W != 0);
    let dy = i32::from(b & S != 0) - i32::from(b & N != 0);
    for t in -8..=8 {
        g.hi.fill(x + 11 + dx * t, y + 11 + dy * t, 3, 3, c);
    }
    let tip = (x + 11 + dx * 8, y + 11 + dy * 8);
    for t in 0..7 {
        // The two barbs run back from the tip, 45 degrees to either side.
        let barbs = if dx != 0 && dy != 0 { [(-dx * t, 0), (0, -dy * t)] } else { [(-dx * t + dy * t, -dy * t + dx * t), (-dx * t - dy * t, -dy * t - dx * t)] };
        for (p, q) in barbs {
            g.hi.fill(tip.0 + p, tip.1 + q, 3, 3, c);
        }
    }
}

impl Battle {
    /// Runic asks for a blade that takes magic in: the original has a list
    /// (`IsValidBlockMagicSword`) that isn't in our data; swords,
    /// knightswords and katanas are `estimated`.
    pub(super) fn six_runes(&self, g: &Game, hero: usize) -> bool {
        g.s.party[hero].gear.iter().any(|&c| matches!(g.d.kind(c), Kind::Weapon(w) if matches!(g.d.i("weapon", w, "category_type"), 1 | 3 | 4)))
    }
    /// Blitz: the buttons of the technique picked, pressed in turn, then OK.
    /// A wrong one starts over; OK too early spoils it.  Where a diagonal is
    /// wanted either of its directions will do.  A button still held counts
    /// where it is right, never as a mistake (estimated).
    pub(super) fn blitz_buttons(&mut self, g: &mut Game, ab: i32) -> Option<i32> {
        const ALL_KEYS: u32 = N | E | S | W | L | R;
        let Some(want) = BLITZES.get((ab - 132) as usize) else { return Some(ab) };
        self.flowing = false;
        let name = g.d.ability_name(ab);
        let (mut done, mut since) = (0usize, 0.0f32);
        loop {
            self.draw(g);
            g.hi.window(100, 60, 440, 96);
            g.hi.text_c(320, 76, &name, WHITE);
            let left = 320 - want.len() as i32 * 20 + 8;
            for (k, &b) in want.iter().enumerate().skip(done) {
                button(g, b, left + k as i32 * 40, 112, if k == done { YELLOW } else { WHITE });
            }
            g.end_frame();
            since += g.dt;
            if g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
            if g.hit(pad::OK) {
                g.ok_sound();
                return Some(if done == want.len() { ab } else { BLITZ_FAILED });
            }
            let Some(&b) = want.get(done) else { continue };
            if g.hit(b) || since >= 0.1 && g.held(b) {
                (done, since) = (done + 1, 0.0);
                g.move_sound();
            } else if g.hit(ALL_KEYS) {
                (done, since) = (0, 0.0);
                g.no_sound();
            }
        }
    }
    /// The move a Blitz, a slot win or a dance's step becomes, at whom it goes.
    pub(super) fn at_whom(&self, g: &Game, me: usize, ab: i32) -> Act {
        let foe = self.foes_open().first().copied().unwrap_or(me);
        Act::Cast { ab, target: if for_own(g, ab) { me } else { foe }, level: CMD_CAST }
    }
    /// Setzer's reels, each stopped with OK from left to right; OK once more
    /// takes what they show.
    pub(super) fn slot_reels(&mut self, g: &mut Game) -> Option<i32> {
        self.flowing = false;
        let mut at = [0usize; 3].map(|_| g.rng.range(0, 15) as usize);
        // Where the reels stopped so far will rest, and how far each has turned.
        let mut rest: [Option<usize>; 3] = [None; 3];
        let mut part = [0.0f32; 3];
        loop {
            self.draw(g);
            self.draw_reels(g, &at, &part);
            g.end_frame();
            for r in 0..3 {
                if rest[r] == Some(at[r]) {
                    part[r] = 0.0;
                    continue;
                }
                part[r] += g.dt / TURN;
                while part[r] >= 1.0 && rest[r] != Some(at[r]) {
                    part[r] -= 1.0;
                    at[r] = on(at[r], 1);
                }
                if rest[r] == Some(at[r]) {
                    part[r] = 0.0;
                }
            }
            let stopped = rest.iter().flatten().count();
            if stopped == 0 && g.hit(pad::BACK) {
                g.back_sound();
                return None;
            }
            // One at a time: the reel before has come to rest.
            if !g.hit(pad::OK) || stopped > 0 && rest[stopped - 1] != Some(at[stopped - 1]) {
                continue;
            }
            g.ok_sound();
            let shown = |r: usize| REELS[r][rest[r].unwrap_or(0)];
            if stopped == 3 {
                return Some(win([shown(0), shown(1), shown(2)]));
            }
            rest[stopped] = Some(match stopped {
                0 => on(at[0], 1),
                r => {
                    let want = shown(0);
                    let same = r == 1 || shown(1) == want;
                    let odds = HELP.iter().find(|h| h.0 == want).map_or(1, |h| h.1[r - 1]);
                    let help = same && g.rng.range(0, odds - 1) == 0;
                    let next = on(at[r], 1);
                    if help {
                        (1..=LOOK).map(|n| on(at[r], n)).find(|&k| REELS[r][k] == want).unwrap_or(next)
                    } else if r == 2 && same && REELS[r][next] == want {
                        // Not to be: it slips past.
                        on(at[r], 2)
                    } else {
                        next
                    }
                }
            });
        }
    }
    /// `ability_slot_window`: 1728 by 370 of 1920 by 1080, three reels of 185
    /// by 300, a symbol 256 by 128, the line across the middle.
    fn draw_reels(&self, g: &mut Game, at: &[usize; 3], part: &[f32; 3]) {
        const TOP: i32 = 346;
        const W1: i32 = 62;
        const H1: i32 = 100;
        const SW: i32 = 86;
        const SH: i32 = 43;
        // (as wide as our own row of windows, which it covers)
        g.hi.window(6, TOP, 632, 130);
        for r in 0..3 {
            let (x, y) = (132 + r as i32 * 150, TOP + 15);
            g.hi.fill(x, y, W1, H1, 0xfff0f0f0);
            for k in -1..=2i32 {
                let sym = REELS[r][on(at[r], (k + 16) as usize)];
                let name = PICTURES.iter().find(|p| p.0 == sym).map_or("", |p| p.1);
                let Some(im) = g.art(&format!("ui_ff6_slot_{name}"), SW, SH) else { continue };
                let top = H1 / 2 - SH / 2 + ((part[r] - k as f32) * SH as f32) as i32;
                let (from, to) = ((-top).max(0), (H1 - top).min(SH));
                if from < to {
                    g.hi.part(&im, (SW - W1) / 2, from, W1, to - from, x, y + top + from, crate::gfx::O);
                }
            }
            g.put_art("ui_common_battleslotline", x - 9, y + H1 / 2 - 4, W1 + 18, 8);
        }
    }
    /// What auto-battle does for whoever gave such an order last: the reels
    /// are drawn anew, a spoilt Blitz becomes a blow.
    pub(super) fn six_again(&mut self, g: &mut Game, k: usize, act: Act) -> Act {
        let me = self.hero_at(k);
        match act {
            // A dance that has ended is begun again (estimated).
            Act::Cast { ab, level: CMD_CAST, .. } if ab == STUMBLE || g.d.i("ability", ab, "type_id") == g.d.i("ability", STEP, "type_id") => match self.danced.iter().find(|d| d.0 == me).map(|d| d.1) {
                Some(grp) => self.dance(g, me, FIRST_DANCE + grp - 1),
                None => Act::Attack(self.foes_up().first().copied().unwrap_or(0)),
            },
            Act::Cast { ab: BLITZ_FAILED, level: CMD_CAST, .. } => Act::Attack(self.foes_up().first().copied().unwrap_or(0)),
            Act::Cast { ab, level: CMD_CAST, .. } if ab == BAHAMUT || g.d.i("ability", ab, "type_id") == SLOT_WIN => {
                let w: Vec<i32> = DRAWN.iter().map(|d| d.1).collect();
                let ab = DRAWN[g.rng.weighted(&w)].0;
                self.at_whom(g, me, ab)
            }
            a => a,
        }
    }
    /// A move drawn from an ability group by its rates.
    fn drawn(g: &mut Game, grp: i32) -> i32 {
        let t = g.d.t("ability_random_group");
        let rows: Vec<i32> = t.ids.iter().copied().filter(|&r| t.i(r, "group_id") == grp).collect();
        if rows.is_empty() {
            return 0;
        }
        let w: Vec<i32> = rows.iter().map(|&r| t.i(r, "invocation_rate").max(1)).collect();
        t.i(rows[g.rng.weighted(&w)], "ability_id")
    }
    /// FFVI: a move from an ability group by its rates (Rage, Dance), at a
    /// foe, or at the hero for moves on one's own side.
    pub(super) fn auto_move(&mut self, g: &mut Game, i: usize, grp: i32) -> Act {
        let foes = self.foes_open();
        let foe = if foes.is_empty() { i } else { foes[g.rng.range(0, foes.len() as i32 - 1) as usize] };
        // An imp only strikes.
        if self.units[i].has(IMP) {
            return Act::Attack(foe);
        }
        // Away from the dance's own ground every other step goes wrong.
        let dance = (1..=8).contains(&grp).then_some(FIRST_DANCE + grp - 1);
        let abroad = dance.is_some_and(|a| self.dance_here(g) != Some(a));
        let ab = Self::drawn(g, if abroad { grp + ABROAD } else { grp });
        if ab <= 1 {
            return Act::Attack(foe);
        }
        Act::Cast { ab, target: if for_own(g, ab) { i } else { foe }, level: CMD_CAST }
    }
    /// The dance at home on the present ground.
    fn dance_here(&self, g: &Game) -> Option<i32> {
        let t = g.d.t("learning");
        let row = t.ids.iter().find(|&&r| t.i(r, "type_id") == BY_GROUND && t.i(r, "value1") == self.ground.0)?;
        match g.d.kind(t.i(*row, "content_id")) {
            Kind::Ability(a) => Some(a),
            _ => None,
        }
    }
    /// A dancer's step as it is taken: on strange ground it brings the
    /// dance's own, or it is a stumble and the dance is over.  True if there
    /// is nothing more to it.
    pub(super) fn dance_step(&mut self, g: &mut Game, i: usize, act: Act) -> bool {
        let Act::Cast { ab, level: CMD_CAST, .. } = act else { return false };
        if ab == STUMBLE {
            self.auto.retain(|a| a.0 != i);
            self.banner = g.d.msg(STUMBLED).to_string();
            self.play(g, i, g.d.i("ability", STUMBLE, "battle_effect_asset_id"), None);
            self.plays_done(g);
            self.pause(g, 0.5);
            self.banner.clear();
            return true;
        }
        let Some(n) = self.auto.iter().find(|a| a.0 == i).map(|a| a.1).filter(|n| (1..=8).contains(n)) else { return false };
        if self.dance_here(g) != Some(FIRST_DANCE + n - 1) {
            self.ground.0 = GROUNDS[n as usize - 1];
            if !FIXED_GROUNDS.contains(&self.ground.1) {
                // (the picture changes as the effect ends: estimated)
                self.play(g, i, FIRST_GROUND + n - 1, None);
                self.plays_done(g);
                let name = g.d.s("battle_background_asset", self.ground.0, "asset_name").to_string();
                if let Some(b) = Img::load(&g.d.root.join("monster").join(format!("{name}.png"))) {
                    self.backdrop = Some(b);
                }
            }
        }
        false
    }
    /// Mog learns the dance of the ground a fight was won on, as it is at the
    /// end (who has fallen doesn't: estimated).
    pub(super) fn dance_learnt(&self, g: &mut Game, h: usize) -> Option<i32> {
        let ab = self.dance_here(g)?;
        let t = g.d.t("learning");
        let job = t.ids.iter().find(|&&r| t.i(r, "type_id") == BY_GROUND).map(|&r| t.i(r, "job_id"))?;
        let c = &mut g.s.party[h];
        (c.job == job && !c.known.contains(&ab)).then(|| {
            c.known.push(ab);
            ab
        })
    }
    /// Function 46: the move is one of a group, drawn as it is made (most
    /// monsters' "one of three", the slot machine's esper).  True if `ab` was
    /// such a move.
    pub(super) fn draws_another(&mut self, g: &mut Game, i: usize, ab: i32, aimed: usize) -> bool {
        let Some(f) = g.d.functions(g.d.i("ability", ab, "battle_function_group_id")).into_iter().find(|f| f[0] == 46) else { return false };
        let pick = Self::drawn(g, f[1]);
        if pick <= 0 || pick == ab {
            return true;
        }
        let hero = self.units[i].hero.is_some();
        // The third number asks for a new target.
        let t = if for_own(g, pick) {
            i
        } else if f[3] == 1 || self.units[aimed & !ALL].hero.is_some() == hero {
            let them = if hero { self.foes_open() } else { self.heroes_up() };
            if them.is_empty() {
                return true;
            }
            them[g.rng.range(0, them.len() as i32 - 1) as usize]
        } else {
            aimed
        };
        if std::env::var_os("FF1_TRACE").is_some() {
            eprintln!("  move {ab} draws {pick}");
        }
        match pick {
            1 if hero => self.attack(g, i, t & !ALL),
            1 => {
                self.drew_blow = true;
                self.act(g, i, Act::Attack(t & !ALL), false);
            }
            _ => {
                if let Some(pick) = self.foe_pays(g, i, pick) {
                    self.cast(g, i, pick, t, None);
                }
            }
        }
        true
    }
    /// A monster pays for its spells.  Without the MP it makes a gesture
    /// (`change_ability_for_mp_shortage_list`) or nothing at all.
    pub(super) fn foe_pays(&mut self, g: &Game, i: usize, ab: i32) -> Option<i32> {
        let cost = g.d.i("ability", ab, "use_value");
        if !self.six_game || self.units[i].hero.is_some() || cost <= 0 {
            return Some(ab);
        }
        if self.units[i].mp >= cost {
            self.units[i].mp -= cost;
            return Some(ab);
        }
        if std::env::var_os("FF1_TRACE").is_some() {
            eprintln!("  {} has {} MP, not the {cost} for {ab}", self.units[i].name, self.units[i].mp);
        }
        let row = g.d.extra_rows("change_ability_for_mp_shortage_list").find(|r| r["before_ability_id"].as_i64() == Some(ab as i64))?;
        row["after_ability_id"].as_i64().map(|a| a as i32)
    }
    /// The Coliseum's hero picks an order alone: even odds among the orders
    /// this hero has, then among what may be used with it.
    pub(super) fn own_mind(&mut self, g: &mut Game, k: usize) -> Act {
        /// Never chosen: Teleport, Soul Spiral, Roulette, Transfusion, Self-Destruct.
        const NEVER: [i32; 5] = [82, 138, 141, 158, 163];
        const ORDERS: [i32; 17] = [1, 7, 8, 10, 11, 12, 14, 15, 16, 17, 18, 21, 22, 23, 25, 30, 31];
        let me = self.hero_at(k);
        let foe = self.foes_open().first().copied().unwrap_or(0);
        let one = |g: &mut Game, n: usize| g.rng.range(0, n as i32 - 1) as usize;
        let cmds: Vec<i32> = self.six_commands(g, k).iter().filter(|c| c.2 && ORDERS.contains(&c.0)).map(|c| c.0).collect();
        if cmds.is_empty() {
            return Act::Attack(foe);
        }
        let cmd = cmds[one(g, cmds.len())];
        let magic = matches!(cmd, 7 | 31);
        let group = if magic { 1 } else { g.d.i("command", cmd, "ability_group_id") };
        let c = &g.s.party[k];
        let fits = |a: i32| {
            let costs = magic || g.d.i("command", cmd, "consume_type") == 1;
            group > 0 && g.d.i("ability", a, "ability_group_id") == group && !NEVER.contains(&a) && (!magic || matches!(g.d.i("ability", a, "type_id"), 1 | 2)) && (!costs || c.mp >= c.mp_cost(&g.d, g.d.i("ability", a, "use_value")))
        };
        let known: Vec<i32> = c.known.iter().copied().filter(|&a| fits(a)).collect();
        let cast = |s: &Battle, g: &Game, ab: i32, level: i32| match s.at_whom(g, me, ab) {
            Act::Cast { ab, target, .. } => Act::Cast { ab, target, level },
            a => a,
        };
        match cmd {
            10 | 11 => Act::Steal { target: foe, mug: cmd == 11 },
            18 => Act::Sketch(foe),
            30 => Act::Jump(foe),
            8 | 16 | 21 => cast(self, g, g.d.i("command", cmd, "ability_id"), CMD_CAST),
            14 => {
                let tools = self.tools(g);
                match tools.len() {
                    0 => Act::Attack(foe),
                    n => Act::Tool { content: tools[one(g, n)].0, target: foe },
                }
            }
            23 => {
                let list: Vec<i32> = g.s.party[k].known.iter().filter(|&&a| g.d.i("ability", a, "type_id") == 625).map(|&a| g.d.i("ability", a, "data_a")).collect();
                if list.is_empty() {
                    return Act::Attack(foe);
                }
                let m = list[one(g, list.len())];
                self.rage(g, me, m)
            }
            _ if known.is_empty() => Act::Attack(foe),
            22 => {
                let ab = known[one(g, known.len())];
                self.dance(g, me, ab)
            }
            7 | 31 => {
                let first = known[one(g, known.len())];
                if cmd == 31 {
                    let ab = known[one(g, known.len())];
                    let second = cast(self, g, ab, MP_CAST);
                    self.twin.retain(|t| t.0 != me);
                    self.twin.push((me, me, second));
                }
                cast(self, g, first, MP_CAST)
            }
            12 | 15 | 17 => {
                let ab = known[one(g, known.len())];
                cast(self, g, ab, if cmd == 17 { MP_CAST } else { CMD_CAST })
            }
            _ => Act::Attack(foe),
        }
    }
    /// Takes up a monster's ways for the rest of the fight.
    pub(super) fn rage(&mut self, g: &mut Game, me: usize, monster: i32) -> Act {
        let grp = g.d.i("monster", monster, "rage_ability_random_group_id");
        self.six_rage(g, me, monster);
        self.auto.retain(|a| a.0 != me);
        self.auto.push((me, grp));
        self.auto_move(g, me, grp)
    }
    /// Begins a dance; its steps are drawn from groups 1 to 8.
    pub(super) fn dance(&mut self, g: &mut Game, me: usize, ab: i32) -> Act {
        let grp = ab - FIRST_DANCE + 1;
        self.auto.retain(|a| a.0 != me);
        self.auto.push((me, grp));
        self.danced.retain(|d| d.0 != me);
        self.danced.push((me, grp));
        self.auto_move(g, me, grp)
    }
    /// Says that a Blitz went wrong.
    pub(super) fn blitz_spoilt(&mut self, g: &mut Game) {
        self.banner = g.d.msg(BLITZ_WRONG).to_string();
        self.pause(g, 1.2);
        self.banner.clear();
    }
}
