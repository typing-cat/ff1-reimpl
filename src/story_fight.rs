//! FFVI's battle scripts beside a fight (`monster_party.script_name`, files
//! `ai/sc_b_*.json`): the talk, moves and turns of the story's fights.  A
//! part of the battle, so that it can reach into it.
use super::*;
use crate::fx::Deed;

/// The SysCalls run here, and those that change nothing in ours (`QUIET`).
/// A script with any other (a boss's own checks) is left alone as a whole:
/// half a script could keep a fight from ever ending.
const CALLS: &[&str] = &[
    "HideBattleUI", "ShowBattleUI", "PauseEscapeManipulate", "ResumeEscapeManipulate", "StopAutoBattle", "RemoveAllAct", "ティナ回想セットアップ", "ティナ回想終了", "sc_b_0036のバトル起動",
    "ティナが魔法を使用したか", "イベントチェック：0036", "状態異常解除：イベントバトル", "ATBゲージ取得(sc_b_0036)", "ATBゲージ設定(sc_b_0036)", "イベントバトル後見た目を状態異常に", "バルガスチェック",
    "参戦待ち表示", "バトルイベント向き変更：右", "バトルイベント向き変更：左", "バトルイベント向き変更：左(0460)", "バルガスで離脱", "オルトロス潜る", "ロックの変装チェック", "ATBリセット(ディッグアーマー)",
    "ケフカファイナルアタックチェック", "エフェクト再生：順番に", "プレイヤーの状況で戦闘終了", "アビリティテキスト表示：0555", "ケフカ歩く", "ケフカ正面向く", "バトル背景変更：0555", "バトル背景元に戻す",
    "LB:バトル移行準備", "LB:画面揺れ再生", "LB:画面揺れ停止", "LB:プレイヤー消去", "LB:プレイヤー表示", "LB:2戦目BGMリクエスト", "LB:3戦目BGMリクエスト", "LB:BGM変更",
    "LB:背景スクロールラウンド2", "LB:背景スクロールラウンド3", "LB:背景スクロールラウンド4", "LB:敵パーティラウンド2", "LB:敵パーティラウンド3", "LB:敵パーティラウンド4", "LB:ケフカ降臨",
    "ガウバトルモード設定", "とびこむで離脱", "敵パーティをガウに", "ガウ登場アニメ", "バトル加入：ガウ", "ガウ初回予約", "メンバー加入：ガウ", "血塗られた盾", "シャドウ離脱抽選", "バトルでシャドウ離脱",
    "ゴエティア敵チェック", "プリン敵チェック", "チェイサー消滅チェック", "オピニンクス時間計測開始", "オピニンクス敵チェック",
    "WaitBattleEndEnemyDisappear", "CheckTimerIsUsing", "FinishBattleByTimeOut", "魔石化イベント用、ケフカの座標設定",
];
const QUIET: &[&str] = &[
    "プレイヤーサイドZ値変更", "プレイヤーサイドZ値戻す", "プレイヤーZ値変更：0036", "プレイヤーZ値変更：0055", "プレイヤーZ値変更：0065ティナ", "プレイヤーZ値変更：0065", "プレイヤーZ値変更：0555", "ケフカZ値変更：0555",
    "プレイヤー重なり順変更：0547_リルム", "プレイヤー重なり順変更：0547", "空のテキストウィンドウ表示", "ティナダウン0036", "ティナ起き上がる0036", "マッシュIdle00", "図鑑登録：バルガス", "図鑑登録：オルトロス(幻獣の洞窟)",
    "バトルデータ保存：sc_b_0055", "ロック変装", "商人・兵士回復", "シャドウ追いかける", "ティナトランス解除", "ティナトランス再開", "タイマー一時停止", "全滅でタイマー停止",
    "LB:バトル行動データ保存", "LB:バトル行動データ保存解除", "LB:バトル行動データ復元", "LB:死の宣告解除", "LB:プレイヤーパーティ変更",
    "ケフカ笑う_0460", "ケフカ指振り_0460", "ケフカ指振り終了_0460", "ケフカ驚く_0460", "ケフカ指振りのみ",
];
/// Who a script brings into the fight, by the word in its SysCall.
const GUESTS: &[(&str, i32)] = &[("マッシュ", 6), ("ティナ", 1), ("リルム", 9), ("ガストラ", 34), ("ケフカ", 33)];

/// The pictures of `MotionType`, in its order.
const MOTIONS: &[&str] = &[
    "Default_00", "Default_01", "Damage_00", "Down_00", "Dying_00", "LeftAttack_01", "LeftAttack_00", "Ready_00", "RightAttack_01", "RightAttack_00", "SkillReady_01", "SkillReady_00", "Win_00",
    "SkillActivate_00", "Spin_00", "Spin_01", "fingerUp", "FingerUp_00", "FingerUp_01", "HandsUp_00", "HandsUpB_00", "Laugh_00", "Laugh_01", "Surprise_00", "WalkB_00", "WalkL_00", "WalkL_01",
    "WalkL_02", "Idle_00", "Default_02", "DamageR_00", "DyingR_00", "LeftAttackR_00", "ReadyR_00", "WinR_00", "WalkB_01", "WalkB_02", "WalkR_00", "WalkR_01", "WalkR_02", "IdleR_00", "CloseEyes_00",
    "CloseEyesL_00", "CloseEyesR_00", "Fall_00", "LookLeft_00", "Wink_00", "LookDownB_00", "FallR_00",
];

