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
    "オルトロスバトル終了時処理", "オルトロス移動チェック", "オルトロス移動アクションOut", "オルトロス移動アクションIn", "オルトロス移動後処理",
    "イフリート・シヴァ移動チェック", "イフリート・シヴァ出現アクション", "No128戦復活可能チェック", "インフェルノ敵チェック", "エアフォース生存チェック", "ヒドゥン敵チェック",
    "プレゼンター死亡チェック", "プレゼンター頭非表示チェック", "プレゼンター頭表示チェック", "ResetATBGaugeAllEnemy", "チャダルヌーク切り替え処理", "魔神のカウンター処理", "ネラパ死の宣告",
    "デスゲイズHP設定", "デスゲイズHP保存", "狂信者の塔状態異常付与", "とりつくで離脱", "しょくしゅバトル", "フンババブレスで離脱", "ソウルセイバーチェック", "敵バトル行動：ヒューリー",
    "キングベヒーモス乱入", "魔列車逃走アニメーション開始",
    "WaitBattleEndEnemyDisappear", "CheckTimerIsUsing", "FinishBattleByTimeOut", "魔石化イベント用、ケフカの座標設定",
];
const QUIET: &[&str] = &[
    "プレイヤーサイドZ値変更", "プレイヤーサイドZ値戻す", "プレイヤーZ値変更：0036", "プレイヤーZ値変更：0055", "プレイヤーZ値変更：0065ティナ", "プレイヤーZ値変更：0065", "プレイヤーZ値変更：0555", "ケフカZ値変更：0555",
    "プレイヤー重なり順変更：0547_リルム", "プレイヤー重なり順変更：0547", "空のテキストウィンドウ表示", "ティナダウン0036", "ティナ起き上がる0036", "マッシュIdle00", "図鑑登録：バルガス", "図鑑登録：オルトロス(幻獣の洞窟)",
    "バトルデータ保存：sc_b_0055", "ロック変装", "商人・兵士回復", "シャドウ追いかける", "ティナトランス解除", "ティナトランス再開", "タイマー一時停止", "全滅でタイマー停止",
    "LB:バトル行動データ保存", "LB:バトル行動データ保存解除", "LB:バトル行動データ復元", "LB:死の宣告解除", "LB:プレイヤーパーティ変更",
    // Empty in the original as well.
    "トンベリ移動初期処理", "トンベリ移動チェック", "インフェルノ敵初期処理",
    // Places are kept by the foes themselves here.
    "ソウルセイバー座標保存",
    // The three stop for half a minute when everyone wears Reflect: not done.
    "夢の三兄弟バトル",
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
    /// 1, or -1 for one who faces the other way: the moves are mirrored.
    way: f32,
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
    pub(super) home: Vec<(i32, i32)>,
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
    /// Clocks of the script's own, by the monster they are for.
    clocks: Vec<(i32, f32)>,
    /// Whom a tentacle holds: tentacle, hero, since when.
    held_by: Vec<(usize, usize, f32)>,
    /// The party runs all through the fight (from the Phantom Train).
    pub runs: bool,
    /// Who a breath has carried off (Humbaba's).
    pub blown: Vec<i32>,
    /// When the script began to count the time.
    since: f64,
}

