# Battle

## Active time (measured on the original, 2026-12-24)

These were measured in the Figaro desert, against a Leaf Bunny and a Darkwind, with Locke (Lv 7, speed 40) and Terra.

- **Gauges.** Every hero has an ATB gauge in the party panel: `ui_common_atbgauge01` is the frame (100×36), `02` the silver fill (176×16), `03` the gold fill when full, and `04` green.
- **Fill rate.** Locke's gauge refills in about 6.85 s, starting after his action ends. That fits a rate of (speed + 20) / 411 of a gauge per second. Ours uses this rate for every hero and monster, × 1, 1.5 or 2 by the battle-speed setting.
- **Wait mode.** Time flows while the hand is on the main command list. It stops in submenus (Magic, Items …) and while choosing a target.
- **Start.** A first strike starts the party full. A back attack starts it empty. Otherwise gauges start part full (ours: 0–60 % at random).
- **Panel.** Each hero shows Name, HP / max HP, MP (only for those who use it: Terra 15, nothing for Locke), and the gauge.
- **Command window.** It has no "1/2". A dpad icon leads to "More Commands" (page 2 = Defend; ours: Defend only).

Engine names: `BattleProgressATBFF6.ATBCalc`, `GetChantingTime` (spells take time to cast), and `CheckAndChangeDyingSpecialAbility` (desperation attacks at low HP).

## Commands per hero (`character_status.command_id1-6`)

| Hero | Commands |
|---|---|
| Terra | Attack, Magitek, Revert, Magic, Items (1, 26, 9, 7, 3) |
| Locke | Attack, Magitek, Steal, Items |
| Cyan | Attack, Magitek, Bushido, Items |
| Shadow | Throw |
| Edgar | Tools |
| Sabin | Blitz |
| Celes | Runic, Magic |
| Strago | Lore |
| Relm | Sketch |
| Setzer | Slot |
| Mog | Dance |
| Gau | Magitek, Rage, Leap, Items |
| Gogo | Magitek, Mimic |
| Umaro | Magitek |

`command.release_type` 3 means shown only in state 1: id 53 is in Magitek armor, 56 is in Trance. Type 5 means hidden in states 1 and 2. So Magitek shows only in the armor, and Revert only in Trance. Ours applies these rules: in the armor only Magitek and Items show.

All the command ids: 1 Attack, 2 Defend, 3 Items, 5 Row, 7 Magic, 8 Trance, 9 Revert, 10 Steal, 11 Mug, 12 Bushido, 13 Throw, 14 Tools, 15 Blitz, 16 Runic, 17 Lore, 18 Sketch, 19 Control, 20 Slot, 21 Gil Toss, 22 Dance, 23 Rage, 24 Leap, 25 Mimic, 26 Magitek, 27 Pray, 28 Shock, 29 Possess, 30 Jump, 31 Dualcast. `command.ability_group_id` matches `ability.ability_group_id`.