/// An effect that moves someone about and has them take poses.
pub struct Play {
    who: usize,
    /// Its picture parts, and the colours it gives.
    pub show: Option<fx::Show>,
    t: f32,
    deeds: Vec<Deed>,
    /// Where each move began, and that it has ended.
    began: Vec<Option<(f32, f32)>>,
    done: Vec<bool>,
    target: Option<usize>,
}
impl Play {
    fn busy(&self) -> bool {
        self.show.is_some() || self.done.iter().any(|d| !d)
    }
}

/// What a battle script has going on.
#[derive(Default)]
pub struct Story {
    pub plays: Vec<Play>,
    /// Where everyone stood when the fight began.
    home: Vec<(i32, i32)>,
    /// The scene has the heroes: they look as told, whatever ails them.
    pub staged: bool,
    /// Standing the other way round.
    pub turned: bool,
    /// BattlePause: no time passes at the script's waits.
    held: bool,
    /// Ended by the script: 1 keeping what happened, 2 without a trace.
    pub forced: u8,
    /// The end was told to the script once already.
    told: bool,
    /// Orders given are to be forgotten.
    pub drop_acts: bool,
    /// What the script last put into its second number (Vargas's stages).
    stage: i32,
    gauges: Vec<f32>,
    /// Who has used magic.
    pub casters: Vec<i32>,
    /// Characters brought in, at the end of the party.
    pub guests: Vec<i32>,
    /// Who the next one-by-one effect hits.
    turn: usize,
    /// The party's shade over the fight (FadeOut): colour, how far.
    pub shade: (u32, f32),
    /// The backdrop as it was.
    scenery: Option<Option<Img>>,
    pub started: bool,
    /// BattleEndEnabled off: the last foe's fall doesn't end the fight.
    goes_on: bool,
    /// The top row of a tall backdrop on the original's screen (216 rows),
    /// and whether it trembles.
    pub view: Option<f32>,
    pub trembles: bool,
    /// How clear the heroes are, and where that is heading.
    pub party: Option<(f32, f32)>,
    /// How far a foe still hangs above its place (Kefka coming down).
    pub above: f32,
    /// How the sky is coloured from now on.
    pub dim: Option<fx::Dye>,
    /// Gau has leapt, and whose ways he takes with him.
    pub leapt: bool,
    pub prey: Vec<i32>,
    /// Who leaves the party and who joins it once the fight is over.
    pub leaves: Vec<i32>,
    pub joins: Vec<i32>,
    /// When the script began to count the time.
    since: f64,
}

/// The last fight's rounds: formation, where its backdrop ends up, and the
/// seconds it climbs. Measured picture by picture in the original.
const ROUNDS: [(i32, f32, f32); 3] = [(513, 434.0, 15.0), (514, 284.0, 21.0), (515, 34.0, 21.0)];

/// Which round a call of the last fight names, counted from its second.
fn round(name: &str) -> usize {
    name.chars().last().and_then(|c| c.to_digit(10)).map_or(0, |d| (d as usize).saturating_sub(2).min(2))
}

/// The lines of a battle script, or none when it holds a call not run here.
pub fn load(g: &Game, name: &str) -> Vec<Line> {
    let Some(v) = std::fs::read(crate::games::resolve(&g.d.root.join("ai").join(format!("{name}.json")))).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) else { return Vec::new() };
    let nums = |o: &serde_json::Value, k: &str| -> Vec<f64> { o[k].as_array().into_iter().flatten().map(|x| x.as_f64().unwrap_or(0.0)).collect() };
    let mut out = Vec::new();
    for m in v["Mnemonics"].as_array().into_iter().flatten() {
        let o = &m["operands"];
        let mut i: Vec<i32> = nums(o, "iValues").iter().map(|&x| x as i32).collect();
        let mut r: Vec<f32> = nums(o, "rValues").iter().map(|&x| x as f32).collect();
        let mut s: Vec<String> = o["sValues"].as_array().into_iter().flatten().map(|x| x.as_str().unwrap_or("").to_string()).collect();
        i.resize(8, 0);
        r.resize(8, 0.0);
        s.resize(8, String::new());
        let op = m["mnemonic"].as_str().unwrap_or("").to_string();
        let c = s[0].as_str();
        let known = op != "SysCall" || CALLS.contains(&c) || QUIET.contains(&c) || c.starts_with("バトル参戦：") || c.starts_with("エフェクト再生：");
        if !known {
            if std::env::var_os("FF1_TOUR").is_some() {
                eprintln!("tour: battle script {name} left alone ({op} {c})");
            }
            return Vec::new();
        }
        out.push(Line { op, i, r, s });
    }
    out
}

