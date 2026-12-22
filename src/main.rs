//! A rebuilt Final Fantasy I for small screens.  No original files are
//! part of the program: they are read from the player's own installed copy.
#![allow(dead_code, non_snake_case, unused_assignments)]
mod audio;
mod battle;
mod data;
mod extract;
mod extract_fx;
mod field;
mod fx;
mod fx_paint;
mod game;
mod gfx;
mod hca;
mod map;
mod menu;
mod minimap;
mod platform;
mod rng;
mod sead;
mod rules;
mod save;
mod script;
mod selftest;
mod title;
mod shop;
mod ui;
mod unity;
mod water;

use game::{Dirs, Game, Stop};
use title::Start;
use rules::State;
use script::Flow;
use std::path::{Path, PathBuf};

struct Args {
    extract_only: bool,
    /// Only the battle effects.
    effects: bool,
    game: Option<PathBuf>,
    shot: Option<PathBuf>,
    test: Option<PathBuf>,
    full: bool,
    lang: String,
}

fn args() -> Args {
    let mut a = Args { extract_only: false, effects: false, game: None, shot: None, test: None, full: false, lang: "en".into() };
    let mut it = std::env::args().skip(1);
    while let Some(s) = it.next() {
        match s.as_str() {
            "extract" => a.extract_only = true,
            "extract-effects" => (a.extract_only, a.effects) = (true, true),
            "--game" => a.game = it.next().map(PathBuf::from),
            "--screenshot" => a.shot = it.next().map(PathBuf::from),
            "--self-test" => a.test = it.next().map(PathBuf::from),
            "--fullscreen" => a.full = true,
            "--lang" => a.lang = it.next().unwrap_or_else(|| "en".into()),
            "-h" | "--help" => {
                println!("ff1 [--fullscreen] [--lang en|fr|de|it|es|pt] [--game <installed game folder>]\nff1 extract [--game <folder>]\nff1 extract-effects [--game <folder>]\nff1 --screenshot <file.png>\nff1 --self-test <file.json>");
                std::process::exit(0);
            }
            other => eprintln!("unknown option {other}"),
        }
    }
    a
}

/// The folder that holds `gamedata/`, `saves/` and `music/`.
fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("FF1_HOME") {
        return h.into();
    }
    let cwd = std::env::current_dir().unwrap_or_default();
    if cwd.join("gamedata").exists() || cwd.join("Cargo.toml").exists() {
        return cwd;
    }
    let exe = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or(cwd.clone());
    for d in exe.ancestors().take(4) {
        if d.join("gamedata").exists() || d.join("Cargo.toml").exists() {
            return d.to_path_buf();
        }
    }
    exe
}

/// Copies what the game needs out of the installed original, showing progress.
fn extract(game: Option<PathBuf>, out: &Path, effects: bool, p: Option<&mut platform::Platform>) -> Result<(), String> {
    let game = game.or_else(extract::find_game).ok_or("The original game was not found. Start with --game <folder of FINAL FANTASY PR>.")?;
    println!("reading the original game from {}", game.display());
    let mut img = gfx::Img::new(640, 480);
    let mut p = p;
    let mut last = -1;
    // A copy made before the battle effects were added gets only those.
    let work = if effects && extract::is_ready(out) { extract::run_effects } else { extract::run };
    work(&game, out, &mut |f, what| {
        let pc = (f * 100.0) as i32;
        if pc / 10 != last / 10 {
            println!("{pc:3}% {what}");
        }
        last = pc;
        if let Some(p) = p.as_deref_mut() {
            img.clear(0xff101830);
            img.text_c(320, 200, "Copying the game's pictures and sounds from your copy...", gfx::WHITE);
            img.fill(120, 240, 400, 20, 0xff303848);
            img.fill(120, 240, (400.0 * f) as i32, 20, 0xff80d8ff);
            img.text_c(320, 280, what, gfx::GREY);
            p.present(&img.px);
        }
    })
}

