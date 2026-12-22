//! Pulls the needed files out of an installed copy of the game into `gamedata/`.
use crate::extract_fx as fxs;
use crate::unity::{self, Bundle, Image};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const FORMAT: &str = "5";

pub fn find_game() -> Option<PathBuf> {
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
    roots.into_iter().map(|r| r.join("FINAL FANTASY PR")).find(|p| bundle_dir(p).is_some())
}

fn bundle_dir(game: &Path) -> Option<PathBuf> {
    for p in [
        game.join("FINAL FANTASY_Data/StreamingAssets/aa/StandaloneWindows64"),
        game.join("StreamingAssets/aa/StandaloneWindows64"),
        game.to_path_buf(),
    ] {
        if let Ok(mut d) = std::fs::read_dir(&p) {
            if d.any(|e| e.is_ok_and(|e| e.file_name().to_string_lossy().starts_with("master_assets_all"))) {
                return Some(p);
            }
        }
    }
    None
}

pub fn is_ready(out: &Path) -> bool {
    std::fs::read_to_string(out.join("format.txt")).is_ok_and(|s| s.trim() == FORMAT)
}

pub fn write_png(path: &Path, im: &Image) -> Result<(), String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let f = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), im.w as u32, im.h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().and_then(|mut w| w.write_image_data(&im.px)).map_err(|e| e.to_string())
}

struct Ex<'a> {
    dir: &'a Path,
    out: &'a Path,
    names: HashMap<String, PathBuf>,
    credits: BTreeMap<String, Vec<String>>,
    warn: Vec<String>,
}

impl Ex<'_> {
    fn open(&self, n: &str) -> Result<Bundle, String> {
        let f = self.names.get(&n.to_lowercase()).ok_or_else(|| format!("{n}: not in this copy of the game"))?;
        Bundle::open(&self.dir.join(f))
    }
    fn save(&mut self, rel: &str, d: &[u8]) -> Result<(), String> {
        let p = self.out.join(rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, d).map_err(|e| format!("{}: {e}", p.display()))
    }
    fn credit_list(&self) -> String {
        let mut c = String::new();
        for (b, l) in &self.credits {
            c += &format!("\n- `{b}`\n");
            for f in l {
                c += &format!("  - {f}\n");
            }
        }
        c
    }
    fn credit(&mut self, bundle: &str, what: &str) {
        let f = self.names.get(&bundle.to_lowercase()).map(|p| p.display().to_string()).unwrap_or_default();
        self.credits.entry(f).or_default().push(what.to_string());
    }
    /// Every text file of a bundle whose path passes the filter; `to` maps path -> output.
    fn texts(&mut self, bundle: &str, to: &dyn Fn(&str) -> Option<String>) -> Result<usize, String> {
        let b = self.open(bundle)?;
        let mut n = 0;
        for (p, id) in &b.container {
            let Some(o) = b.get(*id).filter(|o| o.class == unity::TEXT) else { continue };
            if let Some(t) = to(p) {
                let (_, d) = b.text(o)?;
                self.save(&t, d)?;
                self.credit(bundle, p);
                n += 1;
            }
        }
        Ok(n)
    }
    fn textures(&mut self, bundle: &str, to: &dyn Fn(&str, &str) -> Option<String>) -> Result<usize, String> {
        let b = self.open(bundle)?;
        let mut n = 0;
        let mut seen = HashSet::new();
        for (p, id) in &b.container {
            let Some(o) = b.get(*id).filter(|o| o.class == unity::TEXTURE) else { continue };
            if !seen.insert(*id) {
                continue;
            }
            if let Some(t) = to(p, &b.texture_name(o)?) {
                write_png(&self.out.join(t), &b.texture(o)?)?;
                self.credit(bundle, p);
                n += 1;
            }
        }
        Ok(n)
    }
    /// Sprites packed side by side in one strip, with an index of names.
    fn strip(&mut self, bundle: &str, rel: &str) -> Result<(), String> {
        let b = self.open(bundle)?;
        let mut sp = b.sprites()?;
        sp.sort_by(|a, b| a.name.cmp(&b.name));
        sp.dedup_by(|a, b| a.name == b.name);
        let mut cache = HashMap::new();
        let ims: Vec<(String, Image)> = sp.iter().map(|s| Ok((s.name.clone(), b.sprite_image(s, &mut cache)?))).collect::<Result<_, String>>()?;
        let (w, h) = (ims.iter().map(|i| i.1.w).sum::<usize>().max(1), ims.iter().map(|i| i.1.h).max().unwrap_or(1));
        let mut sheet = Image { w, h, px: vec![0; w * h * 4] };
        let (mut x, mut idx) = (0, String::new());
        for (n, im) in &ims {
            for y in 0..im.h {
                let (a, b) = ((y * w + x) * 4, y * im.w * 4);
                sheet.px[a..a + im.w * 4].copy_from_slice(&im.px[b..b + im.w * 4]);
            }
            idx += &format!("{n}\t{x}\t{}\t{}\n", im.w, im.h);
            x += im.w;
        }
        write_png(&self.out.join(format!("{rel}.png")), &sheet)?;
        self.save(&format!("{rel}.txt"), idx.as_bytes())?;
        self.credit(bundle, &format!("{} pictures ({})", ims.len(), rel.rsplit('/').next().unwrap()));
        Ok(())
    }
}

