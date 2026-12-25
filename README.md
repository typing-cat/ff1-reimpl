This build contains the original game's own files, for the private use of the person who owns the game, on their own computer. It must not be shared or published.

# Final Fantasy Pixel Remaster I–VI — rebuilt for small Linux handhelds

A rebuild of the six FINAL FANTASY Pixel Remaster games in Rust, on one shared
engine, made for 640×480 (4:3) at 60 frames a second on low-end ARM Linux
devices such as the H700 (4× Cortex-A53, Mali-G31, 1 GB RAM). The program
itself has no game files in it. On first start its built-in extractor looks
for every Pixel Remaster game installed through Steam and copies what each one
needs (pictures, maps, scripts, text, sound, music, water and battle effects)
from your own copies into the `gamedata/` folder next to it. Only one game is
loaded at a time, so memory use stays the same however many are installed.

When more than one game has been copied, the first screen shows them as a
carousel of title logos alone on a plain white page: left and right turn it, OK plays the game in the
middle. Only games whose files were fully copied are shown. Back (B) on a game's title
screen returns to that choice.

What works in each game so far: FINAL FANTASY I is complete. FINAL FANTASY II
to VI start a new game with their own heroes and play their story scenes,
maps, events, people, music, sounds and fights on the shared engine:

- FFII: the opening battle, Altair and the rebels' hideout, naming.
- FFIII: the Altar Cave start, naming, battles.
- FFIV: the Red Wings opening, Castle Baron with Cecil's room (resting there
  moves the story on), the guards and the jail.
- FFV: the opening with the meteor, King Tycoon and the wind drake. Bartz rides
  Boko to the meteor and goes into the crater. The job system is there: the
  crystals hand out jobs, won fights give ABP, job levels teach abilities, and
  the Jobs and Abilities menus change jobs and set abilities. Battles run on
  active time, with each job's own commands (Steal, Jump, White Magic, Catch
  …). Spells are known by the whole party, and the Blue Mage learns monsters'
  Blue Magic. `docs/ff5/` describes the original FFV in full.
- FFVI: the prologue, the march on Narshe and the town. Terra, Biggs and Wedge
  keep to the street in their Magitek armor and meet each guard ambush, then
  fight from the armor with its Magitek attacks. FFVI's damage, magic and
  hit rules are its own. Battles run on active time with the original's
  gauges. Each hero has their own commands (Locke's Steal, Cyan's Bushido …).
  Heroes are named as they join, and at most four travel together, picked on
  the "Please form one party." screen. Townsfolk walk their routes, shops
  opened by scenes work (Edgar leading halves Figaro's prices), and countdowns
  carry on from map to map. `docs/ff6/` describes the original FFVI in full and
  what ours still lacks.

Some systems only certain games have are still being built: FFII's growth by
use and keywords, FFIII's jobs and FFIV's active-time battles. See `MECHANICS.md`. Requests in progress are tracked in `REQUESTS.md`.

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

Downloads: `ff1-aarch64` (ARM64 Linux handhelds), `ff1-x86_64` (Linux PCs),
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

For ARM64 handhelds from a PC (needs `rustup target add
aarch64-unknown-linux-gnu` and a linker for that system, e.g. Zig):

    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=<aarch64 cc> \
        cargo build --release --target aarch64-unknown-linux-gnu

Ready-made programs are in `dist/` (`ff1-x86_64`, `ff1-aarch64`). The ARM
one links against glibc 2.17 or newer.

## Checking it

- `FF1_TOUR=<file> ff1` plays back a list of button presses and saves pictures
  of the screens on the way (see `Tour` in `src/selftest.rs`). `until walk`
  presses OK through the story and the naming screens until the party can
  walk; `where` prints the map, place, vehicle and layer; `flag fight N 0`
  starts monster party N's battle.
- `FF1_TRACE=1` prints the story scripts as they run, any script order the
  rebuild doesn't handle yet, and each fight.
- `ff1 --screenshot shot.png` starts the game, runs about two seconds and
  saves a picture.
- `--play N` with these picks the game (FFI when left out).
- `ff1 --list <bundle file>` lists what is inside one of the games' bundles.
- `ff1 --play N --self-test result.json` plays by itself: starts a new game,
  gets through the opening and naming, walks, fights a battle and checks the
  menu shows the real numbers. It never saves. All six games pass.

- `tools/anim-logger/` is a BepInEx plugin for the *original* game. It logs,
  frame by frame, where every sprite and menu picture is drawn and how
  (timing, scale, colour, shader), so animations can be matched exactly. See
  its README. The rebuild doesn't use it.

How the rules work, with where each one comes from, is in `MECHANICS.md`
and `mechanics.json`. The original files used are listed in `CREDITS.md`.
