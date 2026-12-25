# FFV's battles

## Active time

- FFV fights in active time, like FFIV and FFVI: each fighter's gauge fills by its Agility, and a hero whose gauge is full is asked for an order while the others go on.
- Ours runs FFV on the same active-time loop as FFVI (`run_atb`).
- Openings come from `monster_party.battle_pattern`: 1 normal, 2 back attack ("Back attack!", MSG_SYSTEM_042), 5 preemptive ("Preemptive strike!", MSG_SYSTEM_041). Vigilance stops back attacks; First Strike makes preemptive strikes likelier (estimated).
- The escape countdowns' timer runs on and shows during fights.

## Commands

- A hero's commands are the job's `change_command_1-4`, with the commands set in its free places (JOBS.md).
- Each command's name is `command.mes_id_name`. A magic command (`ability_group_id` > 0) is greyed when no spell it covers is known, or when the hero is silenced (songs aren't).

| Command (id) | What it does in ours |
|---|---|
| Attack 1 | A blow at a foe |
| Defend 2, Guard 7 | Halves harm until the next turn |
| Items 3 | An item from the bag |
| Row 5 | Front ↔ back row |
| Steal 12, Mug 13 | Steal, or a blow and a steal |
| Jump 14 | Off the field, then a blow from above |
| Throw 18 | A weapon or scroll from the bag, used up |
| Gil Toss 20 | Greyed without gil |
| Catch 30 | Takes a monster below 1/8 of its HP (not a boss) along: "The enemy is under your control!" / "The enemy's still too strong!" / "This monster can't be caught!" (MSG_SYSTEM_050/051/079) |
| Release 31 | The caught monster uses one of its `release_ability_random_group_id` moves, then goes |
| Mimic 44 | Repeats the last order any hero gave |
| White / Black / Time / Summon / Red / Blue Magic, Spellblade, Sing | The spells the party knows that the command covers, up to its level; MP from `use_value` (Sing is free) |
| Dualcast 77, 94-99 | Two spells in one turn |
| Kick, Focus, Chakra, Scram, Smoke, Image, Animals, Aim, Rapid Fire, Check, Scan, Calm, Gaia, Flirt, Dance … | The command's own ability (`command.ability_id`), aimed by its range |

## Formulas (estimated: the original keeps them in code)

FFV's numbers follow the SNES game. Ours uses these:

- **Physical.** Attack = weapon + rand(0..attack/8). The multiplier is 2 + level × Strength / 128 for heroes, and `attack_count` for monsters (Goblin ×1, Killer Bee ×2). Damage = (attack − defence) × multiplier. 1 in 32 blows is a critical (×2, defence ignored). A blow hits when rand(0..99) < hit − evasion. The back row halves damage both ways unless the weapon has `back_flag`.
- **Barehanded.** Attack = level × 2 + 3.
- **Two-Handed.** A `two_handed_flag` weapon in both hands doubles its attack.
- **Magic.** (power + rand(0..power/8) − magic defence) × (4 + level × Magic / 256).
- **Supports in battle:** HP +10/20/30% raises max HP. Berserk starts the hero berserk. Learn learns Blue Magic.

## Blue Magic

- When a monster's Blue Magic (school 9) reaches a hero with Learn who can still act, the whole party learns it: "Learned (MAGC_N)!" (MSG_SYSTEM_057).
- A spell that hits everyone reaches every hero.

## Victory

- EXP is shared by those standing. Gil and drops are given.
- Every standing member gains `get_ap` ABP. Job level-ups and learnt abilities are listed in their own window.

## Monster AI

- There are 426 scripts in FFVI's format (see `docs/ff6/BATTLE.md`): condition lines jump to the line they name, and the first table reached holds the moves.
- FFV adds these lines:

| Line | Operands | Ours |
|---|---|---|
| IsModeSelecting | mode, line | jumps when the script's mode is that (Metamorph's shapes) |
| IsCounterTypeIdAllSystemType | 1 fight / 2 magic / 3 item, line | jumps when struck that way (estimated reading) |
| IsParameterValue | side, parameter, 0 = / 1 > / 2 <, value, line | the monster's own HP compared (Byblos's 800; estimated) |
| IsRecevieAttribute | element, line | struck by that element |
| ActForConditionTarget | condition, move | at a hero who has the condition |
| CounterActRecevieAbility, CounterActByAbilityOne | ability, moves… | counters that ability |
| TargetedHitAllCounterAct(One), AllActForCounterOne | moves… | counters any hit |
| DamagedCounterActOne | move | counters when harmed |
| SpeackerSideRight | message keys | the words' side of the screen; the words show as a banner |
| SysCallBattleAI | n, name (KrakenJump, LamiaJump) | the monster's own code; falls through |

- FFV's "do nothing" is ability 673 (the Skip command's).

## Monsters

- There are 407 monsters, 119 of them bosses, and 658 formations.
- `monster.script_id` → `monster_ai_script.script_name` → `ai/<name>.json`.
- Drops come from `drop_content_id1` at `drop_rate`. Release moves come from `release_ability_random_group_id`.