/// The last fight's rounds: formation, where its backdrop ends up, and the
/// seconds it climbs. Measured picture by picture in the original.
/// How long the Soul Savers stay down.
const SOULS_SECS: f32 = 1.0;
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
    /// Whether any of these is still moved by an effect.
    pub(super) fn plays_on(&self, who: &[(usize, i32)]) -> bool {
        self.story.plays.iter().any(|p| p.busy() && who.iter().any(|w| w.0 == p.who))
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
        self.story.plays.push(Play { who, show: Some(show), t: 0.0, deeds, began: vec![None; n], done: vec![false; n], target, way: self.units[who].way() });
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
        self.story.plays.push(Play { who, show: None, t: 0.0, deeds, began: vec![None; n], done: vec![false; n], target: None, way: 1.0 });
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
                        (q.0 + add[0] * p.way, q.1 + add[1])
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
        (u.w, u.h) = (24, 30);
        u.away = hidden;
        self.units.push(u);
        let last = self.units.len() - 1;
        self.six_stand(i, i + 1, last);
        self.story.home.push((self.units[last].x, self.units[last].y));
        let n = g.d.char_asset(c.cid, c.job).map_or(String::new(), |i| g.d.s("character_asset", i, "asset_name").to_string());
        self.sheets.push(g.sheets.get(&n));
        self.last.push(Act::Nothing);
        self.mem.push(0);
        self.said.push(String::new());
        g.s.party.push(c);
        self.story.guests.push(cid);
    }
    /// One more foe, at a place of the formation (1 to 9).
    pub(super) fn add_foe(&mut self, g: &mut Game, monster: i32, place: i32) {
        let d = &g.d;
        let mut u = monster_unit(d, monster);
        let pic = monster_picture(d, monster).unwrap_or_else(|| Img::new(32, 32));
        u.sprite = self.pics.len();
        u.place = place - 1;
        (u.w, u.h) = (pic.w, pic.h);
        // It comes up as the fallen ones went (`estimated`).
        u.fade = 0.0;
        self.shadows.push(ground_shadow(&pic));
        self.pics.push(pic);
        self.units.push(u);
        let last = self.units.len() - 1;
        self.six_foe_stands(&g.d, last);
        self.story.home.push((self.units[last].x, self.units[last].y));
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
        // Orders given to the old line-up (auto battle, Mimic) point at
        // places that may be gone.
        self.last.fill(Act::Nothing);
        (self.last_hero, self.aim, self.struck, self.dog) = (None, None, None, None);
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
        // Orders given to the old line-up (auto battle, Mimic) point at
        // places that may be gone.
        self.last.fill(Act::Nothing);
        (self.last_hero, self.aim, self.struck, self.dog) = (None, None, None, None);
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
            if l.i[3] == 0 && matches!(l.i[2], 67 | 84) {
                self.dive(k, l.i[2], false);
                continue;
            }
            if l.i[3] == 0 {
                self.units[k].cond.retain(|c| c.0 != l.i[2]);
                continue;
            }
            if matches!(l.i[2], 67 | 84) {
                self.dive(k, l.i[2], true);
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
            if let Some(t) = t {
                self.six_quiet(g, a, l.i[2], &[t]);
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
    /// Out of the fight and back into it, by condition 67 or 84.
    pub(super) fn dive(&mut self, i: usize, cond: i32, down: bool) {
        let u = &mut self.units[i];
        u.cond.retain(|c| c.0 != cond);
        if down {
            u.cond.push((cond, 0));
        }
        u.hidden = u.cond.iter().any(|c| matches!(c.0, 67 | 84));
        if !down {
            u.gone = false;
        }
    }
    /// The foes of one kind, fallen or not.
    fn kind(&self, monster: i32) -> Vec<usize> {
        self.foes().filter(|&k| self.units[k].monster == monster && self.units[k].place >= 0).collect()
    }
    /// Seconds since something began to hold; 0 when it doesn't.
    fn held_for(&mut self, key: i32, holds: bool) -> f32 {
        let now = self.clock;
        if !holds {
            self.story.clocks.retain(|c| c.0 != key);
            return 0.0;
        }
        match self.story.clocks.iter().find(|c| c.0 == key) {
            Some(c) => now - c.1,
            None => {
                self.story.clocks.push((key, now));
                0.0
            }
        }
    }
    /// A fallen foe up again with all its HP.
    fn rise_again(&mut self, k: usize) {
        let u = &mut self.units[k];
        u.hp = u.mhp;
        u.cond.clear();
        (u.gone, u.hidden, u.fade) = (false, false, 0.0);
        if let Some(a) = self.atb.get_mut(k) {
            *a = 0.0;
        }
    }
    /// An arm that comes back while the body stands.
    fn reborn(&mut self, body: i32, arm: i32, secs: f32) {
        let stands = self.kind(body).iter().any(|&k| self.units[k].up());
        let Some(k) = self.kind(arm).first().copied() else { return };
        let down = stands && !self.units[k].up();
        if self.held_for(arm, down) >= secs {
            self.rise_again(k);
            self.units[k].ai_vars[9] = 1;
            self.held_for(arm, false);
        }
    }
    fn erase_foes(&mut self) {
        for k in self.foes().collect::<Vec<_>>() {
            let u = &mut self.units[k];
            u.hidden = false;
            u.hp = 0;
            u.cond = vec![(KO(), 0)];
        }
    }
    /// The bosses' own checks, as the original's functions of `Current` have
    /// them (MECHANICS.md, "The bosses' own scripts").
    fn boss_call(&mut self, g: &mut Game, name: &str) -> bool {
        match name {
            // Ultros at the falls' four places: his script says where he comes
            // up next (9) and what he says there (8).
            "オルトロス移動チェック" => {
                let all: Vec<usize> = self.foes().collect();
                if let Some(&k) = all.iter().find(|&&k| !self.units[k].has(67) && self.units[k].ai_vars[9] != 0 && self.units[k].up()) {
                    let vars = self.units[k].ai_vars;
                    (self.side_vars[1], self.side_vars[2], self.side_vars[3]) = (self.units[k].place + 1, vars[9], vars[8]);
                    for &j in &all {
                        let v = &mut self.units[j].ai_vars;
                        (v[8], v[9]) = (0, 0);
                    }
                    if let Some(j) = self.named(g, 2, vars[9]) {
                        let from = self.units[k].ai_vars;
                        self.units[j].ai_vars[..11].copy_from_slice(&from[..11]);
                    }
                }
            }
            "オルトロス移動アクションOut" => {
                self.story.goes_on = true;
                let seen = self.foes().find(|&k| !self.units[k].has(67));
                if let Some(k) = seen {
                    self.units[k].ai_vars[14] = 1;
                    self.dive(k, 67, true);
                }
            }
            "オルトロス移動アクションIn" => {
                if let Some(k) = self.named(g, 2, self.side_vars[2]) {
                    self.dive(k, 67, false);
                }
                (self.side_vars[1], self.side_vars[2]) = (0, 0);
            }
            "オルトロス移動後処理" => {
                self.story.goes_on = false;
                let seen = self.foes().find(|&k| !self.units[k].has(67));
                if let Some(k) = seen {
                    let say: &[i32] = match self.side_vars[3] {
                        1 | 6 => &[1118],
                        2 | 7 => &[1116, 1117],
                        3 => &[1122],
                        4 => &[1121],
                        5 => &[1119, 1120],
                        8 => &[1115],
                        _ => &[],
                    };
                    for &ab in say {
                        self.cast(g, k, ab, k, None);
                    }
                    self.units[k].ai_vars[8] = 0;
                }
            }
            "オルトロスバトル終了時処理" => {
                let seen = self.foes().find(|&k| !self.units[k].has(67) && self.units[k].hp <= 0);
                if let Some(k) = seen {
                    if self.units[k].ai_vars[11] == 0 {
                        for j in self.foes().collect::<Vec<_>>() {
                            self.units[j].ai_vars[11] = 1;
                        }
                        self.cast(g, k, 1123, k, None);
                        self.cast(g, k, 1124, k, None);
                        self.erase_foes();
                    }
                }
            }
            // Ifrit and Shiva take turns.
            "イフリート・シヴァ移動チェック" => {
                let all: Vec<usize> = self.foes().collect();
                let next = all.iter().copied().find(|&k| self.units[k].has(67));
                let now = all.iter().copied().find(|&k| self.units[k].ai_vars[9] == 1 && self.units[k].up());
                if let (Some(n), Some(k)) = (next, now) {
                    self.side_vars[2] = self.units[n].place + 1;
                    for &j in &all {
                        self.units[j].ai_vars[9] = 0;
                    }
                    self.dive(k, 67, true);
                    self.story.goes_on = true;
                    self.side_vars[1] = 1;
                }
            }
            "イフリート・シヴァ出現アクション" => {
                if let Some(k) = self.named(g, 2, self.side_vars[2]) {
                    self.dive(k, 67, false);
                }
                self.story.goes_on = false;
                (self.side_vars[1], self.side_vars[2]) = (0, 0);
            }
            // Number 128's blades and Inferno's arms.
            "No128戦復活可能チェック" => {
                self.reborn(268, 320, 20.0);
                self.reborn(268, 321, 40.0);
            }
            "インフェルノ敵チェック" => {
                self.reborn(269, 322, 40.0);
                self.reborn(269, 323, 60.0);
            }
            // The Air Force calls its bit once the laser is gone; the wave
            // cannon tells the bit to go.
            "エアフォース生存チェック" => {
                let laser = self.kind(326).iter().any(|&k| !self.units[k].up());
                if let Some(&k) = self.kind(276).first() {
                    if self.units[k].ai_vars[8] == 1 {
                        for b in self.kind(327) {
                            self.units[b].ai_vars[9] = 1;
                        }
                    }
                    if laser && self.units[k].ai_vars[9] != 1 {
                        self.units[k].ai_vars[9] = 1;
                    }
                }
            }
            // Eighty seconds after the last Erebus Hidon may call them again.
            "ヒドゥン敵チェック" => {
                let some = [295, 353, 354, 355].iter().any(|&m| self.kind(m).iter().any(|&k| self.units[k].up()));
                if let Some(&k) = self.kind(292).first() {
                    if self.held_for(292, !some && self.units[k].ai_vars[9] != 1) > 80.0 {
                        self.units[k].ai_vars[9] = 1;
                    }
                }
            }
            // The Presenter draws its head in after two blows, for 20 s.
            "プレゼンター頭非表示チェック" => {
                let head = self.kind(310).first().copied();
                if self.kind(258).iter().any(|&k| !self.units[k].up()) {
                    self.side_vars[2] = 2;
                } else if head.is_some_and(|k| self.units[k].up() && self.units[k].ai_vars[1] >= 2) {
                    self.side_vars[2] = 1;
                }
            }
            "プレゼンター頭表示チェック" => {
                if self.held_for(310, true) >= 20.0 {
                    self.held_for(310, false);
                    if let Some(k) = self.kind(310).first().copied().filter(|&k| self.units[k].hp > 0) {
                        self.units[k].ai_vars[1] = 0;
                        self.side_vars[2] = 3;
                    }
                }
            }
            "プレゼンター死亡チェック" => {
                let all: Vec<usize> = self.kind(310).into_iter().chain(self.kind(258)).collect();
                if all.iter().any(|&k| self.units[k].hp <= 0) {
                    for k in all {
                        if self.units[k].hidden {
                            self.dive(k, 67, false);
                        }
                    }
                }
            }
            "ResetATBGaugeAllEnemy" => {
                for k in self.foes().collect::<Vec<_>>() {
                    if let Some(a) = self.atb.get_mut(k) {
                        *a = 0.0;
                    }
                }
            }
            // The painting's two faces; one falls, both fall.
            "チャダルヌーク切り替え処理" => {
                let all: Vec<usize> = self.foes().collect();
                if let Some(k) = all.iter().copied().find(|&k| !self.units[k].hidden && self.units[k].hp <= 0) {
                    if self.units[k].ai_vars[5] == 0 {
                        self.units[k].ai_vars[5] = 1;
                        self.cast(g, k, 1164, k, None);
                        self.cast(g, k, 1165, k, None);
                        self.erase_foes();
                    }
                } else if let (Some(k), Some(n)) = (all.iter().copied().find(|&k| self.units[k].ai_vars[9] == 1), all.iter().copied().find(|&k| self.units[k].hidden)) {
                    self.units[k].ai_vars[9] = 0;
                    self.units[n].ai_vars[3] = self.units[k].ai_vars[3];
                    let ((x, y), (nx, ny)) = ((self.units[k].x, self.units[k].y), (self.units[n].x, self.units[n].y));
                    self.cast(g, k, if self.units[k].monster == 329 { 1108 } else { 1107 }, k, None);
                    self.dive(k, 84, true);
                    self.dive(n, 84, false);
                    (self.units[k].x, self.units[k].y, self.units[n].x, self.units[n].y) = (nx, ny, x, y);
                }
            }
            "魔神のカウンター処理" => {
                for k in self.kind(296) {
                    if self.units[k].ai_vars[9] == 1 && self.units[k].up() {
                        self.units[k].ai_vars[9] = 0;
                        for ab in [1056, 733, 1155] {
                            self.cast(g, k, ab, k, None);
                        }
                    }
                }
            }
            // Neraffa: Doom for everyone at the start.
            "ネラパ死の宣告" => {
                if let Some(k) = self.kind(281).into_iter().find(|&k| self.units[k].up() && self.units[k].ai_vars[7] == 0) {
                    self.cast(g, k, 1163, k, None);
                    self.units[k].ai_vars[7] = 1;
                    for h in self.heroes_up() {
                        self.cast(g, k, 140, h, None);
                    }
                }
            }
            // Deathgaze keeps its wounds from one meeting to the next.
            "デスゲイズHP設定" => {
                let hp = g.s.svars.get(3).copied().unwrap_or(0);
                if hp > 0 {
                    for k in self.kind(286) {
                        self.units[k].hp = hp.min(self.units[k].mhp);
                    }
                }
            }
            "デスゲイズHP保存" => {
                if let Some(&k) = self.kind(286).first() {
                    if g.s.svars.len() < 4 {
                        g.s.svars.resize(4, 0);
                    }
                    g.s.svars[3] = self.units[k].hp;
                }
            }
            // Nothing but magic and items in the Fanatics' Tower.
            "狂信者の塔状態異常付与" => {
                for k in self.heroes().collect::<Vec<_>>() {
                    if !self.units[k].has(78) {
                        self.units[k].cond.push((78, 0));
                    }
                }
            }
            "魔列車逃走アニメーション開始" => self.story.runs = true,
            // A ghost that possessed someone, or fell, is gone for good.
            "とりつくで離脱" => {
                for k in self.heroes().collect::<Vec<_>>() {
                    let cid = g.s.party[self.units[k].hero.unwrap()].cid;
                    if matches!(cid, 17 | 18) && !self.units[k].up() {
                        self.story.leaves.push(cid);
                    }
                }
            }
            "フンババブレスで離脱" => {
                for cid in std::mem::take(&mut self.story.blown) {
                    self.story.leaves.push(cid);
                    self.side_vars[1] += 1;
                }
            }
            // The Soul Savers are up again a while after both have fallen.
            "ソウルセイバーチェック" => {
                let two = self.kind(360);
                let down = two.iter().all(|&k| !self.units[k].up()) && self.kind(291).iter().any(|&k| self.units[k].up());
                if self.held_for(360, down) >= SOULS_SECS {
                    for k in two {
                        self.rise_again(k);
                    }
                    self.held_for(360, false);
                }
            }
            "敵バトル行動：ヒューリー" => {
                if let Some(k) = self.named(g, 2, 8) {
                    self.cast(g, k, 355, k, None);
                }
            }
            // The second Behemoth King falls on them from behind.
            "キングベヒーモス乱入" => {
                let Some(k) = self.kind(282).first().copied() else { return true };
                if self.units[k].up() {
                    self.story.goes_on = true;
                } else if self.kind(128).is_empty() && !self.heroes_up().is_empty() {
                    self.rest(g, 1.0);
                    self.cast(g, k, 1188, k, None);
                    self.story.turned = true;
                    self.cast(g, k, 1189, k, None);
                    self.story.turned = false;
                    self.units[k].gone = true;
                    // It becomes a back attack (`KingBehemahInBattle`): they
                    // slide across, turn, and it stands behind them. The
                    // rows stay as they were.
                    self.six_cross(g);
                    self.add_foe(g, 128, 6);
                    self.story.goes_on = false;
                }
            }
            // A free tentacle takes someone who is slowed; it lets go after
            // half a minute or when it falls.
            "しょくしゅバトル" => {
                let arms = [284, 317, 318, 319];
                for (a, h, since) in std::mem::take(&mut self.story.held_by) {
                    if self.units[a].up() && self.units[h].up() && self.clock - since < 30.0 {
                        self.story.held_by.push((a, h, since));
                        continue;
                    }
                    if self.units[a].up() {
                        self.cast(g, a, 356, h, None);
                    }
                    self.units[a].ai_vars[7] = 0;
                    self.units[h].cond.retain(|c| c.0 != 63);
                }
                let free: Vec<usize> = self.foes_up().into_iter().filter(|&a| arms.contains(&self.units[a].monster) && !self.story.held_by.iter().any(|b| b.0 == a)).collect();
                let slow: Vec<usize> = self.heroes_up().into_iter().filter(|&h| self.units[h].has(25) && !self.units[h].has(63)).collect();
                if let (false, Some(&h)) = (free.is_empty(), slow.first()) {
                    let a = free[g.rng.range(0, free.len() as i32 - 1) as usize];
                    self.cast(g, a, 337, h, None);
                    if self.units[h].has(63) {
                        self.units[a].ai_vars[7] = 1;
                        self.units[a].ai_vars[3] = self.units[h].hero.map_or(0, |p| g.s.party[p].cid);
                        self.story.held_by.push((a, h, self.clock));
                    }
                }
            }
            _ => return false,
        }
        true
    }
    fn side_call(&mut self, g: &mut Game, l: &Line) {
        let name = l.s[0].as_str();
        if self.boss_call(g, name) {
            return;
        }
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
                    let rate = super::six_time::gauge_pace(g) as f64;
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
            "CheckTimerIsUsing" => self.side_vars[2] = g.s.timer.is_some() as i32,
            "FinishBattleByTimeOut" => self.side_vars[1] = g.s.timer.as_ref().is_some_and(|t| t.0 <= 0.0) as i32,
            "WaitBattleEndEnemyDisappear" => self.rest(g, 0.5),
            _ => {}
        }
    }
}
