# Open requests from the owner

This file tracks the owner's big request of 2026-12-23. Each item has a GitHub issue in typing-cat/ff1-reimpl, which is closed when the item is fixed. Each item is ticked here with a short note of what was done.

## FFIV
- [x] #2 Cecil's room title shows the name code instead of Cecil's name: map titles, the menu's location line and save slots fill in hero name tags.
- [x] #3 No offer to rest in Cecil's room (blocks the story): an event on a door's tile now goes before the door (sc_e_0005_2 takes Cecil in with "Rest?").
- [x] #4 Baron guard outside the treasure room steps back when talked to: only people who walk about by themselves give way when leaned on.
- [x] #5 Prisoners in Baron's jail can't be talked to: their walking areas come with the jail's entity set; talking reaches through the bars from the relay area.

## FFV
- [x] #6 Dragon in the opening drawn wrong (missing head, black marks) — pictures are now cut along each sprite's own outline (neighbours in the packed sheet bled in as black marks); scene poses hold the numbered frame; the drake's head, body and shadow draw in the right order
- [x] #7 King Tycoon walks backwards in the opening — a finished pose (his nod) now gives way to walking the way he goes
- [x] #8 Galuf's and Bartz's figures missing in their opening scenes — figures with no picture of their own wear the leading hero's (Bartz); a scene's several entity groups now add up (Galuf came with the first of two)
- [x] #9 Meteor animation broken — the looping meteor effect no longer holds the scene 5 s in black; effect parts well behind their camera aren't drawn (the fiery rock flies past it, the small one falls away); the view flies over the world for the flight tasks' times (turns not shown). Narrow blue bands remain at the sides of the sky (it is 256 units wide, the original stretches it to the screen)
- [x] #10 No way into the meteor (blocks the story) — the chocobo now uses the chocobo's own collision and only fires chocobo events, so Boko walks onto the meteor trail and into the crater
- [x] #11 Missing Bartz figure breaks the arrival at the meteor on the chocobo — Bartz keeps riding Boko into the crater, then hops off and Boko waits (on the world map the original also shows Boko alone)

## FFVI
- [x] #12 Feature: skip button for long cutscenes: while a scene may be skipped, a "Skip" sign shows. The pause button (or menu) asks the original's "Skip the scene?". Targets come from the game's SetEventSkipMode (FFVI prologue → march → Narshe); FFV's opening skips to Bartz on the world map.
- [x] #13 Terra's head stays at the bottom edge when the party walks out: in a scene, whoever stops past the original's 180-row view is out of sight again.
- [x] #14 Narshe missing several scripted battles with guards — the Magitek armor now keeps to Narshe's lane (the scene's wall objects work in towns and dungeons too), so it passes over every ambush; scene messages go where the script asks (top/middle/bottom), so the guards above Terra aren't hidden behind the window
- [x] #15 Narshe Magitek battles: armors, Biggs and Wedge missing; enemies always crit — the party now fights from its Magitek armour (the original's armour picture with each rider seated in it) with the original's Magitek and Items orders (Terra all eight attacks, the soldiers four); the Guard's "Critical" no longer knocks anyone out (FFI's rule for effect 23 had been used for every game); FFVI uses its own damage formulas; Narshe's World of Ruin monsters no longer attack before the world falls (NonEncountArea)

## All games
- [x] #16 Full pass through all six games with the self-tester for other bugs. Each game was played from its start with tours (walking, menus, a battle; screenshots), and with the self-test. Found and fixed:
  - FFIV battles were black (no backdrop, monsters or Cecil): an earlier copy had stopped before FFIV's monsters and backdrops. A game now only counts as copied when its battle backdrops are there, so the copy step fills in what is missing (a few seconds).
  - FFV: Bartz now gets off Boko when a scene asks (the dismount showed nobody). Riding the chocobo uses its own walls and events.
  - FFVI: LoseVehicle gives up the Magitek armor.
  - Self-test: it now gets through FFII/FFIII naming, keeps walking when a scene's battle came first (FFII, FFIII, FFIV) and gets off FFV's chocobo to meet monsters. All six games pass all three steps (move, act, hud).
  - Checked and found to be as the original: Narshe's side plaza at rows 41–43 is open to the armor (the original's own walls), with Terra's head showing over the roof. The results window counts EXP down into "Next Level in". FFV's colour wash tints the map only.
  - Still open: FFVI's AddAirshipUpDownMoveTask and ReadyBGM aren't handled (no visible effect found). FFV's meteor sky has narrow side bands.
