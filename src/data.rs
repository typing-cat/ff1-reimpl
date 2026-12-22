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
    tables: HashMap<String, Table>,
    msg: HashMap<String, String>,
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
}

impl Data {
    pub fn load(root: &Path, lang: &str) -> Result<Data, String> {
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
            for f in ["system", "story_mes", "etc_text"] {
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
        Ok(Data { root: root.to_path_buf(), tables, msg, empty: Table::default() })
    }
    pub fn t(&self, name: &str) -> &Table {
        self.tables.get(name).unwrap_or(&self.empty)
    }
    pub fn i(&self, table: &str, id: i32, col: &str) -> i32 {
        self.t(table).i(id, col)
    }
    pub fn s(&self, table: &str, id: i32, col: &str) -> &str {
        self.t(table).s(id, col)
    }
    pub fn constant(&self, key: &str, default: i32) -> i32 {
        let t = self.t("game_constant_int");
        t.ids.iter().find(|&&i| t.s(i, "key_name") == key).map_or(default, |&i| t.i(i, "value1"))
    }
    pub fn msg<'a>(&'a self, key: &'a str) -> &'a str {
        self.msg.get(key).map_or(key, |s| s.as_str())
    }
    pub fn has_msg(&self, key: &str) -> bool {
        self.msg.contains_key(key)
    }
    pub fn speaker(&self, key: &str) -> Option<&str> {
        self.msg.get(&format!("who:{key}")).map(|s| s.as_str())
    }
    /// A numbered interface text.
    pub fn sys(&self, n: i32) -> &str {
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
        strip(self.name(self.content_of_ability(ability)))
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
    pub fn attributes(&self, group: i32) -> Vec<(i32, i32)> {
        let t = self.t("attribute_group");
        t.ids.iter().filter(|&&i| t.i(i, "group_id") == group).map(|&i| (t.i(i, "attribute_id"), t.i(i, "type_id"))).collect()
    }
    pub fn species(&self, group: i32) -> Vec<i32> {
        self.group("species_group", group, "species_id")
    }
    fn group(&self, table: &str, group: i32, col: &str) -> Vec<i32> {
        if group == 0 {
            return Vec::new();
        }
        let t = self.t(table);
        t.ids.iter().filter(|&&i| t.i(i, "group_id") == group).map(|&i| t.i(i, col)).collect()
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
    /// The music file number (as used by the original's own track names).
    pub fn track(&self, bgm: i32) -> u32 {
        track_of(&self.s("bgm_asset", bgm, "asset_name"))
    }
}

/// The track number in a music file name such as `SWAV_BGM_FF1_07.mab`.
pub fn track_of(asset: &str) -> u32 {
    asset.to_lowercase().trim_end_matches(".mab").rsplit('_').next().and_then(|n| n.parse().ok()).unwrap_or(0)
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
