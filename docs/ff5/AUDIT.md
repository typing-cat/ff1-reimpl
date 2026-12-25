# FFV: ours against the original

Each problem found in the deep dive was filed on GitHub, fixed, and checked with tours (`FF1_TOUR`) and the self-tester (`--self-test`, all six games passing). "Estimated" means the original keeps the rule in code and ours follows the SNES game.

| # | Problem | Fix | Checked |
|---|---|---|---|
| [#44](https://github.com/typing-cat/ff1-reimpl/issues/44) | Battles were round-based | FFV runs on the active-time loop; openings from `battle_pattern` (back attack, preemptive), Vigilance, First Strike; the countdown shows in fights | Goblin fight: gauges, turns, ABP window |
| [#45](https://github.com/typing-cat/ff1-reimpl/issues/45) | No job system | `src/jobs.rs`: jobs opened by crystals, job stats and HP/MP scaling on change, gear swapped, ABP and job levels, abilities learnt, Jobs and Abilities menus; Krile takes Galuf's; Freelancer and Mime get mastered jobs' innate abilities (estimated) | Jobs menu screenshots; Thief 40 ABP → levels 1-2 (Find Passages, Scram) |
| [#46](https://github.com/typing-cat/ff1-reimpl/issues/46) | Generic commands | Commands from the job and its set abilities; orders for Attack, Defend/Guard, Items, Row, Steal, Mug, Jump, Throw, Catch, Release, Mimic, Dualcast, every magic command, and the rest by their own ability | Thief: Attack, Steal, Items; with Scram set: Attack, Steal, Scram, Items |
| [#47](https://github.com/typing-cat/ff1-reimpl/issues/47) | FFI formulas | `five_physical` / `five_magic` (estimated, BATTLE.md); Barehanded, Two-Handed, HP+%, Berserk | Test fight damage |
| [#48](https://github.com/typing-cat/ff1-reimpl/issues/48) | Spells per member in charge slots | Spells known party-wide (`learn_magic`); shops teach the party; casting by the job's commands (`can_cast` through `ability_group`); field Magic lists only castable spells | White Mage casts Cure, Blue Mage only Blue Magic, Time Mage none of those |
| [#49](https://github.com/typing-cat/ff1-reimpl/issues/49) | No Blue Magic learning | `blue_learn`: school 9 spells reaching a hero with Learn | Code path; MSG_SYSTEM_057 |
| [#50](https://github.com/typing-cat/ff1-reimpl/issues/50) | Monster scripts unused | FFV uses the script reader, with its extra lines (BATTLE.md) | Goblin script answers hits |
| [#51](https://github.com/typing-cat/ff1-reimpl/issues/51) | Late joiners at 0 HP; EXP read job levels | Shared growth group 1 when a member's group has no rows; type 101 rows left out of EXP | Lenna 44/44, Galuf 37/37 |
| [#52](https://github.com/typing-cat/ff1-reimpl/issues/52) | 30 SysCalls, 3 commands unknown | All handled or knowingly left out (SCRIPTS.md); the survey shows 642 of 642 SysCalls and 207 067 of 207 067 commands known | `tools/docs/survey.py ff5` |
| [#53](https://github.com/typing-cat/ff1-reimpl/issues/53) | Accessories, supports, purchase limits, the Berserker's places | Worn lasting conditions for FFV; Sprint, Equip X supports; `purchase_limit`; the Berserker has one free place | Abilities screen; shop code |

## Matches the original already

- Battle sprites change with the job (`character_asset`); field sprites don't, since the original has one per character.
- Openings, drops, gil and EXP shared by the standing.
- The staff roll and the sepia filter (shared with FFVI).

## Known differences left by choice

- **Code-drawn extras.** The PR's tutorial pages, the elder tree close-up, the ending's camera offsets and epilogue pictures, the flying fortress's explosion loop and the puzzle layers are drawn by code the data doesn't carry. Ours skips them, and the scripts around them carry on.
- **The gil-doubling room.** The next pile stays where the map puts it, instead of a random spot.
- **Tune speed.** The speed-up raises the pitch along with the tempo.
