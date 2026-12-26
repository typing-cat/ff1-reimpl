# Where each game stands

Kept up to date by whoever works on it; how to work is in `GUIDE.md`. Numbers
come from the tools, on the date given.

**Now: FFVI, system 1 (scene scripts).**

## Systems

Closed = every item runs, every kind has a measured rule, its cases pass.

| # | System | VI | V | IV | III | II | I |
|---|---|---|---|---|---|---|---|
| 1 | Scene scripts | open | open | open | open | open | open |
| 2 | Story progress | open | open | open | open | open | open |
| 3 | Field sprites | open; armor and walking measured | open | open | open | open | open |
| 4 | Maps | open | open | open | open | open | open |
| 5 | Battle layout | open; places, entrances and strikes measured | open | open | open | open | open |
| 6 | Monster scripts | open | open | open | open | open | open |
| 7 | Battle effects | open; Magitek beam measured | open | open | open | open | open |
| 8 | Battle rules | open | open | open | open | open | open |
| 9 | The game's own | open | open | not begun | not begun | not begun | open |
| 10 | Menus | open | open | open | open | open | open |
| 11 | Sound | open | open | open | open | open | open |
| 12 | Speed | open | open | open | open | open | open |

**Tidying the code** (`GUIDE.md`): not begun. Its turn comes when FFVI can be played
from start to end (system 2 closed; see there for what is left).

No system is called closed yet, FFI's included: none has been through the
four steps. FFI has been played and compared the most.

## First full run of our build (2026-12-25, `tools/runall.py`)

All there are / with something to look at:

| | VI | V | IV | III | II | I |
|---|---|---|---|---|---|---|
| Scene scripts | 2637 / 5 (*) | 2467 / 633 | 885 / 282 | 810 / 219 | 514 / 131 | 492 / 30 |
| Maps | 649 / 102 | 643 / 160 | 353 / 113 | 361 / 114 | 347 / 178 | 130 / 2 |
| Formations | 1071 / 9 | 658 / 1 | 476 / 1 | 568 / 0 | 1183 / 0 | 830 / 0 |

What the numbers do and don't say:

- (*) VI again later on 2026-12-25, with longer limits and the fights inside scenes
  fought: every scene reaches its end but `sc_e_1031_2`, which waits for the 196th
  second of the ending's music, and what leads to `sc_map_30501_2`, a file that
  doesn't exist in the original either. The landing calls ours has code of its own for
  still print "not handled" when their scene is started by hand.
- **Scripts** were started from a new game with no story behind them. Many stop
  because the people or flags they need aren't there. The commands "not handled"
  are real gaps. Lists: `../../reference/runs/ffN/all-*.txt`.
- **Maps:** nearly all of these name a set-up script that has no file. In VI, V
  and III a few maps have no files at all, and ours stops there.
- **Formations** only shows monsters off the screen or on top of each other. That
  they stand where the original puts them is a case's job, and so far only VI's do.

## Differences on purpose

- **Screen.** 640×480 (4:3), so the field shows 240 rows where the original
  shows 180. People the original keeps out of sight stay out of sight. Menus
  and battle windows have our own layout with larger letters.
- **Name entry** works with a pad; the original wants a keyboard.
- **Code-drawn extras** of FFV that its data doesn't carry (tutorial pages, the
  elder tree close-up, ending camera offsets, epilogue pictures) are skipped.
- **Languages** that need the game's encrypted fonts (Japanese, Korean,
  Russian, Thai, Chinese) aren't offered.

## Known and open

By system. A finding goes here, not into the fix of something else.

**1 Scene scripts**

