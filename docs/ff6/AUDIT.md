# Audit: ours against the original FFVI (2026-12-24)

Each problem has a GitHub issue in typing-cat/ff1-reimpl.

## Fixed in this pass

| Issue | Problem | Now |
|---|---|---|
| #18 | Battles took turns instead of active time | Active time with the original's gauges, fill rate and Wait mode |
| #19 | Every hero had the same commands | Each hero's own commands and the release rules (Magitek only in the armor) |
| #20 | No Steal or Mug | Both, with the original's messages; rare and common items |
| #21 | No naming when heroes join | The naming screen, with defaults and the game's name ideas |
| #22 | A lost story battle ended the game | The battle result goes to the script; revive SysCalls |
| #23 | Sepia never switched off; no grey filter | Both work |
| #24 | Townsfolk stood still | Walking routes |
| #25 | Music-timed scenes didn't wait | WaitBgmTiming waits on the tune |
| #26 | Small scene commands ignored | PauseEnvSe, BackdropColor, airship height tasks, ReadyBGM, LoadSE |
| #27 | Shops opened by name didn't open; no Edgar discount | 26 such shops tied; price coefficients applied |
| #28 | Countdowns stopped at the next map | They carry on; unseen ones; pause and resume |
| #29 | No party forming; the party grew past four | Four at most; the "Please form one party." screen |
| #30 | Monsters always used their first AI table | Turn tables in order |

## Fixed in the second pass

| Issue | Problem | Now |
|---|---|---|
| #38 | FFII–FFVI used FFI's condition numbers: Death only silenced, Break confused, Confuse did nothing | The numbers follow the loaded game (KO 5 … Confuse 12 in FFII–FFVI) |
| #39 | Items in battle showed no effect in any game (a misspelt column) | Fixed |
| #40 | 9999/9999 overlapped in the FFVI battle window | Room made |
| #34 | Monster script conditions, counters, last attacks | The scripts run as the original's jump program; counters and last attacks; what is left is #41 |
| #32 | Throw, Tools, Jump, Sketch, Slot, Mimic, Gil Toss and others greyed | Made; what is left is #42 |
| #33 (part) | No espers | Magicite, Magic AP, learning, summons, bonuses (estimated); relics that change commands |
| #37 (part) | Countdowns stopped in battle | They run and show there; at zero the fight ends and the field's timeout script plays |

## Still open

| Issue | What |
|---|---|
| #31 | Multi-party scenes: two and three parties, switching, the Narshe defence |
| #33 | Relics' own code (function 62, Sprint Shoes …), a second relic slot, desperation attacks, casting time, back and pincer rows, the Colosseum |
| #35 | Scene visuals: layer scrolling, backgrounds, camera target, dizzy swirl, flashes, Water, render area |
| #36 | Set pieces: the opera, the ending's names and staff roll, the mine cart, the Serpent Trench, airship destinations, faces in messages |
| #37 | Vehicles shown or hidden, world-map marks |
| #41 | Monster scripts: timed attacks, boss messages, the function-46 self-changes |
| #42 | Control, Possess, Dualcast, Row, Blitz input, Bushido gauge, Slot reels |

## Equipment, espers and items

The tables are listed in [EQUIPMENT.md](EQUIPMENT.md). Ours against them:
- **Weapons:** attack, hit, stats and elements are used. `trigger_ability_id` (rods casting) and the `process_prog` routines (ADD_MAGIC, ASSASIN_WEAPON, HAWK_EYE, THIEFS_KNIFE, SWORD_THAT_CUTS_IRON, DICE, CHEAT_DICE) are not made. Throwable weapons can be thrown.
- **Armour:** defence, magic defence, evasion, stats and resistances are used. FFVI's parts are 2 shield, 3 helmet, 4 armour, 5 relic; ours keeps the relic in the fifth gear slot, so only one relic can be worn (the original has two).
- **Relics:** those that change a command (function 61) work. Function 62 (Genji Glove, Gauntlet, Master's Scroll, Merit Award, the Miter and Beret line …) and the relics with no function group (Sprint Shoes, Moogle Charm …) are code in the original and are not made.
- **Equipment that teaches** (`learning` type 4, e.g. Paladin's Shield → Ultima) is not made.
- **Espers:** see BATTLE.md, Espers. Checked in tours: Ramuh's Judgment Bolt costs 25 MP; two Peepers give 1 AP and Ramuh's list shows Thunder 10 %, Thundara 2 %, Poison 5 %.
- **Items:** the 50 items' battle and menu function groups are used. Tools (`machine_flag`) are kept; scrolls and other throwables are used up. Drinks (`drink_flag`) have no rule of their own in ours.

## Differences that remain on purpose or by measurement

- **Gauges at the start** of a normal fight are random from 0 to 60 % in ours. The original's start values haven't been measured.
- **Steal chances and the rare 1-in-8** are the SNES rules. The remaster's own numbers are in native code.
- **Figaro Castle's left counter = tools** is read from what each product group sells. It hasn't been checked against the original's counters.
- **Several Act lines in one AI table** take turns in ours (estimated; the original's code is native).
- **Throw and Jump** hit at 1.5 × (estimated). **Magicite bonuses** follow the SNES list (estimated).
- **The field view is 240 rows** against the original's 180. People the original keeps out of sight stay out of sight.

## Checked with the self-tester

`ff1 --play N --self-test out.json` (move, act, hud) after these changes:

| Game | move | act | hud |
|---|---|---|---|
| FFVI | pass (38,49 → 38,48 in Narshe) | pass (the guards' HP 80 → 40) | pass (3 members, 3096 gil) |
| FFI | pass | pass | pass |
| FFII | pass | pass | pass |
| FFIII | pass | pass | pass |
| FFIV | pass | pass | pass |
| FFV | pass, after a fix: the new WaitBgmTiming had waited the whole tune when no sound card plays, so the self-test ran out of time in the opening. It now uses the time since the tune began. | pass | pass |

After the second pass (condition numbers, monster scripts, espers, commands) all six games pass move, act and hud again.

Tours: counters (a lone Imperial Soldier), Ramuh's summon, Magic AP and the magicite list, prologue to Narshe, naming, routes, party forming, the ATB battle (see [SCENES.md](SCENES.md)).
