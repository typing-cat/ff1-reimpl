# How to finish the games

This is the one plan for the remaining work. Follow it in every session. Where
another document says something else about *how to proceed*, this one counts.
`STATUS.md` says where each game stands; `../MECHANICS.md` holds the rules
found so far.

**The rule behind it:** never fix a bug as a single bug. Find the kind of thing
it is, list every case of it in the game's data, check them all by program,
and fix the rule. Past attempts failed because they went scene by scene, by eye.

## Order

Games: **VI, V, IV, III, II, I**. One game at a time, one system at a time,
in the order of the table below. A system is closed before the next is begun;
a bug found in another system is written into `STATUS.md`, not chased.

All six games run on one engine, here and in the original. So:

- A rule found in one game goes into the shared code unless the data shows
  another game differs. Say which games it was checked in.
- After every fix, all six self-tests and all recorded cases run again.
- A later game's list starts shorter: tick what the shared fix already covers,
  after running its checks, never by assumption.

**The code is tidied once**, as soon as FFVI can be played from start to end
(system 2 closed) and before FFV is begun: see *Tidying the code*. FFVI's
remaining systems go on after it. Each later game ends with a short pass, by the
same rules, over the code that game added.

## The four steps, for every system

1. **List.** Everything the game's data holds for the system: scripts, maps,
   formations, abilities, screens. The list is made by a program and is fixed;
   it is the checklist. Count it, and write the count in `STATUS.md`.
2. **Check ours.** Run every item in our build without a window. Log commands
   not handled, crashes, hangs, things off the screen or on top of each other.
   Group the findings by cause and fix the most used cause first.
3. **Measure the original.** Once for each *kind* of thing, not each scene:
   one flying monster, one walking step, one beam. Record it with the driver,
   read the numbers from the log, and write them down as a rule in
   `MECHANICS.md`, with the case that shows it. If two examples of a kind
   disagree, there are two kinds. Look for the table column that tells them apart.
4. **Keep it.** Add a check to `tools/compare.py` and a case in
   `tests/cases/ffN/`. The case is replayed after every change from then on.

**A system is closed when** its list runs with no finding that isn't explained
in `STATUS.md`, every kind on it has a measured rule, and its cases pass.

## The systems

| # | System | The list (step 1) | Checking ours (step 2) | Measuring the original (step 3) | Closed when |
|---|---|---|---|---|---|
| 1 | **Scene scripts** | every `sc_*.json`, every command and SysCall (`tools/sweep.py`) | `tools/runall.py N scripts` | one scene for each command that shows something | every script runs to its end; nothing is "not handled" |
| 2 | **Story progress** | the scenes in order, with the flags each reads and sets (`tools/scene.py`) | a tour that plays from the opening to the ending, scene by scene, and checks flags and party after each | where the original's flags or party differ after the same scene | the game can be played from start to end |
| 3 | **Field sprites and animation** | every way a figure is shown: walk, stand, ride, emote, puppet, fade | cases with the frame log on | timing and offset of each way: first picture, seconds a picture, order, alpha | picture order and timing match within a frame |
| 4 | **Maps** | every row of `map` | `tools/runall.py N maps`, then pictures against the original | one map per kind: roofs, layers, one-time tiles, effects, water, doors, the world from the air | every map shows its layers, people and effects; one-time things happen once |
| 5 | **Battle layout** | every row of `monster_party` | `tools/runall.py N battles` | one formation per place pattern; party in both rows; flying, large and many-part monsters | feet match within 2 dots; no unexplained overlap |
| 6 | **Monster scripts** | every `sc_ai_*` and `sc_b_*` command (`tools/sweep.py`) | sweep first, then each boss against a party made `strong` | bosses with phases, counters or timed moves | every command handled; every boss goes through its phases |
| 7 | **Battle effects** | every effect an ability, item or weapon names, by where it is placed: on a target, on all, from user to target, full screen | play each effect once (`effect N`) | one per placement: place, layer, length, and when the numbers appear | each placement has a rule; no effect is missing |
| 8 | **Battle rules** | every value marked `estimated` in `mechanics.json`; every ability function | sweep: functions used by the data but not in the code | the same blow many times in both: damage, hit rate, status, steal, gauge speed | no value is `estimated` without a reason written beside it |
| 9 | **The game's own systems** | the table below | cases per command or job | each command once | each does what the original's does |
| 10 | **Menus and screens** | every menu, shop, save, naming and results screen | one tour that opens each | one picture of each, same party on both sides | same windows, texts and numbers. Our layout is 4:3 on purpose |
| 11 | **Sound** | every sound and tune asked for by scripts, abilities, maps and menus | each one asked for is found and plays | when it starts, loops, fades; which tune after a battle | nothing asked for is silent |
| 12 | **Speed** | the heaviest maps, fights and effects from the runs above | `work` in a tour, on the handheld itself | – | 60 frames a second at 640×480 on an H700, within 1 GB of memory |

