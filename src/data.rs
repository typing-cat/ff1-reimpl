//! The original tables and texts, read from the extracted `gamedata/` folder.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Table {
    cols: HashMap<String, usize>,
    rows: HashMap<i32, usize>,
    pub ids: Vec<i32>,
    num: Vec<Vec<i32>>,
    txt: Vec<Vec<String>>,
}

impl Table {
    pub fn parse(s: &str) -> Table {
        let mut t = Table::default();
        let mut lines = s.trim_start_matches('\u{feff}').lines();
        for (i, c) in lines.next().unwrap_or("").split(',').enumerate() {
            t.cols.entry(c.trim().to_string()).or_insert(i);
        }
        for l in lines.filter(|l| !l.trim().is_empty()) {
            let cells: Vec<String> = l.split(',').map(|c| c.trim().to_string()).collect();
            let id = cells[0].parse().unwrap_or(0);
            t.rows.insert(id, t.ids.len());
            t.ids.push(id);
            t.num.push(cells.iter().map(|c| c.parse().unwrap_or(0)).collect());
            t.txt.push(cells);
        }
        t
    }
    pub fn has(&self, id: i32) -> bool {
        self.rows.contains_key(&id)
    }
    pub fn i(&self, id: i32, col: &str) -> i32 {
        match (self.rows.get(&id), self.cols.get(col)) {
            (Some(&r), Some(&c)) => self.num[r].get(c).copied().unwrap_or(0),
            _ => 0,
        }
    }
    pub fn s(&self, id: i32, col: &str) -> &str {
        match (self.rows.get(&id), self.cols.get(col)) {
            (Some(&r), Some(&c)) => self.txt[r].get(c).map_or("", |s| s.as_str()),
            _ => "",
        }
    }
    /// First row whose column holds a number.
    pub fn find(&self, col: &str, v: i32) -> Option<i32> {
        let c = *self.cols.get(col)?;
        self.num.iter().position(|r| r.get(c) == Some(&v)).map(|p| self.ids[p])
    }
}

pub struct Data {
    pub root: PathBuf,
    /// Which game, 1 to 6.
    pub game: u8,
    tables: HashMap<String, Table>,
    msg: HashMap<String, String>,
    /// The FFI number of a menu word -> this game's own key for it.
    words: HashMap<i32, String>,
    /// Each character's name in Japanese, as the scripts' requests name them.
    pub ja_names: Vec<(i32, String)>,
    /// FFV: each job's Japanese name, for the scripts' ジョブ開放：<job>.
    pub ja_jobs: Vec<(i32, String)>,
    /// Name tags in the texts, such as (CECIL) -> the character it stands for.
    pub name_tags: HashMap<String, i32>,
    /// `serial_misc_assets.json`: the special cases the original keeps outside
    /// its tables (FFVI's Veldt, the look of story foes and more).
    pub misc: serde_json::Value,
    pub extra: serde_json::Value,
    empty: Table,
}

/// What a content id stands for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    None,
    Gil,
    Item(i32),
    Weapon(i32),
    Armor(i32),
    Ability(i32),
    /// FFVI's magicite (type 9), by esper number.
    Esper(i32),
}