fn base(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

pub fn csv(s: &str) -> Vec<HashMap<String, String>> {
    let mut l = s.trim_start_matches('\u{feff}').lines();
    let h: Vec<&str> = l.next().unwrap_or("").split(',').collect();
    l.filter(|x| !x.is_empty()).map(|r| h.iter().zip(r.split(',')).map(|(a, b)| (a.to_string(), b.to_string())).collect()).collect()
}

fn bundle_names(dir: &Path) -> Result<HashMap<String, PathBuf>, String> {
    let mut names = HashMap::new();
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let f = e.file_name().to_string_lossy().into_owned();
        if let Some(k) = f.find("_assets_all") {
            names.insert(f[..k].to_lowercase(), PathBuf::from(&f));
        }
    }
    Ok(names)
}

/// Whether the battle effects have been copied. They came later than the rest,
/// so an older copy of the files gets just these added.
pub fn effects_ready(out: &Path) -> bool {
    std::fs::read_to_string(out.join("effect/format.txt")).is_ok_and(|s| s.trim() == fxs::FORMAT)
}

pub fn run_effects(game: &Path, out: &Path, progress: &mut dyn FnMut(f32, &str)) -> Result<(), String> {
    let dir = bundle_dir(game).ok_or_else(|| format!("{} doesn't look like the installed game", game.display()))?;
    let names = bundle_names(&dir)?;
    let mut x = Ex { dir: &dir, out, names, credits: BTreeMap::new(), warn: vec![] };
    effects(&mut x, progress)?;
    // The list of files used keeps its other entries.
    let old = std::fs::read_to_string(out.join("credits.txt")).unwrap_or_default();
    let mark = "\n- `";
    let mut all: BTreeMap<String, String> = BTreeMap::new();
    for l in old.split(mark).skip(1).chain(x.credit_list().split(mark).skip(1)) {
        all.insert(l.split('`').next().unwrap_or("").to_string(), l.to_string());
    }
    let c: String = all.values().map(|l| format!("{mark}{l}")).collect();
    x.save("credits.txt", c.as_bytes())
}

