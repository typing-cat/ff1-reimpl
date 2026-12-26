#!/usr/bin/env python3
"""Runs one script in the original and in ours and compares them, unattended.

  python3 -I tools/sidebyside.py run CASE ...     record the original unless that is done, play ours, compare
  python3 -I tools/sidebyside.py ours [WHAT ...]  replay ours only, against the recordings kept (after every change)
  python3 -I tools/sidebyside.py record CASE ...  record the original again
  python3 -I tools/sidebyside.py list [WHAT]

A CASE is ff6/whelk (tests/cases/ff6/whelk.toml); WHAT is a game (ff6), a
system ("battle layout"), a case, or nothing for all. Exit code 1 when a case
fails. Everything a run makes is in reference/runs/ffN/CASE: orig.jsonl.zst and
ours.jsonl (frame logs), orig-*.png and ours-*.png, sheet.png (pairs side by
side, original left) and report.txt.

A case file:

  system = "battle layout"        # a system of docs/GUIDE.md
  about = "why this one, and what it measures"
  at = [21, 1]                    # a new game starts on this map and entry point: no save games
  party = "2:7 1:5"               # who, and at which level (character_status ids)
  flags = "S1:0-41 S2:3 T1:12"    # story so far: ScenarioFlag 1-4, treasure (tools/scene.py says what a scene reads)
  setup = "gil 500; item 2 5; strong"             # anything else of the steps below
  checks = ["foes", "party"]      # compare.py checks that must pass
  open = ["picture"]              # known not to match yet: shown, not failed
  steps = '''
  log on
  battle 26
  until battle 20
  wait 3
  shot start
  log off
  '''

Steps mean the same in both games:
  wait S            until free|battle|command|event [S]      say WORDS
  press KEY ...     action cancel menu shortcut up down left right pageup pagedown start select
  walk DIR N        N tiles (each game at its own speed)
  goto MAP POINT    gotocell MAP X Y [DIR]    script NAME    battle PARTY [BG]
  party 2:7 1:5     item CONTENT N   gil N   strong (9999 HP)
  flag S1:41 0|1    log on|off                shot NAME
  original: ...     ours: ...                 a raw driver command / tour order for one side
"""
import glob
import math
import os
import re
import shutil
import subprocess
import sys
import tomllib
from compression import zstd
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import compare  # noqa: E402
from lib import CASES, DRIVE, RUNS, binary, game_dir, tour  # noqa: E402

KEYS = {"action": "ok", "cancel": "back", "menu": "menu", "shortcut": "x", "up": "up", "down": "down", "left": "left", "right": "right",
        "pageup": "lt", "pagedown": "rt", "start": "pause", "select": "mini"}
SCREENS = {"free": "walk", "battle": "battle", "command": "command", "event": "event"}
# walking speeds in dots a second: the original's, and ours (the owner's choice)
SPEED = {"original": 80, "ours": 60}


