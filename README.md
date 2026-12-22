This build contains the original game's own files, for the private use of the person who owns the game, on their own computer. It must not be shared or published.

# Final Fantasy I — rebuilt for small Linux handhelds

A rebuild of FINAL FANTASY (Pixel Remaster) in Rust, made for 640×480
(4:3) at 60 frames a second on low-end ARM Linux devices such as the H700
(4× Cortex-A53, Mali-G31, 1 GB RAM). The program itself has no game files in
it. On first start its built-in extractor copies the pictures, maps, scripts,
text, sound, water and battle effects it needs from your own installed copy of the
game (Steam) into the `gamedata/` folder next to it.

## Running it

1. Install FINAL FANTASY (Pixel Remaster) on Steam, or copy its install
   folder somewhere you can reach.
2. Start `ff1`. It looks for the game in the usual Steam folders. If it
   is somewhere else: `ff1 --game "/path/to/FINAL FANTASY PR"`.
   On a handheld, copy the game folder over once, run
   `ff1 extract --game <folder>`, then the game folder can be deleted again;
   only `gamedata/` (about 150 MB) is needed afterwards.
   Updating from an older version of this build only adds the original spell
   and combat effects: that happens by itself when the game is installed, or
   with `ff1 extract-effects --game <folder>`. It takes a few seconds.
3. Options: `--fullscreen`, `--lang en|fr|de|it|es|pt` (English by default;
   Japanese, Korean, Russian, Thai and Chinese need the game's own fonts,
   which are encrypted, so they are not offered).

SDL2 must be installed (it is on almost every Linux handheld system); the
game loads it when it starts, so the same file runs with or without a screen.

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
| Pause menu (while walking) | X | R2 |
| Walk/run by default | F1 | in Configuration |
| Walking speed, normal or fast | - | in Configuration |
| Encounters on/off | F3 | in Configuration |

## Saves

Saves go in `saves/` (an autosave, a quick save and ten slots). Quick Save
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
  of the screens on the way (see `Tour` in `src/selftest.rs`).
- `ff1 --screenshot shot.png` starts the game, runs about two seconds and
  saves a picture.
- `ff1 --self-test result.json` plays by itself without a window: starts a
  new game, walks, fights a battle and checks the menu shows the real
  numbers.

- `tools/anim-logger/` is a BepInEx plugin for the *original* game. It logs,
  frame by frame, where every sprite and menu picture is drawn and how
  (timing, scale, colour, shader), so animations can be matched exactly. See
  its README. The rebuild doesn't use it.

How the rules work, with where each one comes from, is in `MECHANICS.md`
and `mechanics.json`. The original files used are listed in `CREDITS.md`.