Layers over and under the map are drawn since 2026-12-25. Still open there:
- the cost of filmed layers on the H700 isn't measured.
- the place-name box (system 10); the boarding signs over vehicles on the world maps aren't drawn
  (the original puts the vehicle's own sign over the hero standing on it; not photographed).
- VI: getting off a chocobo plays the game's scene (`sc_e_cnlanding`) since 2026-12-25; whether
  the rider stands before or behind the bird meanwhile isn't compared.

- VI, fixed 2026-12-25: the Serpent Trench and the mine cart started their stretch
  over for ever, because area variables were lost on a map change inside the area.
- VI: scenes aboard the airship turn, climb and bank as the original's; world, sky and
  haze follow its camera (MECHANICS.md, The world and the airship). Flown by hand it
  steers as the original: OK ahead, sides turn, down climbs, up sinks, BACK lands, the
  menu button goes inside. Open: the ship figure's own way up
  and down is `estimated`, the map screen's mark while inside the ship (`GPSの対象を…号に`), and the capital's searchlights
  lack their beams (a kind of mesh the extractor doesn't read; system 7).
- VI: the story's own battle scripts (`sc_b_*`) run (`src/story_fight.rs`). Played to
  their end in ours: 0036, 0055 (Vargas), 0065, 0067 and 0071 (Locke's clothes), 0017,
  0086, 0115, 0460_1, 0547 (Relm and Ultros), 0555_1, 0555_2. Compared with the original:
  0555_2, 0067, 0071. A script with an order we don't know is left alone as a whole.
  The bosses' own (2000 to 2029, 0709_1, 0939) run since 2026-12-25 and every one was fought
  to its end (`tools/runall.py 6 fights`); not compared with the original on screen yet.
  Left alone: 0738 (no formation uses it).
  0239 (Gau on the Veldt) plays: meeting, both ways of joining, being chased off, Leap.
- VI: the last fight (2022) plays through its four rounds as in the original. Open: the
  screen that puts all fighters in order (ours takes the four chosen, then the reserve).
- All games: a scene's second set of people no longer sends the first away (2026-12-25). It had
  made the exits of Narshe's light mine vanish for good, so the story couldn't go on there.
- VI, open in these: the backdrop's change in 0555, Kefka's poses in 0460.
- VI: the rides still fly straight on. The Trench's real path stands in its scripts
  as disabled flight steps (`Nop` with times and angles); the cart's doesn't.
- VI: the split-party fights work: foes walk their routes (move type 3), meet
  whichever party stands in the way, and a lost fight goes on. The foes' pace is
  estimated: a scene the driver starts doesn't fill the original's map with them.
- II, IV, V: ScreenEffect 2 (the wave from one place) isn't drawn.
- V: leaving vehicles. IV: `OnTheVehicle`, the
  Enterprise. III: chocobos, choosing an item, "is a Thief here", guests. II: every
  keyword question (`NbrAsk`, `NbrSelect`: 63 scenes) and paying at inns.
- VI: many of the scenes that don't end stop because nothing led up to them.
  Set their flags first (`tools/scene.py`), then count again.
- VI: the opera is performed (`six_opera.rs`; its stage is imported by `extract_opera.rs`): the four
  acts with their camera, cast, songs, texts and questions, a mistake and its end. Set beside the original
  (`tests/cases/ff6/opera*.toml`). The light is the original's
  (`six_light.rs`). Still missing: the torches' flames, the beams and dust of the spotlights, the stars.
- VI: Mog's puppet swap in the opera and where split parties are placed are
  fixed code in the original. See `ff6/AUDIT.md`.

**2 Story progress**
- VI, 2026-12-25: from Vector on (`upto 183`) through the Magitek factory, the escape, Zozo, Narshe,
  the Cave to the Sealed Gate, the gate, the banquet, Thamasa and on to the Floating Continent's flags
  (217 to 229, 255). Next: what comes after 229.
- Fixed there: the Cave to the Sealed Gate couldn't be crossed. Its floor never moved, and tiles held
  part of the way through their change (`CueAnim` 0.5; 27 maps of IV, V and VI) showed their last picture.
- `FF1_STORY` plays the story by itself (tools/README.md). VI, 2026-12-25: from the opening to
  scenario flag 90 with nobody's help: Narshe, Figaro and its dive, Mt. Kolts, the raft, Terra's way
  through the light mine, Locke's through South Figaro, and into Sabin's. Started at the Imperial
  camp (`upto 90`) it plays on through Doma, the Phantom Train, the Falls, Mobliz, Gau on the Veldt
  and the Serpent Trench to Nikeah, the three-way split, the defence of Narshe and Zozo's town.
  Zozo itself from its third house up over the roofs, past Dadaluma to Terra, the opera
  (its performance skipped), the rafters, Setzer's airship and Vector, into the Magitek factory.
- Fixed there, 2026-12-25: FFVI's questions with answers of their own (110 of them: Zozo's clock,
  the Emperor's banquet, the ferries, the auction …) only offered Yes and No, so a third answer could
  never be given. All games: the box, the answer first pointed at, no button before it
  (`tests/cases/ff*/question*.toml`).
- Fixed there: Zozo's clock couldn't be solved (scripts could set a variable, not add to it);
  scenes healed and changed only the party, never one person or the reserve; scripted fights always
  took the first line-up; monsters from FFII on had none of the conditions they are born with.
- 2026-12-26: the main story has been played to its end by the robot, in stretches that each start from a
  set state (not yet in one go from the opening): Floating Continent, Solitary Island, Tzen, Figaro,
  the tomb and the Falcon; Kefka's Tower with its three parties (from flag 215, `FF1_SEED=1`), the last
  battle (parties at level 60, automatic fights) and the ending up to the title. All of the World of
  Ruin's side stories have been seen through too, each from a set state: every ScenarioFlag2 that a script
  sets. The Phoenix Cave's solution for two parties is kept as `tests/tours/ff6/phoenix-cave.txt`.
- The robot plays from the opening through Zozo and the opera; from Zozo through the opera, Vector
  and the Magitek factory to the meeting at Narshe; and from there (set state, Terra fetched aboard
  the airship) through the Sealed Gate and the banquet (2026-12-26). Two runs from the opening itself,
  with nothing set, have reached the Floating Continent, where the robot took the way back aboard over
  and over; it now declines, and from a set state goes on into the World of Ruin. One run from the
  opening to the end is still to come.
- Fixed there, 2026-12-26: the three-party screen could leave the last party empty.
- Fixed there, 2026-12-26 (found by a review): a save loaded on Cid's island let him die, or gave him his
  health back; Deathgaze went missing after boarding the Falcon on the ground. Open: a save from before
  v0.7 made during Cid's illness has no clock, and he dies in it.
- Fixed there, 2026-12-26: Deathgaze could never be met; it now waits somewhere in the sky. FFIII's world
  edges name its airships in the same way (508 cells each on map 1): to check on FFIII's turn.
- Fixed there, 2026-12-26: floor switches (object kind 30, 17 of them: Phoenix Cave, Kefka's Tower) did
  nothing, so neither place could be finished. Relm's and others' walking routes set the wrong flags;
  Cid's health ran on a guessed clock; the airship's wheel; the party was moved after a boss's scene.
- Fixed there, 2026-12-25: Zozo couldn't be finished. After a jump between its houses the party stood
  on the wrong layer and found the way shut, and Terra couldn't be spoken to. The opera's party now
  always has Celes and Locke in it. In the opera a stand-in of Celes barred Locke's way: only parties
  a scene places (Narshe, the Phoenix Cave, Kefka's Tower) stand about now. On the rafters the
  dancers on the stage below blocked the beams. In Vector the soldiers "caught" the party from
  anywhere, over and over, as soon as one reached the end of his patrol.
- Fixed there: after Gau's joining the airship his scene borrows stayed on the Veldt, and one could
  fly off with it (`LoseVehicle`; I to V: only chocobos are given up yet).
- Fixed there: walls, locks, triggers and exits a scene hides or moves now go with it (all six
  games). Before, Narshe's secret entrance opened but let nobody in (the story ended there),
  Figaro Castle couldn't be entered where it resurfaces, and an unlocked door kept its lock.

**3 Field sprites**

**4 Maps**
- VI: the original shows both worlds from the tilted camera all the time, the
  hero at twice the size (cases `ff6/world-balance`, `ff6/world-ruin`). Ours shows
  them flat from above.
- Fixed 2026-12-25, all games: every world but the first was handled as a town (no
  world encounters, vehicles, sea or minimap). `Data::is_world` now tells them by
  name. What a vehicle may cross, where it lands and its tune come from its own row.
- VI: getting off the chocobo sends it home, as on the SNES (estimated). Esper
  Terra and the letter bird fly without a figure in the scenes from the air.
- V: the meteor scene's sky has narrow blue bands at its sides (256 wide, not stretched).
- I: Cornelia Castle stands off the middle of the town's road on the world map.
- Some maps name a set-up script, or whole maps, that have no file here. Check
  that the original has none either, and that ours carries on without.

**5 Battle layout**
- V, IV, III and II use our old rows of monsters and heroes. The originals use places of
  their own, already recorded (cases `first-battle`): measure the grid as was done for VI.
- I: party and monsters stand about 6 to 10 dots off the original's places (case `ff1/first-battle`).
- VI: on top of each other or off the screen, to compare with the original:
  parties 272, 438, 441, 443, 457, 460, 471, 485, 3220. Bosses made of parts
  may overlap on purpose.

**6 Monster scripts**
- V, IV, III: moves that turn a monster into another or call one (function 20)
  do nothing. VI's work since 2026-12-25.
- VI: every line the monsters' scripts use is read (2026-12-25); FFV's list: `SWEEP.md`.

**7 Battle effects**
- VI: the magicite's black vortex lies behind the esper in the original, over it in ours.

**8 Battle rules**
- VI, 2026-12-25: magic follows the original's code step by step (MECHANICS.md, FFVI's moves).
  New: Shell, sure hits, moves that ignore defence or aren't halved, half against one's own,
  Rasp's MP, Takedown, Stone. So do blows (each hand, Protect, Berserk, elements, species, dice,
  MP blades), the odds of Steal, Sketch and Control, the weapons' added spells and felling blows,
  Ragnarok and Tapir. Until then no weapon cast its spell, and Steal's common and rare things were
  swapped. Libra tells what the original does (III to VI). None of
  it is compared with the original on screen yet.
- VI, new 2026-12-25 (system 9; MECHANICS.md, "FFVI's heroes with ways of their own"): Umaro fights
  by himself and throws people, Trance can be chosen, runs out and looks right, Interceptor, the
  Black Belt, the rings that cast Shell and Protect, imps, Ultima Weapon and Valiant Knife. Open:
  imps on the field, Interceptor's own pictures.
- Fixed there: the fight crashed when Gau turned up on the Veldt with auto-battle on.
- VI, new 2026-12-25 (system 8; MECHANICS.md, "Time in FFVI's fights" and "FFVI's conditions"):
  gauges at the original's pace, running on while moves are shown; Haste, Slow, Stop, Sleep, Regen,
  Sap, poison, Doom, Reflect, Image, Invisible, Berserk, Zombie and Confuse do what they should, last
  as long as they should and undo each other. Each was tried in a fight of ours; of the original
  only the running gauges were watched. Reraise is in. Since 2026-12-26 also the five speeds, Active and
  Wait, the odds and places of back, pincer and side attacks, and foes' MP. Open: whether the menu changes for an imp (the field doesn't: only `SetKappaCharacter` in the menu knows it), several blows' numbers one by one, Runic's own list of blades (ours: swords, knightswords, katanas, `estimated`), an imp monster's sure critical, foes using Rippler, and the
  same rules for V.
- Fixed 2026-12-25, all games: spells and items can be aimed at either side, at one or at a
  whole side, as their range says (MECHANICS.md, Aiming). Until then a cure reached no foe,
  and in II to V range 6 spells (Cure among them) only offered foes. Healing harms the
  undead in VI since 2026-12-25; open for the others, and how II to V share a spread spell's damage.
- `misc.json` (the original's `serial_misc_assets.json`) holds rules we don't use yet:
  `ignore_magic_avoidance_ability`, `not_counter_ability_id`, `equipment_recovery_conditions`,
  `special_physics_ability_list`, `condition_release_excepition_act`, `monster_party_max_exp`.
- Fixed 2026-12-25, VI: new members join at the party's average level plus a bonus of their
  own, as in the original (MECHANICS.md); ours left them at level 1.
- Fixed 2026-12-25, II, IV, V, VI: a spell of an element that monster or armour takes in heals,
  and one it is immune to does nothing. Blows with an element (weapons) don't ask yet.
- 79 values in `mechanics.json` are `estimated`. Most are VI's and V's.
- Fixed 2026-12-26, VI: the opera kept every picture it had cut to size, up to 12 GB; now it stays near 200 MB. Slow
  zooms are drawn from halved copies (89 to 27 ms a frame on the busy laptop, 12 without a zoom),
  and a slow machine leaves out pictures while the music goes on. Not yet tried on the H700.
- Fixed 2026-12-26, VI: hats, belts and orbs raise maximum HP or MP, in the menu too (until then only the Muscle Belt, in fights).
- VI: random start of the time gauges, Steal's chances, casting time and
  Control's odds aren't measured.

**9 The games' own**
- VI (Blitz's buttons, Slot's reels, dances on their ground, the Coliseum hero's choices and the monsters' "one of three" moves are in since 2026-12-26, read from the code; not yet beside the original; all 1071 formations
  fought in ours, two too long for the time limit, one of them (469, the Fiend) the same as before the change):
  weapons that cast or change a blow. Gear teaches magic since 2026-12-26. Details: `ff6/AUDIT.md`.
- IV active time, III jobs, II growth by use and keywords: not begun.