Speed is last to be closed, but watched all along: if a fix makes
a frame clearly slower, it isn't finished.

### System 9, game by game

| Game | Its own systems |
|---|---|
| **VI** | Blitz (button input), Dance (terrain, stumbling), Rage, Control, Slot, Tools, Bushido, Sketch, Runic, Morph; espers and Magic AP; relics; parties that split and switch; the Colosseum; Opera, rafts, mine cart |
| **V** | 22 jobs (Freelancer and Mime among them), ABP, abilities set and mixed; Blue Magic; Catch and Release; Bard songs, Dancer, Geomancer by terrain, Chemist's Mix |
| **IV** | active time with casting times; each hero's fixed commands (Darkness, Twincast, Jump, Pray, Bluff, Kick …); summons; heroes who come and go; back attack; who holds which corps place |
| **III** | 22 jobs, job levels and changing; spells by level charges; guests who help; Mini and Toad places; airships that change |
| **II** | growth by use for weapons, spells and stats; keywords asked and shown; the changing fourth hero; rows |
| **I** | classes and promotion; spells by level charges; ship, canoe, airship; the later dungeons' floors |

## Tidying the code

**Why:** `script.rs`, `battle.rs` and `field.rs` mix shared commands, one game's
special cases and single scenes' effects in very long functions.

**Steps**, in this order:

1. **Split by subject.** Each of the three becomes a folder of smaller files. For
   scripts: loading, interpreter loop, puppets, and the commands for people,
   screen, sound, party and story.
2. **Break up the giant functions** (`run_code`, `sys_call` and the like): one
   small function per command; the main loop only chooses between them.
3. **Separate the games.** Shared code stays common; each game's special cases go
   into its own file.
4. **Replace bare numbers and `game == N` checks** with the game's data (condition
   types, for example) or named settings per game. The riskiest, so it is last.

**Rules:**

- Tidying changes no behaviour. A bug found on the way is noted in `STATUS.md`
  and fixed in its own commit, never in the same one.
- One small step per commit, pushed when checked.
- Before starting, record a baseline for all six games: self-tests, scene
  replays, fights, and fixed-seed runs with screenshots (kept in `../reference/`,
  never in git). Compare after every step. Steps 1 to 3 must match it exactly; in
  step 4 every difference must be explained. A bug's own commit renews the
  baseline where it changes it.
- Speed must not get worse.

**Done when** no function is longer than about 150 lines without a stated reason,
no shared file holds code for a single scene, and the baseline still matches.

**Until then:** new code goes into the right file from the start, as
`six_moves.rs` does, and no new bare condition numbers go into shared code.

## Finding out how the original does it

Take the first of these that answers the question:

1. **Its data.** `gamedata/ffN`: master tables, scripts, maps, effect files.
2. **Its frame log**, recorded by the driver. Numbers, not screenshots.
3. **Its class and method names**, for where to look and which enum means what.
4. **A picture**, for what a log can't show: how layers blend, a screen's look.

If none answers it, use the older version's known rule, mark it `estimated`
in `mechanics.json`, and list it in `STATUS.md`.

## Side by side

**Never start from a save game.** A case starts a new game on the map it needs
and sets the story in memory: party, levels, items, flags. The same words do it
in both games, so both start equal and anyone can repeat it. The driver refuses
all saving and achievements while it runs.

```toml
# tests/cases/ff6/soldiers-camp.toml
system = "battle layout"
about  = "Three heroes against monster_party 26: everyone's feet"
at     = [21, 1]               # map and entry point
party  = "5:7 2:7 12:8"        # character_status id : level
flags  = "S1:0-41"             # story so far (tools/scene.py says what a scene reads)
checks = ["foes", "party"]     # must pass
open   = ["picture"]           # known not to match yet
steps  = """
log on
battle 26
until battle 20
wait 5
shot start
log off
"""
```

    python3 -I tools/sidebyside.py run ff6/soldiers-camp     records the original once, plays ours, compares
    python3 -I tools/sidebyside.py ours                      after every change: ours against all recordings

All tools and the words a case can use: `../tools/README.md`.

## A session

1. Read `STATUS.md`. Take the first system not closed of the first game not closed,
   or the tidying if its turn has come (*Order*); it has its own steps and rules.
2. Do its next step. Write counts, not impressions.
3. After each fix: `sidebyside.py ours`, the self-tests of all six games
   (`ff1 --play N --self-test FILE`), and the step 2 run of this system.
4. New rules go into `MECHANICS.md`, numbers into `mechanics.json`.
5. Before stopping, update `STATUS.md`: counts, what is open, what comes next.

**Don't:** fix by eye what can be measured · fix one scene when the data shows
forty like it · call something done without the run that shows it · write
another list of requests: findings go into `STATUS.md`.
