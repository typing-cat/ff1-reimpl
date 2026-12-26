//! Which way the story robot goes on: from the maps' doors and scenes, how far
//! each map is from one that holds a scene setting one of the next story
//! flags. For tests only; the game itself never asks.
use crate::data::Data;
use crate::map::{read_objs, Map};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub struct Compass {
    /// Map -> the maps its doors and scenes lead to, and back.
    back: HashMap<i32, HashSet<i32>>,
    /// Story flag -> the maps with someone or something that sets it.
    holds: HashMap<i32, HashSet<i32>>,
    /// Map and scene -> the story flags it leads to, through whatever scenes.
    sets: HashMap<(i32, String), HashSet<i32>>,
    /// For the highest flag set: how far each map is.
    now: (i32, HashMap<i32, i32>),
}
/// What a scene names: story flags it sets, maps it goes to, further scenes.
#[derive(Default)]
struct Scene {
    flags: Vec<i32>,
    maps: Vec<i32>,
    next: Vec<String>,
}
/// The story's flags in one row: the first set, then the second.
pub fn story_flag(set: &str, n: i32) -> Option<i32> {
    match set {
        "ScenarioFlag1" => Some(n),
        "ScenarioFlag2" => Some(256 + n),
        _ => None,
    }
}
fn read(p: &PathBuf) -> Scene {
    let mut s = Scene::default();
    let v: serde_json::Value = std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    for m in v["Mnemonics"].as_array().into_iter().flatten() {
        let (o, name) = (&m["operands"], m["mnemonic"].as_str().unwrap_or(""));
        let first = o["iValues"][0].as_f64().unwrap_or(0.0) as i32;
        match name {
            "SetFlag" => s.flags.extend(story_flag(o["sValues"][0].as_str().unwrap_or(""), first)),
            "ChangeMap" if first > 0 => s.maps.push(first),
            _ => {}
        }
        s.next.extend(o["sValues"].as_array().into_iter().flatten().filter_map(|w| w.as_str()).map(|w| w.trim().to_lowercase()).filter(|w| w.starts_with("sc_")));
    }
    s
}
/// Whether a scene goes on only with a party of three (someone joins them there).
pub fn wants_three(d: &Data, map: i32, scene: &str) -> bool {
    let p = Map::folder(d, map).join(format!("{}.json", scene.to_lowercase()));
    let v: serde_json::Value = std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    v["Mnemonics"].as_array().into_iter().flatten().any(|m| m["mnemonic"] == "BranchByNumOfMember" && m["operands"]["iValues"][1].as_f64() == Some(3.0))
}
impl Compass {
    pub fn new(d: &Data) -> Compass {
        let mut files: HashMap<String, PathBuf> = HashMap::new();
        for a in std::fs::read_dir(d.root.join("map")).into_iter().flatten().flatten() {
            for b in std::fs::read_dir(a.path()).into_iter().flatten().flatten() {
                for f in std::fs::read_dir(b.path()).into_iter().flatten().flatten() {
                    let n = f.file_name().to_string_lossy().to_lowercase();
                    if let Some(n) = n.strip_suffix(".json").filter(|n| n.starts_with("sc_")) {
                        files.entry(n.to_string()).or_insert_with(|| f.path());
                    }
                }
            }
        }
        let mut scenes: HashMap<PathBuf, Scene> = HashMap::new();
        let mut c = Compass { back: HashMap::new(), holds: HashMap::new(), sets: HashMap::new(), now: (-1, HashMap::new()) };
        for &map in &d.t("map").ids {
            let mut todo: Vec<String> = Vec::new();
            for f in std::fs::read_dir(Map::folder(d, map)).into_iter().flatten().flatten() {
                let n = f.file_name().to_string_lossy().to_lowercase();
                if !(n.starts_with("ev_") || n.starts_with("entity")) || !n.ends_with(".json") {
                    continue;
                }
                for o in read_objs(&f.path()) {
                    if o.kind() == 3 {
                        c.back.entry(o.i("map_id")).or_default().insert(map);
                    } else if o.i("script_id") > 0 {
                        todo.push(d.s("script", o.i("script_id"), "script_name").to_lowercase());
                    }
                }
            }
            todo.sort();
            todo.dedup();
            for root in todo {
            let mut done: HashSet<String> = HashSet::new();
            let mut todo = vec![root.clone()];
            while let Some(n) = todo.pop() {
                if !done.insert(n.clone()) {
                    continue;
                }
                // (several maps have a scene of the same name: its own first)
                let own = Map::folder(d, map).join(format!("{n}.json"));
                let Some(p) = own.is_file().then_some(&own).or(files.get(&n)) else { continue };
                let s = scenes.entry(p.clone()).or_insert_with(|| read(p));
                for f in &s.flags {
                    c.holds.entry(*f).or_default().insert(map);
                    c.sets.entry((map, root.clone())).or_default().insert(*f);
                }
                for m in &s.maps {
                    c.back.entry(*m).or_default().insert(map);
                }
                todo.extend(s.next.iter().cloned());
            }
            }
        }
        c
    }
    /// The story flags a scene started on a map leads to.
    pub fn sets(&self, map: i32, scene: &str) -> impl Iterator<Item = i32> + '_ {
        self.sets.get(&(map, scene.to_lowercase())).into_iter().flatten().copied()
    }
    /// How far a map is from where the story goes on, `None` if no way is known.
    pub fn far(&mut self, top: i32, map: i32) -> Option<i32> {
        if self.now.0 != top {
            let mut far: HashMap<i32, i32> = HashMap::new();
            // The flag after next counts as a little further away.
            let mut edge: Vec<(i32, i32)> = (1..=6).flat_map(|k| self.holds.get(&(top + k)).into_iter().flatten().map(move |m| (*m, k - 1))).collect();
            edge.sort_by_key(|e| e.1);
            let mut queue: std::collections::BTreeSet<(i32, i32)> = edge.into_iter().map(|(m, n)| (n, m)).collect();
            while let Some((n, m)) = queue.pop_first() {
                if far.contains_key(&m) {
                    continue;
                }
                far.insert(m, n);
                for &b in self.back.get(&m).into_iter().flatten() {
                    if !far.contains_key(&b) {
                        queue.insert((n + 2, b));
                    }
                }
            }
            self.now = (top, far);
        }
        self.now.1.get(&map).copied()
    }
}
