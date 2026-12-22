# How the game works (rules sheet)

Every rule below was read from the original game: either from its own data
tables (extracted at first start into `gamedata/master/*.csv`) or from the
compiled game code (addresses are in `GameAssembly.dll` of FINAL FANTASY PR,
Unity 2019.4.26f1, IL2CPP). The rebuild's code was written from this sheet.
Anything marked **estimated** could not be read exactly and is a best guess.
The same values are listed in `mechanics.json`.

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
- Townspeople who stroll take a tile in about 0.27 s (one dot a frame), with
  the same two pictures per step, and stand still between strolls. People who
  stay put step in place, 0.2 s a picture.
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
  (`WaterGroup` in `tilemap.json`); missing ones use the shader's defaults.
- Falling water of that shader is left out, as no map of the game uses it.
- Fountains, torches, the world map's waterfall, crystals and the lights of the
  story are the game's `ef_ff1_*` effects, placed by the maps
  (`mapobject.csv`). `play_on_awake` starts them by themselves, `screen` puts
  them in front of the whole picture, as with the four crystals of the opening.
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
- Menu: commands, crystals, time and gil on the left; the four members with HP,
  charges per spell level and experience still needed on the right.
- Accuracy and evasion are kept out of 255 and shown as a percentage, rounded
  down. The reference shows Attack 10, Accuracy 10 %, Defense 1, Evasion 23 %
  for a new Warrior with a Knife, and 14 / 9 % with a Rapier; these sums give
  the same numbers.
- Battle: command window only while choosing, enemy names with counts, party
  names with HP and the chosen command. Two wolves give 12 gil and 48 EXP, 12
  each, as in the reference recording.
- The three rows of a formation stand 39 pixels apart (240-pixel screen),
  measured on two wolves; the spacing of the inner columns is an estimate.
