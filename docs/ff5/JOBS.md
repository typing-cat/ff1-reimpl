# FFV's job system

All of this comes from the master tables. Numbers marked "estimated" are not in the tables (the original keeps them in code) and follow the SNES game.

## Jobs

There are 22 jobs (`job.csv`), named by `MSG_JOB_NAME_nn`. Note that the row order is not the name order: job 2 is the Thief and job 7 the Knight. JOB-TABLE.md lists each job's stats, commands and levels.

- **Stats.** A job adds its Strength, Vitality, Agility and Magic to the member's own small numbers (Bartz's own Strength is 4; as a Freelancer it is 4 + 24 = 28). Changing jobs swaps these. Max HP and MP are the level's base from `growth_curve` group 1, scaled by the new Vitality or Magic: base × (stat + 32) / 32.
- **Commands.** These are `change_command_1-4`. A 0 is a free place for a learnt ability: the Freelancer has two, the Mime three, the other jobs one. The Berserker's row reads like the Freelancer's, `[1,0,0,3]`, but the job has only one free place. Its second place stays empty (estimated; the original tells the job apart in code).
- **Jobs handed out.** The crystals give jobs with the SysCall `ジョブ開放：<job name>` (21 uses). The Freelancer is always there.
- **Equipment.** `equip_job_group_id` (via `job_group`) lists the jobs that may wear each item. Support abilities add to that: Equip Shields, Armor, Ribbons, Swords, Lances, Katanas, Axes, Bows, Whips, Harps and Rods. On a job change, gear the new job can't use goes back to the bag and the best is put on.

## ABP and job levels

- A won fight gives every standing member `monster_party.get_ap` ABP, for the job they hold.
- `exp_table` type 101 holds the levels: group = job, `total_exp` = the ABP total (Thief: 10, 30, 60, 110, 185, 335, 635).
- Reaching a level teaches `learning` type 5's ability: `value1` = level, `job_id`, `content_id`. The content is either a command (content type 7: Steal, White Magic Lv. 1 …) or a support ability (content type 4, ability type 13: HP +10%, Equip Shields …).
- The results window says "(CHA_N)'s job leveled up!", "Learned (MAGC_N)!" and "(CHA_N) mastered (MAGC_N)!" (MSG_SYSTEM_091-093).
- The Freelancer has no job levels. It and the Mime gain the innate abilities of every job the member has mastered (estimated, SNES rule; ours does the same).

## Free places and support abilities

- The Abilities menu (MSG_SYSTEM_166 "Set character abilities.") puts any learnt ability into a free place. A command shows in battle; a support ability works without showing.
- Support abilities, by ability id:
  - 51-60 Equip Shields, Armor, Ribbons, Swords, Lances, Katanas, Axes, Bows, Whips, Harps;
  - 61 Artful Dodger; 62-64 HP +10/20/30%; 65-66 MP +10/30%;
  - 67 Barehanded; 68 Two-Handed; 70 Pharmacology; 72 Counter; 73 Shirahadori; 74 Learn; 75 Magic Shell; 76 Berserk; 77 Vigilance; 78 First Strike;
  - 79 Find Passages; 80 Light Step; 81 Find Pits; 82 Equip Rods; 83 Sprint.
- Innate abilities: the job descriptions name them; the table doesn't (estimated):
  - Thief: Find Passages, Sprint, Vigilance;
  - Monk: Barehanded, Counter;
  - Knight: Equip Shields, Armor, Swords;
  - Berserker: Berserk, Equip Axes;
  - Samurai: Shirahadori, Equip Katanas;
  - Ninja: First Strike;
  - Dragoon: Equip Lances;
  - Chemist: Pharmacology;
  - Dancer: Equip Ribbons;
  - Blue Mage: Learn;
  - Mystic Knight: Magic Shell.

## Magic is known by the party

- A spell bought in a shop, or learnt as Blue Magic, is known by everyone: those in the party, those waiting and those who join later.
- Who can cast it depends on the job's commands. A magic command (`command.ability_group_id` > 0) casts the schools `ability_group` lists for its group, up to `command_lv`.
- `ability_group` names kinds of magic by numbers of its own (1, 2, 44, 45, 9, 11, 46, 40, 47). The rows of groups 1-9 each give one kind its school (`ability.ability_group_id`): 1 White, 2 Black, 3 Time, 4 Spellblade, 5 Summon, 6 Song, 9 Blue. Red Magic (group 10) is kinds 1 and 2, so white and black.
- The White Mage's own command is White Magic Lv. 6 (command 56): every white spell known. A White Magic Lv. 2 ability set on another job casts white spells to level 2.
- The field's Magic menu lists only the spells the member's commands let them cast.
