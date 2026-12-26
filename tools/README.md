# Tools

What to use them for, and in which order, is in `../docs/GUIDE.md`.
Run the Python ones with `python3 -I`. They need nothing beyond Python 3.14,
ImageMagick (`magick`) and `ilspycmd` for reading the original's class names.

| Tool | What it does |
|---|---|
| `sweep.py [GAME …]` | Lists the commands, SysCalls, monster-script lines and ability functions the data uses and our code doesn't name. Writes `docs/SWEEP.md` |
| `runall.py GAME scripts\|maps\|battles\|fights` | Plays every one of them in ours, without a window, and lists what goes wrong. `--part K/N`, `--secs S` |
| `scene.py GAME NAME` | What a scene reads, sets, fights and leads to: what a test before it needs |
| `sidebyside.py run\|ours\|record\|list` | Plays a case in the original and in ours and compares them |
| `compare.py ORIGINAL OURS` | The checks themselves, on two frame logs |
| `original/` | The driver and frame logger inside the original games ([README](original/README.md)) |
| `docs/` | Makes the generated pages: `survey.py ff5\|ff6`, `equipment-ff5.py`, `equipment-ff6.py` |
| `cross/build.sh linux\|arm\|windows` | Builds the programs of a release |
| `lib.py` | What the tools share: paths, tables, running a tour |

The program tests itself too: `ff1 --play N --self-test FILE` (new game, walk,
fight, menu), and `FF1_TOUR=FILE ff1 --play N [--at MAP:POINT]` plays a list of
orders without a window, as fast as it can (all orders: `Tour` in
`src/selftest.rs`). `FF1_TRACE=1` prints scripts and whatever isn't handled.
Use `cargo build --profile fast` for testing: built in seconds, nearly as fast.


## Playing the story by itself

`FF1_STORY=<frames> target/fast/ff1 --play 6` starts a new game and walks on by the game's own
rules (`src/robot.rs`): it prefers what it hasn't tried since a story flag last changed, fights by
itself (nobody falls, every blow fells) and prints each map, scene and flag. It stops when a scene
hangs for three minutes or when nothing new happens, and says where. Maps aren't drawn meanwhile.
It looks into scenes for the one that sets a new flag, and `src/compass.rs` tells it which doors lead
towards maps with such scenes.

- `FF1_TRACE=1` also prints each choice; `FF1_SEED=n` chooses otherwise;
- `FF1_PATIENCE=n` how many tries without a new flag before it gives up (400).
- to start it later in the story, let a tour hand over to it (`FF1_TOUR=file`): `upto 90` (FFVI's
  story flags 0 to 90), `setflag`, `party`, `ship KIND MAP X Y`, `goto`, then `story FRAMES`;
- `reach` in a tour lists every event, door and person the party can walk to from where it stands, with the steps;
- in a fight a tour can say `cast MOVE` (the next hero to act does that move to the first foe;
  `cast MOVE 1`: to themselves);
- `via GOAL / GOAL …` lets the robot take those goals in order, named as `reach` prints them (`via Event(822) / Swap / Exit(499, 3)`);
- `steer ID` turns the flying airship towards a thing on the world map;
- `trance N`: Terra knows Trance and has N points for it;
- `wear CID CONTENT PLACE` puts a thing on a member (place 0 the right hand, 1 the left);
- it boards the airship, chooses where to land by the game's rules (the flight itself is skipped),
  and changes between FFVI's parties.

## Cases

`tests/cases/ffN/NAME.toml`; the format is at the top of `sidebyside.py`. The
words of a case mean the same in both games:

| Word | |
|---|---|
| `party 2:7 1:5` · `item CONTENT N` · `gil N` · `strong` | who, at which level; the bag; 9999 HP |
| `foehp N` | in a fight: the foes at N HP at most, for a boss's next stage |
| `frail` | ours only: one blow kills a foe |
| `opening N` | ours only, FFVI: the next fights open so (2 back, 3 pincer, 4 side, 5 first strike; 0 by the dice) |
| `undying [2]` · `auto 0\|1` · `fell PLACE` | ours only: the party's HP come back at once (2: the foes' too); fights by itself; that foe falls |
| `notunes` · `autosave` | ours only: scenes don't wait for a moment of the music (the ending); saves as a door does, in the test's own folder |
| `wield WEAPON [HAND]` · `relic ARMOR` | ours only: the first member holds that weapon (its row; hand 0 or 1) or wears that relic |
| `join CID` · `leave CID` | ours only: someone joins or leaves the party |
| `flag S1:41 1` | a story flag (S1–S4) or treasure (T1) |
| `goto MAP POINT` · `gotocell MAP X Y [DIR]` | the game's own map change |
| `ents` | print the camera and everyone and everything standing on the map |
| `script NAME` · `battle PARTY [BG]` | plays a scene; starts a fight |
| `walk DIR N` · `press KEY …` · `wait S` · `until free\|battle\|command\|event S` | playing |
| `log on\|off` · `shot NAME` | the frame log and pictures that are compared |
| `original: …` · `ours: …` | one side only, in its own words |

No save game is used or written. While the driver runs, the original's saving,
cloud and achievements are refused.

Recordings are made from the owner's games, so they stay out of git:
`../../reference/runs/ffN/CASE/`. A recording counts only while the case's
steps are the same; a changed case is recorded again.

`FF1_BIN=FILE` makes the tools use that copy of the program, so building doesn't
disturb a long run. `ents` starts with `ahead`: whom OK would act on.
