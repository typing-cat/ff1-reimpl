# Working on this project

**Follow `docs/GUIDE.md`.** It says what to do next and how. `docs/STATUS.md`
says where each game stands: read it first, update it last.

- `MECHANICS.md` rules of the games, with their source · `mechanics.json` the numbers
- `docs/ff5/`, `docs/ff6/` what those originals are made of; `AUDIT.md` there: what ours leaves out
- `tools/README.md` every test tool · `docs/SWEEP.md` what the data uses and ours doesn't handle (generated)
- `../reference/` screenshots, recordings and runs of the originals (never in git)

Rules that hold everywhere:

- Never use save games to reach a part of a game; start a new game and set the
  state (`tools/README.md`, Cases). Never write to the owner's saves.
- One engine for six games: check a shared fix in all six.
- Numbers come from the data or a recording. A guess is marked `estimated`.
- Commit, push or publish only when asked.
- Nothing taken from the games goes into git.
