//! Where everyone stands in FFVI's four ways a fight can open
//! (`BattleController.InitBattleFormation`; MECHANICS, "How FFVI's fights
//! open").  Places are measured from the middle of the screen.
use super::*;

/// `battle_pattern1-6`: the kinds of opening.
pub(super) const BACK: u8 = 2;
pub(super) const PINCER: u8 = 3;
pub(super) const SIDE: u8 = 4;
/// How much further from the foes the back row stands.
const ROW: i32 = 11;

impl Battle {
    /// The kind of opening whose places are in use (FFV keeps the usual ones).
    fn six_kind(&self) -> u8 {
        if self.six_game { self.opening } else { 1 }
    }
    /// Draws how the fight opens and puts everyone in place, before anyone is seen.
    pub(super) fn six_line_up(&mut self, g: &mut Game, scripted: bool) {
        let allowed: Vec<bool> = (1..=6).map(|k| g.d.i("monster_party", self.formation, &format!("battle_pattern{k}")) == 1).collect();
        // A scene's fight opens as usual if it may (estimated).
        self.opening = if scripted && allowed[0] { 1 } else { self.six_opening(g, &allowed) as u8 };
        // (a test names the one it wants)
        if let Some(&k) = g.probe.get("opening").filter(|&&k| (1..=5).contains(&k)) {
            self.opening = k as u8;
        }
        if std::env::var_os("FF1_TOUR").is_some() {
            eprintln!("tour: opening {} (allowed {allowed:?})", self.opening);
        }
        for u in self.units.iter_mut().filter(|u| u.hero.is_some()) {
            // A back attack turns the rows about; surrounded, all stand in front.
            match self.opening {
                BACK => u.six.back = !u.six.back,
                PINCER => u.six.back = false,
                _ => {}
            }
        }
        if !matches!(self.opening, BACK | PINCER | SIDE) {
            return;
        }
        let n = self.heroes().count();
        for i in 0..self.units.len() {
            match self.units[i].hero {
                Some(k) => self.six_stand(k, n, i),
                None => self.six_foe_stands(&g.d, i),
            }
        }
    }
    /// Puts hero number `k` of `n` (unit `i`) in place.
    pub(super) fn six_stand(&mut self, k: usize, n: usize, i: usize) {
        let kind = self.six_kind();
        let u = &mut self.units[i];
        let (row, k) = (if u.six.back { ROW } else { 0 }, k as i32);
        // Of a side attack's party the first half stands on the right.
        let half = if n > 2 { 2 } else { 1 };
        let (x, y, turn) = match kind {
            BACK => (-82 - 10 * k - row, 16 - 19 * k, true),
            PINCER => (0, 16 - 19 * k, k % 2 == 0),
            SIDE => {
                let (left, place) = (k >= half, k % half);
                let x = 102 + 10 * place + row;
                (if left { -x } else { x }, 6 - 38 * place, left)
            }
            _ => (82 + 10 * k + row, 16 - 19 * k, false),
        };
        (u.x, u.y, u.turn) = (fx::MIDDLE.0 as i32 + x, fx::MIDDLE.1 as i32 - y, turn);
    }
    /// Puts a foe in the place the formation gives it.
    pub(super) fn six_foe_stands(&mut self, d: &Data, i: usize) {
        let slot = self.units[i].place as i32 + 1;
        let (mut x, mut y) = foe_spot(d, self.formation, slot);
        let mid = fx::MIDDLE.0 as i32;
        let first = d.i("monster_party", self.formation, &format!("monster{slot}_group")) != 2;
        let mut turn = false;
        match self.six_kind() {
            BACK => (x, turn) = (2 * mid - x, true),
            PINCER => {
                // Some formations have places of their own for this.
                if let Some(r) = d.misc_rows("enemy_side_attack_monster_positions").find(|r| r["monster_party_id"].as_i64() == Some(self.formation as i64)) {
                    let own = |a: &str| r["monster_position"][format!("monster{slot}_{a}")].as_i64().unwrap_or(0) as i32;
                    let was = |a: &str| d.i("monster_party", self.formation, &format!("monster{slot}_{a}_position"));
                    x += own("x") - was("x");
                    y -= own("y") - was("y");
                }
                if first {
                    // (19.6 to the right: `estimated`)
                    (x, turn) = (2 * mid - x + 20, true);
                }
            }
            SIDE => {
                let more = d.extra_rows("side_attack_offset").find(|r| r["party_id"].as_i64() == Some(self.formation as i64));
                x += 75 + more.and_then(|r| r["offset_x"].as_i64()).unwrap_or(0) as i32;
                turn = !first;
            }
            _ => {}
        }
        let u = &mut self.units[i];
        (u.x, u.y, u.turn) = (x, y, turn);
    }
    /// The party slides over to the other side and turns about: a back attack
    /// in the middle of a fight (half a second, estimated).
    pub(super) fn six_cross(&mut self, g: &mut Game) {
        let mid = fx::MIDDLE.0 as i32;
        let who: Vec<usize> = self.heroes().collect();
        for k in 1..=30 {
            for &i in &who {
                self.units[i].shift = (2 * (mid - self.units[i].x)) as f32 * k as f32 / 30.0;
            }
            self.pause(g, 0.016);
        }
        self.opening = BACK;
        for &i in &who {
            let u = &mut self.units[i];
            (u.x, u.shift, u.turn) = (2 * mid - u.x, 0.0, true);
            if let Some(h) = self.story.home.get_mut(i) {
                *h = (u.x, u.y);
            }
        }
    }
    /// The hero changes rows and steps there; the party keeps it.
    pub(super) fn six_row(&mut self, g: &mut Game, i: usize) {
        let own = if g.d.game == 6 { ROW } else { 12 };
        let kind = self.six_kind();
        let u = &mut self.units[i];
        u.six.back = !u.six.back;
        if let Some(p) = u.hero {
            // Surrounded, there is no way back to step.
            if kind != PINCER {
                u.x += if u.six.back == u.turn { -own } else { own };
            }
            // Where everyone was put in front, the row they step to is the one
            // kept; a back attack's swapped rows are not.
            let front = self.opening == PINCER || g.d.game == 5 && self.opening == SIDE;
            g.s.party[p].back = if front { self.units[i].six.back } else { !g.s.party[p].back };
        }
    }
    /// Those in the middle turn to whom they aim at (`ChangeAttackUnitDirection`).
    pub(super) fn six_turn_to(&mut self, i: usize, act: Act) {
        let middle = match self.opening {
            PINCER => self.units[i].hero.is_some(),
            SIDE => self.units[i].hero.is_none(),
            _ => false,
        };
        let aim = match act {
            Act::Attack(t) | Act::Jump(t) => t,
            Act::Cast { target, .. } | Act::Tool { target, .. } | Act::Throw { target, .. } | Act::Steal { target, .. } => target,
            _ => return,
        };
        // (all of them may stand on both sides)
        if !middle || aim & ALL != 0 || aim >= self.units.len() || aim == i {
            return;
        }
        let right = self.units[aim].x > self.units[i].x;
        self.units[i].turn = if self.units[i].hero.is_some() { right } else { !right };
    }
}
impl Unit {
    /// Which way the unit steps back from its foes: 1 to the right for a hero
    /// as usual, -1 for one who is turned.
    pub(super) fn way(&self) -> f32 {
        if self.turn { -1.0 } else { 1.0 }
    }
}
