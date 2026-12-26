"""Shared by the tools here: where things are, and how to read what the
original and ours write.  Tools run with `python3 -I`, so each adds this
folder to its path first."""
import csv
import glob
import json
import os
import subprocess

APP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOP = os.path.dirname(APP)
REF = os.path.join(TOP, "reference")          # never in git: made from the owner's games
RUNS = os.path.join(REF, "runs")              # recordings of both sides, per case
CASES = os.path.join(APP, "tests", "cases")   # what to run
DRIVE = os.path.join(APP, "tools", "original", "drive.sh")
ROMAN = ["", "I", "II", "III", "IV", "V", "VI"]


def game_dir(n):
    name = "FINAL FANTASY PR" if n == 1 else f"FINAL FANTASY {ROMAN[n]} PR"
    return os.path.join(os.path.expanduser("~/.steam/root/steamapps/common"), name)


def data(n, *parts):
    return os.path.join(APP, "gamedata", f"ff{n}", *parts)


def table(n, name):
    with open(data(n, "master", name + ".csv"), encoding="utf-8") as f:
        return list(csv.DictReader(f))


def binary():
    """Our program for test runs, built when its source is newer. FF1_BIN names
    another one, so a long run isn't disturbed by building."""
    if os.environ.get("FF1_BIN"):
        return os.environ["FF1_BIN"]
    exe = os.path.join(APP, "target", "fast", "ff1")
    src = [os.path.join(APP, "Cargo.toml"), *glob.glob(os.path.join(APP, "src", "*.rs"))]
    if not os.path.exists(exe) or max(map(os.path.getmtime, src)) > os.path.getmtime(exe):
        subprocess.run(["cargo", "build", "--profile", "fast", "-q"], cwd=APP, check=True)
    return exe


def tour(n, orders, at=None, timeout=60, env=None):
    """Plays a tour in ours without a window. Returns (exit code, output);
    -1 when it did not end in time."""
    import tempfile
    exe = os.environ.get("FF1_BIN") or os.path.join(APP, "target", "fast", "ff1")
    with tempfile.NamedTemporaryFile("w", suffix=".tour", encoding="utf-8") as f:
        f.write("\n".join(orders) + "\n")
        f.flush()
        cmd = [exe, "--play", str(n)] + (["--at", at] if at else [])
        try:
            r = subprocess.run(cmd, cwd=APP, env={**os.environ, "FF1_TOUR": f.name, **(env or {})}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout)
            return r.returncode, r.stdout.decode("utf-8", "replace")
        except subprocess.TimeoutExpired as e:
            return -1, (e.stdout or b"").decode("utf-8", "replace")


def scripts(n):
    """Every scene script of a game: (name, path)."""
    for f in sorted(glob.glob(data(n, "map", "**", "*.json"), recursive=True)):
        b = os.path.basename(f)[:-5]
        if b.startswith("sc_"):
            yield b, f


def mnemonics(path):
    try:
        with open(path, encoding="utf-8") as f:
            v = json.load(f)
    except (ValueError, OSError):
        return []
    return (v.get("Mnemonics") or []) if isinstance(v, dict) else []