impl Data {
    pub fn load(root: &Path, lang: &str, game: u8) -> Result<Data, String> {
        crate::rules::set_condition_numbers(game);
        let mut tables = HashMap::new();
        let dir = root.join("master");
        for e in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "csv") {
                let s = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                tables.insert(p.file_stem().unwrap().to_string_lossy().into_owned(), Table::parse(&s));
            }
        }
        let mut msg = HashMap::new();
        for lang in ["en", lang] {
            let mut files: Vec<String> = ["system", "story_mes", "etc_text"].iter().map(|s| s.to_string()).collect();
            if let Ok(rd) = std::fs::read_dir(root.join("message")) {
                let mut more: Vec<String> = rd.flatten().filter_map(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    n.strip_suffix(&format!("_{lang}.txt")).filter(|s| s.starts_with("common_")).map(str::to_string)
                }).collect();
                more.sort();
                files.extend(more);
            }
            for f in &files {
                let p = root.join("message").join(format!("{f}_{lang}.txt"));
                for l in std::fs::read_to_string(&p).unwrap_or_default().trim_start_matches('\u{feff}').lines() {
                    if let Some((k, v)) = l.split_once('\t') {
                        if !v.is_empty() {
                            msg.insert(k.to_string(), v.replace("\\n", "\n"));
                        }
                    }
                }
            }
        }
        // Who is speaking, shown above the message.
        for l in std::fs::read_to_string(root.join("message").join(format!("story_cha_{lang}.txt"))).unwrap_or_default().trim_start_matches('\u{feff}').lines() {
            if let Some((k, v)) = l.split_once('\t') {
                if !v.trim().is_empty() {
                    msg.insert(format!("who:{k}"), v.to_string());
                }
            }
        }
        // Menu words: the other games number them differently, so each is
        // found by its English text (the first key that has it).
        let mut words = HashMap::new();
        if game != 1 {
            let mut by_text: HashMap<String, String> = HashMap::new();
            let en = std::fs::read_to_string(root.join("message").join("system_en.txt")).unwrap_or_default();
            let mut keys: Vec<(String, String)> = en.trim_start_matches('\u{feff}').lines().filter_map(|l| l.split_once('\t')).map(|(k, v)| (k.to_string(), v.trim_end().to_string())).filter(|(k, _)| k.starts_with("MSG_SYSTEM_")).collect();
            keys.sort();
            for (k, v) in keys {
                by_text.entry(v.to_lowercase()).or_insert(k);
            }
            for &(n, w) in crate::words::WORDS {
                match by_text.get(&w.to_lowercase()) {
                    Some(k) => words.insert(n, k.clone()),
                    None => words.insert(n, String::new()),
                };
            }
        }
        let mut d = Data { root: root.to_path_buf(), game, tables, msg, words, ja_names: vec![], ja_jobs: vec![], name_tags: HashMap::new(), misc: std::fs::read(root.join("misc.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(), extra: std::fs::read(root.join("battle/battle_extra_data.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(), empty: Table::default() };
        let mut ja = HashMap::new();
        for f in ["system", "story_cha", "story_mes"] {
            for l in std::fs::read_to_string(root.join("message").join(format!("{f}_ja.txt"))).unwrap_or_default().lines() {
                if let Some((k, v)) = l.split_once('\t').filter(|p| !p.1.trim().is_empty()) {
                    ja.entry(k.to_string()).or_insert_with(|| v.trim().to_string());
                }
            }
        }
        let t = d.t("character_status");
        let names: Vec<(i32, String)> = t.ids.iter().filter_map(|&c| ja.get(t.s(c, "mes_id_name")).filter(|n| !n.is_empty()).map(|n| (c, n.clone()))).collect();
        let t = d.t("character_default_name");
        let mut tags: HashMap<String, i32> = HashMap::new();
        let mut names = names;
        for &i in &t.ids {
            tags.entry(format!("({})", t.s(i, "tag_name"))).or_insert(t.i(i, "character_id"));
            // FFVI names Terra "??????" until she is named; scripts call her by
            // her default name (ティナ).
            if let Some(n) = ja.get(t.s(i, "mes_id_name")).filter(|n| !n.is_empty() && !n.contains('?')) {
                let cid = t.i(i, "character_id");
                if !names.iter().any(|(c, m)| *c == cid && m == n) {
                    names.push((cid, n.clone()));
                }
            }
        }
        d.ja_names = names;
        let j = d.t("job");
        d.ja_jobs = j.ids.iter().filter_map(|&id| ja.get(j.s(id, "mes_id_name")).filter(|n| !n.is_empty()).map(|n| (id, n.clone()))).collect();
        d.name_tags = tags;
        Ok(d)
    }
    pub fn t(&self, name: &str) -> &Table {
        self.tables.get(name).unwrap_or(&self.empty)
    }
    /// The rows of one of the misc file's lists.
    pub fn misc_rows(&self, list: &str) -> impl Iterator<Item = &serde_json::Value> {
        self.misc[list].as_array().into_iter().flatten()
    }
    pub fn i(&self, table: &str, id: i32, col: &str) -> i32 {
        self.t(table).i(id, col)
    }
    pub fn s(&self, table: &str, id: i32, col: &str) -> &str {
        self.t(table).s(id, col)
    }
    /// Whether a map is one of the worlds walked in small: those are named
    /// Map_10010, Map_10020 … in every game (FFVI has two, FFV five).
    pub fn is_world(&self, map: i32) -> bool {
        self.s("map", map, "map_name").get(..6).is_some_and(|n| n.eq_ignore_ascii_case("map_10"))
    }
    pub fn constant(&self, key: &str, default: i32) -> i32 {
        let t = self.t("game_constant_int");
        t.ids.iter().find(|&&i| t.s(i, "key_name") == key).map_or(default, |&i| t.i(i, "value1"))
    }
    pub fn msg<'a>(&'a self, key: &'a str) -> &'a str {
        self.msg.get(key).map_or(key, |s| s.as_str())
    }
    /// "The chest contained …": FFI's words, or the later games' own.
    pub fn found_key(&self, gil: bool) -> &'static str {
        match (self.has_msg("MSG_OTHER_11"), gil) {
            (true, false) => "MSG_OTHER_11",
            (true, true) => "MSG_OTHER_12",
            (false, false) => "S0005_999_a_02",
            (false, true) => "S0005_999_a_03",
        }
    }
    pub fn has_msg(&self, key: &str) -> bool {
        self.msg.contains_key(key)
    }
    pub fn speaker(&self, key: &str) -> Option<&str> {
        self.msg.get(&format!("who:{key}")).map(|s| s.as_str())
    }
    /// A numbered interface text.
    pub fn sys(&self, n: i32) -> &str {
        if self.game != 1 {
            return match self.words.get(&n) {
                Some(k) if !k.is_empty() => self.msg.get(k).map_or("", |s| s.as_str()),
                // A word this game doesn't have: the English one.
                _ => crate::words::WORDS.iter().find(|w| w.0 == n).map_or("", |w| w.1),
            };
        }
        self.msg.get(&format!("MSG_SYSTEM_{n:03}")).map_or("", |s| s.as_str())
    }

    pub fn kind(&self, content: i32) -> Kind {
        let v = self.i("content", content, "type_value");
        match self.i("content", content, "type_id") {
            1 => Kind::Item(v),
            2 => Kind::Weapon(v),
            3 => Kind::Armor(v),
            4 => Kind::Ability(v),
            5 => Kind::Gil,
            9 => Kind::Esper(v),
            _ => Kind::None,
        }
    }
    pub fn name(&self, content: i32) -> &str {
        self.msg(self.s("content", content, "mes_id_name"))
    }
    pub fn plain_name(&self, content: i32) -> String {
        strip(self.name(content))
    }
    pub fn info(&self, content: i32) -> &str {
        let k = self.s("content", content, "mes_id_description");
        self.msg.get(k).map_or("", |s| s.as_str())
    }
    pub fn content_of_ability(&self, ability: i32) -> i32 {
        let t = self.t("content");
        t.ids.iter().copied().find(|&i| t.i(i, "type_id") == 4 && t.i(i, "type_value") == ability).unwrap_or(0)
    }
    pub fn ability_name(&self, ability: i32) -> String {
        let c = self.content_of_ability(ability);
        // FFVI names a summon's attack in battle (Ramuh: "Judgment Bolt").
        let b = self.s("content", c, "mes_id_battle");
        if self.game == 6 && !b.is_empty() && b != "None" {
            return strip(self.msg(b));
        }
        // Moves without a name of their own show none.
        Some(strip(self.name(c))).filter(|n| n != "None").unwrap_or_default()
    }
    pub fn price(&self, content: i32) -> i32 {
        match self.kind(content) {
            Kind::Item(v) => self.i("item", v, "buy"),
            Kind::Weapon(v) => self.i("weapon", v, "buy"),
            Kind::Armor(v) => self.i("armor", v, "buy"),
            Kind::Ability(v) => self.i("ability", v, "buy"),
            _ => 0,
        }
    }
    /// What a shop pays; `None` when it cannot be sold.
    pub fn sell_price(&self, content: i32) -> Option<i32> {
        let (t, v) = match self.kind(content) {
            Kind::Item(v) => ("item", v),
            Kind::Weapon(v) => ("weapon", v),
            Kind::Armor(v) => ("armor", v),
            _ => return None,
        };
        let p = self.i(t, v, "sell");
        (self.i(t, v, "sales_not_possible") == 0 && p > 0).then_some(p)
    }
    pub fn is_key_item(&self, content: i32) -> bool {
        matches!(self.kind(content), Kind::Item(v) if self.i("item", v, "type_id") == 2)
    }
    pub fn job_allowed(&self, group: i32, job: i32) -> bool {
        self.i("job_group", group, &format!("job{job}_accept")) == 1
    }
    /// Conditions belonging to a condition group.
    pub fn cond_group(&self, group: i32) -> Vec<i32> {
        self.group("condition_group", group, "condition_id")
    }
    /// The first condition of a type.
    pub fn cond_of_type(&self, ty: i32) -> Option<i32> {
        let t = self.t("condition");
        t.ids.iter().copied().filter(|&i| t.i(i, "condition_type") == ty).min()
    }
    pub fn attributes(&self, group: i32) -> Vec<(i32, i32)> {
        let t = self.t("attribute_group");
        t.ids.iter().filter(|&&i| t.i(i, "group_id") == group).map(|&i| (t.i(i, "attribute_id"), t.i(i, "type_id"))).collect()
    }
    pub fn species(&self, group: i32) -> Vec<i32> {
        self.group("species_group", group, "species_id")
    }
    pub fn group(&self, table: &str, group: i32, col: &str) -> Vec<i32> {
        if group == 0 {
            return Vec::new();
        }
        let t = self.t(table);
        t.ids.iter().filter(|&&i| t.i(i, "group_id") == group).map(|&i| t.i(i, col)).collect()
    }
    /// The rows of a list in `battle/battle_extra_data.json` (FFVI).
    pub fn extra_rows(&self, list: &str) -> impl Iterator<Item = &serde_json::Value> {
        self.extra.get(list).and_then(|v| v.as_array()).into_iter().flatten()
    }
    /// A function group: up to three (function, v1, v2, v3).
    pub fn functions(&self, group: i32) -> Vec<[i32; 4]> {
        let t = self.t("function_group");
        (1..=3)
            .map(|n| [t.i(group, &format!("function{n}_id")), t.i(group, &format!("function{n}_value1")), t.i(group, &format!("function{n}_value2")), t.i(group, &format!("function{n}_value3"))])
            .filter(|f| f[0] != 0)
            .collect()
    }
    pub fn gil_group(&self, group: i32) -> i32 {
        let t = self.t("product");
        t.find("group_id", group).map_or(0, |i| t.i(i, "coefficient"))
    }
    /// The `character_asset` row for a member in a job: their own if the game
    /// has one, else the job's usual look.
    pub fn char_asset(&self, cid: i32, job: i32) -> Option<i32> {
        let t = self.t("character_asset");
        let mine = t.ids.iter().copied().find(|&i| t.i(i, "job_id") == job && t.i(i, "character_id") == cid);
        mine.or_else(|| t.ids.iter().copied().find(|&i| t.i(i, "job_id") == job && t.i(i, "character_id") == 1))
            .or_else(|| t.ids.iter().copied().find(|&i| t.i(i, "job_id") == job))
    }
    /// A start-up value from `initialize_data` by its key name: (value1, value2).
    pub fn init(&self, key: &str) -> (i32, i32) {
        let t = self.t("initialize_data");
        t.ids.iter().find(|&&i| t.s(i, "key_name") == key).map_or((0, 0), |&i| (t.i(i, "value1"), t.i(i, "value2")))
    }
    /// The flags of a group of monsters (`BattleFlagType`, in the game's code:
    /// 1 losing goes on with the story, 3 no results, 11 no experience, 12 no
    /// gil, 23 an event fight that never ends the game).
    pub fn battle_flags(&self, party: i32) -> Vec<i32> {
        let g = self.i("monster_party", party, "battle_flag_group_id");
        if g == 0 {
            return vec![];
        }
        let t = self.t("battle_flag_group");
        t.ids.iter().filter(|&&i| t.i(i, "group_id") == g).map(|&i| t.i(i, "battle_flag_id")).collect()
    }
    /// A music number from `game_constant_int`; 0 when this game has none.
    pub fn bgm_constant(&self, key: &str) -> i32 {
        self.constant(key, 0)
    }
    /// Things the party starts with: (content, count).
    pub fn init_items(&self) -> Vec<(i32, i32)> {
        let t = self.t("initialize_data");
        t.ids.iter().filter(|&&i| t.s(i, "key_name").starts_with("INIT_ITEM_")).map(|&i| (t.i(i, "value1"), t.i(i, "value2"))).filter(|p| p.0 > 0).collect()
    }
    /// Every start-up value whose key begins with `prefix`, in key order.
    pub fn init_list(&self, prefix: &str) -> Vec<i32> {
        let t = self.t("initialize_data");
        let mut v: Vec<(i32, i32)> = t.ids.iter().filter_map(|&i| {
            let k = t.s(i, "key_name");
            k.strip_prefix(prefix).and_then(|n| n.parse().ok()).map(|n| (n, t.i(i, "value1")))
        }).collect();
        v.sort();
        v.into_iter().map(|p| p.1).filter(|&x| x > 0).collect()
    }
    /// Where a sound effect is stored (in the shared folder, by its name).
    pub fn se_file(&self, id: i32) -> PathBuf {
        let name = crate::extract::se_stem(self.s("se_asset", id, "asset_name"));
        self.root.join("se").join(format!("{name}.wav"))
    }
    /// The music file number (as used by the original's own track names).
    pub fn track(&self, bgm: i32) -> u32 {
        track_of(&self.s("bgm_asset", bgm, "asset_name"))
    }
    /// The music file's own name: "07", or "01b" and "01ab_last" for the
    /// versions FFIII and FFVI keep beside their numbered tracks.
    pub fn track_name(&self, bgm: i32) -> String {
        track_key(self.s("bgm_asset", bgm, "asset_name"))
    }
}