/// Every battle and map effect with the pictures and shapes it uses, and the
/// pictures the water in towns and caves is made of.
fn effects(x: &mut Ex, progress: &mut dyn FnMut(f32, &str)) -> Result<(), String> {
    let what = "Copying battle, water and map effects";
    progress(0.0, what);
    // Only the pictures and shapes that something uses are kept.
    let _ = std::fs::remove_dir_all(x.out.join("effect"));
    let table = |n: &str| std::fs::read_to_string(x.out.join("master").join(n)).map(|s| csv(&s)).unwrap_or_default();
    let mut list: Vec<(String, &str)> = table("battle_effect_asset.csv").iter().map(|r| (r["asset_name"].to_lowercase(), "battle effect")).collect();
    let mut seen: HashSet<String> = list.iter().map(|l| l.0.clone()).collect();
    for r in table("mapobject.csv") {
        let n = r["asset_name"].to_lowercase();
        if n.starts_with("ef_") && seen.insert(n.clone()) {
            list.push((n, "map effect"));
        }
    }
    let art = x.open("effects_textures")?;
    let mut pics = fxs::pictures(&art)?;
    let mut shapes = BTreeMap::new();
    let mut bad = vec![];
    for (i, (n, kind)) in list.iter().enumerate() {
        progress(0.5 * i as f32 / list.len() as f32, what);
        match x.open(n).and_then(|b| fxs::effect(&b, &mut pics, &mut shapes)) {
            Ok(t) => {
                x.save(&format!("effect/{n}.json"), t.as_bytes())?;
                x.credit(n, kind);
            }
            Err(e) => bad.push(format!("effect {n}: {e}")),
        }
    }
    let mut modes = String::new();
    // How the field gives way to a fight; these carry pictures of their own.
    for n in ["encount_screenscale", "encount_dungeon", "encount_bossec"] {
        let mut one = |x: &mut Ex| -> Result<(), String> {
            let b = x.open(n)?;
            let own = fxs::pictures(&b)?.names;
            pics.names.extend(own.iter().map(|(id, k)| (*id, format!("{n}_{k}"))));
            let t = fxs::effect(&b, &mut pics, &mut shapes)?;
            x.save(&format!("effect/{n}.json"), t.as_bytes())?;
            x.credit(n, "opening of a fight");
            for (id, k) in own {
                let k = format!("{n}_{k}");
                if let Some(o) = b.get(id).filter(|_| pics.used.contains_key(&k)) {
                    write_png(&x.out.join(format!("effect/{k}.png")), &b.texture(o)?)?;
                    modes += &format!("{k},{}\n", fxs::picture_mode(&b, o)?);
                    x.credit(n, &k);
                }
            }
            Ok(())
        };
        if let Err(e) = one(x) {
            bad.push(format!("opening {n}: {e}"));
        }
    }
    let count = pics.used.len() as f32;
    for (i, (n, id)) in pics.used.iter().enumerate() {
        progress(0.5 + 0.48 * i as f32 / count, what);
        let Some(o) = art.get(*id) else { continue };
        match art.texture(o) {
            Ok(im) => {
                write_png(&x.out.join(format!("effect/{n}.png")), &im)?;
                modes += &format!("{n},{}\n", fxs::picture_mode(&art, o)?);
                x.credit("effects_textures", n);
            }
            Err(e) => bad.push(format!("effect picture {n}: {e}")),
        }
    }
    x.save("effect/pictures.csv", modes.as_bytes())?;
    let solid = x.open("effects_meshes")?;
    let mut all = serde_json::Map::new();
    for (n, id) in shapes.iter().filter(|s| !s.0.starts_with("std")) {
        match fxs::shape(&solid, *id) {
            Ok(v) => {
                all.insert(n.clone(), v);
            }
            Err(e) => bad.push(format!("effect shape {n}: {e}")),
        }
    }
    x.credit("effects_meshes", &format!("{} shapes used by the effects", all.len()));
    x.save("effect/shapes.json", Value::Object(all).to_string().as_bytes())?;
    for n in ["water_fluctuation_noise", "water_normal_small", "water_normal_large", "water_condensing_pattern"] {
        let to = |p: &str, _: &str| base(p).to_lowercase().starts_with(n).then(|| format!("effect/{n}.png"));
        if let Err(e) = x.textures("map_common", &to) {
            bad.push(format!("{n}: {e}"));
        }
    }
    // The paper, the frame and the signs of the small map.
    let sheet = |p: &str, _: &str| {
        let b = base(p).to_lowercase();
        ["minimapframe", "minimapmask01", "minimapmask02"].iter().any(|k| b.contains(k)).then(|| format!("effect/{b}"))
    };
    for b in ["map_ui", "common_expand_minimap"] {
        if let Err(e) = x.textures(b, &sheet) {
            bad.push(format!("{b}: {e}"));
        }
    }
    let signs = |x: &mut Ex| -> Result<(), String> {
        let b = x.open("map_ui")?;
        let mut cache = HashMap::new();
        for s in b.sprites()?.iter().filter(|s| s.name.contains("MiniMapIcon") || s.name == "UI_Common_WorldMapIcon01") {
            write_png(&x.out.join(format!("effect/{}.png", s.name.to_lowercase())), &b.sprite_image(s, &mut cache)?)?;
            x.credit("map_ui", &s.name);
        }
        Ok(())
    };
    if let Err(e) = signs(x) {
        bad.push(format!("map signs: {e}"));
    }
    // The battle's own digits for damage and the "HIT"/"HITS" words beside a
    // count of blows (white set, as the anim logs show: _2).
    let digits = |x: &mut Ex| -> Result<(), String> {
        for (bundle, keep) in [("view_damage", "Battle_Common_DamageNumber_"), ("hit_sprite", "Battle_Common_DamageNumber_HIT")] {
            let b = x.open(bundle)?;
            let mut cache = HashMap::new();
            for s in b.sprites()?.iter().filter(|s| s.name.starts_with(keep)) {
                let n = s.name.to_lowercase();
                if bundle == "hit_sprite" && !n.ends_with("_2") {
                    continue;
                }
                write_png(&x.out.join(format!("effect/{n}.png")), &b.sprite_image(s, &mut cache)?)?;
                x.credit(bundle, &s.name);
            }
        }
        Ok(())
    };
    if let Err(e) = digits(x) {
        bad.push(format!("damage digits: {e}"));
    }
    x.save("effect/skipped.txt", bad.join("\n").as_bytes())?;
    x.warn.extend(bad);
    x.save("effect/format.txt", fxs::FORMAT.as_bytes())
}