impl Battle {
    /// The fight's own battle script.  Without one, FFVI's first magic of
    /// Terra's can still come up (ScenarioFlag1 25, script `none`).
    pub(super) fn side_script(&self, g: &Game) -> Vec<Line> {
        let id = g.d.i("monster_party", self.formation, "script_name");
        let name = g.d.s("script", id, "script_name").to_lowercase();
        if id == 0 || name.is_empty() || name == "none" || name == "sc_b_none" {
            let first_magic = g.s.flag(1, 25) && g.s.party.iter().any(|c| c.cid == 1);
            return if first_magic { load(g, "sc_b_0036") } else { Vec::new() };
        }
        load(g, &name)
    }
    /// Before the fight is shown: up to WaitToBattleStart.
    pub(super) fn side_start(&mut self, g: &mut Game) {
        self.side = self.side_script(g);
        self.story.home = self.units.iter().map(|u| (u.x, u.y)).collect();
        self.speed = 1.5;
        self.side_pass(g);
        self.story.started = true;
    }
    /// The script holds back the end of the fight.
    pub(super) fn story_goes_on(&self) -> bool {
        self.story.goes_on && self.side_on()
    }
    fn side_on(&self) -> bool {
        self.side_pc < self.side.len()
    }
    /// One side is down, or the script has ended the fight: what comes of it.
    /// `None` when the fight goes on after all.
    pub(super) fn side_over(&mut self, g: &mut Game) -> Option<Outcome> {
        let down = |b: &Battle| b.heroes_up().is_empty() || b.foes_up().is_empty();
        if self.side_on() && down(self) && !self.story.told && self.story.forced == 0 {
            // First the scene that waits for this moment, then the end.
            self.story.told = true;
            self.side_vars[0] = 0;
            self.side_pass(g);
            for _ in 0..6 {
                if !self.side_on() || !down(self) || self.story.forced > 0 {
                    break;
                }
                self.side_vars[0] = 1;
                self.side_pass(g);
            }
            if !down(self) {
                self.story.told = false;
            }
        }
        (self.story.forced > 0).then_some(Outcome::Won)
    }
    /// Real seconds going by, with the picture running.
    fn rest(&mut self, g: &mut Game, secs: f32) {
        let mut t = 0.0;
        while t < secs {
            self.draw(g);
            g.end_frame();
            t += g.dt;
        }
    }
    pub(super) fn plays_done(&mut self, g: &mut Game) {
        let mut t = 0.0;
        while t < 40.0 && self.story.plays.iter().any(Play::busy) {
            self.draw(g);
            g.end_frame();
            t += g.dt;
        }
    }
    /// Someone the script names, fallen or not: a character by its number,
    /// a monster by its place.
    fn named(&self, g: &Game, side: i32, who: i32) -> Option<usize> {
        if side == 1 {
            self.heroes().find(|&k| g.s.party.get(self.units[k].hero.unwrap()).is_some_and(|c| c.cid == who))
        } else if who <= 0 {
            self.foes_up().first().copied()
        } else {
            self.foes().find(|&k| self.units[k].place == who - 1)
        }
    }
    /// Starts an effect that moves and poses `who`.
    pub(super) fn play(&mut self, g: &mut Game, who: usize, id: i32, target: Option<usize>) {
        self.units[who].away = false;
        g.se(g.d.i("battle_effect_asset", id, "se_asset_id"));
        let Some(e) = g.effect(id) else { return };
        let at = target.unwrap_or(who);
        let spots = [(at, self.spot(&g.d, at))];
        let show = fx::Show::new(e.clone(), (who, self.caster_spot(&g.d, who)), &spots, false, g.frame as u32 + 1);
        let deeds = e.deeds();
        let n = deeds.len();
        // The newest has the say over the same one's looks.
        self.story.plays.retain(|p| p.who != who || p.show.is_some());
        self.story.plays.push(Play { who, show: Some(show), t: 0.0, deeds, began: vec![None; n], done: vec![false; n], target });
    }
    /// A pose or a little act of `BattleAnimatorBase`'s, by its number.  The
    /// times are `estimated` but the laugh's (0.15 s a picture, as in
    /// ef_ff6_0460_kefka_003).
    fn act_out(&mut self, who: usize, n: i32) {
        self.units[who].away = false;
        let steps: Vec<(f32, usize)> = match n {
            10 => vec![(0.0, 11)],
            17 => vec![(0.0, 13)],
            24 => vec![(0.0, 12)],
            62 => vec![(0.0, 19), (0.6, 0)],
            63 => (0..3).flat_map(|k| [(k as f32 * 0.5, 19), (k as f32 * 0.5 + 0.25, 0)]).collect(),
            64 => (0..16).map(|k| (k as f32 * 0.15, 21 + k % 2)).chain([(2.4, 0)]).collect(),
            65 | 66 => vec![(0.0, 19), (0.5, 0)],
            79 => vec![(0.0, 34)],
            83 => (0..2).flat_map(|k| [(k as f32 * 0.5, 19), (k as f32 * 0.5 + 0.25, 0)]).collect(),
            _ => vec![(0.0, 0)],
        };
        let deeds: Vec<Deed> = steps.into_iter().map(|(t, m)| Deed::pose(t, m)).collect();
        let n = deeds.len();
        self.story.plays.retain(|p| p.who != who || p.show.is_some());
        self.story.plays.push(Play { who, show: None, t: 0.0, deeds, began: vec![None; n], done: vec![false; n], target: None });
    }
    /// Moves the scene's effects on.
    pub(super) fn play_story(&mut self, dt: f32) {
        if let Some((now, to)) = &mut self.story.party {
            // A second and a half either way (estimated from the pictures).
            *now += (*to - *now).clamp(-dt / 1.5, dt / 1.5);
            if *now >= 1.0 && *to >= 1.0 {
                self.story.party = None;
            }
        }
        let mut plays = std::mem::take(&mut self.story.plays);
        for p in &mut plays {
            if p.show.as_mut().is_some_and(|s| !s.step(dt)) {
                // What the last end did to the sky stays (Kefka's).
                if p.target.is_some_and(|t| self.units[t].ends) {
                    self.story.dim = p.show.as_ref().map(|s| s.backdrop()).filter(|d| *d != fx::PLAIN);
                }
                p.show = None;
            }
            p.t += dt;
            for k in 0..p.deeds.len() {
                let d = &p.deeds[k];
                if p.done[k] || p.t < d.delay {
                    continue;
                }
                if let Some((m, flip)) = d.pose {
                    if p.began[k].is_none() {
                        p.began[k] = Some((0.0, 0.0));
                        self.units[p.who].pose = MOTIONS.get(m).copied().unwrap_or("Default_00");
                        self.units[p.who].flip = flip;
                    }
                }
                if let (true, Some(t)) = (d.dissolve, p.target) {
                    // The picture's dots go by themselves (`Show::melt`).
                    if p.t >= d.delay + d.time {
                        self.units[t].fade = 0.0;
                        self.units[t].hidden = !self.units[t].ends;
                    }
                }
                if let Some(go) = &d.go {
                    let u = &self.units[p.who];
                    let now = (u.x as f32 - fx::MIDDLE.0, fx::MIDDLE.1 - u.y as f32);
                    let start = *p.began[k].get_or_insert(now);
                    let place = |kind: i32, direct: [f32; 2], add: [f32; 2]| -> (f32, f32) {
                        let q = match kind {
                            1 => p.target.map_or(start, |t| (self.units[t].x as f32 - fx::MIDDLE.0, fx::MIDDLE.1 - self.units[t].y as f32)),
                            2 => (direct[0], direct[1]),
                            3 => self.story.home.get(p.who).map_or(start, |h| (h.0 as f32 - fx::MIDDLE.0, fx::MIDDLE.1 - h.1 as f32)),
                            _ => start,
                        };
                        (q.0 + add[0], q.1 + add[1])
                    };
                    let (a, b) = (place(go.from, go.a, go.a2), place(go.to, go.b, go.b2));
                    let k = if d.time > 0.0 { ((p.t - d.delay) / d.time).min(1.0) } else { 1.0 };
                    let (x, y) = go.at(k, a, b);
                    let u = &mut self.units[p.who];
                    u.x = (x + fx::MIDDLE.0).round() as i32;
                    u.y = (fx::MIDDLE.1 - y).round() as i32;
                }
                p.done[k] = p.t >= d.delay + d.time;
            }
        }
        plays.retain(Play::busy);
        // One with an end of its own is gone when that is over.
        for i in 0..self.units.len() {
            if self.units[i].ends && !plays.iter().any(|p| p.target == Some(i)) {
                self.units[i].fade = 0.0;
            }
        }
        self.story.plays = plays;
    }
    /// Brings a character into the fight, beside the party.
    fn add_guest(&mut self, g: &mut Game, cid: i32, hidden: bool) {
        if g.s.party.iter().any(|c| c.cid == cid) {
            return;
        }
        let c = match g.s.reserve.iter().find(|c| c.cid == cid) {
            Some(c) => c.clone(),
            None => g.s.fresh(&g.d, cid),
        };
        let i = g.s.party.len();
        let mut u = hero_unit(&g.d, &c, i);
        (u.x, u.y) = (242 + i as i32 * 10, 100 + i as i32 * 19);
        (u.w, u.h) = (24, 30);
        u.away = hidden;
        self.story.home.push((u.x, u.y));
        self.units.push(u);
        let n = g.d.char_asset(c.cid, c.job).map_or(String::new(), |i| g.d.s("character_asset", i, "asset_name").to_string());
        self.sheets.push(g.sheets.get(&n));
        self.last.push(Act::Nothing);
        self.mem.push(0);
        self.said.push(String::new());
        g.s.party.push(c);
        self.story.guests.push(cid);
    }
    /// One more foe, at a place of the formation (1 to 9).
    fn add_foe(&mut self, g: &mut Game, monster: i32, place: i32) {
        let d = &g.d;
        let mut u = monster_unit(d, monster);
        let pic = monster_picture(d, monster).unwrap_or_else(|| Img::new(32, 32));
        u.sprite = self.pics.len();
        u.place = place - 1;
        (u.w, u.h) = (pic.w, pic.h);
        (u.x, u.y) = foe_spot(d, self.formation, place);
        // It comes up as the fallen ones went (`estimated`).
        u.fade = 0.0;
        self.shadows.push(ground_shadow(&pic));
        self.pics.push(pic);
        self.story.home.push((u.x, u.y));
        self.units.push(u);
        self.atb.push(0.0);
        self.cast_at.push(0.0);
        g.expect_effects(&self.units);
    }
    /// Another formation in place of the foes; the heroes stay as they are.
    fn change_foes(&mut self, g: &mut Game, formation: i32) {
        let new = Battle::new(g, formation, 50);
        let heroes: Vec<(Unit, f32)> = self.heroes().map(|i| (self.units[i].clone(), self.atb.get(i).copied().unwrap_or(0.0))).collect();
        self.units = new.units.into_iter().filter(|u| u.hero.is_none()).collect();
        self.atb = vec![0.0; self.units.len()];
        for (u, t) in heroes {
            self.units.push(u);
            self.atb.push(t);
        }
        (self.pics, self.shadows) = (new.pics, new.shadows);
        self.formation = formation;
        self.story.home = self.units.iter().map(|u| (u.x, u.y)).collect();
        self.story.plays.clear();
        self.story.drop_acts = true;
        self.story.told = false;
        (self.show, self.active) = (None, None);
        (self.marks, self.pops, self.extra, self.twin, self.auto) = Default::default();
        self.cast_at = vec![0.0; self.units.len()];
    }
    /// The next foes of the last fight; those who fell make room for the
    /// next who wait, and the rest close up (seen in the original).
    fn next_round(&mut self, g: &mut Game, formation: i32) {
        self.keep(g);
        let order: Vec<usize> = (0..g.s.party.len()).collect();
        let stand: Vec<usize> = order.iter().copied().filter(|&p| self.heroes().any(|i| self.units[i].hero == Some(p) && self.units[i].up())).collect();
        let old: Vec<(i32, Unit, f32)> = stand.iter().filter_map(|&p| self.heroes().find(|&i| self.units[i].hero == Some(p)).map(|i| (g.s.party[p].cid, self.units[i].clone(), self.atb.get(i).copied().unwrap_or(0.0)))).collect();
        let mut party = Vec::new();
        let mut fell = Vec::new();
        for (p, c) in std::mem::take(&mut g.s.party).into_iter().enumerate() {
            if stand.contains(&p) { party.push(c) } else { fell.push(c) }
        }
        while party.len() < 4 {
            let Some(k) = g.s.reserve.iter().position(|c| c.hp > 0 && !g.s.away.contains(&c.cid) && c.cid <= 14) else { break };
            party.push(g.s.reserve.remove(k));
        }
        g.s.party = party;
        g.s.reserve.extend(fell);
        let new = Battle::new(g, formation, 50);
        let n = new.units.len();
        (self.units, self.pics, self.shadows, self.sheets) = (new.units, new.pics, new.shadows, new.sheets);
        (self.last, self.mem, self.said) = (new.last, new.mem, new.said);
        self.formation = formation;
        self.flags = g.d.battle_flags(formation);
        for i in 0..n {
            let Some(p) = self.units[i].hero else { continue };
            let cid = g.s.party[p].cid;
            if let Some((_, was, _)) = old.iter().find(|o| o.0 == cid) {
                let (x, y) = (self.units[i].x, self.units[i].y);
                self.units[i] = Unit { x, y, hero: Some(p), pose: "Default_00", defending: false, ..was.clone() };
            }
        }
        self.story.home = self.units.iter().map(|u| (u.x, u.y)).collect();
        self.story.plays.clear();
        self.story.drop_acts = true;
        (self.show, self.active) = (None, None);
        (self.marks, self.pops, self.extra, self.twin, self.auto) = Default::default();
        self.summoned.clear();
        let gauges: Vec<f32> = (0..n).map(|i| self.units[i].hero.and_then(|p| old.iter().find(|o| o.0 == g.s.party[p].cid)).map_or(0.0, |o| o.2)).collect();
        self.atb = gauges;
        self.cast_at = vec![0.0; n];
    }
    fn unstage(&mut self) {
        self.story.staged = false;
        self.story.turned = false;
        for u in self.units.iter_mut().filter(|u| u.hero.is_some()) {
            u.pose = "Default_00";
            u.flip = false;
        }
    }
    /// Runs the battle script from where it stopped to its next SyncBattleAI,
    /// where its loop waits for the fight: at the start, after each move and
    /// now and then in between.  Its first number is 0 there while the fight
    /// goes on and 1 once a side is down.
    pub(super) fn side_pass(&mut self, g: &mut Game) {
        let mut steps = 0;
        while self.side_on() && steps < 5000 && self.story.forced == 0 {
            steps += 1;
            let l = self.side[self.side_pc].clone();
            self.side_pc += 1;
            let var = |k: i32| (k.clamp(0, 15)) as usize;
            if self.story.started && !matches!(l.op.as_str(), "Nop" | "Blank" | "Branch" | "SyncBattleAI" | "Jump" | "Call" | "Return") {
                crate::trace::event("fight", &format!("{} {} {:?}", l.op, l.s[0], &l.i[..5]));
                if std::env::var_os("FF1_TRACE").is_some() {
                    eprintln!("  side {} {} {} {:?}", self.side_pc - 1, l.op, l.s[0], &l.i[..5]);
                }
            }
            match l.op.as_str() {
                "WaitToBattleStart" if !self.story.started => return,
                "SyncBattleAI" => {
                    if self.story.held && !self.heroes_up().is_empty() && !self.foes_up().is_empty() {
                        // The fight stands still: straight on to the scene.
                        self.rest(g, 0.001);
                        self.side_vars[0] = 0;
                        if steps > 300 {
                            self.story.held = false;
                        }
                        continue;
                    }
                    self.side_vars[0] = 0;
                    self.set_told();
                    return;
                }
                "Exit" => self.side_pc = self.side.len(),
                "Call" => {
                    self.side_calls.push(self.side_pc);
                    self.side_pc = l.i[0].max(0) as usize;
                }
                "Return" => match self.side_calls.pop() {
                    Some(b) => self.side_pc = b,
                    None => self.side_pc = self.side.len(),
                },
                "Jump" => self.side_pc = l.i[0].max(0) as usize,
                "Branch" => {
                    let a = match l.s[0].as_str() {
                        "ScriptLocalVariable" => self.side_vars[var(l.i[0])],
                        "ScenarioVariable" => g.s.svars.get(l.i[0].max(0) as usize).copied().unwrap_or(0),
                        f => g.s.flag(crate::script::category(f), l.i[0]) as i32,
                    };
                    if compare(a, &l.s[1], l.i[1]) {
                        self.side_pc = l.i[2].max(0) as usize;
                    }
                }
                "Calc" => {
                    let k = var(l.i[0]);
                    let v = match l.s[2].as_str() {
                        "ScriptLocalVariable" => self.side_vars[var(l.i[1])],
                        "ScenarioVariable" => g.s.svars.get(l.i[1].max(0) as usize).copied().unwrap_or(0),
                        _ => l.i[1],
                    };
                    self.side_vars[k] = match l.s[1].as_str() {
                        "＋" => self.side_vars[k] + v,
                        "－" => self.side_vars[k] - v,
                        _ => v,
                    };
                    if k == 1 {
                        self.story.stage = self.side_vars[1];
                    }
                }
                "SetFlag" => {
                    g.s.flags.insert((crate::script::category(&l.s[0]), l.i[0]));
                }
                "ResetFlag" => {
                    g.s.flags.remove(&(crate::script::category(&l.s[0]), l.i[0]));
                }
                // One who has fled has no stage to tell: the script's own "done"
                // mark stands, and it ends.
                "BattleAddEnemy" => self.add_foe(g, l.i[0], l.i[1]),
                "GetEnemyMode" => match self.named(g, 2, l.i[0]) {
                    Some(k) if self.units[k].gone => {}
                    k => self.side_vars[1] = k.map_or(0, |k| self.units[k].ai_mode),
                },
                "BattlePause" => self.story.held = l.i[0] != 0,
                "Wait" => self.rest(g, l.r[0]),
                "PlaySE" => g.se(l.i[0]),
                "StopSE" => g.mixer().lock().unwrap().stop_se(l.i[0], l.r[0]),
                "StopEnvSe" => g.mixer().lock().unwrap().stop_se(crate::script::ENV_SE, l.r[0].max(0.1)),
                "PlayBGM" => g.music(l.i[0]),
                // Until the tune that plays once is over.
                "SyncBGM" => {
                    for _ in 0..60 * 40 {
                        if g.mixer().lock().unwrap().music_done() {
                            break;
                        }
                        self.rest(g, 0.001);
                    }
                }
                "BattleEndEnabled" => self.story.goes_on = l.i[0] == 0,
                "StopBGM" => g.mixer().lock().unwrap().stop_music(l.r[0]),
                "FadeOut" => {
                    let secs = l.r[0].max(0.01);
                    while self.story.shade.1 < 1.0 {
                        self.story.shade.1 = (self.story.shade.1 + g.dt / secs).min(1.0);
                        self.draw(g);
                        g.end_frame();
                    }
                }
                "Msg" if g.d.has_msg(&l.s[0]) => {
                    if l.i[0] == 0 {
                        self.talk(g, &l.s[0]);
                    } else {
                        // Words over the fight, as a monster's.
                        self.banner = g.fill_text(g.d.msg(&l.s[0]));
                        self.rest(g, if l.r[0] > 0.0 { l.r[0] } else { 2.0 });
                        self.banner.clear();
                    }
                }
                "MsgClose" => self.banner.clear(),
                "BattleForceExit" => self.story.forced = 2,
                "BattleForceExitOnSave" => self.story.forced = 1,
                "BattleAddFellow" => self.add_guest(g, l.i[0], false),
                "BattleAnim" => {
                    if let Some(k) = self.named(g, l.i[0], l.i[1]).filter(|_| self.mech.is_none()) {
                        self.act_out(k, l.i[2]);
                    }
                }
                "BattleCondition" => self.side_condition(g, &l),
                "BattleAction" => self.side_action(g, &l),
                "PlayBattleEffect" => {
                    if let Some(k) = self.named(g, l.i[0], l.i[1]) {
                        self.play(g, k, l.i[2], None);
                        if l.i[3] == 0 {
                            self.plays_done(g);
                        }
                    }
                }
                "SyncBattleEffect" | "BattleSyncAction" => self.plays_done(g),
                "SysCall" => self.side_call(g, &l),
                // ExecBattleAI, BattleInteractive, BattleSleepEnemy: the
                // fight stands still while a script runs in ours anyway.
                _ => {}
            }
        }
    }
    fn set_told(&mut self) {
        if !self.heroes_up().is_empty() && !self.foes_up().is_empty() {
            self.story.told = false;
        }
    }
    /// side, who (0 all), condition, 1 on / 0 off: Locke's disguises change
    /// his sheet.
    fn side_condition(&mut self, g: &mut Game, l: &Line) {
        let hit: Vec<usize> = match (l.i[0], l.i[1]) {
            (1, 0) => self.heroes().collect(),
            (_, 0) => self.foes().collect(),
            (s, w) => self.named(g, s, w).into_iter().collect(),
        };
        for k in hit {
            if l.i[3] == 0 {
                self.units[k].cond.retain(|c| c.0 != l.i[2]);
                continue;
            }
            self.inflict(&g.d, k, l.i[2]);
            match l.i[2] {
                // EventFadeOut.
                98 => self.units[k].hidden = true,
                // Locke in a soldier's and in a merchant's clothes.
                79 | 80 => {
                    let n = if l.i[2] == 79 { "bc_ff6_p021_c01" } else { "bc_ff6_p025" };
                    if let (Some(h), Some(s)) = (self.units[k].hero, g.sheets.get(n)) {
                        self.sheets[h] = Some(s);
                    }
                }
                _ => {}
            }
        }
    }
    /// side, who, ability (1 = attack), target side, target, without waiting.
    fn side_action(&mut self, g: &mut Game, l: &Line) {
        let Some(a) = self.named(g, l.i[0], l.i[1]) else { return };
        let t = self.named(g, if l.i[3] == 0 { l.i[0] } else { l.i[3] }, l.i[4]);
        // The scenes' own moves (type 35) are an effect and nothing more.
        if g.d.i("ability", l.i[2], "type_id") == 35 {
            self.play(g, a, g.d.i("ability", l.i[2], "battle_effect_asset_id"), t);
            if l.i[5] == 0 {
                self.plays_done(g);
            }
            return;
        }
        let Some(t) = t else { return };
        if l.i[2] <= 1 {
            self.attack(g, a, t);
        } else {
            self.cast(g, a, l.i[2], t, None);
        }
        // No hero falls in a scene.
        for u in self.units.iter_mut().filter(|u| u.hero.is_some() && u.hp <= 0 && !u.gone) {
            u.hp = 1;
            u.cond.retain(|c| c.0 != KO());
        }
    }
    fn side_call(&mut self, g: &mut Game, l: &Line) {
        let name = l.s[0].as_str();
        if let Some(who) = name.strip_prefix("バトル参戦：") {
            if let Some(q) = GUESTS.iter().find(|q| q.0 == who) {
                self.add_guest(g, q.1, true);
            }
            return;
        }
        if name == "エフェクト再生：順番に" {
            // One hero after another is struck down (effect 2912, as the
            // unused sc_b_0460_2 has it).
            let up = self.heroes_up();
            if let Some(&k) = up.get(self.story.turn) {
                self.story.turn += 1;
                self.play(g, k, 2912, None);
            }
            return;
        }
        if let Some(n) = name.strip_prefix("エフェクト再生：").and_then(|n| n.parse::<i32>().ok()) {
            for k in self.heroes_up() {
                if !self.story.guests.iter().any(|&c| Some(k) == self.named(g, 1, c)) {
                    self.play(g, k, n, None);
                }
            }
            return;
        }
        match name {
            "HideBattleUI" => self.hide_ui = true,
            "ShowBattleUI" => {
                self.hide_ui = false;
                self.unstage();
            }
            "LB:バトル移行準備" => {
                if self.side_vars[0] >= 0 {
                    self.side_vars[0] = (self.foes_up().is_empty() && !self.heroes_up().is_empty()) as i32;
                }
            }
            "LB:画面揺れ再生" => self.story.trembles = true,
            "LB:画面揺れ停止" => self.story.trembles = false,
            "LB:プレイヤー消去" => self.story.party = Some((self.story.party.map_or(1.0, |p| p.0), 0.0)),
            "LB:プレイヤー表示" => self.story.party = Some((0.0, 1.0)),
            "LB:2戦目BGMリクエスト" => g.music_with(66, 0.5),
            "LB:3戦目BGMリクエスト" => g.music_with(67, 0.5),
            "LB:BGM変更" => g.music_with(68, 0.5),
            "LB:ケフカ降臨" => {
                let (from, secs) = (self.story.above, 8.0);
                let mut t = 0.0;
                while t < secs {
                    t += g.dt;
                    self.story.above = from * (1.0 - (t / secs).min(1.0));
                    self.draw(g);
                    g.end_frame();
                }
                self.story.above = 0.0;
            }
            n if n.starts_with("LB:背景スクロールラウンド") => {
                let (_, to, secs) = ROUNDS[round(n)];
                let from = self.story.view.unwrap_or(to);
                let mut t = 0.0;
                while t < secs {
                    t += g.dt;
                    self.story.view = Some(from + (to - from) * (t / secs).min(1.0));
                    self.draw(g);
                    g.end_frame();
                }
            }
            n if n.starts_with("LB:敵パーティラウンド") => {
                let k = round(n);
                self.next_round(g, ROUNDS[k].0);
                self.story.above = if k == 2 { 160.0 } else { 0.0 };
            }
            // The rules below are read from the original's own functions
            // (MECHANICS.md, "The Veldt and Gau").
            "ガウバトルモード設定" => {
                self.story.prey.clear();
                let met = g.s.party.iter().chain(&g.s.reserve).any(|c| c.cid == 12);
                if !met || !g.on_veldt() {
                } else if g.s.party.iter().any(|c| c.cid == 12) {
                    self.side_vars[2] = 1;
                } else if !matches!(self.opening, 2 | 4 | 5) && g.s.party.len() < 4 && g.rng.range(0, 99) < 70 {
                    self.story.prey = self.foes().map(|i| self.units[i].monster).collect();
                    self.side_vars[2] = 2;
                }
            }
            "とびこむで離脱" if self.story.leapt => {
                let prey: Vec<i32> = self.foes().map(|i| self.units[i].monster).collect();
                g.s.learn_rages(&g.d, &prey);
                if let Some(k) = self.named(g, 1, 12) {
                    self.units[k].away = true;
                }
                self.story.leaves.push(12);
                self.side_vars[0] = -1;
            }
            // Another formation for his first coming than for the later ones.
            "敵パーティをガウに" => self.change_foes(g, if g.s.flag(1, 126) { 523 } else { 522 }),
            "ガウ登場アニメ" => {
                if let Some(&k) = self.foes_up().first() {
                    self.play(g, k, 2088, None);
                    self.plays_done(g);
                }
            }
            "バトル加入：ガウ" | "メンバー加入：ガウ" => self.story.joins.push(12),
            "ガウ初回予約" => g.after_fight = Some("sc_e_0239".into()),
            "血塗られた盾" => {
                for p in 0..g.s.party.len() {
                    let Some(k) = g.s.party[p].gear.iter().position(|&e| e == 213) else { continue };
                    g.s.shield_wins += 1;
                    if g.s.shield_wins >= 256 {
                        g.s.shield_wins = 0;
                        g.s.party[p].gear[k] = 214;
                        self.side_vars[1] = -1;
                    }
                }
            }
            "シャドウ離脱抽選" => {
                let now = [(97, 108), (123, 125), (147, 158)].iter().any(|&(a, b)| g.s.flag(1, a) && !g.s.flag(1, b));
                let him = self.named(g, 1, 4).filter(|&k| self.units[k].up());
                if now && him.is_some() && !g.on_veldt() && g.s.party.len() > 1 && !matches!(self.opening, 2 | 4 | 5) && g.rng.range(0, 99) < 1 {
                    self.side_vars[3] = 1;
                }
            }
            "バトルでシャドウ離脱" => {
                if let Some(k) = self.named(g, 1, 4) {
                    self.units[k].away = true;
                }
                self.story.leaves.push(4);
            }
            // While a Goetia stands, the others know it by their 15th number.
            "ゴエティア敵チェック" => {
                let stands = self.foes_up().iter().any(|&i| self.units[i].monster == 116) as i32;
                for i in self.foes().collect::<Vec<_>>() {
                    if self.units[i].monster == 210 {
                        self.units[i].ai_vars[14] = stands;
                    }
                }
            }
            // The flan's place says what comes when it falls.
            "プリン敵チェック" => {
                if self.side_vars[0] == 0 {
                    if let Some(p) = self.foes_up().iter().map(|&i| self.units[i].place + 1).max() {
                        self.side_vars[5] = p;
                    }
                } else if matches!(self.side_vars[5], 5 | 6 | 8) {
                    self.side_vars[3] = std::mem::take(&mut self.side_vars[5]);
                    self.side_vars[0] = 0;
                }
            }
            "チェイサー消滅チェック" => {
                if self.foes().any(|i| !self.units[i].up()) {
                    self.side_vars[1] = 1;
                }
            }
            "オピニンクス時間計測開始" => {
                if self.story.since == 0.0 {
                    self.story.since = g.time as f64;
                }
            }
            "オピニンクス敵チェック" => {
                self.side_vars[3] = 0;
                if self.side_vars[4] != 1 && self.side_vars[0] != 0 && !self.heroes_up().is_empty() {
                    let rate = [1.0, 1.5, 2.0][g.settings.battle_speed.clamp(0, 2) as usize];
                    if (g.time as f64 - self.story.since) * rate < 70.0 {
                        let last = if self.side_vars[5] == 0 { 1 } else { self.side_vars[5] };
                        let left: Vec<i32> = [1, 2, 4, 7, 8].into_iter().filter(|&n| n != last).collect();
                        self.side_vars[5] = left[g.rng.range(0, 3) as usize];
                        self.side_vars[3] = self.side_vars[5];
                    } else {
                        self.side_vars[3] = 10;
                        self.side_vars[4] = 1;
                    }
                }
            }
            "StopAutoBattle" => g.auto_battle = false,
            "RemoveAllAct" => self.story.drop_acts = true,
            "状態異常解除：イベントバトル" => {
                self.plays_done(g);
                self.story.staged = true;
                for u in self.units.iter_mut().filter(|u| u.hero.is_some()) {
                    u.pose = "Default_00";
                }
            }
            "イベントバトル後見た目を状態異常に" => self.unstage(),
            "参戦待ち表示" => self.units.iter_mut().filter(|u| u.hero.is_some() && !u.gone).for_each(|u| u.away = false),
            "バトルイベント向き変更：右" => self.story.turned = true,
            "バトルイベント向き変更：左" | "バトルイベント向き変更：左(0460)" => self.story.turned = false,
            "ATBゲージ取得(sc_b_0036)" => self.story.gauges = self.atb.clone(),
            "ATBゲージ設定(sc_b_0036)" => {
                for (a, b) in self.atb.iter_mut().zip(std::mem::take(&mut self.story.gauges)) {
                    *a = b;
                }
            }
            "ATBリセット(ディッグアーマー)" => self.atb.iter_mut().for_each(|a| *a = 0.0),
            "ティナが魔法を使用したか" => self.side_vars[1] = self.story.casters.contains(&1) as i32,
            // Terra casts by herself once the fight would end without it
            // (3; the original's own moment is estimated).
            "イベントチェック：0036" if self.story.stage == 2 => self.side_vars[1] = 2,
            "イベントチェック：0036" => self.side_vars[1] = if self.foes_up().is_empty() && !self.heroes_up().is_empty() { 3 } else { 0 },
            "バルガスチェック" => self.side_vars[1] = self.story.stage,
            "バルガスで離脱" => {
                // Vargas blows the others away: only Sabin fights on.
                for k in self.heroes().collect::<Vec<_>>() {
                    if g.s.party[self.units[k].hero.unwrap()].cid != 6 {
                        (self.units[k].gone, self.units[k].away) = (true, true);
                    }
                }
            }
            "オルトロス潜る" => {
                if let Some(k) = self.named(g, 2, 5) {
                    self.units[k].hidden = true;
                }
            }
            "ロックの変装チェック" => self.side_vars[2] = if g.s.flag(1, 52) { 1 } else if g.s.flag(1, 53) { 2 } else { 0 },
            "ケフカファイナルアタックチェック" => self.side_vars[1] = self.foes_up().is_empty() as i32,
            "プレイヤーの状況で戦闘終了" => {
                if self.heroes_up().is_empty() {
                    (self.side_vars[0], self.side_vars[1]) = (-1, -1);
                }
            }
            // He stands lower than the party's first does (252, 120 in the
            // original) and takes in the espers' fire.
            "魔石化イベント用、ケフカの座標設定" => {
                if let Some(k) = self.named(g, 1, 33) {
                    let u = &mut self.units[k];
                    (u.x, u.y, u.pose) = (252, 120, "Idle_00");
                    u.absorb.push(1);
                    self.story.home[k] = (252, 120);
                }
            }
            "アビリティテキスト表示：0555" => {
                // The name of the move that comes next.
                if let Some(n) = self.side[self.side_pc..].iter().find(|n| n.op == "BattleAction") {
                    self.banner = g.d.ability_name(n.i[2]);
                }
            }
            "ケフカ歩く" => {
                if let Some(k) = self.named(g, 1, 33) {
                    self.units[k].pose = "WalkL_01";
                }
            }
            "ケフカ正面向く" => {
                if let Some(k) = self.named(g, 1, 33) {
                    self.units[k].pose = "Idle_00";
                }
            }
            "CheckTimerIsUsing" => self.side_vars[2] = g.f.timer.is_some() as i32,
            "FinishBattleByTimeOut" => self.side_vars[1] = g.f.timer.as_ref().is_some_and(|t| t.0 <= 0.0) as i32,
            "WaitBattleEndEnemyDisappear" => self.rest(g, 0.5),
            _ => {}
        }
    }
}
