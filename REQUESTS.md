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

## Notes
