//! What FFVI's airship can meet in the sky: Deathgaze.
use crate::field::Ent;
use crate::game::Game;
use crate::script::Flow;

/// Deathgaze's cells on the world map (`ev_e_0964`), its first one first.
const DEATHGAZE: [i32; 10] = [157, 171, 172, 173, 174, 175, 176, 177, 178, 179];
/// What is drawn there (its two effects), placed on the first cell.
const SHOWN: [i32; 2] = [240, 241];

impl Game {
    /// `Current.SetDeathgazeTrigger`: Deathgaze waits anywhere on the world,
    /// up to 128 cells from the party but never within two. It moves each time
    /// the world map is entered. How its ten cells lie to one another is
    /// taken from the map file (estimated: the code has a table of its own).
    pub fn place_deathgaze(&mut self) {
        let Some(m) = self.f.map.clone() else { return };
        let Some(first) = self.f.ents.iter().find(|e| e.id == DEATHGAZE[0]) else { return };
        let (fx, fy) = (first.x, first.y);
        let (dx, dy) = loop {
            let d = (self.rng.range(-128, 127), self.rng.range(-128, 127));
            if d.0.abs() > 2 || d.1.abs() > 2 {
                break d;
            }
        };
        let (x, y) = (self.s.at.x + dx, self.s.at.y + dy);
        for e in self.f.ents.iter_mut().filter(|e| DEATHGAZE.contains(&e.id)) {
            let (ex, ey) = ((e.x - fx) as i32, (e.y - fy) as i32);
            e.x = (x + ex).rem_euclid(m.w as i32) as f32;
            e.y = (y + ey).rem_euclid(m.h as i32) as f32;
        }
        for e in self.f.ents.iter_mut().filter(|e| SHOWN.contains(&e.id)) {
            (e.x, e.y) = (x.rem_euclid(m.w as i32) as f32, y.rem_euclid(m.h as i32) as f32);
        }
    }
    /// The scene the airship flies into: events that name its way of travel.
    pub fn met_in_the_sky(&mut self, ship: i32) -> Flow {
        let (x, y, map) = (self.s.at.x, self.s.at.y, self.s.at.map);
        let names = |e: &&Ent| e.obj.s("target_transportation_ids").split(',').any(|s| s.trim().parse() == Ok(ship));
        let hit = self.f.ents.iter().find(|e| e.obj.kind() == 2 && e.alpha_to > 0.0 && names(e) && e.at(x, y)).map(|e| e.obj.i("script_id"));
        let Some(script) = hit else { return Flow::Go };
        let name = self.d.s("script", script, "script_name").to_string();
        self.run_script(&name, map)
    }
}
