//! The six Final Fantasy Pixel Remaster games, rebuilt for small screens on one
//! shared engine. No original files are part of the program: they are read
//! from the player's own installed copies.
#![allow(dead_code, non_snake_case, unused_assignments)]
mod audio;
mod battle;
mod bird;
mod coliseum;
mod collection;
mod compass;
mod crew;
mod data;
mod defeat;
mod extract;
mod extract_fx;
mod extract_opera;
mod field;
mod flight;
mod flight_paths;
mod fx;
mod fx_paint;
mod game;
mod games;
mod gfx;
mod hca;
mod jobs;
mod map;
mod menu;
mod minimap;
mod platform;
mod rng;
mod robot;
mod sead;
mod rules;
mod save;
mod script;
mod selftest;
mod title;
mod trace;
mod shop;
mod six_light;
mod six_opera;
mod six_sky;
mod ui;
mod unity;
mod water;
mod words;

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
    /// Start a new game on this map and entry point, without the title and the
    /// opening scenes (tests).
    at: Option<(i32, i32)>,
    full: bool,
    lang: String,
    /// Start this game (1-6) straight away, without the choosing screen.
    play: Option<u8>,
}

fn args() -> Args {
    let mut a = Args { extract_only: false, effects: false, game: None, shot: None, test: None, full: false, lang: "en".into(), play: None, at: None };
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
            "--at" => a.at = it.next().and_then(|s| s.split_once(':').and_then(|(m, p)| Some((m.parse().ok()?, p.parse().ok()?)))),
            "--play" => a.play = it.next().and_then(|n| n.trim_start_matches("ff").parse().ok()).filter(|n| (1..=6).contains(n)),
            "-h" | "--help" => {
                println!("ff1 [--fullscreen] [--lang en|fr|de|it|es|pt] [--play 1-6] [--game <installed game folder>]\nff1 extract [--game <folder>]   (every installed game without --game)\nff1 extract-effects [--game <folder>]\nff1 [--play 1-6] --screenshot <file.png>\nff1 [--play 1-6] --self-test <file.json>");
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

/// Copies what one game needs out of its install, showing progress.
fn extract(game: &Path, gamedata: &Path, effects: bool, p: Option<&mut platform::Platform>) -> Result<(), String> {
    let n = games::which(game).unwrap_or(1);
    let name = games::edition(n).name;
    println!("reading {name} from {}", game.display());
    let mut img = gfx::Img::zoned(p.as_ref().map_or(640, |p| p.width()), 480, 640);
    let mut p = p;
    let mut last = -1;
    // A copy made before the battle effects were added gets only those.
    let work = if effects && extract::is_ready(&games::own_dir(gamedata, n)) { extract::run_effects } else { extract::run };
    work(game, gamedata, &mut |f, what| {
        let pc = (f * 100.0) as i32;
        if pc / 10 != last / 10 {
            println!("{pc:3}% {what}");
        }
        last = pc;
        if let Some(p) = p.as_deref_mut() {
            img.clear(0xff101830);
            img.text_c(320, 170, name, gfx::WHITE);
            img.text_c(320, 200, "Copying the game's pictures and sounds from your copy...", gfx::WHITE);
            img.fill(120, 240, 400, 20, 0xff303848);
            img.fill(120, 240, (400.0 * f) as i32, 20, 0xff80d8ff);
            img.text_c(320, 280, what, gfx::GREY);
            p.present(&img.px);
        }
    })
}

/// Files left by the single-game version (everything straight in `gamedata/`
/// and `saves/`) are moved or cleared away.
fn tidy_old_layout(base: &Path) {
    let data = base.join("gamedata");
    if data.join("format.txt").exists() {
        for d in ["ai", "master", "message", "sprite", "ui", "monster", "effect", "map", "bgm", "se"] {
            let _ = std::fs::remove_dir_all(data.join(d));
        }
        for f in ["format.txt", "credits.txt", "skipped.txt"] {
            let _ = std::fs::remove_file(data.join(f));
        }
    }
    let saves = base.join("saves");
    let own = saves.join("ff1");
    if !own.exists() {
        if let Ok(rd) = std::fs::read_dir(&saves) {
            let old: Vec<_> = rd.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).collect();
            if !old.is_empty() && std::fs::create_dir_all(&own).is_ok() {
                for e in old {
                    let _ = std::fs::rename(e.path(), own.join(e.file_name()));
                }
            }
        }
    }
}

fn main() {
    // For looking inside one bundle file: `ff1 --list <bundle>`.
    let raw: Vec<String> = std::env::args().collect();
    if raw.get(1).map(String::as_str) == Some("--list") {
        if let Some(p) = raw.get(2) {
            match unity::Bundle::open(Path::new(p)) {
                Ok(b) => {
                    // With a third word: print that text file instead.
                    if let Some(want) = raw.get(3) {
                        for (path, id) in &b.container {
                            if let Some(o) = b.get(*id).filter(|o| o.class == 49 && path.contains(want.as_str())) {
                                if let Ok((_, t)) = b.text(o) {
                                    println!("{}", String::from_utf8_lossy(t));
                                }
                            }
                        }
                        return;
                    }
                    for (path, id) in &b.container {
                        println!("{} {}", b.get(*id).map_or(0, |o| o.class), path);
                    }
                }
                Err(e) => eprintln!("{e}"),
            }
        }
        return;
    }
    let a = args();
    let base = home();
    tidy_old_layout(&base);
    let gamedata = base.join("gamedata");
    // Which installs to read: the one named, or every one found.
    let mut found = games::installed();
    if let Some(g) = &a.game {
        match games::which(g) {
            Some(n) => {
                found.retain(|f| f.0 != n);
                found.push((n, g.clone()));
            }
            None => eprintln!("{} doesn't look like an installed Pixel Remaster game", g.display()),
        }
    }
    if a.extract_only {
        let list: Vec<_> = match &a.game {
            Some(g) => found.iter().filter(|f| &f.1 == g).cloned().collect(),
            None => found.clone(),
        };
        if list.is_empty() {
            eprintln!("No Pixel Remaster game was found. Use --game <folder of the installed game>.");
            std::process::exit(1);
        }
        for (_, g) in list {
            if let Err(e) = extract(&g, &gamedata, a.effects, None) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        if let Some((_, g)) = found.first() {
            if let Err(e) = extract::se_extras(g, &gamedata) {
                eprintln!("{e}");
            }
        }
        println!("done: {}", gamedata.display());
        return;
    }
    if let Some(p) = std::env::var_os("FF1_CHOOSER_SHOT") {
        collection::snapshot(&gamedata, Path::new(&p));
        return;
    }
    let tour = std::env::var_os("FF1_TOUR").and_then(|f| std::fs::read_to_string(f).ok());
    let story = std::env::var("FF1_STORY").ok().and_then(|v| v.parse::<u64>().ok());
    // Played by the program itself, without a window.
    let alone = a.test.is_some() || tour.is_some() || story.is_some();
    let quiet = a.shot.is_some() || alone;
    // The self-test plays without a window, so it never gets in the player's way.
    // The screen settings are shared by every game; test runs use the plain
    // 640x480 unless FF1_SIZE (0-2) asks for a wider one.
    let display_file = base.join("saves/display.json");
    let mut display: platform::Display = if quiet { None } else { std::fs::read(&display_file).ok().and_then(|b| serde_json::from_slice(&b).ok()) }.unwrap_or_default();
    if let Some(k) = std::env::var("FF1_SIZE").ok().and_then(|v| v.parse::<u8>().ok()) {
        display.size = k.min(2);
    }
    let opened = if alone { Err("self-test".to_string()) } else { platform::Platform::open(a.full, quiet, display) };
    let mut p = match opened {
        Ok(p) => p,
        Err(_) if alone => platform::Platform::headless(),
        Err(e) if quiet => {
            eprintln!("{e}; drawing off-screen");
            platform::Platform::headless()
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    p.display = display;
    if !quiet {
        let _ = std::fs::create_dir_all(base.join("saves"));
        p.display_file = Some(display_file);
    }
    // Tests play the first game unless told otherwise, and copy only that one.
    let pick = a.play.or(quiet.then_some(1));
    for (n, g) in &found {
        if pick.is_some_and(|k| k != *n) {
            continue;
        }
        let own = games::own_dir(&gamedata, *n);
        if !extract::is_ready(&own) || !extract::effects_ready(&own) {
            let fresh = !extract::is_ready(&own);
            if let Err(e) = extract(g, &gamedata, !fresh, Some(&mut p)) {
                eprintln!("{e}");
            }
        }
    }
    // The menus' faces, for copies made before they were taken.
    for (n, g) in &found {
        let own = games::own_dir(&gamedata, *n);
        if pick.is_none_or(|k| k == *n) && extract::is_ready(&own) && !extract::faces_ready(&own) {
            if let Err(e) = extract::run_faces(g, &gamedata) {
                eprintln!("{e}");
            }
        }
    }
    // The ending's staff roll, for copies made before it was taken.
    for (n, g) in &found {
        let own = games::own_dir(&gamedata, *n);
        if pick.is_none_or(|k| k == *n) && extract::is_ready(&own) && !extract::roll_ready(&own) {
            if let Err(e) = extract::run_roll(g, &gamedata) {
                eprintln!("{e}");
            }
        }
    }
    // Where monsters stand in battle, for copies made before it was taken.
    for (n, g) in &found {
        let own = games::own_dir(&gamedata, *n);
        if pick.is_none_or(|k| k == *n) && extract::is_ready(&own) && !extract::extras_ready(&own) {
            if let Err(e) = extract::run_extras(g, &gamedata) {
                eprintln!("{e}");
            }
        }
    }
    // FFVI's opera, likewise.
    for (n, g) in found.iter().filter(|f| f.0 == 6) {
        let own = games::own_dir(&gamedata, *n);
        if pick.is_none_or(|k| k == *n) && extract::is_ready(&own) && !extract::opera_ready(&own) {
            if let Err(e) = extract::run_opera(g, &gamedata) {
                eprintln!("{e}");
            }
        }
    }
    // The lettered music versions, for copies made before they were taken.
    for (n, g) in &found {
        let own = games::own_dir(&gamedata, *n);
        if pick.is_none_or(|k| k == *n) && extract::is_ready(&own) && !extract::music_ready(&own) {
            if let Err(e) = extract::run_music(g, &gamedata) {
                eprintln!("{e}");
            }
        }
    }
    // Where sounds loop and how loud they are: read once from any install.
    if !extract::se_extras_ready(&gamedata) && games::ready(&gamedata).len() > 0 {
        if let Some((_, g)) = found.first() {
            if let Err(e) = extract::se_extras(g, &gamedata) {
                eprintln!("{e}");
            }
        }
    }
    if games::ready(&gamedata).is_empty() {
        eprintln!("No Pixel Remaster game was found. Install one on Steam, or start with --game <folder of the installed game>.");
        std::process::exit(1);
    }
    let mut last = std::fs::read_to_string(base.join("saves/last_game.txt")).ok().and_then(|s| s.trim().parse().ok());
    loop {
        let ready = games::ready(&gamedata);
        let n = match pick {
            Some(n) if ready.contains(&n) => n,
            Some(n) => {
                eprintln!("{} has not been copied from an installed game", games::edition(n).name);
                std::process::exit(1);
            }
            None if ready.len() == 1 => ready[0],
            None => match collection::choose(&mut p, &gamedata, last) {
                Some(n) => n,
                None => return,
            },
        };
        last = Some(n);
        if !quiet {
            let _ = std::fs::create_dir_all(base.join("saves"));
            let _ = std::fs::write(base.join("saves/last_game.txt"), n.to_string());
        }
        let own = games::own_dir(&gamedata, n);
        games::set_roots(&own, &games::shared_dir(&gamedata));
        let d = match data::Data::load(&own, &a.lang, n) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        };
        let mut dirs = Dirs { data: own, saves: base.join("saves").join(format!("ff{n}")), music: base.join("music").join(format!("ff{n}")) };
        if n == 1 && !dirs.music.exists() {
            // The single-game version kept the player's own music straight in music/.
            dirs.music = base.join("music");
        }
        if quiet || a.at.is_some() {
            // Test runs never touch the player's own saves.
            dirs.saves = std::env::temp_dir().join(format!("ff1-test-{}", std::process::id()));
            p.unthrottled = alone;
        }
        let mut g = Game::new(d, p, dirs);
        if let Some(s) = &a.shot {
            g.driver = Some(Box::new(selftest::Shot { path: s.clone(), frames: 0 }));
        }
        g.begin = a.at;
        if let Some(t) = &tour {
            // The same tour plays the same way every time.
            g.rng = rng::Rng::new(20_261_225);
            g.driver = Some(Box::new(selftest::Tour::new(t)));
        }
        if let Some(n) = story {
            g.rng = rng::Rng::new(20_261_225);
            g.driver = Some(Box::new(robot::Robot::new(n)));
        }
        if let Some(t) = &a.test {
            g.rng = rng::Rng::new(20_261_220);
            g.driver = Some(Box::new(selftest::Test::new(t.clone())));
        }
        g.other_games = pick.is_none() && ready.len() > 1;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(&mut g)));
        if quiet {
            let _ = std::fs::remove_dir_all(&g.dirs.saves);
        }
        match r {
            // Back to the choosing screen.
            Ok(()) => {
                g.mixer().lock().unwrap().stop_music(0.3);
                p = g.into_platform();
            }
            Err(e) => {
                if e.downcast_ref::<Stop>().is_none() {
                    let why = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                    eprintln!("stopped: {why}");
                    std::process::exit(1);
                }
                return;
            }
        }
    }
}

/// Plays one game until the player goes back to choose another.
fn play(g: &mut Game) {
    loop {
        if let Some((map, point)) = g.begin.take() {
            let flow = g.begin_at(map, point);
            g.play_on(flow);
            continue;
        }
        let first = g.title();
        let flow = match first {
            Start::OtherGame => return,
            Start::New(party) => {
                g.s = State::new(&g.d, party);
                g.new_game()
            }
            Start::Load(s) => {
                g.s = s;
                g.resume()
            }
        };
        g.play_on(flow);
    }
}

impl Game {
    /// Plays until the title is asked for.
    fn play_on(&mut self, mut flow: Flow) {
        loop {
            match flow {
                Flow::Title if std::mem::take(&mut self.lost) => flow = self.after_defeat(),
                Flow::Title => break,
                Flow::Reload => flow = self.resume(),
                Flow::Go => flow = self.field_loop(),
            }
        }
        self.mixer().lock().unwrap().stop_music(0.5);
    }
    /// A new game that starts anywhere (`--at MAP:POINT`), for tests: the game's
    /// first party under its own names, and no opening scene.
    fn begin_at(&mut self, map: i32, point: i32) -> Flow {
        let mut who = self.d.init_list("INIT_PARTY_");
        if who.is_empty() {
            who = (1..=4).collect();
        }
        let name = |c: i32| Some(rules::Char::default_name(&self.d, c)).filter(|n| !n.is_empty() && n != "None" && !n.starts_with("MSG_")).unwrap_or_else(|| format!("Hero{c}"));
        let party = who.into_iter().map(|c| rules::Char::from_status(&self.d, c, &name(c))).collect();
        self.s = State::new(&self.d, party);
        self.s.gil = self.d.init("INIT_GIL").0;
        for (c, n) in self.d.init_items() {
            self.s.give(c, n);
        }
        self.arrive(map, point)
    }
    fn new_game(&mut self) -> Flow {
        self.mixer().lock().unwrap().stop_music(0.6);
        // Where the story begins and the event that opens it, from the game's own table.
        let (map, script) = self.d.init("INT_START_MAP_ID");
        let map = map.max(1);
        let point = self.d.init("INT_MAP_POINTIN").0;
        let gil = self.d.init("INIT_GIL").0;
        self.s.gil = gil;
        for (c, n) in self.d.init_items() {
            self.s.give(c, n);
        }
        let name = self.d.s("script", script, "script_name").to_string();
        let name = if name.is_empty() { "sc_e_0001".to_string() } else { name };
        self.f.fade = (0xff000000, 1.0);
        self.enter_map(map, point);
        // The story starts at once: no map name over its first scene.
        self.f.title = None;
        self.f.fade = (0xff000000, 1.0);
        self.f.fade_to = (1.0, 1.0);
        self.run_script(&name, map)
    }
    fn resume(&mut self) -> Flow {
        let at = self.s.at;
        let m = std::rc::Rc::new(map::Map::load(&self.d, at.map).unwrap_or_else(|e| panic!("{e}")));
        self.f.fade = (0xff000000, 1.0);
        // The map's own script says which sets of people stand here.
        self.s.events.clear();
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
