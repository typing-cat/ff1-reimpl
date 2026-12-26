# How the game works (rules sheet)

Every rule below was read from the original game: either from its own data
tables (extracted at first start into `gamedata/master/*.csv`) or from the
compiled game code (addresses are in `GameAssembly.dll` of FINAL FANTASY PR,
Unity 2019.4.26f1, IL2CPP). The rebuild's code was written from this sheet.
Anything marked **estimated** could not be read exactly and is a best guess.
The same values are listed in `mechanics.json`.

## The six games on one engine
All six Pixel Remaster games use the same engine, file formats and table
layouts, so one program plays them all. Rules below this section were read
from FINAL FANTASY (I); the later games use their own tables in the same way
unless a rule here says otherwise.
- **Finding the games**: every install folder `FINAL FANTASY … PR` in the
  usual Steam folders (or one named with `--game`). Which game an install is
  comes from its `…_Data` folder name, or from its one `ffN_bgm` music bundle
  (every game carries all six `ffN_se` sound banks).
- **Storing them**: each game's own tables, texts, maps, menus and music go in
  `gamedata/ffN/`. Sound effects (stored by their `se_asset` file name), field
  and battle characters (`mo_`, `bc_`, `wp_ff*`), monsters and backdrops
  (`mn_`, `bg_ff*`) and effect pictures go once into `gamedata/shared/`. The
  games lend each other these (FFV uses `mn_ff4`, `wp_ff1` and `wp_ff6`), and
  their names carry the game they come from, so one copy serves all.
- **New game**: `initialize_data` key `INT_START_MAP_ID` gives the map (value1)
  and the opening event (value2, a row of `script.csv`); `INT_MAP_POINTIN` the
  entry point; `INIT_PARTY_n` the members (rows of `character_status`, in key
  order), `INIT_GIL` the gil, `INIT_ITEM_n` items. Members start with that
  row's level, experience, HP, MP, numbers and equipment, and its name
  (`mes_id_name`). FFIII's four have no names, so the player names them
  (suggestions from `MSG_NAME_LIST_nn`). FFI keeps its own party screen.
- **Pictures of a member**: the `character_asset` row for that member and job
  (FFV dresses each hero differently for every job), else the job's usual row.
- **Menu words**: the games number their system texts differently. A word is
  found by matching its English text in the running game's `system_en.txt`,
  then shown in the chosen language.
- **Joining and leaving**: the scripts ask for it by name, for example
  `パーティ加入：レイラ` (FFII, FFV), `カイン加入` (FFIV) or `メンバー離脱：シャドウ`
  (FFVI). The rebuild matches the Japanese name to `MSG_CHAR_NAME_nn` in
  `system_ja.txt`. Someone who leaves keeps their numbers and comes back as
  they were. FFIII's companions (`同行者`) only walk along.
- **Names in texts**: tags such as `(CECIL)` or `(BARTZ)` become the member's
  current name (`character_default_name`: tag → character). `<CT>` centres a
  line; colour and pause marks (`<C0>`, `<WAIT…>`, `<PRESS>`, `<AUTO_P>`) are
  not drawn.
- **Battle flags** (`monster_party.battle_flag_group_id` → `battle_flag_group`):
  the names come from the game's code (`Last.Defaine.Master.BattleFlagType`):
  LoseEvent, Auto, NoResultNoSave, NoFanfare, WhiteFade, StopFieldBGM,
  FinalBattle, OffAvenger, NoSaveItem, NoFanfareNoResult, NoExp, NoGil, …,
  EventBattleNoBackTitle. Their numbers are taken in that order from 1
  (**estimated**; FFII's opening fight has 1, 3 and 14, which fits a fight
  meant to be lost). A lost fight with LoseEvent goes on with the story, the
  party getting up with at least 1 HP. NoExp and NoGil give none.
- **Fights the story plays by itself** (flag Auto, e.g. FFIV's Red Wings
  fights against the Floating Eyeballs and Zu): `monster_party.script_name`
  is a `script` row whose file (`ai/sc_b_*.json`) is run line by line instead
  of the player's orders. `Call`/`Return`/`Exit` steer, `Wait` pauses,
  `PlaySE` plays, `BattleAction [side, who, ability, target side, target]`
  makes someone act (side 1 = party by character number, side 2 = monsters
  by place 1-9, ability 1 = attack, 0 = first standing target) and
  `BattleCondition [side, who, condition]` gives a condition (0 = all; 5 = KO
  ends the fight). There is no auto-battle switch in such fights.
  NoResultNoSave and NoFanfareNoResult skip the spoils window (no experience,
  gil, items or new levels); the fanfare plays unless NoFanfare or
  NoFanfareNoResult is set (**estimated**). `ATBGaugeMax`, `BattleAnim` and
  the AI hooks (`ExecBattleAI`, `SyncBattleAI`) are not drawn.
- **Victory and defeat music**: `game_constant_int` `BGM_BATTLE_WIN` and
  `BGM_BATTLE_LOSE` (0 = no tune). The later games' title tunes are not known
  yet, so their title screens stay quiet rather than play a wrong tune.
- **Levels (FFIII–FFVI)**: experience from `exp_table` by the member's
  `growth_curve_group_id` and level. Each new level's `growth_curve` row adds
  to the numbers; `insert_type_1` 1 adds `hp_value1`/`mp_value1`, 2 adds a
  random amount between the two values, 3 sets a base that grows with stamina
  (FFV) (**estimated** from the tables' shape). FFII has no levels.
- **Later games' script lines**: `ResetFlag`; `Lerp` (a straight move to a spot
  in a set time, with an animation); branches by the leader, by who is in the
  party, by party size, by an entity being shown and by the way the leader
  faces; `AreaLocalVariable` numbers; `SetRandomValue`; `SetTimer` /
  `FinishTimer` (a countdown, its script plays at zero, shown top right);
  `Tag ITEM_N`; `RemoveItem`; `AddCondition`; `SubtractionHP`; `ShowPlayer`.
  Vehicles, the airship's scripted flights, screen effects and the later
  games' own requests (`SysCall`) are not done yet.
- **The view from the air** (`ChangeView 1` in a scene, or `ChangeMap` with
  its third number 1 onto a world map; `ChangeView 0`, a map change or the
  scene's end turns it off; used by FFI's opening over Cornelia, FFIV's Red
  Wings flights and many later airship scenes): the world map seen from a
  tilted camera, bending away to a horizon. Fitted to the owner's screenshots
  of FFIV's opening (`reference/screenshots/ff4`, 2026-12-22): the camera's
  point is mid-screen; the airships' shadows 0, 1 and 2 tiles behind it lie
  on rows 121, 139 and 160 (of 240) and spread 24 and 49.5 dots a side; the
  sky meets the ground on row 23. A camera looking 51.4° down from 176.5 map
  dots away, focal length 245.4 rows, over ground that bends down with radius
  455.5 dots (a cylinder) matches all of these within a dot; every screen row
  is worked out from it once. (The anim log shows the original's own camera
  has a 60° view and stands 119 dots up and 118 back, on a bent mesh not
  logged; a plain 3D placement of its airships does not match the
  screenshots, so the fitted one is used.)