fn main() {
    let a = args();
    let base = home();
    let data_dir = base.join("gamedata");
    if a.extract_only {
        match extract(a.game.clone(), &data_dir, a.effects, None) {
            Ok(()) => println!("done: {}", data_dir.display()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let tour = std::env::var_os("FF1_TOUR").and_then(|f| std::fs::read_to_string(f).ok());
    let quiet = a.shot.is_some() || a.test.is_some() || tour.is_some();
    // The self-test plays without a window, so it never gets in the player's way.
    let opened = if a.test.is_some() || tour.is_some() { Err("self-test".to_string()) } else { platform::Platform::open(a.full, quiet) };
    let mut p = match opened {
        Ok(p) => p,
        Err(_) if a.test.is_some() || tour.is_some() => platform::Platform::headless(),
        Err(e) if quiet => {
            eprintln!("{e}; drawing off-screen");
            platform::Platform::headless()
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    if !extract::is_ready(&data_dir) || !extract::effects_ready(&data_dir) {
        let fresh = !extract::is_ready(&data_dir);
        if let Err(e) = extract(a.game.clone(), &data_dir, !fresh, Some(&mut p)) {
            eprintln!("{e}");
            // Without the original at hand an older copy still plays, just plainer.
            if fresh {
                std::process::exit(1);
            }
        }
    }
    let d = match data::Data::load(&data_dir, &a.lang) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let mut dirs = Dirs { data: data_dir, saves: base.join("saves"), music: base.join("music") };
    if quiet {
        // Test runs never touch the player's own saves.
        dirs.saves = std::env::temp_dir().join(format!("ff1-test-{}", std::process::id()));
        p.unthrottled = a.test.is_some() || tour.is_some();
    }
    let mut g = Game::new(d, p, dirs);
    if let Some(s) = a.shot {
        g.driver = Some(Box::new(selftest::Shot { path: s, frames: 0 }));
    }
    if let Some(t) = tour {
        g.driver = Some(Box::new(selftest::Tour::new(&t)));
    }
    if let Some(t) = a.test {
        g.rng = rng::Rng::new(20_261_220);
        g.driver = Some(Box::new(selftest::Test::new(t)));
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(&mut g)));
    if quiet {
        let _ = std::fs::remove_dir_all(&g.dirs.saves);
    }
    if let Err(e) = r {
        if e.downcast_ref::<Stop>().is_none() {
            let why = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            eprintln!("stopped: {why}");
            std::process::exit(1);
        }
    }
}

fn play(g: &mut Game) {
    loop {
        let mut flow = match g.title() {
            Start::New(party) => {
                g.s = State::new(&g.d, party);
                g.new_game()
            }
            Start::Load(s) => {
                g.s = s;
                g.resume()
            }
        };
        loop {
            match flow {
                Flow::Title => break,
                Flow::Reload => flow = g.resume(),
                Flow::Go => flow = g.field_loop(),
            }
        }
        g.mixer().lock().unwrap().stop_music(0.5);
    }
}

impl Game {
    fn new_game(&mut self) -> Flow {
        self.mixer().lock().unwrap().stop_music(0.6);
        let map = self.d.i("initialize_data", 17, "value1").max(1);
        let point = self.d.i("initialize_data", 18, "value1");
        self.f.fade = (0xff000000, 1.0);
        self.enter_map(map, point);
        self.f.fade = (0xff000000, 1.0);
        self.f.fade_to = (1.0, 1.0);
        self.run_script("sc_e_0001", map)
    }
    fn resume(&mut self) -> Flow {
        let at = self.s.at;
        let m = std::rc::Rc::new(map::Map::load(&self.d, at.map).unwrap_or_else(|e| panic!("{e}")));
        self.f.fade = (0xff000000, 1.0);
        self.put_on_map(m, at);
        self.f.fade = (0xff000000, 1.0);
        self.f.fade_to = (1.0, 1.0);
        self.music(self.field_music());
        let r = self.map_script();
        if let Flow::Go = r {
            self.fade_in(0.4);
        }
        r
    }
}