- [x] #17 Update README.md: what each game has now, skipping scenes, Magitek battles, the self-test and tours.

## FFVI deep dive (2026-12-24)

The owner asked for a full picture of the original FFVI, documented, with ours audited against it and the problems filed as issues and fixed. The notes are in `docs/ff6/`. The issues:

- [x] #18 Battles took turns: active time with the original's gauges (measured fill rate), Wait mode.
- [x] #19 Same commands for everyone: each hero's own, with Magitek only in the armor.
- [x] #20 Steal and Mug.
- [x] #21 Naming when heroes join.
- [x] #22 A lost story battle ended the game: battle result and revive SysCalls.
- [x] #23 Sepia off; mono filter.
- [x] #24 Walking routes for townsfolk.
- [x] #25 Music-timed scenes wait on the tune.
- [x] #26 Small scene commands (PauseEnvSe, BackdropColor, airship height tasks, ReadyBGM, LoadSE).
- [x] #27 Shops opened by name; price coefficients (Edgar's discount).
- [x] #28 Countdowns carry across maps; unseen ones; pause and resume.
- [x] #29 Four at most in the party; the party-forming screen.
- [x] #30 Monster AI turn tables in order.
- [x] #31 Multi-party scenes.
- [x] #32 The remaining hero commands: Throw, Tools, Jump, Sketch, Slot, Mimic, Gil Toss, Shock, Runic, Trance, Revert, Leap; command-changing relics. Left over: #42.
- [x] #33 Espers done (magicite, Magic AP, learning, summons, bonuses estimated); relics' own code, a second relic slot, desperation attacks and casting time open.
- [x] #34 Monster AI: the scripts run as the original's jump program, with counters and last attacks. Left over: #41.
- [x] #35 Scene visuals (layer scrolling, backgrounds, camera, swirl).
- [x] #36 Set pieces (opera, ending, mine cart, Serpent Trench).
- [x] #37 Countdowns run and show in battle; vehicles and world-map marks.

Second pass (same day): "Continue the deep dive: fix the remaining issues, and also include weapons, armor, accessories, espers, items."

- [x] Weapons, armour, relics, espers and items documented in `docs/ff6/EQUIPMENT.md` (generated by `tools/ff6-equipment.py`).
- [x] #38 FFII–FFVI used FFI's condition numbers (Death didn't kill, Break confused).
- [x] #39 Items in battle showed no effect in any game (misspelt column).
- [x] #40 Four-figure HP overlapped in FFVI's battle window.
- [x] #41 Monster scripts: timed attacks, boss messages, self-changes.
- [x] #42 Control, Possess, Dualcast, Row, Bushido gauge, Slot reels (Blitz input is native code; see docs/ff6/AUDIT.md).

Third pass (2026-12-24): "Resolve all open tickets, then commit, push, merge, and publish. Then complete a deep dive on FFV …"

- [x] #31, #33, #35, #36, #37, #41, #42 resolved and closed (what each leaves out is in `docs/ff6/AUDIT.md`, "Fixed in the third pass").
- [x] Staff roll texts copied from end_roll; CREDITS.md lists them.
- [x] Published as v0.4.0.
- [x] FFV deep dive (`docs/ff5/`): a full picture of the original FFV (engine, data tables, jobs, battle, monsters and AI, scripts, maps, graphics, scenes, and every weapon, armour, accessory, summon and item), ours audited against it. The issues, all fixed and closed:
  - [x] #44 Battles were round-based: active time, openings, the countdown in fights.
  - [x] #45 No job system: jobs, ABP, job levels, abilities, Jobs and Abilities menus.
  - [x] #46 Generic commands: the job's commands and set abilities, with their orders.
  - [x] #47 FFI formulas: FFV's physical and magic damage (estimated).
  - [x] #48 Spells per member: known party-wide, cast by the job's magic commands.
  - [x] #49 No Blue Magic learning.
  - [x] #50 Monster scripts unused; FFV's own AI lines.
  - [x] #51 Late joiners at 0 HP; EXP read job levels.
  - [x] #52 30 SysCalls and 3 commands unknown: now 642 of 642 and all commands.
  - [x] #53 Accessories' lasting statuses, support abilities, purchase limits, the Berserker's places.
- [x] Published as v0.5.0.

## Notes
