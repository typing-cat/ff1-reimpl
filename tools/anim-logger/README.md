# Animation logger for the original game

A BepInEx 6 (IL2CPP) plugin that writes down, frame by frame, what the original
game draws, so the rebuild can match its animations exactly instead of by eye.
It is a helper for comparing. The rebuild never loads it, and it contains nothing
from the game.

## Install (once)

1. BepInEx 6 for IL2CPP must be installed in the game, and the game must have
   been started with it at least once (that creates `BepInEx/interop`).
2. Run `app/tools/anim-logger/install.sh` (add the game folder as an argument
   if it isn't in the usual Steam place). It builds the plugin against your
   BepInEx and copies `AnimLogger.dll` into `BepInEx/plugins/AnimLogger/`.

## Use

| Key | What it does |
|---|---|
| F9 | start / stop recording (it also stops by itself after 120 seconds) |
| F10 | drop a marker: press it right after something looks wrong |
| F11 | write a full snapshot of everything on screen (starts recording if it is off) |

Record short stretches: one battle, one spell, one menu opening. Each recording
is one file in `BepInEx/anim-logs/` named by date and time. Keys, time limit and
output folder can be changed in `BepInEx/config/craftanything.animlogger.cfg`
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
