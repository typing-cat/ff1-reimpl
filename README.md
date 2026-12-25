# Final Fantasy Pixel Remaster I–VI — rebuilt for small Linux handhelds

A rebuild of the six FINAL FANTASY Pixel Remaster games in Rust, on one shared
engine, made for 640×480 (4:3) at 60 frames a second on low-end ARM Linux
devices such as the H700 (4× Cortex-A53, Mali-G31, 1 GB RAM). The program
itself has no game files in it. On first start its built-in extractor looks
for every Pixel Remaster game installed through Steam and copies what each one
needs (pictures, maps, scripts, text, sound, music, water and battle effects)
from your own copies into the `gamedata/` folder next to it. That folder is for
your own use: never share or publish it. Only one game is
loaded at a time, so memory use stays the same however many are installed.

When more than one game has been copied, the first screen shows them as a
carousel of title logos alone on a plain white page: left and right turn it, OK plays the game in the
middle. Only games whose files were fully copied are shown. Back (B) on a game's title
screen returns to that choice.

## Where it stands

This is unfinished. FINAL FANTASY I is mostly complete. The other five start,
play their openings, maps, scenes and fights, and still have many bugs:

- **FFVI** has active-time battles, each hero's own commands and its own damage
  rules. Known faults: the world map's sea is black, chocobos aren't drawn
  under their riders, and some story commands do nothing yet.
- **FFV** has its jobs, ABP, abilities and active-time battles.
- **FFIV** lacks its active-time battles, **FFIII** its jobs, and **FFII** its
  growth by use and its keywords.
- Outside FFVI, monsters and heroes stand a little off the original's places in
  battle.

Work goes game by game from VI back to I, one system at a time, each checked
against the original running beside it. [docs/STATUS.md](docs/STATUS.md) says
where each game stands, and [docs/GUIDE.md](docs/GUIDE.md) how the rest gets done.

Long story scenes can be skipped where the original allows it (FFV's opening,
FFVI's prologue and march on Narshe). While a "Skip" sign shows, press the
pause button (X on the keyboard, R2 on a pad) or Menu to be asked "Skip the
scene?".

## Running it

1. Install any of the FINAL FANTASY Pixel Remaster games on Steam, or copy
   their install folders somewhere you can reach.
2. Start `ff1`. It looks for the games in the usual Steam folders. For a game
   somewhere else: `ff1 --game "/path/to/FINAL FANTASY IV PR"`.
   On a handheld, copy the game folders over once and run
   `ff1 extract --game <folder>` for each (or plain `ff1 extract` to copy
   every game found); the game folders can be deleted again afterwards.
   Everything needed then lives in `gamedata/`: one folder per game
   (`ff1/` … `ff6/`, about 100–500 MB each) and `shared/` (about 700 MB) for
   the sounds, characters, monsters and effect pictures the games share.
3. Options: `--play 1-6` starts that game straight away, `--fullscreen`,
   `--lang en|fr|de|it|es|pt` (English by default; Japanese, Korean, Russian,
   Thai and Chinese need the game's own fonts, which are encrypted, so they are
   not offered).
4. Screen: Configuration (on the title screen or in the menu) has
   Resolution — 640x480 (4:3), 720x480 (3:2) or 854x480 (16:9) — and Display
   Settings: Windowed, Borderless Windowed or Fullscreen. On a wider screen
   the map and battle backgrounds fill the sides, while menus, messages and
   battles stay in the middle 640x480. Double-clicking a borderless window
   fills the screen and double-clicking again gives the window back; F11 or
   Alt+Enter switches full screen at any time. These settings are kept for
   every game in `saves/display.json`.

SDL2 must be installed (it is on almost every Linux handheld system); the
game loads it when it starts, so the same file runs with or without a screen.

On Windows, run `ff1.exe` with `SDL2.dll` beside it (the Windows download
comes with both). It looks for the games in Steam's own folders, including
libraries on other drives, and keeps `gamedata/` and `saves/` next to itself.

[Downloads](https://github.com/typing-cat/ff1-reimpl/releases): `ff1-aarch64` (ARM64 Linux handhelds), `ff1-x86_64` (Linux PCs),
`ff1-windows-x86_64.zip` (Windows 10 or newer).

## Controls

| Action | Keyboard | Pad |
|---|---|---|
| Move (two directions together walk diagonally) | WASD / arrow keys | D-pad / stick |
| Confirm, talk, search | Enter | A |
| Back, cancel (hold to walk fast in towns and dungeons) | Backspace, Shift or Esc | B |
| Menu | Tab | Y / Start |
| Map; auto-battle; suggested names | Q | X |
| Mini-map on/off | Space | Select |
| Switch party member | 2 and 3 | L1 / R1 |
| Scroll a page | Z and X | L2 / R2 |
| Pause menu (while walking); skip a scene | X | R2 |
| Walk/run by default | F1 | in Configuration |
| Walking speed, normal or fast | - | in Configuration |
| Encounters on/off | F3 | in Configuration |

## Saves

Saves go in `saves/ff1/` … `saves/ff6/`, one folder per game (an autosave, a
quick save and ten slots each). Saves from the single-game version are moved
into `saves/ff1/` by themselves. Quick Save
works anywhere from the menu. Save on the world map or
at save points.

## Building

    cargo build --release

The programs of a release, from a Linux PC:

    tools/cross/build.sh linux
    tools/cross/build.sh arm
    tools/cross/build.sh windows

The ARM program needs glibc 2.17 or newer. Ready-made programs are on the
[releases page](https://github.com/typing-cat/ff1-reimpl/releases).

## Checking it

- `ff1 --play N --self-test result.json` plays by itself: starts a new game,
  gets through the opening and naming, walks, fights a battle and checks the
  menu shows the real numbers. It never saves.
- `ff1 --screenshot shot.png` starts the game, runs about two seconds and
  saves a picture. `ff1 --list <bundle file>` lists what is inside one of the
  games' bundles.
- Everything else (batch checks, side-by-side comparison with the original) is
  in `tools/README.md`.

How the rules work, with where each one comes from, is in `MECHANICS.md`
and `mechanics.json`. The original files used are listed in `CREDITS.md`.