pub fn run(game: &Path, out: &Path, progress: &mut dyn FnMut(f32, &str)) -> Result<(), String> {
    let dir = bundle_dir(game).ok_or_else(|| format!("{} doesn't look like the installed game", game.display()))?;
    let names = bundle_names(&dir)?;
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let _ = std::fs::remove_file(out.join("format.txt"));
    let mut x = Ex { dir: &dir, out, names, credits: BTreeMap::new(), warn: vec![] };

    progress(0.0, "Reading tables and text");
    x.texts("master", &|p| p.ends_with(".csv").then(|| format!("master/{}", base(p).to_lowercase())))?;
    x.texts("message", &|p| p.ends_with(".txt").then(|| format!("message/{}", base(p).to_lowercase())))?;
    let ai = x.names.keys().filter(|k| k.contains("monster_ai") || k.contains("battle_script")).cloned().collect::<Vec<_>>();
    for b in ai {
        x.texts(&b, &|p| p.ends_with(".json").then(|| format!("ai/{}", base(p).to_lowercase())))?;
    }
    let tab = |n: &str| std::fs::read_to_string(out.join("master").join(format!("{n}.csv"))).map(|s| csv(&s)).unwrap_or_default();

    // maps
    let maps: Vec<String> = x.names.keys().filter(|k| k.strip_prefix("map_").is_some_and(|r| r.len() == 5 && r.bytes().all(|c| c.is_ascii_digit()))).cloned().collect();
    let total = maps.len() as f32;
    for (i, m) in maps.iter().enumerate() {
        progress(0.04 + 0.3 * i as f32 / total, "Copying maps and story events");
        let to = |p: &str| {
            let i = p.find("/Res/Map/")?;
            p.ends_with(".json").then(|| format!("map/{}", &p[i + 9..]).to_lowercase())
        };
        x.texts(m, &to)?;
        x.textures(m, &|p, _| p.find("/Res/Map/").map(|i| format!("map/{}", p[i + 9..].to_lowercase())))?;
    }
    x.texts("map_script", &|p| p.ends_with(".json").then(|| format!("map/map_script/{}", base(p).to_lowercase())))?;
    let far: Vec<String> = x.names.keys().filter(|k| k.starts_with("map_far") || k.starts_with("map_near")).cloned().collect();
    for b in far {
        if let Err(e) = x.textures(&b, &|p, _| Some(format!("map/far/{}", base(p).to_lowercase()))) {
            x.warn.push(e);
        }
    }

    // characters, monsters, weapons, backdrops
    let sets: Vec<String> = {
        let mut v: Vec<String> = x.names.keys().filter(|k| k.starts_with("mo_ff") || k.starts_with("bc_ff1") || k.starts_with("wp_ff1")).cloned().collect();
        v.sort();
        v
    };
    let total = sets.len() as f32;
    for (i, b) in sets.iter().enumerate() {
        progress(0.34 + 0.2 * i as f32 / total, "Copying characters and weapons");
        x.strip(b, &format!("sprite/{b}"))?;
        if b.starts_with("mo_") {
            x.texts(b, &|p| p.ends_with("anim_info.json").then(|| format!("sprite/{b}.json")))?;
        }
    }
    let mons: Vec<String> = x.names.keys().filter(|k| k.starts_with("mn_ff1") || k.starts_with("bg_ff1")).cloned().collect();
    let total = mons.len() as f32;
    for (i, b) in mons.iter().enumerate() {
        progress(0.54 + 0.2 * i as f32 / total, "Copying monsters and backdrops");
        x.textures(b, &|_, n| Some(format!("monster/{}.png", n.to_lowercase())))?;
    }

    progress(0.74, "Copying menu pictures");
    x.textures("common", &|p, _| {
        let b = base(p);
        (b.starts_with("UI_Common") || b.starts_with("UI_FF1") || b.contains("_en") || b.starts_with("Field_")).then(|| format!("ui/{}", b.to_lowercase()))
    })?;
    x.textures("common_title", &|p, _| Some(format!("ui/{}", base(p).to_lowercase())))?;
    x.textures("chara_field", &|p, _| Some(format!("ui/{}", base(p).to_lowercase())))?;
    x.textures("battle", &|p, _| Some(format!("ui/{}", base(p).to_lowercase())))?;
    x.textures("key_menu", &|p, _| base(p).starts_with("cursor").then(|| format!("ui/{}", base(p).to_lowercase())))?;
    x.strip("ui_icons", "ui/icons")?;

    // sound effects
    let mut by: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for r in tab("se_asset") {
        by.entry(r["se_name"].clone()).or_default().push((r["id"].clone(), r["asset_name"].to_lowercase()));
    }
    let total = by.values().map(|v| v.len()).sum::<usize>().max(1) as f32;
    let mut done = 0;
    for (bundle, list) in by {
        let b = match x.open(&bundle) {
            Ok(b) => b,
            Err(e) => {
                x.warn.push(e);
                continue;
            }
        };
        for (id, name) in list {
            progress(0.78 + 0.12 * done as f32 / total, "Converting sound effects");
            done += 1;
            let Some((p, o)) = b.container.iter().find(|(p, _)| base(p).to_lowercase().starts_with(&name)) else {
                x.warn.push(format!("sound {name} isn't in this copy"));
                continue;
            };
            let Some(o) = b.get(*o) else { continue };
            let (_, d) = b.text(o)?;
            // The banks scramble their streams like the music's; read them the
            // same way, and fall back to a plain stream for any other kind.
            let pcm = match crate::sead::materials(d).ok().and_then(|m| m.into_iter().next()) {
                Some(m) => crate::hca::decode(&m.hca),
                None => crate::hca::find_stream(d).ok_or("no sound inside".to_string()).and_then(crate::hca::decode),
            };
            match pcm {
                Ok(pcm) => {
                    let w = wav_bytes(&pcm);
                    x.save(&format!("se/{id}.wav"), &w)?;
                    x.credit(&bundle, p);
                }
                Err(e) => x.warn.push(format!("{name}: {e}")),
            }
        }
    }

    // music: the SEAD banks are unscrambled and kept as HCA streams, decoded while playing
    let mut loops = String::from("track,loop_start,loop_end\n");
    let rows = tab("bgm_asset");
    match x.open("ff1_bgm") {
        Ok(b) => {
            let total = rows.len().max(1) as f32;
            let mut seen = HashSet::new();
            for (i, r) in rows.iter().enumerate() {
                progress(0.9 + 0.1 * i as f32 / total, "Copying music");
                let name = r["asset_name"].to_lowercase();
                let track = crate::data::track_of(&name);
                if track == 0 || !seen.insert(track) {
                    continue;
                }
                // SWAV_BGM_FF1_07.mab is stored as SWAV_BGM_FF1_07.win.mab.bytes
                let stem = name.trim_end_matches(".mab");
                let Some((p, o)) = b.container.iter().find(|(p, _)| {
                    let n = base(p).to_lowercase();
                    n.strip_prefix(stem).is_some_and(|t| t.starts_with('.') && t.contains(".mab"))
                }) else {
                    x.warn.push(format!("music {name} isn't in this copy"));
                    continue;
                };
                let Some(o) = b.get(*o) else { continue };
                let (_, d) = b.text(o)?;
                match crate::sead::materials(d) {
                    Ok(m) if !m.is_empty() => {
                        let m = &m[0];
                        if let Err(e) = crate::hca::Decoder::new(&m.hca) {
                            x.warn.push(format!("{name}: {e}"));
                            continue;
                        }
                        x.save(&format!("bgm/{track:02}.hca"), &m.hca)?;
                        loops += &format!("{track},{},{}\n", m.loop_start, m.loop_end);
                        x.credit("ff1_bgm", p);
                    }
                    Ok(_) => x.warn.push(format!("{name}: no music stream inside")),
                    Err(e) => x.warn.push(format!("{name}: {e}")),
                }
            }
        }
        Err(e) => x.warn.push(e),
    }
    x.save("bgm/loops.csv", loops.as_bytes())?;

    effects(&mut x, &mut |f, w| progress(0.97 + 0.03 * f, w))?;
    let c = x.credit_list();
    x.save("credits.txt", c.as_bytes())?;
    let w = x.warn.join("\n");
    x.save("skipped.txt", w.as_bytes())?;
    x.save("format.txt", FORMAT.as_bytes())?;
    progress(1.0, "Done");
    let _ = Value::Null;
    Ok(())
}

pub fn wav_bytes(p: &crate::hca::Pcm) -> Vec<u8> {
    let data: Vec<u8> = p.s.iter().flat_map(|v| ((v * 32767.0).clamp(-32768.0, 32767.0) as i16).to_le_bytes()).collect();
    let mut o = Vec::with_capacity(44 + data.len());
    o.extend(b"RIFF");
    o.extend((36 + data.len() as u32).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend((p.ch as u16).to_le_bytes());
    o.extend(p.rate.to_le_bytes());
    o.extend((p.rate * p.ch as u32 * 2).to_le_bytes());
    o.extend((p.ch as u16 * 2).to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend((data.len() as u32).to_le_bytes());
    o.extend(data);
    o
}