- **Its sky** comes from the `world_skybox` bundle:
  `bird_view_skybox_<map>_normal.png` (a 256×16 cloud strip) from one row above
  the top, a row per row, 1.25 times wide, drifting 3 dots a second; lightened
  towards the horizon by `bird_view_skyfog_…` (8 picture rows per screen
  row); the ground is hazed from the horizon down by `bird_view_fogtex_…`
  (3.5 picture rows per screen row). `SysCall` `暗雲スカイボックス` switches to
  the `_dark` set (FFI's storm clouds), `通常スカイボックス` back. The sea there
  is the world sea's own pattern without its sun and swell; past 4 dots of map
  per screen dot every tile shows its average colour.
- **In that view** only the party, the scene's flyers (`birdview_puppet`
  entities, such as the Red Wings' five airships in a V) and the buildings
  standing on the map (`object_type` 5: castles and towers, such as Baron
  Castle, upright like the party) are seen. Flyers
  float 39 times the ground's size above their shadows and show 0.74 times it
  (from the screenshots: the ships sit 54, 57 and 61 rows above shadows where
  the ground shows 1.39, 1.47 and 1.56 times). `MoveBirdView` moves them like
  `Move` (direction, tiles, speed), so they keep pace with the camera. While
  the view is on, everyone moves 3.1 times slower than the same speed on the
  flat map: in the owner's log of the opening (20261222-175641) the camera
  climbs 120 dots every 22.5 frames at 0.062 s a frame, about 5.3 tiles a
  second, and the Red Wings are still flying north near tile row 150 when the
  picture fades to white. The shared field set's engine drone (`se_asset.se_name` `ff0_field`, such as
  FFIV's propeller) is not played while the view is on: the original's
  opening starts on its music alone (owner's report).
- **Changing grounds** (regions such as FFIV's 開いた山, the mountain opened to
  the underworld) show their closed or open picture from the air as on the
  flat map.
- **Tilting** (`ChangeView` with its second number 1): the camera turns
  between the view from the air and the flat map over 0.5 s (owner's burst of
  the landing at Baron, 2026-12-22 18:17:49.25 to 49.79): it looks further
  down until straight down, moves back until the map shows dot for dot, the
  ground stops bending, the sky goes up out of sight where the ground's far
  edge passes the top, the haze thins away, and flyers come down onto their
  spots at their flat-map size. A time after it (first decimal) is waited for.
- **Sepia** (`ScreenEffect 1`, `ScreenEffect 0` or a map change ends it; FFIV's
  memory of the raid on Mysidia): the map, and the colour around it, toned
  sepia while people stay in colour. Read off the screenshots: a colour's
  brightness L becomes 0.795 L + 45.3, shown as dark brown (77,52,37) at 58,
  (117,87,63) at 93, (162,129,93) at 135, (200,163,118) at 169, (254,212,155)
  at 218 and pale yellow (255,255,195) at 248. Other `ScreenEffect` kinds
  (2, 3: used by FFII, FFIV and FFVI) are not done yet.
- **The colour around a map** is its tile group's `backdrop` property
  (`#aarrggbb`; FFIV uses 15 or so, such as `#ff101010` for the crystal room).
- **The original's field view** in the FFIV screenshots (2560×1600) shows
  7.8 screen dots per map dot, about 328×206 dots of map.
- **Story actors** (FFIV): entity −N in a scene is the character drawn by
  `character_asset` N (−3 Kain, −2 Rosa, −6 Cecil as a dark knight), made
  hidden when a scene first moves it. Placing the leader or an actor in a
  pose (`SetPos` with an animation name) brings them into view: the throne
  room scene at Baron hides Cecil, then places him at the door, and never
  shows him otherwise.
- **Cued pictures**: `CueAnim` on a changing ground (doors, the storage
  room's gate at Baron) sets it to the point of its animation given by its
  first decimal: 0 shut, 1 open. Each visit's map script cues the storeroom
  door shut until its switch has been pressed (ScenarioFlag2 27).
- **Chests**: a chest says its own words (`message_key`, in FFIV "The chest
  contained …!" or "Found …."); FFI's words are used when it has none. FFIV
  has no words for an opened chest and says nothing.
- **Parked people**: scenes park people and craft just off the edge of a map
  until they are needed (soldiers beside the Red Wings' deck at x −1, the
  later airships past the world map's edge). Standing there, outside the map,
  they are not drawn, even on maps that wrap.

## Movement and camera
- Tiles are 16×16 pixels. The game shows 320×240 pixels, doubled to 640×480.
- The original takes 0.24 s a tile divided by a speed multiplier
  (0x180e91db0, 0x180e91c30): walking 1.2 (80 pixels a second), dashing and
  ship 2.4, airship 4.0. At 60 pictures a second that is an uneven number of
  pixels per picture, which stutters, so the owner asked for other speeds.
- **This rebuild's speeds** (owner's choice): walking 60 pixels a second, or
  120 with "Walking Speed: Fast" in Configuration; ship 120; airship 240.
  Every picture moves the map by exactly 1, 2 or 4 pixels.
- Fast walking: hold Back, or set "Default Speed" to Run (then Back walks).
  It doubles the walking speed and works in towns and dungeons only, never on
  the world map.
- The walking picture follows the step itself (anim log of the original,
  walking and running in a town): the first picture of the pair (`WalkB_01`,
  `Default_01`, ...) from the start of each tile, the second from its middle,
  so it changes twice a tile at any speed. Standing shows the second picture.
- The same log shows the original walking 16 dots in 6 frames at 30 frames a
  second (80 dots a second, as the code says); the rebuild keeps the owner's
  60.
- People who walk by themselves (`move_type` 2 stroll, 3 follow a drawn line)
  take a tile in the seconds of their speed number: 1 0.24, 2 0.48, 4 0.96,
  8 1.92, 15 0.096, 26 0.08 (`PropertyNpc.ConvertPropertyToData`; 2 measured
  in FFVI's Jidoor). After each step they pause by `move_interval_id`: none,
  3.15, 1.575, 6.3, 9.45, 0.1 or 0.2 s, times 0.8 to 1.2 drawn anew each time
  (Jidoor: 1.26 to 1.89 s for number 2). Someone with no way to go tries again
  at once.
- Type 1 stays put. Outside FFVI those with type 1 or `idling` set step in
  place, 0.2 s a picture.
- A glide (`Lerp`) can hop: 4 h (t - t²) dots up, h its second number, t from
  0 to 1 over its time; the shadow (`shadow_mo`) stays on the ground and shows
  only then. Its third number less 1 is the layer it ends on: someone going up
  changes layer at once, someone going down on arrival (case `jump-rocks`).
- The lights in FFVI's mine: OK counts when the red one is on the tile ahead,
  within 8 dots along its way (`Current.CheckShineRoute`); else fight 380 or
  381. Nobody can walk while flag 3:47 is set.
- Two directions together walk diagonally, one tile each way (0x180963560),
  and the party faces left or right (0x180e89da0). The original takes √2 times
  as long for it (0x180e88610); here it takes as long as a straight step, to
  stay on whole pixels. Vehicles do the same.
- When the diagonal is closed the party slides along the wall instead. It
  never cuts a corner, squeezes past a person or changes vehicle on a
  diagonal (**estimated**: the original's corner rule was not read).
- The camera stays centred on the party leader, but never goes past the edges
  of a town or cave (0x1802ece50): there the view stops and the party walks on
  alone. A place smaller than the screen sits in the middle (**estimated**).
  Maps that wrap around, such as the 256×256 world map, have no such edges.
- Forests on the world map (ground types 7 and 9, set in the original's
  TransportationEvent 0x180384590): a walker standing there has the lower
  37.5% of its figure drawn at 56.25% strength, so the legs show faintly
  through the trees (FieldCharaEntity.ConversionSemiTransparentBody
  0x1807e8be0 and the materials FieldCharaEntityBody/Head, split by
  `_AlphaThreshold` 0.375). The square under the walker's middle decides
  (**estimated**: when the original checks was not read).
- Invisible walls (map objects of kind 19) stop only the ways of travel they
  list in `target_transportation_ids`; one that lists none stops every way
  (PropertyEntity.CheckTargetTransportationIds 0x1805301d0). That is how the
  broken bridge north of Cornelia stays shut: the world map's script loads the
  wall `ev_e_0005` until scenario flag 6 (the first boss beaten) is set, then
  the bridge-building scene `ev_e_0006` takes its place.
- Ways to travel (`transportation.csv`): on foot, canoe (rivers), ship (sea,
  docks only at ports), airship (lands on grass). The airship has no
  encounters.

## Random encounters
- On entering a map, the steps needed are `Random.Range(min, max+1)` from
  `map.csv` `required_steps_min/max` (EncounterLot 0x180269c80).
- Each step adds the ground's value (`foot_information.csv`
  `subtract_steps`, 6 on the world map; dungeons use `map.csv`). A battle
  starts when the total reaches the need (0x180269390, 0x180269350).
- World map monsters come from `encount_area.csv` by area cell and ground
  type; dungeons use the map's `monster_set_id`. The group is picked by the
  weights in `monster_set.csv`.
- Opening of a battle (`game_constant_int.csv`), normal / first strike /
  ambush: party level higher and walking 75/20/5, dashing 85/10/5; otherwise
  90/5/5. Which side is "higher" is **estimated** as the party's average
  level against the enemies' average level.

## How a fight begins
Which opening plays comes from `encount_effect.csv`; the timing and pictures
come from the game's own `encount_*` effect files. All play sound 13 while the
field's music fades in 0.2 s.
- **World map** (`encount_screenscale`, 1.2 s): the view blinks to a quarter
  of its brightness at 0.03-0.07 s, then zooms: size 1, out to 1/0.4 at
  0.23 s, in to 1.5 at 0.37 s, and right in (0.1) by 0.87 s. The party's figure
  keeps its size until 0.62 s. The battle scene shrinks from 3 times to normal
  size between 0.7 and 0.95 s; music starts at 0.82 s.
- **Everywhere else** (`encount_dungeon`, 1.33 s): the view turns 23.3° and
  grows to 2.4 times while rows of falling white dots wipe it away from top to
  bottom, leaving black that clears between 0.73 and 1.2 s. The battle scene
  shrinks from 1.5 times to normal; music starts at 0.73 s.
- **Bosses started by the script instruction `EncountBoss`**
  (`encount_bossec`, 2.7 s): the view rushes toward a point just below the
  middle, whitens from 0.8 to 1.17 s, then a blue light crosses a black screen
  and uncovers the battle. Music starts at 1.13 s, the boss appears from 1.57 s.
- On a wider screen (720 or 854 across) these openings cover the whole
  picture, not just its middle 640: the falling squares are born on a sheet
  512 units wide, wider than a 4:3 screen, and are drawn out to the edges.
- A fight whose formation has no tune of its own (`battle_bgm_asset_id` 0,
  such as the Red Wings' fights in FFIV's opening) keeps the music that is
  playing and ends without the victory fanfare cutting it.
- Then the enemies slide in from the left by half a screen in 0.29 s and the
  party from the right in 0.47 s. The twelve monsters with `in_type_id` 6 do
  not slide: they fade in over 1 s, from dark to full brightness.

## Fighting (physical attacks) — CalcExecuteFF1.PhysicalExecution 0x18056f7b0
- Start from a hit value of 205. A blind attacker: −40 hit and the target's
  evasion +40; a blind target: +40 hit, evasion −40.
- A weapon that is strong against the target's kind or weakness: +40 hit and
  +4 attack.
- A sleeping or paralysed target: attack ×1.25 and evasion is not used;
  otherwise hit = hit + accuracy − evasion. Hit stays between 1 and 255.
- Each swing rolls 0..200; it lands if the roll ≤ hit. Damage is
  max(A + random(0..A) − defence, 1) with A capped at 255; a roll ≤ the
  critical rate adds A again.
- Swings: accuracy/32 + 1, up to 8; unarmed Monk/Master swing twice as often
  (up to 16) (0x18037ef80).
- Attack = weapon + STR/2 (0x18037f5e0); unarmed Monk STR/2 + VIT×0.75,
  unarmed Master STR/2 + VIT. Accuracy = weapon + base + agility
  (0x18037ee90). Critical rate = the weapon's, or the level for unarmed
  Monk/Master (0x18037eef0).
- Defending halves damage (minimum 1). Damage shown is at most 9999.
- An extra effect on a weapon/monster hit is tried once, on the first landed
  swing: 100 − magic evasion (0 if resisted), at least 1, against 0..200
  (0x18056a830).

## Battle animation
- Every monster has a shadow on the ground at its feet: its own figure upside
  down, squashed to an eighth of its height, black at 37.5 %, lying across the
  line of its feet (two thirds above it, behind the figure) and 3 dots to the
  right (seen on the reference pictures; the game's `LastShadowMatrial` draws
  it; the sizes are **estimated**).
- A foe never steps out of its place. Before it acts it flashes twice: 0.1 s
  in reversed grey (bright parts dark), then 0.1 s as usual
  (BattleEnemyAnimatorBase.MoveFront 0x180405f90 and its update 0x180407c20:
  `_Color1` white, `_Color2` black, `_ColorWeight` 1 then 0, 0.2 s a flash).
- A hero who attacks steps forward and swings: a raised pose with the weapon
  up for 0.1 s, then the strike for 0.13 s (BattlePlayerAnimatorBase
  ReadyRightAttack 0x18040ee90 and RightAttack 0x18040f090; times from the
  battle anim log). A second swing raises the weapon for only a frame or two.
  The weapon sweeps through its three swing pictures during the strike
  (**estimated**: the weapon's own picture timing was not read).
- Every strike starts its own hit spark (0.4 s for the white slash), so two
  swings show two overlapping sparks. The damage shows 0.14 s after the last
  spark is gone.
- "2 HITS" (the game's own digits and HIT/HITS pictures) stands over the
  target from the first swing, or from a foe's first flash, until the damage
  shows.
- Damage numbers use the game's own digit pictures, drawn at 5/6 of the size
  of the other battle pictures. Each digit hops 13 dots up and back by
  0.165 s, then 3 dots, still by 0.3 s; each digit starts one frame (0.033 s)
  after the one on its left; the number goes after 0.7 s. Healing numbers are
  the same digits in green (**estimated** colour).
- The next fighter moves about 0.36 s after a number leaves (stepping back
  and forward included).
- A spell's name stays at the top until its numbers show.
- The command window slides in from the left at each hero's turn, 53 dots of
  this screen in 0.26 s, easing in and out.
- Number of swings shown, from the attacker's number of blows
  (BattleUtility.GetSwingTimes 0x18086c2c0, table set in 0x1802ea3e0):
  1 blow one swing, up to 6 two, up to 11 three, more four. So fighters
  with several blows (often the Warrior and Thief) swing twice in quick
  succession while the mages swing once. Unarmed Monks punch with each hand in
  turn.
- These times are the original's at the usual battle speed and shrink or grow
  with the "Battle Speed" setting.

## Health and armour
- HP up to 999; stats up to 99; attack/defence/accuracy/evasion up to 255
  (`game_constant_int.csv`).
- Evasion = armour + base + agility − armour weight (0x18037f2e0). Magic
  evasion = armour + base (0x18037f3d0). Unarmoured Monk/Master get defence
  from VIT (0x18037f080).
- Level up (StatusUpProvider 0x180381cb0): HP + VIT/4 + 1, plus 20–25 more on
  the growth table's strong levels or on a 1-in-7 roll (top end of that
  range **estimated**). Each stat adds the table value, or has a 1-in-7
  chance of +1. Spell charges rise with the table, at most 9 (Knight and
  Ninja at most 4).
- Poison: in battle max(1, max HP/16) a turn (0x180461880); on the field 1
  HP a step. Lava floors (`damage.json`) also hurt on each step.

## Magic
- Damage spells (0x18056ba80): m = INT/10 below 50 INT, otherwise
  (INT−50)/16 + 5 (at least 1); damage = m × power + (luck + INT)/2 +
  random(0..luck)/2. Hit = 148 + accuracy − magic evasion; on a hit add
  INT/5. Resisted: half. Weak: ×1.5 (**estimated**, the constant was not
  read back). Heroes with magic evasion under 100 take 1/8 less, under 200
  1/4 less, otherwise half.
- Healing (0x180573810): (INT + power) × rank + random(0..luck)/2 − 1.
- Status spells (0x1805692e0): 148 (+40 if weak, 0 if resisted) + accuracy −
  magic evasion, against 0..200.
- Death/stun/blind "unique" effects (0x180573ec0): work if not resisted and
  the target has 300 HP or less.

## Enemies
- Enemies pick a hero with weights 100/50/25/25 by party slot
  (0x18086f730, `ENEMY_TARGET_RATE_1..4`).
- What each monster does comes from `monster_ai_script.csv`.
- With 1..9 enemies, at most 1,2,3,4,4,5,5,6,6 enemy actions run in a row
  (ActLimitEnemey 0x180416850).
- Turn order: agility + random(0..40), highest first (**estimated**:
  BattleProgressTurn was not fully read).

## Spell and combat effects
- Every effect is the original's own: the extractor reads all of the game's
  battle effect bundles (particles, animation, shapes, pictures, colour
  changes) into `gamedata/effect/`, and `src/fx.rs` plays them. Which one
  belongs to a spell, weapon or monster is in the game's own tables
  (`ability.csv`, `weapon.csv`, `monster.csv`, `condition.csv`:
  `battle_effect_asset_id`).
- White and black magic first show the glow around the caster (effects 1 and
  2 of `battle_effect_asset.csv`, sounds 201 and 202), then the spell.
- Poison, sleep, silence, petrify, haste and so on keep the original's mark on
  whoever has them (`condition.csv`), one at a time, the latest first.
- The original draws for a wide screen. Here the effects keep their size and
  sit around the same middle; only the tidal wave is stretched a little in
  height so it covers the taller 4:3 picture.
- Random parts (sparks, smoke) fall differently each time, as in the original.
- Damage numbers use the same letters and size as the rest of the battle
  screen.

## Water, fire and other effects on the maps
All pictures and settings here are the original's; `src/water.rs` and
`src/field.rs` put them together the way its water shaders do.
- Sea: the wave pattern (`bg_far_sea_tex`) sways up to 16 dots each way, a
  noise picture nudges single dots by up to 2, and slow bands of light and a
  bright patch at the lower right of the screen lighten it. Compared with eight
  reference pictures, the colours differ by about 2 % on average.
- Rivers and lakes on the world map use a pattern of their own
  (`bg_far_river_tex`); a small guide picture says where they begin.
- The stormy sea of the opening has its own settings ("荒れた海").
- Water and lava in towns and caves: the ground below is bent by up to about two
  dots, tinted, mirrors the sky and glints. Every map brings its own settings
  (`WaterGroup` in `tilemap.json`); missing ones use the defaults of
  the original's `MapWaterLayerProperty`.
- III, V and VI have a later water shader: the ground under water first keeps
  only part of its colour and light (`base_color_saturation`, `_brightness`;
  0.78 and 0.45 unless set, 1 and 1 in V), and `_WaterColor`'s alpha is how
  much of all the water shows. I, II and IV have no such step.
- The water tiles are signs, not pictures: alpha says water, blue how open to
  the sky, green that it falls (the ground trembles within its tile, streaks
  run down), red that there is none after all (cases `jump-rocks`,
  `waterfall`).
- Fountains, torches, the world map's waterfall, crystals and the lights of the
  story are the game's `ef_ff1_*` effects, placed by the maps
  (`mapobject.csv`). `play_on_awake` starts them by themselves, `screen` puts
  them in front of the whole picture, as with the four crystals of the opening.
- A scene waiting on a map effect (`PlayAnim` on an effect entity) waits as
  long as the effect actually runs, times its repeats: the three sword strokes
  of FFIV's memory of Mysidia take 0.45 s each (the original's log 075506:
  shakes 10.05, 15.91 and 23.74 s after the map appears, about 0.6 s each).
- Before each attack of the sepia memory of Mysidia (from a `ColorFade` to
  dark while sepia is on until the screen starts to shake) the fades,
  flickers and the scene's own waits play 3 times faster than its script's
  times; the attack from the shaking on (slash, sound, the light coming
  back) keeps its usual pace
  (owner's requests, 2026-12-22).
- Dots that move in their system's own scaled space feel gravity divided by
  that scale (Unity turns it with the world-to-local matrix). FFIV's torch
  embers (`ef_ff4_m_002` "Sparkle", gravity -2.97, scaled 7 times upwards)
  so rise about 18 dots before they die, as the owner's burst of Baron's gate
  (20261222-181758) shows, not 120.
- A map effect is filmed by its own camera, so nothing of it shows farther
  from its spot than that camera's orthographic size. The size is read from
  each effect's prefab: mostly 64, so the embers of Baron's gate torches rise
  only to the banners. FFVI's Narshe chimney smoke (ef_ff6_m_001) has 128, so
  it drifts twice as far. The anim log shows the same sizes: 16, 32 and 64.
- The width of the fountain's jet was measured on the reference pictures, as
  the game engine's own rule for it isn't written down in the game's files.

## Scoring and rewards
- Experience: all beaten enemies' exp, shared by the heroes still standing;
  gil: their gil added up (BattleAddExpPlug 0x1809cf5b0). Config boosts:
  ×0, ×0.5, ×1, ×2, ×4.
- Drops use each monster's `drop_rate` and item.
- Limits: 999,999 gil, 99 of each item, level 99.

## Rules and modes
- Escape (BattleFunction16.IsEscape 0x1808ad780): random(0..100) ≤ luck +
  50 when the party's level is higher, + 30 otherwise; boss fights can't be
  fled.
- Game over when the whole party is down; back to the title.
- Inns cost 30/50/100/100/200/300/500 gil, church revival 40/80/200/400/
  750/750 gil (× level) by town (`product.csv`).
- Save anywhere on the world map and at save points; one autosave slot, one
  quick save (anywhere, from the menu) and ten slots.
- Story scenes, chests, doors, shops and people run the original map
  scripts (`sc_*.json`) and event tables.

## Controls
| Action | Keyboard | Pad |
|---|---|---|
| Move | WASD / arrow keys | D-pad / stick |
| Confirm, talk, search | Enter | A |
| Back, cancel (hold to run) | Backspace, Shift or Esc | B |
| Menu | Tab | Y / Start |
| Map; auto-battle; suggested names | Q | X |
| Mini-map on/off | Space | Select |
| Switch party member | 2 and 3 | L1 / R1 |
| Scroll a page | Z and X | L2 / R2 |
| Pause menu (while walking) | X | R2 |
| Walk/run by default | F1 | in Configuration |
| Encounters on/off | F3 | in Configuration |

In battle: left / right turns the command page (Attack, Magic, Items; then
Defend, Flee).

## Sounds
- Menus: moving and confirming both play the short "choice" sound (2), back
  plays "cancel" (902), a refused choice plays "beep" (4). The game's own list
  of system sounds (`SystemSeDefine`) names choice, beep and cancel but no
  separate confirm sound, so confirming with the long "decision" chime (3) was
  dropped (**estimated**: the list's numbers were not read).
- Opening the menu plays the same "choice" sound; closing it plays "cancel".
- Changing maps (entering a town, stairs) makes no sound of its own. A door
  plays the sound its map entry names (`se_id`, usually 9) as it opens and
  falls shut silently; map scripts play every other sound (`PlaySE`).
- Every sound bank's own loop points and volume are kept (the `.sab`
  file's material loop start and end, counted from after the encoder's lead-in,
  and the first entry of its sound list): FFIV's airship propeller loops
  between samples 57218 and 251140 at 0.283 of full volume, so it hums
  quietly under the whole talk on the Red Wings' deck until `StopSE`. The
  extractor writes them to `gamedata/shared/se/extras.csv`.
- A foe leaving a fight plays 15 (`dead02`), or 16 (`boss_dead`, a long
  crumble) when its `disappear_type_id` is not 1; the `boss` mark alone does
  not choose it (the Red Wings' foes in FFIV's opening are marked bosses but
  fade like any other). Foes falling together play it once.
- Riding the ship and airship use the sounds in `transportation.csv` (38,
  941); poison steps 912, harmful floors 5, the start of a fight 13
  (`encount_effect.csv`).

## Screen (HUD)
Compared with the reference screenshots of the original (`reference/`).
- Walking: mini-map at the top right, "Pause Menu" hint at the bottom right.
- The mini-map of towns and caves is the place itself, shrunk: 544 of its
  pixels across, or all of it when it is smaller, but at least 272
  (0x1802e62e0, 0x1802dcb30). Its brightness is turned into a shade between
  dark brown (60, 36, 25) and pale paper (shader Last/MinimapSepiaShader). It
  lies on the game's own paper and frame under a ragged edge
  (`UI_Common_MiniMap*`), and stays centred on the party up to the map's edges.
- Its signs come from the map's own list (`minimap_icon_type`): 6 items,
  7 weapons, 8 armour, 9 white magic, 10 black magic, 11 inn, 3 way out,
  2 stairs, 4 other (0x180381ba0, 0x180398250). The red arrow is the party. On
  this screen everything is half the original's size.
- The large map on the map button uses the game's large sheet of paper, made
  narrower for a 4:3 screen, and always shows the whole place (**estimated**:
  the original can zoom and scroll here).
- Talk (all six games, measured on the owner's FFIV screenshot
  20261222-075536-809): one window 506×122 dots at (66, 31) of the 640×480
  middle, four lines 24 dots apart from 23 dots in, its blue 90 % opaque
  (alpha 230) so the map shows faintly through. The speaker's name sits in a
  small blue tab over the window's top left edge, without the brackets the
  message files put around it. The "more" arrow is in the lower right corner.
- Menu: commands, crystals, time and gil on the left; the four members with HP,
  charges per spell level and experience still needed on the right.
- **Choosing a game**: the logos on white, all at one scale (0.452 of their
  pictures, at the owner's wishes), each
  standing with its underline on the same row so every chosen title takes the
  same place; the neighbours are smaller and fade into the white.
  Nothing else is on the page (no heading, name, dots or arrows), and the
  chosen logo stands in its middle.
- **Menu letters**: every menu (main menu and its screens, shops, saving,
  settings) uses medium letters, about 10 dots tall for capitals: the 5×7
  glyphs' dots placed half as far apart again and joined by one-dot strokes,
  centred on the usual lines (owner's wish, 2026-12-22: the double-size
  letters were too big, the dot-for-dot ones too small). Classes, slot names
  and button names stay small, as in the original. Item and weapon signs
  beside names are 12 dots, the pointing hand 24. FFIV's command rows are 24
  dots apart. Talk windows, battles and the naming screen keep the
  double-size letters.
- **FFIV's order** (`Last.Defaine.User.CorpsId` Front/Back, `INIT_CORPS_1..5`
  = 1 2 1 2 1): places 1, 3 and 5 start in the front row, 2 and 4 in the back.
  In Order the hand goes over all five places, empty ones too; choosing two
  swaps whoever stands there, and left or right changes the formation (every
  place's row swaps, `GetChangeCorpsId`). The face frame is wider than the
  face: a front-row face stands at its right, a back-row face at its left
  (the owner's Order screenshot shows Cecil, in front, at the right with an
  arrow on the left); the chosen member's frame shows the arrow. The member
  standing highest leads on the map. Battles do not use the rows yet.
- FFIV's items: Use, Key Items and Sort along the top (Sort puts the bag in
  the game's own `sort_id` order), the bag in two columns of "name : count".
- FFIV's menu (owner's screenshots 20261222-204526 to 204758): the commands
  alone in a window on the left with time and gil under it; five places for
  the party on the right, the members centred among them, each with their
  face (`Chara/Face/FA_FF4_Pnnn`), job in small letters, name, HP, MP, level
  and experience still needed, and "Current Location" under them.
  - **Status**: face, level, HP, MP and the favoured hand
    (`character_status.dominant_arm` 1 right, 2 left, 3 both); strength,
    agility, stamina, intellect and spirit with the equipment's bonuses;
    attack, accuracy, defence, evasion, magic defence and magic evasion; the
    battle commands (`command_id1..6` → `command.mes_id_name`); experience.
  - The numbers (**estimated**, fitted to the owner's Cecil: Str 13, Agi 10,
    Sta 11, Int 6, Spi 3, level 10, Dark Sword, Dark Shield, Helm, Armor,
    Gloves gives 2 × 15, 82 %, 1 × 17, 22 %, 0 × 1, 1 %; with the sword
    removed 5 and 52 %, with the helm removed defence 13): attack = weapon
    attack + Str/4 + level/4, times 1 + Str/8 + Agi/16; accuracy = the
    weapon's (50 bare-handed) + level/4; defence = armour + Sta/2, times Agi/8
    with a shield; evasion = the armour's evasion (the helm-less screenshot's
    32 % is not explained yet); magic defence = the armour's, times
    (Agi + Int)/32; magic evasion = the armour's + Spi/2.
  - **Equip**: right hand, left hand, arms on the left; head and body on the
    right; the favoured hand is marked "(Favored Hand)". Each hand holds a
    weapon or a shield; Optimal puts the best weapon in the favoured hand and
    a shield in the other. Under them attack, defence and magic defence beside
    accuracy, evasion and magic evasion.
  - **Magic**: members without spells see "Cannot use magic." (MSG_SYSTEM_160);
    others a list of their spells with the MP each costs (`ability.use_value`).
- Accuracy and evasion are kept out of 255 and shown as a percentage, rounded
  down. The reference shows Attack 10, Accuracy 10 %, Defense 1, Evasion 23 %
  for a new Warrior with a Knife, and 14 / 9 % with a Rapier; these sums give
  the same numbers.
- Battle: command window only while choosing, enemy names with counts, party
  names with HP and the chosen command. Two wolves give 12 gil and 48 EXP, 12
  each, as in the reference recording.
- The three rows of a formation stand 39 pixels apart (240-pixel screen),
  measured on two wolves; the spacing of the inner columns is an estimate.

## Hidden passages (FFIII–FFVI)

- Maps with a `hidden_passage.json` mark the places of their secret
  passages. The tiles there take turns between two pictures, each 200 ms
  (FFIV also has some at 300 ms). The first picture hides the passage: an
  empty floor, and plain stone or wall where it goes through a room's side.
  The second shows it see-through: the floor, and the wall at 70%.
- These tiles never loop. Away from the passage they keep the first
  picture. This matches the original in Castle Baron's east tower
  (screenshot 20261223-080935-957), where the passage is invisible.
- While the leader stands in a passage (each joined run of places is one
  passage), its tiles show the second picture. Its cover is then drawn
  under the party, so they are seen walking through. This look is inferred
  from the tile pictures and has not been checked against the original.
- The cover of a closed passage stays drawn even where the roofs are
  lifted (party on the bottom layer). Otherwise the room's wall would show
  a hole.

## Openings, narration and new-game naming (FFII, FFIII, FFVI)

Checked against the originals with the self-tester (`tools/original/drive.sh`).
It plays the real game and takes screenshots, every 2 s through each
opening. Captures are kept outside the build.

- **FFII and FFIII naming.** New Game opens a 2×2 naming screen: picture,
  "Name" and the name box for each of the four. On FFIII, X suggests a
  random name from the game's list that nobody else has. Done (the menu key)
  opens the "Start the game with these names?" question at once. An empty
  name gets the game's own warning. The original's Yes/No starts on No.
  Layout matched against the original's screen, pixel by pixel in
  position.
- **Captions.** FFII's opening calls `SysCall "OP①"…"OP⑩"`; FFIII's calls
  `"PRL：…"` and `"OP：…"`. Each is a line of narration on screen. Which
  text each name shows was matched by reading the original's screen. The
  FFIII captions stay up about 7 s. That is estimated from the screenshots
  (one every 2 s), not measured exactly.
- **FFIII's opening** sequences its scenes with `ScenarioVariable`
  (Calc/Branch). Without it, the opening looped.
- **Message boxes (`Msg`).** i[0] is the style; 3 means no window: white
  text with a shadow, centred near the top, as in FFVI's narration. r[0]
  is the time:
  - 0 waits for the button;
  - above 0, the box closes by itself after that many seconds;
  - below 0, it stays up while the script goes on, until `MsgClose` or the
    end of the scene.

  This is inferred from the scripts and the original's screenshots. It
  matches FFVI's opening, which moves on by itself with no window.
- **Colour wash (`ColorFade`)** tints the map only. People, monsters and
  fires on it keep their own colours. In FFII's burning village (map 14)
  the fires stay bright on the darkened, then red, village.
- **Far backgrounds (`FarBGLayer`).** In the original, a full-screen layer
  draws the picture and scrolls it inside itself. The original's field view
  is 320×180 map pixels (camera `CameraFieldMain`, orthographic size 90).
  For a view whose top-left corner is at (x, y) on the map, the picture's
  corner sits:
  - at −s·(x − offsetx) across, repeating every picture width;
  - at offsety − s·y down, drawn once;

  where s is `h_/v_manual_speed_scale`. This was measured exactly in FFVI
  (maps 609 and 178). The driver read the camera, and parts of the
  screenshots were found pixel for pixel in the picture. Our view is
  taller, so it is lined up on the middle of the screen. Layers that don't
  follow the view at all stay centred.
- **Still different:**
  - FFII's title has no "Extras" entry;
  - the original FFII opening holds about 2 s more black at the start;
  - FFII's ending captions (ED①–④) are not shown.

## Pass through the six openings with the self-tester (2026-12-23)

Each original was driven from New Game to first control with the
self-tester. Its menus were shot, and its sound was recorded through
PipeWire. Our build was then toured to the same point.

- **Volume.** The originals start at Master 100, BGM 5, SFX 5. FFI's
  world-map music measured −25.3 dB mean and its cursor sound −25.9 dB peak
  (`ffmpeg volumedetect`). Ours were about 7 and 15 dB louder. Full volume
  is now `BGM_FULL` 0.59 and `SE_FULL` 0.274, scaled linearly by the slider,
  which starts at 5 like the original's. At 5/5 ours measures the same as
  the original. Old option files are reset to 5/5 once. That the slider is
  linear is assumed.
- **Menus by game** (left column, from the original's own text):
  - FFI: Items, Magic, Equip, Status, Order, Configuration, Quick Save,
    Save, Load.
  - FFII: adds Key Terms after Formation; it is greyed at Altair.
  - FFIII: adds Jobs after Equip; it is greyed until the first crystal.
  - FFVI: Abilities for Magic and Formation for Order. Its column shows
    Time, Steps and Gil.

  The arrow key in the button bar carries the menu's own word for the
  order entry. While the menu is open, the bar starts with "Close Menu".
  Items always has the Use / Key Items / Sort tabs.
- **Party rows.**
  - FFII and FFVI show faces in frames.
  - FFVI writes the class small over the name and shows the level and the
    experience still needed. It leaves MP out for members without any
    (Wedge, Biggs).
  - FFVI's faces follow the member's look: the soldiers share
    `fa_ff6_p019`.
  - FFIII writes the class small, with "Job Level" at the right.
- **Location line.** It adds the map's `map_title` part: "Altar Cave – B3",
  "Altair – Rebel Hideout".
- **Party naming.** FFI's Done key checks the names at once. The notes
  have a Close button, or Back in FFIII.
- **FFII story fight.** After the Black Knights, the party wakes in Altair
  at full HP and MP with no conditions. When Leon leaves, his gear goes to
  the bag, weapons first.
- **FFVI Terra** already knows Cure and Fire. `learning.csv` has no rows 1
  and 2, so these are added when her status is made.
- **FFV** (observed once the owner removed the other project's mod):
  - **Stats.** `character_status` gives only the member's own small
    numbers. The job adds its strength, stamina, agility and magic
    (`job.csv`). HP and MP are the level's `growth_curve` base scaled by
    (stamina + 32) / 32 and (magic + 32) / 32. Bartz as a Freelancer at
    Lv. 1 has 28 strength, 36 HP and 5 MP, as in the original's menu.
  - **Menu.** Jobs and Abilities come after Equip, greyed at first. The
    rows show the battle figure in a frame, with the class on a darker
    band, then "Lv." and "Next".
  - **Inline scenes.** On world maps some scenes exist only inside the
    map's `package.json`, as base64 ("inline"). One is the meteor flying
    over the world, `sc_e_0001_7`. Without it our opening stopped on map 2.
    These scenes are now read from there.
  - **Boko.** `SetVehicle` of a type-11 transportation (the chocobo) puts
    it on the map. The SysCall 乗り物に乗る：チョコボ puts Bartz on it. The
    chocobo:
    - walks the ground its transportation group allows;
    - meets no monsters;
    - runs about twice as fast as walking (original: 11 tiles in 1.5 s
      held);
    - is left standing with the action button, or at an entrance.
  - **Not yet done:** the meteor's flight over the world (AirShip tasks),
    and Bartz riding Boko into the meteor site (the original keeps him on
    the chocobo there until "Boko, wait here").
- **Heroes step forward** when it's their turn for orders, and step back
  once given them (owner). They now slide there over six frames, like the
  step before a swing, instead of jumping. How long each spell effect runs
  before the numbers show differs from effect to effect. It still needs a
  frame burst of each in the original.
- **Still different:**
  - FFII's Status page (weapon skill levels), the Ask/Learn keyword
    system, and the Right Hand / Left Hand equip labels;
  - FFIII's Magic page (Use / Learn / Remove / Exchange), its Status page,
    and job levels (always 1);
  - FFVI's Status page, its Relic slots in Equip, and the "Magic" step
    before the spell list;
  - the Configuration list, which keeps our own settings.

## Lettered music versions (FFIII, FFV, FFVI)

`bgm_asset` names some tracks with letters after the number:
`SWAV_BGM_FF6_01b` (the FFVI opening, played by `sc_e_0001`'s
`PlayBGM 1`), `01ab_Last`, FFIII's `03a`/`54b`, and FFVI's opera tracks
`33_eng` and so on. They used to be read as "no track", so they were never
copied, and the FFVI opening ran silent. The extractor now keeps every
track under its own name (`bgm/01b.hca`), and `loops.csv` is keyed by that
name. Older copies get the missing ones added once (`bgm/names.txt` marks
it). Still not done: `ReadyBGM` and `WaitBgmTiming`, and `PlayBGM`'s
start-at offset (r[1], 72.8 s in the advertising demo).

## FFVI's opening scenes, matched to the original (2026-12-23)

- **Magitek armor.** SysCall 乗り物に乗る (with SetVehicle type 12) puts the party in armor.
  - The armor frame is drawn first. The rider is drawn on top, 14 dots higher, with her lowest 8 rows hidden inside it. This was measured dot for dot on the original's Narshe shot.
  - RideVehicleNPC seats Biggs and Wedge the same way, but they show only once a SetPos places them. The original never shows them at their resting spot on the cliff. 乗り物から降りる takes the armor off.
- **Out of view.** Our field view is 240 rows tall; the original's is 180. A party member placed (SetPos) where the original's view can't see it is drawn further out by our 30 extra rows, and comes back to its real spot over its last 96 dots. So at the original's edge it is at ours: Terra stays hidden below the cliff during the narration, and the riders enter from our bottom edge as they do from the original's.
- **Timed messages.** A message with a positive time splits into pages at each `<AUTO_P>`. Each page shows for its `<WAITnn>` (hex) at 0.45 + 0.24·nn s, fitted to the original: WAIT08 2.4 s, WAIT10 4.2 s, WAIT18 6.2 s. A page without a wait stays as long as its words take to read. The last page holds at least the script's own time.
- **The place's own sound.** PlayEnvSe plays a sound (FFVI's wind, se 949) round and round at its own volume (0.35 for the wind) until StopEnvSe. When the mixer is full, one-off sounds give way to it.
- **Music without loop points plays once.** This covers the FFVI prologue (01, 01a–01c) and FFI's 19/26/28, the same tracks whose HCA files have no loop chunk.
- **The march on Narshe** (map 572, sc_e_0001_4; SysCall スカイボックススクロール：OP):
  - Our bird view runs with a low camera: pitch 50°, distance 138, point on row 154, ground bend as in FFIV. The horizon sits at row 80. The walkers show at 0.74 of the ground's scale.
  - The ground repeats past the 32×32 map. Above the horizon, the skybox picture `nalshe_op` scrolls slowly. The haze is `bird_view_fogtex_nalshe_op`, thinning within a few rows.
  - The snow effect (ef_ff6_e_014) is stretched over the screen. The SysCall holds until the walkers' 117 s Lerps end.
  - The staff names (`op_staff_ja.txt` from the end_roll bundle, English despite its name) show one card at a time, centred near the top of the original's view: role in cyan, name in white, both bold. The first card comes 10.8 s after the fade-in begins, then a new card every 4.8 s, each fading in and out over 0.6 s (timed on the original's shots).

## FFVI's active-time battle, commands and Steal (2026-12-24)

- **Gauges, start, conditions over time:** "Time in FFVI's fights" below. FFV still fills at (speed + 20)/411 of a gauge per second, × 1, 1.5 or 2 by battle speed; starts 0 to 60 % full.
- **Wait mode.** Time stops in submenus and target choice, and flows on the main command list. (FFVI's is done; in FFV ours still stops it on the command list.)
- **Gauge art.** `ui_common_atbgauge01` (frame), `02` (fill), `03` (full).
- **End of round.** FFV: poison and other end-of-round rules come every 6 s.
- **Commands.** Each hero's come from `character_status.command_id1-6`. `release_type` 3 means only in Magitek armor or Trance; 5 means hidden there. Unfinished commands are greyed out (issue #32).
- **Steal.** The chance is level + 50 − the target's level, out of 100 (128 or more always works). The rare item (`steal_content_id1`) comes 1 time in 8, otherwise the common one (`id2`). A monster can be robbed once, and Mug attacks first. These are the SNES rules.
- **Monster AI.** Each StartTable…EndTable is one turn, and the turns come in order. Conditions are taken as not met (issue #34).
- **Shops.** The price is the item's own plus the product row's `coefficient`.

See `docs/ff6/BATTLE.md`.

## FFVI's espers, monster scripts and conditions (2026-12-24, second pass)

- **Condition numbers.** FFII–FFVI number the lasting conditions from 5 (KO 5, Silence 6, Sleep 7, Paralysis 8, Darkness 9, Poison 10, Petrify 11, Confuse 12). FFI numbers them from 4. The rebuild's names (`rules::KO()` …) follow the loaded game.
- **Magic AP** is `monster_party.get_value`. Each spell an esper teaches moves `learning.value2` × AP percent toward 100, and is known at 100. Checked: 1 AP with Ramuh gives Thunder 10 %, Thundara 2 %, Poison 5 %.
- **Summons**: once per hero per battle (SNES rule, estimated). They are named by the content's `mes_id_battle`. The level-up bonus follows the SNES list (estimated).
- **Monster scripts** run as a jump program (docs/ff6/BATTLE.md). 696 is "do nothing". Several Act lines in a table take turns (estimated).
- **Throw and Jump** hit at 1.5 × (estimated). 1000 Needles is 1000 × power. Traveler is steps ÷ power. Gil Toss costs level × 30 per foe and does twice that (estimated).


## FFVI: parties, relics, rows, openings and scenes (2026-12-24, third pass)

- **Parties.** パーティ編成：２/３パーティ forms two or three parties (MSG_SYSTEM_326–328). Each slot keeps its members and where it was left. X or the scripts' ChangePartySlot and OrganizePartySlot switch between them.
- **Relics.** There are two relic places. The amounts follow the SNES rules (estimated): Earring and Hero's Ring +25 % magic, Gigas Glove and Hero's Ring +25 % physical, Hyper Wrist vigor × 1.5, Gauntlet × 1.5, Master's Scroll four blows at half, Thief's Bracer steal × 2, Ward Bangle half the encounters, Molulu's Charm none, Tintinnabulum 1/32 max HP a step, Growth Egg × 2 experience, Dragon Horn 2–4 falls, Sprint Shoes run speed, MP half or 1. Maximum HP rises by 1/8 (Green Beret), 1/4 (Red Cap) or 1/2 (Muscle Belt), MP likewise (Priest's Miter, Minerva Bustier, Crystal Orb): from the items' own texts; how several add up is estimated. The auto-statuses come from `wear_condition_group_id`.
- **Rows.** The back row halves the damage of blows, given and taken, unless the weapon reaches (`weapon.back_flag`).
- **Openings.** `monster_party.battle_pattern1-6` allow normal, back, surrounded, side and first strike; a formation that allows one always opens with it. The weights are 240/8/8/8/16 (estimated); the Alarm Earring removes back and surrounded, and the Gale Hairpin doubles first strike.
- **Casting time.** `ability_wait` × 0.1 s (estimated).
- **Desperation attacks.** 1 in 16 when Attacking below 1/8 HP, once a battle.
- **Commands.** Control 70 % on non-bosses. Bushido climbs a level every 0.5 s. Both are estimated. Blitz, Slot, Dance: "FFVI's orders".
- **Scenes.** The dizzy sway, the ride times and the staff roll's pace are estimated (see mechanics.json).



## FFVI: Narshe and the Whelk, measured against the original (2026-12-24, frame logs)

Both games now write the same frame log: the original's logger (tools/original) and ours (the tour command `log FILE` / `log off`). `tools/compare.py ORIGINAL OURS` rebuilds both frame by frame and prints PASS/FAIL checks in numbers. It passes 5/5 on the opening march and the Narshe exit, and 4/4 on the guards' battle and the Silver Lobo battle.

- **Field walk.** The walking picture changes every 0.15 s of walking at any pace. The cycle is step-S, rest, step, rest, and the first step uses the `-S` picture. Armor sheet mo_ff6_v006_c00: WalkB [02,00], WalkB-S [01,00]. The rider stands 14 dots above the armor's foot (6 above its top), is drawn in front and is cut by 8 rows. Back view WalkB_00; sideways RideL_00/01. Armors show at full alpha on their first frame.
- **Battle in armor.** The armors' feet are at (82,16), (92,−3), (102,−22) in the original's battle units, which is (242,100), (252,119), (262,138) on ours. The rider is 24 above the armor (uv offset 0.25: its top 24 rows), drawn in front. It stands on Idle_00 and walks on WalkL_xx; the armor stands on WalkL_01. An acting armor walks to (target.x + w + 48, target.y) in about 0.37 s, then back. The beam (EF_FF6_FireBeam_A00) starts at the armor's foot + (−11, 14 up).
- **Monster places.** Place s gives col = (s−1)/3 and row = (s−1)%3. The base is (−40 − 35·col − 8·(row−1), 35·(1−row)). Add `monsterN_x/y_position` to get the foot (bottom-centre, y up). This fits all four measured monsters exactly, and it puts Ymir's head (place 2, offset 0,−6) at its shell's mouth (place 5, offset 0,−10).
- **Spoils.** Window 1 holds Gil and EXP. Window 2 has the headers "EXP" and "Next Level in" with a row per member. The items page has a centred heading and lines "name : count". The original's layout is mapped to ours as x·0.6−24, y·0.6+16.
- **One-time tiles.** An event object hidden by its script (Hide) stays spent for that map. It is not fired again until the map lays its layer out afresh. This applies to every game.
- **Riders.** RideVehicleNPC on a scene's actors puts them in armor too, including Biggs and Wedge and the soldiers before the Whelk.
- **Ymir.** Condition 67 is "hidden": the head is out of reach and takes no turns. The shell's script asks whether the head (place 2) is hidden (IsCondition [2, 2, 67, …]). Every ten seconds it hides the head (776: function 9, condition 67) or brings it out (738: function 11). The shell counters with Mega Volt only once its HP is below 50000. Either part's last move, 735 (SM_ERASER), takes the other with it. IsTimerJump counts again from each jump.
- **Effect layers (FFVI).** Layer-4 parts laid on each target are drawn in front of the fighters. Slime's mud figure covers the one it hits: its centre is 30 dots above the machine's foot (measured in the original's Whelk fight, 2026-12-24).
- **Where a machine is hit.** Effects meet a hero in armor at the rider, 24 above the armor's foot; effects the hero starts still leave from the gun port, foot + 14.
- **Ymir's places** in the original: shell (−75,−10), head (−40,−6), exactly what the place grid gives. The head is gone from the screen while hidden.
- **Battle scripts.** A party's `script_name` (sc_b_0011 for the Whelk) runs beside the fight, up to each SyncBattleAI: Branch and Calc on its own variables, Wait, PlaySE, Msg (a window at the bottom, with the speaker) and Hide/ShowBattleUI. A script with any other command is left alone for now (`docs/SWEEP.md` lists them).
- **<PRESS> in messages** (all games): the text stops there until a key, then goes on in the same window.

The whelk log passes 6/6 in `compare.py` (homes, rider-front, foes, beam, walk-up, on-target). `tools/sweep.py` lists, for every game, the script commands, SysCalls, AI commands and battle functions the game's data uses but the rebuild does not handle yet; it writes `docs/SWEEP.md`.

## FFV: jobs, ABP, active time and formulas (2026-12-24, FFV deep dive)

- **Jobs.** Stats are the member's own plus the job's (`job.csv`). Max HP/MP = the level's base (`growth_curve` group 1, shared by everyone) × (Vitality or Magic + 32) / 32. Changing jobs swaps the stats and scales HP and MP.
- **ABP.** `monster_party.get_ap` per standing member, for the job held. Levels are `exp_table` type 101; abilities come from `learning` type 5.
- **Free places.** Freelancer 2, Mime 3, other jobs 1. The Berserker's second place is empty (estimated). Innate abilities per job are from the job descriptions (estimated). The Freelancer and Mime gain mastered jobs' innate abilities (estimated).
- **Magic.** Known by the party; cast by the job's magic commands up to `command_lv`, schools from `ability_group`.
- **Physical damage** (estimated): (weapon + rand(0..atk/8) − defence) × (2 + level × Strength / 128); monsters × `attack_count`; 1/32 critical ×2 ignoring defence; Barehanded attack level × 2 + 3; Two-Handed doubles.
- **Magic damage** (estimated): (power + rand(0..power/8) − magic defence) × (4 + level × Magic / 256).
- **Catch** (estimated): below 1/8 HP, not a boss.
- **Tune speed-up:** 1.4 (PitchBGM's own value, used for BGMテンポアップ too).

See `docs/ff5/`.

## Battle places, measured (2026-12-25, `tests/cases/*/first-battle`)

Feet, in our dots (320 wide, 240 high), as `compare.py` prints them. The battle
camera's height in the log differs by game; `FxQuad2` stands 2 rows above its top.

| Game | Party in front, from a new game | Example formation |
|---|---|---|
| VI | (242,100) (252,119) (262,138): 10 right and 19 down each | party 26: (138,106) (72,124) (120,156) |
| V | (228,73) (238,98): 10 right and 25 down each | party 5, three Nutkins: (85,106) (130,126) (47,141) |
| IV | (252,81) (268,97), two heroes | party 5: (118,81) (60,116) (145,116) (112,151) |
| III | (228,73) (238,98) (248,123) (258,148): 10 right and 25 down each | party 5: (88,96) (128,96) (80,136) (120,136) |
| II | front (220,73), then (256,123) and (262,98); rows and a hero stepping up not told apart yet | party 5: (58,101) (98,101) (50,146) |
| I | (252,80) (260,104) (268,128) (276,152): 8 right and 24 down each | party 5: (83,71) (75,106) (67,141) |

VI is in the code. The others still use the old rows.

## Screen effects (ScreenEffect kind, 0 begin / 1 end; seconds), all games

The presets are read from the running original (driver order `presets`):

| Kind | Preset | In ours |
|---|---|---|
| 0 | `use_raster`, amplitude 0 to 0.5, time scale 0.5, distortion 3 | nothing: a third of a dot |
| 1 | `sepia_ratio` 0 to 1 | the map toned, people in colour |
| 2 | `use_wave`, distortion 4.2 to 0, from the cell given | not yet (II, IV and V use it) |
| 3 | `use_raster`, amplitude 0 to 5, time scale 2, `blur_ratio` 0 to 1 | measured: rows swing 3 dots by sin(0.2333 row - 4 pi t); only green is blurred |

The third and fourth numbers name a cell; only kind 2 uses it.

## Split parties (FFVI)

- ScenarioFlag3 45 lets the party key switch; 41 marks the two defences.
- Foes carry `action_id` 9 and `move_type` 3: they walk the polyline (object
  type 14) with the number `link_object_id`. Meeting a party, or the end of the
  route, plays their script. MapLocalVariable 0 is then the party (0 to 2), or 3
  at the end of the route: the defence is lost. Outside the two defences (Vector's soldiers)
  they turn round at the end.
- Pace: a step, then the pause of `move_interval_id` (3.15 s in the moogles'
  defence, 1.575 s at Narshe). `estimated`
- The moogles' defence begins with party 1 at (14, 15), the others at (13, 14)
  and (15, 14) (original, 2026-12-25).
- Trance is offered once the scene in the esper world has added state 56.

## Gear that teaches (FFVI)

`learning.csv` type 4: worn gear (content id) teaches a spell at `value2` points for each Magic AP, out of 100, as magicite does: Flame, Ice and Thunder Shield their second spell (5), Tortoise Shield, Saucer and Reed Cloak Imp (1), Paladin's Shield Ultima (1), Force Shield Shell (5), Cursed Ring Banish (5).

## FFVI's orders

Read from the original's code, 2026-12-26 (`src/six_orders.rs`).

**Blitz** (`BattleInfomationController`). Pick the technique, then press its buttons, which stay on show, then OK. No time limit. A wrong button starts over; OK too early is move 255, "Incorrect blitz command input!". A diagonal takes either of its two directions. No target is asked for. Auto-battle repeats the technique without buttons.

| Move | Buttons |
|---|---|
| 132 | ← → ← |
| 133 | ↓ ↙ ← |
| 134 | R L ↓ ↑ |
| 135 | ← ↙ ↓ ↘ → |
| 136 | R L R L ↓ ↑ |
| 137 | ↑ ↗ → ↘ ↓ ↙ ← |
| 138 | R L ↑ ↓ → ← |
| 139 | ← ↖ ↑ ↗ → ↘ ↓ ↙ ← |

**Slot** (`SlotInfomationData`, `BattleSlotController`). Sixteen symbols a reel, 0.071 s each, turning from the last to the first (D diamond, C chocobo, B bar, A airship, H Bahamut):
`7CDACDBDHCDADBAH`, `7CHDACHDCABDCABD`, `7HACBDCAHDCABDCD`. A stopped reel rests on the next symbol.
Reels 2 and 3 may help: 1 time in N they look 5 symbols ahead for the first reel's. N for reel 2 / 3: D 1/1, C 1/1, B 256/2, A 256/2, H 64/4, 7 8/32. Reel 3 only helps if 1 and 2 match; if it doesn't help and would match by itself, it slips one further.
Wins: DDD 213, CCC 211, BBB 214, AAA 212, HHH 112, 777 216 (the foes die), 77B 215 (the party dies), anything else 210. Back only before the first stop. Auto-battle draws the win: 213 31.25 %, 210 25, 211 18.75, 212 9.375, 214 6.25, 215 6.055, 112 3.125, 216 0.195.

**Dance** (`ActSelectDance`, `DanceActFunction`). `learning.csv` type 3 names the grounds (`battle_background_asset`) each dance is at home on. There, a step comes from `ability_random_group` 1–8 (37/37/19/7); elsewhere from 37–44, where every other step is 262, "Stumbled!", which ends the dance. A step that works elsewhere brings the dance's own ground (1, 4, 3, 44, 12, 36, 11, 19 for 164–171; effects 1013–1020), and it is at home from then on. Fights that began on 38, 49, 8, 42, 33, 14 or 50 keep their picture. Mog learns the dance of the ground a fight is won on, as it is at the end.

**One move of a group** (`BattleFunction46`). Function 46 draws a move from `ability_random_group` number `value1`: most monsters' "one of three" (1056–1092 and others) and the slot machine's BAR (group 9, an esper). With `value3` 1 it takes a new target. Move 696 is doing nothing.

**The Coliseum** (`ActSelectColosseum`). Even odds among the hero's usable commands out of 1, 7, 8, 10, 11, 12, 14–18, 21, 22, 23, 25, 30, 31, then among the techniques, tools or spells (types 1 and 2, no espers). Never 82, 138, 141, 158, 163. Nothing to use, or Mimic: a blow.

## The Coliseum (FFVI)

- What can be bet, whom it brings and what is won are in `src/coliseum.rs`, read
  from the original's code (driver order `colosseum`). 105 bets have their own
  fight; all others bring Typhon and an Elixir. The Ichigeki's prize is secret.
- One hero of the party fights alone and chooses their own orders ("FFVI's
  orders" above). The bet is gone whatever happens.
- A lost fight ends the game only if the scene after it doesn't ask how it went.

## The world and the airship (FFVI), measured (2026-12-25, `bird` and `birdlog`)

- **Ground:** flat behind the camera's point, then strips bending down: 45 dots at 1°,
  45 at 2°, 22.5 at 3° and 4°, 11.25 at 5° and 6°, 5.625 at 7° to 10°.
- **Camera:** 155.885 dots from its point. On foot it looks down 70° with a 60° lens,
  aboard 35° with a lens of 35° + 25° × height. It banks 5° in turns, 5° a second.
- **Ship:** its ground point lies 16 dots behind the camera's; it hangs 12 + 24 × height
  dots along the camera's up. On foot the feet stand 21.9 dots behind the point.
- **Sky:** the cloud picture dot for dot, centred, its lower edge on the horizon. It
  neither drifts nor turns with the ship. 7.26 rows of `skyfog` to a dot.
- **Haze:** `fogtex` by distance along the ground, not by row: height in the picture
  0.5 + dots ahead / 360, plus 0.0056 for each degree the lens is under 60°; on foot
  0.3333 + dots ahead × 0.0036.
- **Speed** of `AddAirShipMoveTask`: kind 0 goes 26.67 tiles a second at 1.0, kind 3
  6.67. Kinds 1, 2 and 4 are `estimated` (13.33, 13.33, 6.67).
- **By hand:** ahead 533 dots (33.3 tiles) a second, at once. Counted in frames of a
  sixtieth: the turn builds up by 0.2° to 2° a frame, the climb by 0.005 to 0.02 of the
  height; both fade out after (0.1° and 0.00125, read off the log). The menu button runs
  `sc_e_BJinboard` or `sc_e_FAinboard`; the ship hangs where it was till the party is back.
- **Landing** (`sc_e_BJlanding`): the ship sinks 0.02 a frame, then in one second the
  view swings to 82.8° down with a lens of 60°, fading out over 0.7 s; on foot again it
  fades in over 0.7 s with the ship coming down. Taking off runs the other way.
- **The ruined world's haze** is `fogtex_twilight`, not its own `fogtex` (by picture).
- **Flights to a named place** follow `src/flight_paths.rs`, made by
  `tools/flightpaths.py` from logs of the original.
- **The capital** (map 575): its picture scrolls from -0.1016 by -0.01373 heights a
  second once called, for 26.4 seconds.

## Scenes inside a fight (FFVI), measured (2026-12-25)

From recordings of fights 392, 44 and 41 in the original, started by the driver.

- `BattleCondition` is side, who, condition, 1 on or 0 off.
- Locke's thefts (scripts `sc_b_0067`, `sc_b_0071`): the clothes come off only when the
  Steal succeeds. The foe then has the picture and name of monster 316 ("Birthday Suit").
  Locke changes sheet: merchant `p025` (condition 80), soldier `p021_c01` (condition 79).
  He keeps the clothes after the fight, on the map and in the next fight, by ScenarioFlag1
  52 and 53, until `sc_e_0077` clears them. The foe leaves with move 331, "Flee".
- Kefka and the esper (`sc_b_0555_2`): Kefka's feet are at 252,120. The espers' fire heals him:
  the whole amount shows in green even when little was missing.
- An effect's Dissolve step makes its target disappear; what else it draws stays.
- `NotTargeting` (condition 76) keeps Vargas from being picked until both bears are down (from
  the data; `estimated` for moves that hit everyone).

## The level someone joins with (FFVI), measured (2026-12-25)

By calling the original's own joining functions (driver order `syscall JoinMash`) with
parties of known levels.

- New members come at the average level of everyone with us, rounded down, plus a bonus.
  The reserve counts. Those who left, guests, moogles and ghosts don't.
- Bonus +2: Locke, Cyan, Edgar, Sabin, Strago, Gogo, the first ghost, moogles 19, 24, 25, 28.
  +5: Mog, Leo. -3: Banon, the second ghost, moogle 22. 0: Shadow, Celes, Relm, Setzer, Umaro
  and the other moogles.
- Gau +2, read from the list the original itself keeps (`correctLevelAtFirstTime`), which
  agrees with all the measured ones.
- Someone who comes back keeps the level they had. Terra starts at 3 (`in_type_id` 1);
  Biggs, Wedge, Maduin and the esper Terra stay at 1.
- HP agree: Sabin at level 39 has 2442 in both.

## The last fight (FFVI), measured (2026-12-25)

Formations 472, 513, 514, 515 in one fight, by the script `sc_b_2022`.

- The backdrop (472×784) shows 384×216 dots of itself on the original's screen, as every
  battle backdrop does. Its top row there: 568, then 434, 284 and 34. It climbs evenly in
  15, 21 and 21 seconds and jolts up to 2 dots sideways meanwhile (every picture fits to the dot).
- The statues have no pictures of their own: they are painted on the backdrop.
- The party fades out before each climb and back in after it. Those who fell are gone from the
  next round and the rest close up; whoever waits takes a free place.
- Tunes 65, 66 and 67 for the rounds, 68 once through on the way to Kefka, then 70.

## The Veldt and Gau (FFVI), read from the original's code (2026-12-25)

- The Veldt is footing 31 (World of Balance) and 32 (World of Ruin), on foot. Tune 18.
- `beast_field_encount_table` (in `serial_misc_assets.json`; ours `misc.json`) has 55 groups
  of formations. Meeting a formation anywhere, by chance or by script, opens its place.
  Each fight on the Veldt steps to the next group with something open, in rising order and
  round again, then draws one of the open formations of that group.
- Gau shows up after a win there 7 times in 10, if he has been met, isn't with us, a place
  in the party is free, and the encounter wasn't a pincer, back or side attack.
  Dried Meat brings him along: the first time through the scene `sc_e_0239`, later at once.
  A blow sends him off.
- Leap: only on the Veldt and not alone. The fight ends without spoils, his gear goes back
  to the bag, and he learns the Rages of that fight's foes and of those of the fight he
  comes back in.
- Shadow leaves after a won fight 1 time in 100 while the story allows it, never on the Veldt.
- The Cursed Shield (213) becomes the Paladin Shield (214) after 256 won fights worn.

## Aiming (all games), read from FFVI's code (2026-12-25)

`battle_renge_id` says what can be pointed at (`BattleTargetSelectUtility`), `system_id`
where the pointer starts: 1, 2 and 4 on our side, the rest on the foes'.

| Range | Reaches |
|---|---|
| 1, 12 | one friend |
| 2 | all friends |
| 3 | one foe |
| 4, 16 | all foes |
| 5 | oneself |
| 6 | one of either side, or a whole side |
| 7 | one of either side |
| 8 | the whole of either side |
| 9 | everyone (Quake) |
| 13 | one foe by chance; all are pointed at |
| 14 | one foe, or all |
| 20 | as 6, starting on all |
| 21 | as 14, starting on all |

- Left and right cross to the other side. Away from it, past the last one, takes the whole side.
- FFVI: magic that reaches more than one does half to each (`CalcExecuteFF6.MagicExecution`);
  tools don't share. For FFII to FFV ours does the same when a spell is spread by choice (`estimated`).
- 13 as "by chance" is `estimated`.
- A foe that is aimed at answers with its script even when nothing about it changes.

## Battle effects' reactions (all games), read from the original (2026-12-25)

`EffectReactionInspector.currentType`, in the original's own words: 0 CameraShake,
1 CameraShakeStop, 2 DamageColor, 3 MultiplicationColor, 4 AdditionalColor, 5 NegativePositive,
6 BlendMode, 7 Mosaic, 8 MultiSprite, 9 Raster, 10 Cutting, 11 Curve, 12 Preset, 13 OverrideColor,
14 MoveCharaProg, 15 MoveEffect, 16 Sprite, 17 DirectSprite, 18 Unique, 19 MoveEntity,
20 EnemyChangeSprite, 21 CreatePrefab, 22 ChangeBackGround, 23 Follow, 24 MoveCharaV2,
25 HollowColor, 26 Afterimage, 27 Zpos, 28 TargetMove, 29 WhiteOut, 30 CaracterMask,
31 MoveCharaMulti, 32 CharaReverse, 33 CharaVoltex, 34 MoveCharaRandom, 35 MoveCharaV2Target,
36 Dissolve, 37 Dice, 38 Rotation, 39 Offset, 40 ShakeEntity, 41 PlaySe, 42 SwitchBgSprite,
43 AlwaysUpdatingSprite, 44 MoveCharaV2IgnoreSelfTarget, 45 ConditionEffectView.

- `isNotReset`: what a reaction did stays when its time is over (the sky dimmed at Kefka's end).
- Dissolve: dots whose place in its picture is brighter than the curve's value are gone.
- MoveCharaProg: away from its place, curves × `maxPosition`; curves shorter than the time repeat.
- Kefka's end (1041): sky × (0.37, 0.32, 0.29) from 0.8 s over 2 s, he sinks 90 dots in 25 s from
  3 s on and crumbles over 23 s; then black, with no cheering.

## FFVI's moves (`six_moves.rs`), read from the original (2026-12-25)

An ability's function group is a list of numbers, each a class of the original:
1 heals, 2 plain blow, 3 magic, 9/10 gives a condition or a group of them, 11/12 takes them away,
13 absorbs, 15 one of several, 16 leaves the fight, 17 changes row, 19 does nothing, 20 calls a foe,
29 dispels, 32/33/34 HP by a fixed amount or share, 38/43 a condition for the user, 46 says
something or plays its own routine (`process_prog`), 50 scans, 52 steals, 54 and 71 bring another
move after it, 56 leaves 1 HP, 63 condition only for those who have another, 64 trades equipment,
66 one condition of several, 69/77 drain by magic or by blow, 70 calls four foes.

- **Hitting with a condition.** `accuracy_rate` 255, or a target asleep or paralysed: always.
  Else open = 256 − 2 × magic evasion (1 to 255), and it hits when
  rand(0..255) × 100 / 256 < open × rate / 256.
- **The undead** are harmed by healing, drain the drainer, are healed by Death and fall when raised.
- **Level spells** ask for the target's level: divisible by 3, 4, 5, or by the last figure of the
  party's gil (0 misses). Traveler steps ÷ 32. Flare Star level × 80, shared. Chakra the user's own HP
  shared among the others.
- **Magic** (`CalcExecuteFF6.MagicExecution`), whole numbers after each step: power × 4 + level ×
  magic × power / 32 (monsters × 1.5), at most 65535; + 25 % per Earring; × 2 in Trance;
  × rand(224..255) / 256 + 1; × (255 − magic defence) / 256 + 1; Shell × 170 / 256 + 1; half
  against one's own party; half against someone in Trance; weak × 2, resisted half; half when it
  reaches several; 1 to 9999. Healing skips defence, Shell and the element.
  `content_flag_group`: 1 always hits, 2 isn't halved over several, 5 ignores defence and Shell.
  Function 3 with value 2 takes MP (Rasp). 78 (Takedown) goes by the vigor in place of the magic.
- **Items as moves.** Scrolls thrown always hit; machines aren't halved over several. Stone: eight
  times the power when caster and target have the same level.
- **Steal** (`StealExecution`): (50 + own level − target's) × 100 / 99, doubled by the Thief's
  Bracer, against 0–100. Then `steal_content_id2` 32 times in 256 if there is one, else `id1`.
  Mug strikes first and must hit; the Thief's Knife makes a Mug of 25 in 101 plain Attacks.
- **Sketch**: (20 + own level − target's) × 5, doubled by the Beret; not on the invisible. The
  drawing strikes with the monster's level, attack and magic.
- **Control**: 100 − (target's level − own) × 5, doubled by the Hypno Crown; never bosses, those in
  `not_manipulate_monster_list`, or who is asleep, confused, petrified and the like.
- **Weapons.** `battle_extra_data.json`: `add_ability_weapon` follows 25 % of the hits with a spell,
  `change_ability_by_weapon` (Kazekiri) replaces the Attack. ASSASIN_WEAPON and
  SWORD_THAT_CUTS_IRON fell the target 25 times in 101 unless it is safe from condition 5 or 72;
  assassins' weapons give the undead all their HP.
- **Ragnarok** turns the first foe into one of four things (`monster_exchange_item`), at the
  chance in `monster_exchange_weight`. **Tapir** heals sleepers whole and zombies by an eighth.
- Moves 61, 107, 211, 226, 227, 325 and 374 pass under who floats (condition type 409).
- **Libra** (function 50, `ScanBattleFunction`, FFIII to FFVI): a line every 1.5 s: level, HP, MP,
  weaknesses, conditions. Value 1 = 1 works on those who resist (monster flag 1); value 2 = 1 tells
  the HP alone, 3 the level first.
- **Golem** takes the foes' plain blows. **Force Field** closes one element more each time.

## FFVI's blows, read from the original (`CalcExecuteFF6.PhysicalExecution`, 2026-12-25)

Whole numbers after each step, each hand by itself:

1. Hero: attack + level² × (attack + min(255, 2 × vigor)) / 256 × 1.5; the Gauntlet doubles the
   attack. Foe: level² × (4 × attack + 56..63) / 256.
2. From the back row half (not weapons that reach, jumps or throws). Plain Attack only: Master's
   Scroll half each of four, Genji Glove with two weapons × 0.75.
3. Gigas Glove or Hero's Ring × 1.25 once; Hawkeye and Sniper 50 in 101 × 1.5, × 3 on who floats;
   Jump × 1.5, with a spear × 2; Trance × 2; Berserk × 1.5.
4. Hit rate = weapon's accuracy, half when blind, × 1.25 / × 0.75 by the target's conditions, at
   most 255. Hits when rand(0..255) × 100 / 256 < rate × 2 × (128 − evasion) / 256. Always: the
   Scroll, Sniper Eye, throws, 255, and on who is asleep, petrified or stopped.
5. × rand(224..255) / 256; Protect × 170 / 256; × (255 − defence) / 256 + 1; then half each for the
   target's back row, Defend, and a hero struck by a hero. Throws skip this step.
6. The weapon's element (absorb heals, null 0, resisted half) or weakness or species × 2.
7. Critical × 2: `critical_rate` in 100 (weapons 3, monsters 0), never with the Scroll. Weapons 14,
   25, 28, 29 and 61 always, for 10 to 20 MP, for who can use magic.
8. At most 9999. Throws double after it. The Blood Sword gives what it takes; weapon 53 heals.

Dice: 2 × level × the pips multiplied (two dice, the Fixed Dice three), once more times the pip when
all are alike. They never miss, and only Berserk changes them.
Ultima Weapon (30): f = ((HP / 256 + 1) × level / (max HP / 256 + 1)) mod 256, then blow × f / 64 + 1;
Trance and Berserk don't count. Valiant Knife (11): the HP lost × 1.2 on top, after a critical.
Neither minds Protect, defence, the target's row or Defend.
Blows from behind (× 1.5) are written in the original but nothing found there switches them on
(estimated: never). Bare hands hit with 100 (estimated).

## How FFVI's fights open (`BattlePopPlug.GetWeight`, `BattleController.InitBattleFormation`, 2026-12-26; `six_places.rs`)

- `battle_pattern1-6` allow: normal 68, back attack 13, pincer 3, side attack 3, first strike
  13 (weights among those allowed; the sixth is never drawn). Levels don't matter.
  A single foe: no pincer. A single hero: no side attack (but party 470).
  Alarm Earring: no back attack or pincer (but parties 176, 177, 438, 441, 3129, 3130).
  Gale Hairpin: 13 from normal to first strike (`estimated`). A scene's fight opens as usual
  if it may (`estimated`).
- Places, from the middle, y up, hero i from 0; the back row stands 11 further out:
  normal (82 + 10i, 16 − 19i); back attack the same mirrored, rows swapped; pincer x 0, the
  first and third facing right, everyone in front; side attack (102, 6), (112, −32) and the
  same on the left (of two heroes one each side). Rows count in a side attack.
- Foes: back attack mirrored. Pincer: `monsterN_group` 2 on the left as usual, 1 mirrored
  and 20 to the right (`estimated`); 18 parties have places of their own
  (`misc.json`, `enemy_side_attack_monster_positions`, instead of the party's x and y).
  Side attack: 75 to the right, and `side_attack_offset`; group 2 faces left.
- Who stands in the middle turns to the one they aim at (`ChangeAttackUnitDirection`).
- The second Behemoth King (`KingBehemahInBattle`): the party slides across and turns, he
  stands at (68, −25) facing left; the rows stay.
- Foes pay MP for their moves. Without enough the move becomes the gesture of
  `change_ability_for_mp_shortage_list`, or nothing.

## How FFVI's heroes move (`FF6BattlePlayerAnimatorBase`, logs of `tests/cases/ff6/enter-*`, `strike-*`, `cast-step`, 2026-12-26; `six_poses.rs`)

- **Coming in:** Terra and Leo walk in from the side in 0.47 s (WalkL_00, 01, 02, 01, 0.1 s each). The others then
  make an entrance of their own, all at once: effects 1000 (Locke) to 1012 (Umaro) of `battle_effect_asset`; Umaro has
  1040 in a back attack or mirrored in a side attack, 1038/1039 in a pincer. Who rides the armour walks.
- **Standing:** Idle_00; weak or ill Dying_00, defending Ready_00. An order given shows until it is carried out: a blow
  Ready_00, a spell SkillReady_00/01 by turns, 0.2 s each. Nobody steps forward while orders are taken.
- **A spell:** 16 dots forward of the front row's place, arms up (Win_00) all through, back before the damage shows.
- **A blow:** 24 dots at the foe from where one stands, 8 high, in 0.125 s, and back the same way; the damage shows
  1.05 s after the hit began. In between it goes by the weapon's `motion_type`:

  | Motion | Weapons | What happens |
  |---|---|---|
  | 1 | claw-like 67–69, 83, 84 | no hop: raised 0.1 s, struck 0.1 s |
  | 2 | most | the hit begins with the hop, the weapon shows only during it, 0.54 s there |
  | 3 | spears | thrust on landing, 0.3 s |
  | 4 | 71, 74 | thrown at 300 dots a second, turning a quarter each 0.05 s, and back |
  | 5, 6 | 79–82 | three pieces 0.033 s apart; 5 spins for 0.5 s first |
  | 7 | bare fists | left and right by turns, 0.05 s each, for 1 s |
  | 8 | rods | held up on landing, 0.6 s |
  | 9 | 73, 78 | flies by its own effect, 1 s |

- `equipment_asset_posture` says where the weapon is held (from the hero's foot), how it is turned and by which corner
  (`position_type` 9 lower left, 3 lower right, 2 the middle of the right side). The arc it leaves is chosen by weapon in the
  original's code (`WeaponsTrailEffect`).
- **Several blows:** two weapons strike in turn (right first), the Master's Scroll makes that four rounds, all in **one**
  hop. Every blow is a blow of its own: hit, critical, damage (9999 each), MP, what the weapon adds. Its number shows
  1.05 s after it began, the next begins 0.15 s later. With the Scroll every blow after the first goes at anyone, and no
  weapon adds its spell; else the target stays, or the first one standing takes its place. Answers wait for the last
  blow. (`CreateContinuousActData`, `CheckRandamAct`)
- **Being hit:** Damage_00 from the hit until the damage shows, about 0.95 s, 2 dots back for the first 0.07 s. No
  flicker and no count of hits.
- **A foe's blow:** two white flashes, the hit 0.62 s after the first began. Kept off, the hero guards (WalkL_00), 0.17 s
  later holds up what stopped it (`guard_icon`, a row of `battle_equipment_asset`: shield, cloak, parrying blade), and
  after another 0.5 s "Miss" shows. Which of several shows is `estimated` (any).
- **Victory:** once round on the spot in 0.3 s, then Win_00 and WalkL_01, 0.4 s each.
- Monsters are listed by kind: the four Tentacles, which share a name, have a line each.
- FFI–FFV: heroes run in with RightAttack_01 and Default_00 by turns, 0.19 s each.

## Time in FFVI's fights, read from the original (`BattleProgressATBFF6`, 2026-12-25; `six_time.rs`)

- A gauge gains 5.4545 × ((agility − weight of the gear)/21 + 1) × speed % a second,
  half more with Haste, half less with Slow, nothing while stopped, asleep or
  frozen. Monsters: divided by 1.2. Locke at 40 with 6 of gear: 7.0 s (measured: 6.85 s).
- Start: 50 to 80 % for both sides; a first strike 100/0, an ambush 0/100.
  Pincers 20 to 50 / 50 to 80; a side attack as a first strike.
- The setting: × 0.5, 0.75, 1 (usual), 1.5, 2, for both sides' gauges and for the
  conditions' clock; moves are shown at one pace (`GetBattleSpeedByConfigValue`).
- Wait (usual): time stops while a target, an item, a spell or gear is chosen, and runs on
  the first list of orders. Active: it runs there too (in ours the
  gauges and conditions do, but foes and orders already given wait for that window to close). Slots and the Blitz input stop it
  either way (`estimated`). While a hero is asked, a foe whose gauge is full acts, and the
  list opens again where it was. The original also takes orders while a move is shown; ours
  can't, so time stands still on the list as long as the hero had to wait (own rule).
- Time goes on while moves are shown (seen in the original too, case `gauges-fill`:
  Locke's gauge fills while Number 024 strikes). It is real time × the battle speed.
- How long a condition lasts (`condition.until_type`, `until_value`): 7 seconds
  (Stop 30, Reflect 60); 9 seconds or a blow (Sleep 30; the gauge is empty then); 8 a
  blow (Confuse); 16 a chance in % at every blow (Image 25); 19 magic
  (Invisible); 2 and 3 last; 15 (frozen, 60) seconds, `estimated`.
- Poison: 1/16 of the most HP every 16 s (Haste 8, Slow 32), twice to the weak, half
  to the resistant, healing who absorbs it. Regen and Sap: every 6 s, most HP/1000 ×
  vitality (monsters: level, `estimated`) × 0.9 to 1.1; Regen at most 255, twice in
  Trance, harms the undead; Sap half as much, at most 127. The first comes after half the time.
- Doom counts from `until_value` (40), one every 2 s (Haste 1.33, Slow 4); at 0 one
  falls (`estimated`). Stop halts all of these.

## FFVI's conditions, read from the original (2026-12-25; `six_states.rs`)

- **Undoing.** `condition_group_id`: what a condition keeps out while it lasts.
  `erase_condition_group_id` leads to `erase_condition_group`, by `type_id`: 3 the new one
  removes these (Haste and Slow), 4 both vanish (Imp on an imp, Sap and Regen), 5 it
  removes all but these (KO, Petrify), 6 while it lasts these can't come.
- **Invisible** (604): no blow lands, magic always does and ends it (songs and the like don't).
  Drawn as an outline. **Image** (14): no blow lands.
- **Reflect** (413): moves with `invalid_reflection` 0 go back to a caster from the other
  side, or from one's own side to anyone opposite; never twice; not off the invisible.
- **Berserk** (410): attacks a random opponent. **Confuse** (12): a hero gives any order
  he could, the sides changed over (ours: neither Teleport nor Quick; the original
  excepts Quick only); a monster has a line in its script for it.
  **Zombie** (34): attacks anyone else, counts as undead and as fallen, can't
  fall. The original sets its HP to 0, ours to 1. A side of nothing but zombies has lost.
- What stays through a fall: petrified, imp, zombie, Reraise and what scenes gave.
- **Reraise** (602): whoever falls with it casts move 290 on themselves, once; the condition is then gone.

## FFVI's heroes with ways of their own, read from the original (2026-12-25)

- **Umaro** (condition 59, `ActSelectUmalo`) takes no orders. Attack 1 and charge 201, half each;
  with the Berserker Ring 25 / 37.5 and throw 200 at 37.5; with the Blizzard Orb the snowstorm 199
  instead; with both 13 / 29 / 29 / 29. In the armour one of its three beams. Charge and throw always
  hit, with the move's own power and past any defence.
- **The throw** (`ThrowAtActFunction`): he hops to a comrade (0.3 s, 16 high; it may be himself), who
  flies straight to the foe (0.4 s), and after 0.2 s comes back in a bow 32 high (0.4 s), awake and
  clear of mind.
- **Trance** (condition 56): won fights save up the formation's Magic AP, to 128 at most; the command
  needs 8. It lasts half a second for a point, a whole one after flag 1:41, and what Revert or a fall
  leaves is kept. Blows and magic twice as strong, half the harm from magic. Drawn from
  `bc_ff6_p001_tr`.
- **Interceptor** (condition 52, Shadow): keeps off half of all blows, and after half of those strikes
  back with Takedown 226 or Wild Fang 227. Not on maps 431, 432, 601, 607, 608, 631, 641.
- **Black Belt** (48): strikes back at 75 blows in 100. **Barrier Ring** (46) and **Mythril Glove**
  (47): Shell and Protect once, at an eighth of the HP or less.
- **Imp** (13): weapons and armour are worth 1, only the Impartisan (weapon 38), Tortoise Shield,
  Saucer and Reed Cloak keep their worth (1 for everyone else). Only Attack, Defend, Items, Row and
  Magic, and of the spells only Imp. Drawn from `bc_ff6_p016`.
- What one is or wears works again after a fall (estimated). Darkness, Imp, Zombie and Float last
  beyond the fight (`condition.until_type` 3).
- The Fanatics' Tower forbids by condition 78 (type 670).

## Scene commands: who, and how much

Read from FFVI's program (`External.*`), whose engine all six share.

- Who a command means: 0 the party, -1 everyone with us, else one character.
- `RecoveryHP`/`RecoveryMP`: amount (0 = all); 1 = the fallen too, and HP raises
  them; 1 = the petrified too (they stay stone); (MP) 1 = points, 0 = charges;
  who. It makes no sound of its own.
- `AddCondition`/`RemoveCondition`: the condition's *type* (`condition_type`), not
  its row, and who. Remove 0 takes all of them (the original keeps a few, which
  isn't read yet). What a scene lays on someone (types over 500) stays through
  fights until a scene lifts it: Terra's lasting Trance is one (type 684).
- `Encount`: one of up to four line-ups, even odds; a number given twice counts
  twice. The fifth number, the way into the fight (`encount_effect`), isn't used yet.
- `ChangeScript`: 1 plays another script and comes back, 0 plays it instead.
- `Calc`: sets, adds, takes away; the right side is a number or a variable.
- `Hide`/`Show`: seconds to fade, seconds before it begins; what follows doesn't wait.
- `HideMob`: up to five people who stay in sight. The original turns the others
  black; ours lets them fade.
- `ShowMapTitle`: "area – place" when both are given.
- `SetTimer`: seconds; 1 = no clock shown; 1 = stands still in fights; (fourth)
  1 = runs on during scenes.
- `PlayBGM`: a fifth number over 0 starts the tune again even if it is playing. It
  is the place to start from (72.8 s once), which ours doesn't seek.
- `SetTimer` i0 1: unseen; i1 1: stands still in fights; i3 1: runs on in scenes. A running countdown is kept in the save.
- Cid on the island (FFVI): his health is the seconds left on such a timer, 120 at first. Each visit reads it, adds the fish
  eaten since (+32, +12, -8, -32) and starts it again: 29 or less he dies, over 255 he is well. It stands still in fights and
  on the world map.
- The airships' wheel (FFVI): the first flight sets TreasureFlag4 135 (Blackjack) or 136 (Falcon). Without it the wheel puts
  the ship at 22,93; with it the ship stays where it waits, and from ScenarioFlag2 28 on the wheel offers the Floating Continent,
  for a party of three.
- A route's flag instructions (types 9 and 10) count the sets from 0: category 2 is ScenarioFlag3.
- `EncountBoss` i1, i2: the tile the party stands on afterwards; 0,0 (34 scenes in III, V and VI): where it is (estimated).
- Floor switches (type 30, FFVI's Phoenix Cave and Kefka's Tower): `script_id` as a party steps on, `leave_script_id` as it steps off. A waiting party keeps its switch down.
- Deathgaze (FFVI, `Current.SetDeathgazeTrigger`): each time the world map is entered it moves to a random cell -128 to 127 from the party both ways, never within two cells. It is met by flying onto one of its ten cells (how they lie: estimated from the map file).
- `LoseVehicle`: the vehicle is gone. FFVI's airships and all chocobos only so far.

What monsters are born with (`monster.initial_condition`) is one condition in FFI
and a condition *group* in the others: Haste, Shell, Protect, Float, Reflect …
- `Lerp`'s third number is the layer one lands on (1 below, 2 ground, 3 above; 0 stays). With no
  time it holds at once: Zozo's jumps end that way.
- People marked `all_layers` (`AllLayerTarget`; Terra in Zozo, 14 in VI, one each in III and V) are
  talked to from any layer.
- `パーティ編成：オペラ入場`: Celes and Locke are in the party in any case, two more are chosen
  (`OrganizeEnterOperaParty`).

## Questions in scenes (`Select`, all games, measured 2026-12-25)

- The answers open by themselves once the message's last words stand; no button first.
- Without words of its own `Select` asks Yes or No, in a window 170 × 78 (of 640 × 480) under the
  message's right corner. Back means No. With words (FFVI only, two to six) the window is as wide as
  the message, 26 above the foot of the screen, 28 a line, and Back does nothing.
- Its third number is the answer first pointed at (0 or 1), the first the window's place.

## The bosses' own scripts (FFVI), read from the original (2026-12-25)

`sc_b_2000` to `2029` call functions made for one fight. A monster's script talks to them by
its variables 8 and 9. In ours `boss_call` in `story_fight.rs`.

| Formation | Rule |
|---|---|
| 475 Ultros | variable 9 is the place he comes up next, 8 the line he says there; each place has HP of its own |
| 440 Ifrit, Shiva | the one whose variable 9 is 1 leaves, the other comes |
| 443 Number 128 | blades come back after 20 s (place 3) and 40 s (place 2) while the body stands |
| 485 Inferno | arms come back after 40 s and 60 s |
| 460 Air Force | without the Laser Gun it calls the Bit and counts down to the Wave Cannon |
| 465 Hidon | calls the Erebuses again 80 s after the last fell |
| 434 Presenter | after two blows the head is gone for 20 s, all gauges to 0 at each change |
| 457 Chadarnook | the faces trade places; when either falls the fight is over |
| 452 Nelapa | Doom on everyone at the start |
| 464 Deathgaze | keeps its HP between meetings (ScenarioVariable 3) |
| 455 Tentacles | a free one takes a slowed hero out of the fight; lets go after 30 s or when it falls |
| 453 Behemoth King | when the first falls the undead one comes from behind |
| 463 Wrexsoul | both Soul Savers fallen: they come back after 1 s |
| 423 Humbaba | who is blown away leaves the party; the second one ends the fight |
| Fanatics' Tower | only magic and items |
| Phantom Train's ghosts | one that possessed a foe, or fell, leaves the party for good |

- Out of sight is condition 67 (84 for Chadarnook): such a one can't be aimed at and doesn't act.
- `IsEnemyAttackJump` in a monster's script means "has just acted itself", not "was attacked":
  Ultros, the Guardian and Chadarnook count their turns by it.
- Not done: the Dream Stooges' rare 30 s stop when everyone wears Reflect.
- Conditions in monster scripts: `IsMyCondition`, `IsCondition`, `IsCheckPlayerConditionAll` name the
  row of `condition.csv`; `IsNotCondition`, `IsCheckUnitStatus`, `IsConditionAct`,
  `IsUsedConditionTargetAct`, `IsUnitAddCondition` the `condition_type` (413 Reflect, 5 KO).
- `IsReverseUnit` [side, place, line]: the ally in that place was struck, and this one answers for it.
  `MonsterActRemove`: what it was about to do is dropped after a counter, its gauge starts over.
- A party that is blown away (Snort) hasn't lost: the fight ends as if it had run.

## Defeat, and the ending's cast (FFVI), read and watched in the original (2026-12-25)

`defeat.rs`, `Game::draw_ed_name`.

- "The party was defeated." stays until a key is pressed; the picture fades to
  black in 1 s. FFVI then goes to map 584 and runs `sc_e_0258_1`: the leader
  alone, sitting down, tune 55, until a key.
- Then a box asks "Start from recent save data?" with the last save's figures.
  No leads to "Load / Return to Title Screen". The other games ask at once.
- The frozen esper (`sc_e_0012`) is a field scene with the battle's windows over
  it ("謎の幻獣戦バトルUI"). Its empty gauges are `estimated`.
- The ending's names are pictures (`ending_sprite`, 155 x 22, shown six times as
  large on 1080 lines), the player's own name is text over the picture "as".
  FI: name and "as" fade in, 0.3 of the light a second. SO: they sink away at
  180 of 1080 lines a second. SI: the full name rises at that speed to 276 above
  the bottom edge (54). FO: it fades, 0.3 a second. "And You" just stands there.
  Read from `EndingScrollMessageController` and its layout file. Not compared on
  screen: started out of order, the original stops at the first name.

## Layers over and under the map (all games)
Measured against the originals on FFVI maps 22-609, FFV 129-629, FFIII 15-60; code in `map.rs` (`Pane`) and `field.rs`.
- FFVI maps have a part of their own (object kind 27, MapRange): nothing outside it shows and the camera stops at it.
- FFVI's camera looks 16 dots above whom it follows. People stand 3, 4, 4, 2, 2, 8 dots above their tile's lower edge (FFI to FFVI).
- Far and near layers are one kind: measured from the corner of the map's part on the 320x180 view, times the layer's follow speed; positive speeds move right and up. A repeating picture hangs from its sheet's lower edge.
- `blend_type` 2 multiplies by the picture's colour. A mask is solid outside and open round the party: 18 dots above the tile's middle in FFVI, at the feet in FFV. The Imperial Camp's roofs open and close in 0.35 s.
- `screen_effect` layers are effects filmed on 512x512 dots and tiled (mist, sparks). FFIII map 20, 14 samples each: mean brightness 11.3 in the original, 11.6 in ours.
- The mist's shape fades over its outer ring: seen in the pictures, not in its file (estimated).
- Filmed layers ignore their own offset. The pivot moves a picture only along an axis on which it doesn't follow the camera.
- **Sliding tile layers (FFVI, "レイヤースクロール").** A call sets where a tile layer stands (dots) or how fast it slides (dots a second). Positive x is left, positive y is down. Read from the program (`Current.LayerScroll*`, `*PhantomTrain`); the arriving train and the factory lift compared with the original in pictures. Layers: 0 bottom, 1 ground, 2 upper, 3 ceiling.
  - Train, layers 0 and 1: out of sight at 2000, waiting at -400, stops from -450 to 224 in 12.8 s slowing down (cube), leaves in six steps to 608 over 12.16 s, then 96 a second. The scene waits for the moves. Uncoupling, layers 0 and 3: 0 to -170 in 6 s (cube), then -320.
  - Speeds: desert (48, 0) on 0; Figaro diving (0, -32) on 0; lift (0, -48) on 0-2; Barren Falls (0, 25), then (0, 60) on 1 and 2; the Blackjack (8, 32), then (8, 60) on 0.
  - Zone Eater, layer 2: y -128, falls in 0.35 s, rises in 1.4 s.
- **BranchByCharacter** `[who, not, owned, label]` (FFVI): jumps if the person is there; with `not` 1, if they are not. `owned` 1 asks everyone who has joined and hasn't left, 0 only the party.

## Who covers whom on a map (all games), read and measured (2026-12-25)

- The original draws every person in two parts (`VisualInstanceBody`, then
  `VisualInstanceHead`; shader `FieldCharaEntityShader`), with the nearly solid
  tiles of the layers above between them:
  - tile dots that are wholly solid (alpha 255) on a higher layer hide the figure;
  - tile dots with a lower alpha (mostly 252, a mark by the artists) hide only
    the body: the head shows before the desk, railing or chair's back.
- The body is the lowest 3/8 of the picture (`_AlphaThreshold` 0.375); in FFVI
  8 of its 32 rows, or what the map says (`body_threshold` on the tile group:
  12 on most that set it, also 13, 16 and 32).
- Checked in pictures of FFIII, FFV and FFVI; the threshold was read from the
  running original of all six games.

## Sets of people and things on a map (all games), read and tried (2026-12-25)

`SetEntities` switches one more set (`ev_e_*`) on; those before it stay until the map is left
(`FieldController.SetEventEntityGroup`; tried in the originals of FFI and FFV with the driver's word
`entities`). Whom a scene wants gone, it hides itself. A set that is on already isn't laid again.

## Slanting stairs (FFVI), measured (2026-12-25)

- Wall numbers 8 to 11 (160 of FFVI's maps, no other game) line stairs. A
  step towards one from its two inner sides goes on slantwise over the stairs,
  facing left or right; from the two outer sides it is a wall.

| number | lies | a step ... goes |
|---|---|---|
| 8 | below stairs rising to the right | right: up right; down: down left |
| 10 | above them | up: up right; left: down left |
| 9 | below stairs rising to the left | left: up left; down: down right |
| 11 | above them | up: up left; right: down right |

- The original takes √2 times as long for such a step, as for every diagonal;
  ours keeps the time of a straight one (see Movement).

## Signs over the one in front (all games), measured (2026-12-25)

- Over whom or what OK would act on now stands a sign: "…" for talking, "!" for
  things, others for getting on and off (`map_common`'s icons, 17×15 dots), at
  the thing's `h_offset` and `v_offset`. FFI to FFV ignore the height for people.

## Ground that changes with an event (all games), read from FFVI's code (2026-12-25)

- A region's tiles (object type 1) carry an animation. `CueAnim` holds them at a part of it, 0 to 1:
  the time is that part of all frames' milliseconds, and on the border of two frames the
  earlier one shows (`FieldTileAnimRegionEntity.CueAnimation`, `MapTileUVData.GetCurrentTileId`). So 0.5 of four equal
  frames is the second. 1 is the last.
- `ギミック開始` starts something the map does by itself: the two halves of the floor in the Cave to the
  Sealed Gate every 3 s (`sc_e_0443_t`, `sc_e_0444_t` play the same steps), Owzer's doors every 1 s (`sc_e_1063_t`).
  Then the event that now lies under the party plays, once they stand still (`ExecFootScriptFromGimmmick`:
  the floor is gone, they fall). Missing slabs block the way (invisible things of type 5).

## The opera (FFVI), read and measured (2026-12-25; `six_opera.rs`)

- Fourteen parts (100 to 103, 200 to 206, 300 to 302), each a stage of its own with a camera and cast moved by
  animation curves. Queue up to 2500 is drawn first, nearest first within a layer; stage pictures keep out
  whatever lies behind them, in any layer.
- Light (`six_light.rs`, from the shaders): stage fronts are lit by up to two lamps (the brighter counts), with slopes and
  shade from two more pictures; backs flicker with their shade; figures take one lamp. The sprite's own colour doesn't count
  for them. Dots of colour 251, 41, 255 in the audience are lit from behind (`_RimLightRate`).
- Song texts: `<WAITnn>` waits nn (hexadecimal) quarter seconds, `<AUTO_P>` clears the page.
- Three mistakes are forgiven (flags 160, 162, 163); the fourth ends it (`sc_e_0328_1`).
