# Animation logger for the original game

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
2. Run `app/tools/anim-logger/install.sh`. With no arguments it finds all six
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

    app/tools/anim-logger/drive.sh start 6                 # start FFVI and wait for the plugin
    app/tools/anim-logger/drive.sh send 6 'wait 5; keys action; shot /tmp/ffx/orig/ff6/title'
    app/tools/anim-logger/drive.sh send 6 -f my-test.txt   # commands from a file
    app/tools/anim-logger/drive.sh stop 6                  # close it
    app/tools/anim-logger/drive.sh run 6 my-test.txt       # all three in one go

The commands are listed at the top of `Driver.cs`. With them a script can:

- press the game's keys;
- wait for a time, or for a text, scene or map to show;
- take screenshots and bursts to any folder;
- start and stop animation logs;
- write down every text on screen and where the party is.

The game reads them from `BepInEx/driver/in.txt` and answers in
`BepInEx/driver/out.txt`.

Safety:

- Nothing is driven until a script sends its first command, so playing
  normally is unchanged.
- From that first command until the game closes, the game never saves:
  its save calls are turned away.
- `drive.sh` also copies the save folder to `~/.cache/pr-driver/saves/`
  before each start, keeping the last ten copies.

Keys are pressed through the game's own input layer (`InputListener`): its
`GetKey`, `GetKeyDown` and `GetKeyUp` answer "yes" for the key being held.
This works the same way in all six games. The game's window doesn't need to
be in front.