class Case:
    def __init__(self, name):
        self.name = name
        path = os.path.join(CASES, name + ".toml")
        if not os.path.exists(path):
            sys.exit(f"No case {name} in {CASES}")
        with open(path, "rb") as f:
            c = tomllib.load(f)
        self.game = int(re.match(r"ff(\d)/", name)[1])
        self.system, self.about = c.get("system", ""), c.get("about", "")
        self.at = c.get("at", [1, 1])
        self.setup = [f"party {c['party']}"] if c.get("party") else []
        for f in c.get("flags", "").split():
            cat, r = f.split(":")
            a, _, b = r.partition("-")
            self.setup += [f"flag {cat}:{k} 1" for k in range(int(a), int(b or a) + 1)]
        self.setup += [x.strip() for x in c.get("setup", "").split(";") if x.strip()]
        # entered again, now that the flags say who and what is there
        self.setup += [f"goto {self.at[0]} {self.at[1]}", "until free 20", "wait 0.5"]
        self.checks, self.open = c.get("checks", []), c.get("open", [])
        self.steps = [s for s in (l.split("#")[0].strip() for l in c["steps"].splitlines()) if s]
        self.dir = os.path.join(RUNS, name)
        self.orig = os.path.join(self.dir, "orig.jsonl.zst")

    def translate(self, side):
        """The steps as the driver's commands (original) or tour orders (ours)."""
        o, out = side == "original", []
        for s in self.setup + self.steps:
            m = re.match(r"(original|ours):\s*(.*)", s)
            if m:
                if m[1] == side:
                    out.append(m[2])
                continue
            w = s.split()
            op, a = w[0], w[1:]
            if op == "wait":
                out.append(s if o else f"wait {round(float(a[0]) * 60)}")
            elif op == "say":
                out.append(s if not o else "echo " + " ".join(a))
            elif op == "until":
                secs = float(a[1]) if len(a) > 1 else 30
                if o and a[0] in ("command", "event"):
                    out.append(f"until text Items {secs:g}" if a[0] == "command" else f"until state Event {secs:g}")
                else:
                    out.append(f"until {a[0]} {secs:g}" if o else f"await {SCREENS[a[0]]} {round(secs * 60)}")
            elif op == "press":
                out += ["keys " + " ".join(a)] if o else [x for k in a for x in (KEYS[k], "wait 7")]
            elif op == "walk":
                secs = float(a[1]) * 16 / SPEED[side]
                out.append(f"press {a[0]} {secs - 0.08:.2f}" if o else f"hold {a[0]} {math.ceil(secs * 60) - 4}")
                out.append("wait 0.4" if o else "wait 24")
            elif op == "flag":
                c, i = a[0].split(":")
                kind, k = c[0], int(c[1:])
                if o:
                    out.append(f"flag {'ScenarioFlag' if kind == 'S' else 'TreasureFlag'}{k} {i} {a[1]}")
                else:
                    out.append(f"setflag {k if kind == 'S' else 5} {int(i) if kind == 'S' else (k - 1) * 256 + int(i)} {a[1]}")
            elif op == "log":
                on = a[0] == "on"
                out.append(("rec on" if on else "rec off") if o else (f"log {self.dir}/ours.jsonl" if on else "log off"))
            elif op == "shot":
                out.append(f"shot {self.dir}/{'orig' if o else 'ours'}-{a[0]}.png")
            elif op in ("goto", "gotocell", "script", "battle", "party", "item", "gil", "strong"):
                out.append(s)
            else:
                sys.exit(f"{self.name}: unknown step {s!r}")
        return out

    def recorded(self):
        """The original was recorded with exactly these steps."""
        try:
            with open(os.path.join(self.dir, "orig.cmd"), encoding="utf-8") as f:
                return os.path.exists(self.orig) and f.read() == "\n".join(self.translate("original"))
        except OSError:
            return False

    def limit(self):
        return 60 + sum(float(w[-1]) if w[0] in ("wait", "until") and re.fullmatch(r"[\d.]+", w[-1]) else 3 for w in map(str.split, self.setup + self.steps))


