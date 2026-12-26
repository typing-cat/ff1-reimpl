# Driver and frame logger for the original games

A BepInEx 6 (IL2CPP) plugin that writes down, frame by frame, what the original
games draw (any of the six Pixel Remaster games: they share Unity 2019.4 and
BepInEx, so one build serves all), and takes screenshots, so the rebuild can match its animations exactly instead of by eye.
It is a helper for comparing. The rebuild never loads it, and it contains nothing
from the game.

## Install (once)

1. BepInEx 6 for IL2CPP must be in each game's folder, and Proton must load
   it: either the Steam launch option `WINEDLLOVERRIDES="winhttp=n,b" %command%`
   or a `"winhttp"="native,builtin"` override in the game's Proton prefix
   (`compatdata/<app id>/pfx/user.reg`, section `[Software\\Wine\\DllOverrides]`).
2. Run `app/tools/original/install.sh`. With no arguments it finds all six
   games in Steam's usual folder (or name game folders as arguments). It
   builds the plugin against the first game whose BepInEx has made its
   `BepInEx/interop` folder, copies `AnimLogger.dll` into every game's
   `BepInEx/plugins/AnimLogger/`, and points screenshots at
   `reference/screenshots/` (seen by the game as drive `Z:`).
3. A game whose BepInEx has never started finishes that on its next start
   (the first start takes a minute longer); the logger then loads too.

## Use

| Key | What it does |
|---|---|
| F9 | start / stop recording (it also stops by itself after 120 seconds) |
| F10 | drop a marker: press it right after something looks wrong |
| F11 | write a full snapshot of everything on screen (starts recording if it is off) |
| F6 | take a screenshot |
| F7 | start / stop a burst: a screenshot every frame until F7 is pressed again (stops by itself after 3000) |

Screenshots go to `reference/screenshots/<ff1 … ff6>/`, by the game that is
running: `<date>-<time>.png`, and bursts as `<date>-<time>-burst-0001.png`, …
with `<date>-<time>-burst.txt` giving each picture's frame number and game time
(the game slows down while a burst runs, so read times from that file). While
a log is recording it also notes each screenshot (`shot`, `burst` lines).

Record short stretches: one battle, one spell, one menu opening. Each recording
is one file in the game's `BepInEx/anim-logs/` named by date and time; its
`head` line names the game (`ff1` … `ff6`). Keys, time limit and
output folders can be changed in `BepInEx/config/craftanything.animlogger.cfg`
after the first start.

## What a log holds

One JSON object per line. Each frame starts with an `f` line (frame number,
time since recording started, game time, frame time, time scale, scene). After
that come only the things that changed since the previous frame:

- `spr`: sprites. Object path, sprite and texture name, the sprite's pixel
  rectangle and pivot, on-screen rectangle in pixels (`scr`, top-left origin),
  world position, scale, rotation, flip, colour and alpha, draw order,
  material, shader and shader keywords.
- `ui`: menu and HUD pictures (Image or RawImage). The same fields, plus fill
  amount and size.
- `anim`: Animator state changes: state, clip length, loop count, transitions.
- `cam`: cameras: position, zoom, viewport, background colour.
- `gone`: something stopped being drawn.
- `mark`: your F10 markers. `head` and `end` lines start and stop each file.

So when something appears, moves, flashes or fades, its exact frame and values
are in the file.

## Self-tests: letting a script play the game

The same plugin can play the game by itself, so the rebuild can be checked
against the original without anyone at the keyboard. `drive.sh` does it from
the shell:

    app/tools/original/drive.sh start 6                 # start FFVI and wait for the plugin
    app/tools/original/drive.sh send 6 'wait 5; keys action; shot /tmp/title'
    app/tools/original/drive.sh send 6 -f my-test.txt   # commands from a file
    app/tools/original/drive.sh stop 6                  # close it
    app/tools/original/drive.sh run 6 my-test.txt       # all three in one go

The commands are listed at the top of `Driver.cs`. With them a script can:

- press the game's keys;
- wait for a time, or for a text, scene or map to show;
- take screenshots and bursts to any folder;
- start and stop animation logs;
- write down every text on screen and where the party is;
- start one of the current map's scenes by name (`script sc_e_0010`), set a
  story flag (`flag`), list the map's doors (`doors`) and read the game's
  state (`state`, `until free`).

To reach a place in the story, start a new game there and set the state. No
save game is involved, and it works in all six games:

    newgame 21 1                 new game on map 21, entry point 1, without the opening
    party 2:7 1:5 5:9            character_status ids and levels; growth is the game's own
    slot 2 5:9 6:9               fills party 2 of FFVI (1 to 3)
    entities ev_e_0010           switches a set of the map's people and things on, as SetEntities does
    op                           which script the original is on, and at which command
    encounters 0|1               fights on the way off or on (never saved)
    vehicle TYPE MAP X Y         leaves a vehicle there (types: master/transportation.csv; FFVI 4 = Blackjack)
    syscall JoinMash             one of the game's script calls by its function's name
    foehp 500                    in a fight: the foes at 500 HP at most
    static rampageAbilityList    a list of numbers the script calls keep, by its name
    owned                        everyone who ever joined: level, most HP, experience
    colosseum PATH               writes FFVI's bets: thing, formation, prize, secret or not
    bird PATH                    the view from the air: camera, bent ground, flyers
    birdlog PATH                 the same for every frame of a flight, until `birdlog` alone
    flag ScenarioFlag1 41 1      the story so far
    item 2 5; gil 500; strong    the bag; 9999 HP
    goto 21 1                    enter again, now that the flags say who is there
    until free 20
    battle 26                    or: script sc_e_0011

`newgame` answers the naming screens by itself. For a comparison with ours,
write a case instead (`../README.md`): it does all this in both games.

The game reads them from `BepInEx/driver/in.txt` and answers in
`BepInEx/driver/out.txt`.

Safety:

- Nothing is driven until a script sends its first command, so playing
  normally is unchanged.
- From that first command until the game closes, nothing is written: saving,
  deleting, cloud and achievement calls are all turned away (`guards` says how many).
- `drive.sh` also copies the save folder to `~/.cache/pr-driver/saves/`
  before each start, keeping the last ten copies.

Keys are pressed through the game's own input layer (`InputListener`): its
`GetKey`, `GetKeyDown` and `GetKeyUp` answer "yes" for the key being held.
This works the same way in all six games. The game's window doesn't need to
be in front.

### Placing the party and looking inside the picture

- `gotocell MAP X Y [DIR] [Z]`, then `cell X Y Z`: cells count from the corner of
  the map's own range (as `where` tells them), Z is the layer's depth: 349 bottom,
  249 ground, 149 upper. Only `cell` sets the layer; without it the party meets no walls.
- `find WORD` also prints a thing's camera layer, drawing order, shader and where
  people are parted. `draw NAME 0|1` stops drawing whatever has that name, to see
  which part of the picture it is.
- The view is 180 dots high. Its width follows the window: 320 in a 16:9 one, 288
  in a 16:10 one. The games differ in this; `compare.py` and `sidebyside.py` go by
  the picture's size.

## Comparing with the rebuild

Battles are logged too: `mesh` lines are the fighters (their texture, uv box
and screen box), and `fx` lines are effect parts (path, screen box, layer and
order). The rebuild writes the same kind of log with the tour command
`log FILE`. `python3 app/tools/compare.py ORIGINAL.jsonl OURS.jsonl` rebuilds
both logs frame by frame and prints numbered PASS/FAIL checks, with no
screenshots needed.
