# FFV's engine

## The original

FFV Pixel Remaster is a Unity 2019.4 game built with IL2CPP. It uses the same framework as the other five remasters: the same manager classes, the same table loader and the same script machine. Only the data and a few game-specific classes differ. What sets FFV apart:

- **Master tables.** There are 92 CSV tables, loaded by name (`gamedata/ff5/master`). FFV's own tables are `job` (22 jobs), `job_group`, `learning` (type 5: job level → ability), `exp_table` type 101 (ABP totals per job level), `ability_group` (magic schools per command), and `command` (238 rows, including the leveled White/Black/Time/Summon/Spellblade/Red Magic Lv. 1-6 commands).
- **Scene scripts.** These are JSON lists of mnemonics, the same format as FFVI. FFV uses 102 command kinds and 53 SysCall names. The game-specific SysCalls are code in the original and are only named in the scripts: crystals handing out jobs, sepia memories, the escape countdowns' faster music, the ending's branches by who is standing, and so on (SCRIPTS.md).
- **Battle.** Battle is active-time, as in FFIV and FFVI. Unlike FFVI, the commands come from the job (`job.change_command_1-4`) plus the abilities set in its free places, rather than from the character (BATTLE.md).
- **Monster AI.** It uses FFVI's script format (`Mnemonics` with tables of `Act`/`CounterAct` lines), plus some FFV-only lines: `IsModeSelecting`, `CounterActRecevieAbility`, `TargetedHitAllCounterAct(One)`, `AllActForCounterOne`, `DamagedCounterActOne`, `CounterActByAbilityOne`, `IsParameterValue`, `IsCounterTypeIdAllSystemType`, `ActForConditionTarget`, `IsRecevieAttribute`, `SpeackerSideRight` and `SysCallBattleAI`.
- **Characters.** There are five heroes (1 Bartz, 2 Lenna, 3 Galuf, 4 Faris, 5 Krile). Krile takes over Galuf's jobs, ABP and abilities. Every character's `growth_curve_group_id` points at a group with no rows except Bartz's group 1: all members share one base HP/MP table, which their Vitality and Magic scale.

## Ours

FFV runs on the shared engine (`src/`). These parts are FFV's own:

| Part | Where |
|---|---|
| Jobs, ABP, job levels, abilities, support abilities, Jobs and Abilities menus | `src/jobs.rs` |
| FFV stats: job stats added, HP/MP = base × (stat + 32) / 32, the shared growth table | `src/rules.rs` (`from_status`, `table_group`) |
| Active-time battle (shared with FFVI), FFV commands and orders, FFV formulas, Blue Magic learning, Catch/Release, ABP at the end | `src/battle.rs` (`five_commands`, `five_order`, `five_physical`, `five_magic`, `blue_learn`) |
| Monster scripts with FFV's extra lines | `src/battle.rs` (`six_script`) |
| Spells known party-wide; shops teach the party | `src/jobs.rs` (`learn_magic`), `src/shop.rs` |
| FFV SysCalls | `src/script.rs` (`five_sys_call` and the shared list) |
| The tune's speed (PitchBGM, BGMテンポアップ) | `src/audio.rs` (`music_pitch`) |
