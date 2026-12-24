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

## Fixed in the third pass

Every issue from the first two passes is now closed. What each one does now, and what it leaves out on purpose:

| Issue | Now | Left out, and why |
|---|---|---|
| #31 | Two and three parties are formed on the "Please form two/three parties." screens, each showing only who is still free. Each party keeps its members and the place it was left. X switches party (fade out, switch, fade in, the map's music). Scripts switch with OrganizePartySlot, ChangePartySlot and RTS：操作パーティ切替. | パペット入れ替え (who leads on the field in the opera) and パーティ配置 (where the parties stand) are fixed native routines. Ours keeps the leader and the stored places. |
| #33 | Two relic places. Relic code: Sprint Shoes, Molulu's Charm, Ward Bangle, Tintinnabulum, Earring, Hero's Ring, Gigas Glove, Hyper Wrist, Thief's Bracer, Sniper Eye, Gale Hairpin, Alarm Earring, Growth Egg, Dragon Horn, Genji Glove, Gauntlet, Master's Scroll, HP and MP +50 %, half and 1-MP casting, and the auto-statuses. Desperation attacks (1 in 16 below 1/8 HP, once a fight). Casting time from `ability_wait` (0.1 s a unit). Rows (the Row command, the formation order, half damage). Back, surrounded, side and first-strike openings from `battle_pattern1-6`, with their banners. | The Merit Award's armour rule, the Black Belt's counter and the Crystal Orb are code with no table to read. The Colosseum's wager table isn't in the data (native code), so the Colosseum isn't made. |
| #35 | Layer scrolls (the train, desert, Barren Falls, the Blackjack, the Floating Continent, the Zone Eater) slide the far picture. Backgrounds can be hidden and shown. The camera holds or follows. UI非表示 hides the corner map. The dizzy spell sways the picture row by row. White tile tint. ChangeMapRenderArea stretches the map picture. | The scroll speeds and the dizzy wave are estimated (native code). ChangeMapRenderArea is read as [w, h, seconds, pivot x, pivot y]; that reading is ours. There is no near layer (近景), so those calls change nothing. |
| #36 | The ending's hero names (fade or slide in and out), faces, and the staff roll from the game's own pages (copied from end_roll) in seven pieces. The mine cart, the Serpent Trench and the airship flights fly on in the view from the air for the ride's time. Cid's health on the island is counted down (ScenarioVariable 2, one point every 2 s, estimated), paused and resumed. The opera's set-up calls are recognised. | The rides' paths are in native code: ours flies straight. The staff pages' columns and logos are drawn as one column of names. Shadow's wait is the script's own countdown. |
| #37 | FFVI's airships park where SetVehicle puts them, show as the Blackjack or the Falcon, and are shown or hidden (SwitchVehicleActive). OnTheVehicle and boarding SysCalls set which ship. ChangeGpsData keeps the world-map record. Battle countdowns (second pass). | ChangeScriptAtOnTrigger changes nothing in ours, because our scenes run their own scripts. The world-map overlay pictures aren't drawn: our small map is drawn from the tiles. |
| #41 | Timed moves (TimerAttackAct, IsTimerJump counted from the last one), boss words (Act sValues shown under ExecMsg; AttackAfterMes after the first move; DeleteExecMsg), function-46 immunities (52–59 add the element to the warded list and take away the weakness), IsCondition, IsWeakCheck, IsReverseAttribute, IsEnemyAttackJump, IsEnemyUnitIndex, IsLevelCheck, IsCheckMp, IsUnitAlive, IsGroupAlive, IsCheckPlayerConditionAll, IsCheckEnemyConditionAllReflex, ModeSet and ModeCount, CounterActAttribute (also MultiAbility), CounterActByForAiTypeId, CounterActAnyConditionTarget, FirstLoopAttackAct. | Readings marked "estimated" in the code: IsUnitAlive's place number, IsLevelCheck's side and TimerAddValiable's rate. MonsterActRemove, IsUnitAddCondition, IsReverseUnit and IsUsedConditionTargetAct fall through, so they never hold. |
| #42 | Dualcast (two spells), Possess (the hero and a non-boss monster both go), Control (a non-boss monster, won over 70 % of the time, makes one of its own moves from its `command_group`), Rage (Gau fights by himself with a beaten monster's `rage_ability_random_group`), Dance (Mog dances on, a step from groups 1–8 each turn), Bushido's gauge (a level each 0.5 s, OK lets go), Slot's three reels (stopped with OK; three alike win), Row. Jump leaves the field. | Blitz takes no button input: the PR's input sequences are code, not data. Control lasts one move in ours. Rages come from monsters already beaten, not from Leap. Dance terrain and stumbling aren't made. The reel symbols are words, not the original's pictures. |

## Equipment, espers and items

The tables are listed in [EQUIPMENT.md](EQUIPMENT.md). Ours against them:
- **Weapons:** attack, hit, stats and elements are used. `trigger_ability_id` (rods casting) and the `process_prog` routines (ADD_MAGIC, ASSASIN_WEAPON, HAWK_EYE, THIEFS_KNIFE, SWORD_THAT_CUTS_IRON, DICE, CHEAT_DICE) are not made. Throwable weapons can be thrown.
- **Armour:** defence, magic defence, evasion, stats and resistances are used. FFVI's parts are 2 shield, 3 helmet, 4 armour, 5 relic; ours has two relic places (gear slots 5 and 6), as the original does.
- **Relics:** those that change a command (function 61) work, and so do the function-62 relics and those without a function group listed under #33 above (amounts estimated, see MECHANICS.md).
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

After the third pass: see the table below the tours.

Tours: two parties (forming, switching with X, places kept), openings (formation 26 with the Gale Hairpin: normal, surrounded), counters (a lone Imperial Soldier), Ramuh's summon, Magic AP and the magicite list, prologue to Narshe, naming, routes, party forming, the ATB battle (see [SCENES.md](SCENES.md)).
