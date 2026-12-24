//! The six Pixel Remaster games this program can play, and where to find them.
//!
//! All six run on one engine, so one program plays them all. Each game's own
//! tables, maps, menus and music go in `gamedata/ffN/`. Things the games share
//! (sound effects, characters, monsters, effect pictures) go once in
//! `gamedata/shared/`, so nothing is stored twice.
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edition {
    /// 1 to 6.
    pub n: u8,
    /// The install folder under `steamapps/common`.
    pub folder: &'static str,
    /// The Unity data folder inside it.
    pub data: &'static str,
    pub name: &'static str,
    /// The Roman numeral shown on the choosing screen.
    pub numeral: &'static str,
}

pub const ALL: [Edition; 6] = [
    Edition { n: 1, folder: "FINAL FANTASY PR", data: "FINAL FANTASY_Data", name: "FINAL FANTASY", numeral: "I" },
    Edition { n: 2, folder: "FINAL FANTASY II PR", data: "FINAL FANTASY II_Data", name: "FINAL FANTASY II", numeral: "II" },
    Edition { n: 3, folder: "FINAL FANTASY III PR", data: "FINAL FANTASY III_Data", name: "FINAL FANTASY III", numeral: "III" },
    Edition { n: 4, folder: "FINAL FANTASY IV PR", data: "FINAL FANTASY IV_Data", name: "FINAL FANTASY IV", numeral: "IV" },
    Edition { n: 5, folder: "FINAL FANTASY V PR", data: "FINAL FANTASY V_Data", name: "FINAL FANTASY V", numeral: "V" },
    Edition { n: 6, folder: "FINAL FANTASY VI PR", data: "FINAL FANTASY VI_Data", name: "FINAL FANTASY VI", numeral: "VI" },
];

pub fn edition(n: u8) -> Edition {
    ALL[(n.clamp(1, 6) - 1) as usize]
}

/// The usual places Steam keeps games.
pub fn steam_roots() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut roots: Vec<PathBuf> = [
        ".steam/root/steamapps/common",
        ".steam/steam/steamapps/common",
        ".local/share/Steam/steamapps/common",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common",
    ]
    .iter()
    .map(|p| Path::new(&home).join(p))
    .collect();
    roots.push("C:/Program Files (x86)/Steam/steamapps/common".into());
    roots.push("C:/Program Files/Steam/steamapps/common".into());
    // Libraries on other drives, as Steam lists them.
    let mut more = vec![];
    for r in &roots {
        let Some(apps) = r.parent() else { continue };
        let Ok(vdf) = std::fs::read_to_string(apps.join("libraryfolders.vdf")) else { continue };
        for line in vdf.lines() {
            let mut parts = line.split('"').filter(|p| !p.trim().is_empty());
            if parts.next() == Some("path") {
                if let Some(p) = parts.next() {
                    more.push(Path::new(&p.replace("\\\\", "/")).join("steamapps/common"));
                }
            }
        }
    }
    for m in more {
        if !roots.contains(&m) {
            roots.push(m);
        }
    }
    roots
}

/// The folder of bundles inside an install (or the folder itself if it holds them).
pub fn bundle_dir(game: &Path) -> Option<PathBuf> {
    let mut tries: Vec<PathBuf> = ALL.iter().map(|e| game.join(e.data).join("StreamingAssets/aa/StandaloneWindows64")).collect();
    tries.push(game.join("StreamingAssets/aa/StandaloneWindows64"));
    tries.push(game.to_path_buf());
    tries.into_iter().find(|p| {
        std::fs::read_dir(p).is_ok_and(|mut d| d.any(|e| e.is_ok_and(|e| e.file_name().to_string_lossy().starts_with("master_assets_all"))))
    })
}

/// Which game an install is: from its folder names, else from its music bundle.
pub fn which(game: &Path) -> Option<u8> {
    for e in ALL.iter().rev() {
        if game.join(e.data).is_dir() {
            return Some(e.n);
        }
    }
    let dir = bundle_dir(game)?;
    let names: Vec<String> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect();
    // Every game carries all six sound banks, but only its own music.
    (1..=6).find(|n| names.iter().any(|f| f.starts_with(&format!("ff{n}_bgm_assets_all"))))
}

/// Every installed game found in the usual Steam folders, in order.
pub fn installed() -> Vec<(u8, PathBuf)> {
    let roots = steam_roots();
    ALL.iter().filter_map(|e| roots.iter().map(|r| r.join(e.folder)).find(|p| bundle_dir(p).is_some()).map(|p| (e.n, p))).collect()
}

/// Where a game's own extracted files go.
pub fn own_dir(gamedata: &Path, n: u8) -> PathBuf {
    gamedata.join(format!("ff{n}"))
}
pub fn shared_dir(gamedata: &Path) -> PathBuf {
    gamedata.join("shared")
}

static ROOTS: std::sync::RwLock<Option<(PathBuf, PathBuf)>> = std::sync::RwLock::new(None);

/// Tells file loading which game is running: its own folder and the shared one.
pub fn set_roots(own: &Path, shared: &Path) {
    *ROOTS.write().unwrap() = Some((own.to_path_buf(), shared.to_path_buf()));
}

/// A file of the running game: its own copy if it has one, else the shared copy.
pub fn resolve(p: &Path) -> PathBuf {
    if p.exists() {
        return p.to_path_buf();
    }
    if let Some((own, shared)) = ROOTS.read().unwrap().as_ref() {
        if let Ok(rel) = p.strip_prefix(own) {
            return shared.join(rel);
        }
    }
    p.to_path_buf()
}

/// The games whose files have been extracted and are ready to play.
pub fn ready(gamedata: &Path) -> Vec<u8> {
    (1..=6).filter(|&n| crate::extract::is_ready(&own_dir(gamedata, n))).collect()
}