def record(case):
    """Plays the case in the original (started afresh, left running)."""
    os.makedirs(case.dir, exist_ok=True)
    for f in glob.glob(os.path.join(case.dir, "orig*")):
        os.remove(f)
    n = str(case.game)
    # every case starts from a fresh game: what an earlier one set must not stay
    subprocess.run([DRIVE, "stop", n], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
    subprocess.run([DRIVE, "start", n], stdout=subprocess.DEVNULL, check=True)
    logs = os.path.join(game_dir(case.game), "BepInEx", "anim-logs")
    before = set(glob.glob(os.path.join(logs, "*.jsonl")))
    lines = [f"newgame {case.at[0]} {case.at[1]}"] + case.translate("original") + ["rec off", "wait 0.3"]
    r = subprocess.run([DRIVE, "send", n, "-f", "/dev/stdin"], input="\n".join(lines), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                       env={**os.environ, "LIMIT": str(int(case.limit()))})
    with open(os.path.join(case.dir, "orig.txt"), "w", encoding="utf-8") as f:
        f.write(r.stdout)
    trouble = [l for l in r.stdout.splitlines() if "timed out" in l or " error " in l or "unknown" in l or ": no" in l or "TIMED" in l or "FAILED" in l]
    new = sorted(set(glob.glob(os.path.join(logs, "*.jsonl"))) - before)
    if new:
        with open(new[-1], "rb") as a, zstd.open(case.orig, "wb") as b:
            shutil.copyfileobj(a, b)
        for f in new:
            os.remove(f)          # made by this run; kept packed in the case's folder
    if r.returncode or trouble:
        print(f"  original: {r.stdout.splitlines()[-1] if r.returncode and r.stdout else '; '.join(trouble)}")
        return False
    # only a run without trouble counts as recorded
    with open(os.path.join(case.dir, "orig.cmd"), "w", encoding="utf-8") as f:
        f.write("\n".join(case.translate("original")))
    return True


def play(case):
    """Plays the case in ours. Returns what went wrong, or None."""
    os.makedirs(case.dir, exist_ok=True)
    for f in glob.glob(os.path.join(case.dir, "ours*")):
        os.remove(f)
    code, out = tour(case.game, ["await walk 1800"] + case.translate("ours") + ["log off", "say TOUR END"],
                     f"{case.at[0]}:{case.at[1]}", timeout=max(60, case.limit()))
    with open(os.path.join(case.dir, "ours.txt"), "w", encoding="utf-8") as f:
        f.write(out)
    bad = [l for l in out.splitlines() if "TIMED OUT" in l or "FAILED" in l or "panicked" in l]
    if bad:
        return "; ".join(bad[:2])
    return None if code == 0 and "TOUR END" in out else f"ours ended early (code {code}): {out.strip().splitlines()[-1:] or ''}"


def shots(case):
    """The pictures both sides took: (name, original, ours)."""
    out = []
    for f in sorted(glob.glob(os.path.join(case.dir, "orig-*.png")), key=os.path.getmtime):
        u = f.replace("orig-", "ours-")
        if os.path.exists(u):
            out.append((os.path.basename(f)[5:-4], f, u))
    return out


def sheet(case):
    """Both pictures of each step side by side, dot for dot.

    The originals' view is 180 dots high; its width follows the window, which
    is 16:9 in some of the games and 16:10 in others.  Ours is 320x240, so the
    same part is cut from its middle."""
    row = []
    for _, orig, ours in shots(case):
        w, h = map(int, subprocess.run(["magick", "identify", "-format", "%w %h", orig], stdout=subprocess.PIPE, text=True, check=True).stdout.split())
        wide = round(w * 180 / h)
        row += ["(", orig, "-filter", "box", "-resize", f"{wide}x180!", "-filter", "point", "-resize", "300%", ")"]
        row += ["(", ours, "-filter", "box", "-resize", "320x240!", "-gravity", "center", "-crop", f"{min(wide, 320)}x180+0+0", "+repage", "-filter", "point", "-resize", "300%", ")"]
    if row:
        subprocess.run(["magick", "montage", *row, "-tile", "2x", "-geometry", "+4+4", "-background", "#444", os.path.join(case.dir, "sheet.png")], check=False)


def judge(case):
    """Compares, writes the report; True when nothing that must pass fails."""
    trouble = play(case)
    ours = os.path.join(case.dir, "ours.jsonl")
    res = []
    if not trouble and os.path.exists(case.orig) and os.path.exists(ours):
        res = compare.compare(case.orig, ours, shots(case))
    sheet(case)
    lines, ok = [f"{case.name}  [{case.system}]  {case.about}"], not trouble
    if trouble:
        lines.append(f"  STOP  {trouble}")
    got = {c: (r, d) for c, r, d in res}
    for c, (r, d) in got.items():
        must = c in case.checks
        if r == "SKIP" and not must:
            continue
        word = r if must or r != "FAIL" else ("OPEN" if c in case.open else "note")
        ok &= not (must and r != "PASS")
        lines.append(f"  {word:4}  {c:12} {d}")
    if not trouble:
        for c in case.checks:
            if c not in got:
                ok = False
                lines.append(f"  FAIL  {c:12} not measured")
    if not case.recorded() and case.checks:
        ok = False
        lines.append("  no recording of the original with these steps yet: sidebyside.py run " + case.name)
    lines.append("  " + ("ok" if ok else "FAILED") + f"   {case.dir}")
    text = "\n".join(lines)
    with open(os.path.join(case.dir, "report.txt"), "w", encoding="utf-8") as f:
        f.write(text + "\n")
    return ok, text


def pick(what):
    every = [os.path.relpath(f, CASES)[:-5] for f in sorted(glob.glob(os.path.join(CASES, "ff*", "*.toml")))]
    if not what:
        return [Case(n) for n in every]
    out = []
    for w in what:
        w = w.removesuffix(".toml")
        hit = [n for n in every if n == w or n.startswith(w + "/")] or [n for n in every if Case(n).system == w]
        if not hit:
            sys.exit(f"Nothing called {w} (a game, a system or a case); there are: {', '.join(every)}")
        out += hit
    return [Case(n) for n in dict.fromkeys(out)]


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in ("run", "ours", "record", "list"):
        sys.exit(__doc__)
    cmd, cases = sys.argv[1], pick(sys.argv[2:])
    if cmd == "list":
        for c in cases:
            print(f"{c.name:28} {c.system:18} {'recorded' if c.recorded() else '-':9} {c.about}")
        return
    binary()
    if cmd in ("run", "record"):
        games = {}
        for c in cases:
            if cmd == "record" or not c.recorded():
                games.setdefault(c.game, []).append(c)
        for n, cs in sorted(games.items(), reverse=True):
            for c in cs:
                print(f"recording {c.name} in the original …", flush=True)
                if not record(c):
                    print(f"  see {c.dir}/orig.txt")
            subprocess.run([DRIVE, "stop", str(n)], check=False)
    with ThreadPoolExecutor(6) as ex:
        done = list(ex.map(judge, cases))
    for _, text in done:
        print(text)
    bad = [c.name for c, (ok, _) in zip(cases, done) if not ok]
    print(f"\n{len(cases) - len(bad)} of {len(cases)} cases match" + (f"; not: {', '.join(bad)}" if bad else ""))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