/// The track number in a music file name such as `SWAV_BGM_FF1_07.mab`.
pub fn track_of(asset: &str) -> u32 {
    asset.to_lowercase().trim_end_matches(".mab").rsplit('_').next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// What follows the game in a music file name: `SWAV_BGM_FF6_01b.mab` is
/// "01b", `SWAV_BGM_FF1_7.mab` "07"; empty when it isn't one.
pub fn track_key(asset: &str) -> String {
    let a = asset.to_lowercase();
    let a = a.trim_end_matches(".mab");
    let Some(i) = a.find("_ff") else { return String::new() };
    let rest = &a[i + 3..];
    let Some(j) = rest.find('_') else { return String::new() };
    let key = &rest[j + 1..];
    match key.parse::<u32>() {
        Ok(n) if n > 0 => format!("{n:02}"),
        _ if !key.is_empty() && key.as_bytes()[0].is_ascii_digit() => key.to_string(),
        _ => String::new(),
    }
}

/// Names carry an icon tag such as `<IC_SRD>`; this splits it off.
pub fn icon_of(s: &str) -> (Option<&str>, &str) {
    if s.starts_with('<') {
        if let Some(e) = s.find('>') {
            return (Some(&s[..=e]), &s[e + 1..]);
        }
    }
    (None, s)
}
pub fn strip(s: &str) -> String {
    icon_of(s).1.to_string()
}

/// The row a content id stands for in its own table (item, weapon …).
pub fn kind_value(k: Kind) -> i32 {
    match k {
        Kind::Item(v) | Kind::Weapon(v) | Kind::Armor(v) | Kind::Ability(v) | Kind::Esper(v) => v,
        Kind::Gil | Kind::None => 0,
    }
}