Ours:
- **Works:** Attack, Defend, Items, Magic (with the held esper's summon first), Steal, Mug, Magitek, Pray.
- **Made in the second pass:**
  - Throw: a weapon or scroll from the bag (`throw_flag`). Weapons hit with 1.5 × their attack (estimated); scrolls use their own effect. Both are used up.
  - Tools: `item.machine_flag` 1 (Noiseblaster … Auto Crossbow), aimed by the item's `battle_renge_id`, kept after use.
  - Jump: a blow at 1.5 × (estimated). The hero doesn't leave the field yet.
  - Sketch: one of the drawn monster's two moves (`release_ability_random_group_id`, 50/50). Bosses give "No effect".
  - Slot: one of abilities 210–213 at random. The reels aren't shown.
  - Mimic: repeats the last hero order.
  - Gil Toss, Shock, Runic, Trance, Revert, Leap, Pray: cast the command's own `ability_id`.
  - Relics that change a command (`wear_function_group` function 61): Dragoon Boots (Attack → Jump), Brigand's Glove (Steal → Mug), Fake Mustache (Sketch → Control), Soul of Thamasa (Magic → Dualcast), Heiji's Jitte (Slot → Gil Toss).
- **Picked from the known list:** Bushido, Blitz, Lore, Dance and Rage. The hero picks from the abilities they know in that group. Lore costs MP.
- **Not yet:** Control and Possess (greyed). Dualcast gives one spell, not two. Row. Blitz button input, the Bushido gauge, Rage's automatic fighting, Dance's terrain, Slot's reels.

## Ability routines (`ability.process_prog`)

40 named routines of the original, used when an ability's function group has function 23. Ours makes:
- FixedDamage: 1000 Needles, 1000 × power.
- WALK_COUNT: Traveler, steps ÷ power.
- GIL_THROW: Gil Toss, level × 30 gil per foe, damage × 2.
- LEVEL5/4/3: Lv. 5 Death, Lv. 4 Flare, Lv. 3 Confuse reach only levels divisible by n.

The rest are not made: LEVEL_RANDOM_HOLY, StealAttack, DRAGON, CHAKRA, FLARE_STAR, GOLEM, SM_RAGNAROK, STONE, BAKU, ForceField, DISCHORD, BARRIERCHANGE, ATB_CHANGE, MOVE, the bosses' *_BATTLE_VARIABLE_CALC, and "multiply" (146 uses, data_a percent). They work as their function groups say without the routine.

## Espers

See [EQUIPMENT.md](EQUIPMENT.md) for the 27 espers, what each teaches and their summons. Ours, from the second pass:
- The magicite is owned when a script's `GetItem` names content 62–88. It is equipped in Abilities → X ("Magicite"), one per hero.
- After a battle, each standing hero with magicite gains the formation's `get_value` as Magic AP. Each spell moves rate × AP percent toward 100, and the results show "Magic AP n" and "(CHA_N) learned (MAGC_N)!".
- Each hero may call their esper once per battle, from the top of Magic. It is announced by its attack name ("Judgment Bolt").
- The level-up bonus follows the SNES list (estimated; the remaster's is in native code).

## Steal

- **Messages:** MSG_SYSTEM_002 "Nothing to steal!", 003 "Couldn't steal!", 004 "Stole (ITEM_N)!".
- **Items:** `monster.steal_content_id1` is the rare one, `id2` the common one. This is FFVI's rule, read from the table's shape.
- **Ours:**
  - Mug attacks first.
  - The chance is level + 50 − the target's level, out of 100; 128 or more always works.
  - The rare item comes 1 time in 8, otherwise the common one.
  - A monster can be robbed once.
- These are the SNES rules. The Pixel Remaster's own numbers are in native code and haven't been measured.

## Damage

`six_physical` and `six_magic` follow FFVI's formulas:
- vigor, battle power and level for physical hits; magic power and spell power for magic;
- a critical hit 1 time in 32 doubles the damage;
- a random 224–255 / 256 spread;
- defence and magic defence then reduce it.

The Guard's "Critical" no longer knocks a hero out; it had been using FFI's rule for effect 23.

## Monster AI

483 scripts (`ai/sc_ai_*.json`), one list of lines (`Mnemonics`) each. A line is `mnemonic`, an optional `label`, and `iValues`, `rValues` and `sValues`.

The script is a small program read from the top every time the monster has a turn, is struck, or falls:
- **Conditions jump.** A condition line jumps to the line whose index is its last iValue when it holds, and falls through when not. The labels (Japanese notes) confirm the meanings:
  - `IsMyCondition [12, 15]`: when confused (condition 12) go to line 15, "混乱" (confusion).
  - `IsCheckHp [1280, 19] ≦`: when HP ≤ 1280 go to 19, "HP1280以下".
  - `IsVariableComparison [var, value, line] op`, `IsTimerJump [line] [seconds]`, `IsOnlyAlive [line]`, `IsUnitAliveCount [side, n, line] op`, `IsCheckUnitStatus [side, condition, _, line]`, `IsCheckPlayerId [hero, line]` (Heavy Armor's "セリスがいる", Celes is here), `IsCheckMonsterPTId`.
  - On being struck: `DamagedJump`, `IsRecevieAttackByHit`, `IsRecevieAbility [ability, line]` (Vargas: 132, "ばくれつけんを受けた", hit by Pummel), `IsRecevieItem`, `IsCheckReceiveCommand [kind, line]` (Fafnir: 4, "戦うを受けた時", hit by Fight; Behemoth: 9, "幻獣", an esper), `IsCounterTypeId [2, line]` (Borghese: "魔法を受けた時", hit by magic).
- `JumpBattleAI [line]` jumps; `JumpBattleAI []`, `EndTable` and `Exit` end the reading.
- **The first `StartTable … EndTable` reached** holds the monster's choices:
  - on its turn: `Act [abilities] [weights]`, `LoopAct` (all in order, in one turn), `ActForTarget`, `IsConditionAct`, `FirstAttackAct` (its first turn only);
  - when struck: `CounterAct`, `CounterActAll`, `CounterActRandom`, `DamagedCounterAct`, `CounterActByHit`, `CounterActReceiveCommand [kind, abilities…] [0, weights…]`, `CounterActByAbility [ability, …]`;
  - when it falls: `FinalAttackAct`, `FinalLoopAttackAct`.
- `VariableAssign [var, value]` and `ValueCalc [var, n] ＋` keep the monster's own numbers.
- Ability 696 has no name and no effect: it is "do nothing" (Imperial Soldier: `CounterAct [378, 696] [35, 65]`, so it counters 35 % of the time). Abilities with function 46 are the monster changing itself, with the system text of their value ("Now immune to fire." is 52).

Ours (`six_script`, `six_react` in battle.rs) reads them this way. Several Act lines in one table take turns in order (Vargas: attack, Gale Cut, attack). This is estimated: the original's code for it is native. Counters answer the hero who struck. Not made yet: `TimerAttackAct`, `IsCondition`, `IsReverseAttribute`, `IsWeakCheck`, `ModeSet`/`ModeCount`, `CounterActAttribute*`, the boss messages (`ExecMsg`, `AttackAfterMes`, the sValues on Act lines), and the change itself of the function-46 moves.

Checked in a tour: a lone Imperial Soldier answered 3 of 9 blows with "Counterattack" (378) and did nothing when it fell.

## Monsters and formations

| Table | Rows |
|---|---:|
| `monster` | 509 |
| `monster_party` | 1071 formations |
| `monster_set` | 361 encounter sets |
| `battle_background_asset` | 58 backdrops |

Monster rows carry FFVI's stats (strength, agility, magic, attack, defence, evasion, magic evasion, steal and drop items). Our monster loading, formations, backdrops and rewards read them directly.

## Still to do (FFVI only)

- Relics' own code: Genji Glove, Gauntlet, Master's Scroll, Merit Award, Offering and the rest of function 62, Sprint Shoes and the relics with no function group. A second relic slot: ours has one (the fifth gear slot).
- Desperation attacks. Trance's change of looks and power.
- Control, Possess, true Dualcast, Row, the Blitz input, the Bushido gauge, Rage's auto-battle, Dance's terrain, Slot's reels.
- Spell casting time (`GetChantingTime`).
- Back and pincer attacks' rows.
- Multi-party battles (the Narshe defence) and the Colosseum.
