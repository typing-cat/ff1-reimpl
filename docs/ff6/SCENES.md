# Story scenes

There are 2832 scripts. These are the scene features that carry the story, with what ours does.

| Scene feature | Where in the story | Ours |
|---|---|---|
| Prologue narration, timed messages | Opening | Done, matched to the original's timing (MECHANICS.md, "FFVI's opening scenes") |
| March on Narshe with the staff roll | Opening (bird view) | Done |
| Magitek armor and the guards' ambushes | Narshe | Done |
| Naming (名前入力) | Each hero as they appear (Terra at Arvis's house, …) | Done: the default name and the game's name ideas; Back keeps the default |
| Walking routes (AssignMoveRoute) | Townsfolk, guards on their beats | **New** |
| Joining and leaving | Throughout | Done. Now four at most in the party, the rest in reserve. |
| Forming a party (パーティ編成) | Narshe, the Returners, the airship, Kefka's Tower | **New:** one party. Two or three parties, and the switching between them (RTS, ChangePartySlot), are not done yet. |
| Battle result (戦闘結果取得) | Scenes that go on after a lost or fled fight (Kefka at Narshe, the Colosseum …) | **New** |
| Revive after a scene battle | After story fights | **New** |
| Sepia flashbacks | Locke and Rachel, Celes, Terra's past | Sepia on and off. The mono filter is **new**; the dizzy swirl is not done. |
| Countdowns (SetTimer, タイマー) | Opera House rafters (5 min), Floating Continent (6 min), Zozo …, short unseen ones | **New:** they carry on across maps; pause and resume; unseen ones. The timer doesn't run during battles, and the timeout script switch isn't done. |
| Shops opened by name | Figaro Castle, South Figaro and Mobliz after the fall, Phantom Train | **New** |
| The opera (オペラ, music-timed) | Opera House | Its timing is followed now that WaitBgmTiming waits on the tune. Aria choices, the lyrics and the opera's own SysCalls are not done. |
| Airship flights | Blackjack, Falcon | Moves take their time, but the height isn't shown, and the destination flights aren't done |
| Mine cart, Serpent Trench, Lete River | Magitek Factory, Serpent Trench, Lete River | Not done (トロッコ移動, 蛇の道移動, layer scrolling) |
| Ending names and the staff roll | The ending | Not done (ED名前, スタッフロール) |
| Faces in messages (顔グラ表示) | A few scenes | Not done |
| Shadow's and Cid's timers | Floating Continent, the island | Not done |

## Checked with tours (ours)

- **Prologue → Narshe** (`n6b.tour`): the opening plays through to Terra at 38,49 in Narshe.
- **Naming** (`nm.tour`, scene sc_e_0013): the naming screen comes up with "Terra", and the menu then shows the chosen name.
- **Routes** (`rt.tour`): Narshe's townsfolk walk their routes.
- **Party forming** (`ps.tour`): nine heroes are listed with faces. Picking three walks on with them in the order chosen, and the menu shows the three.
- **ATB battle** (`atb.tour`): the Narshe guards' fight, with the gauges filling and the full hero's commands.
