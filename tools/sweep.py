#!/usr/bin/env python3
"""Lists, game by game, every order the original's data uses and whether the
rebuild names it anywhere in its code, so gaps show up before a scene does.

  python3 -I tools/sweep.py [GAME ...]      (GAME 1..6; all by default)

What it sweeps, from app/gamedata/ffN:
  scene scripts   map/**/sc_*.json and ev_*.json mnemonics     (src/script.rs)
  battle scripts  ai/sc_b_*.json mnemonics and their SysCalls  (src/story_fight.rs)
  monster AI      ai/sc_ai_*.json mnemonics                    (src/battle.rs)
  functions       master/function_group.csv function ids used by abilities and
                  items, against the numbers apply() matches   (src/battle.rs)

"Handled" means the name appears as a quoted match arm in the code (or, for
functions, as a number arm in apply()). That is a first check, not proof that
it behaves as in the original: each row says how many files use it, so the
most used gaps come first. Writes docs/SWEEP.md and prints a summary.
"""
import csv
import glob
import json
import os
import re
import sys
from collections import Counter, defaultdict

APP = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def arms(path):
    """Every quoted name used as a match arm (or in a list of names) in a file."""
    src = open(os.path.join(APP, path), encoding="utf-8").read()
    names = set()
    for m in re.finditer(r'((?:"[^"\n]+"\s*\|\s*)*"[^"\n]+")\s*(?:if [^\n]*?)?=>', src):
        names.update(re.findall(r'"([^"\n]+)"', m.group(1)))
    # names kept in arrays (SIDE_OPS, SIDE_CALLS ...) and matches!(..)
    for m in re.finditer(r'&\[(&?"[^\]]+)\]', src):
        names.update(re.findall(r'"([^"\n]+)"', m.group(1)))
    for m in re.finditer(r'matches!\([^,]+,\s*([^)]*)\)', src):
        names.update(re.findall(r'"([^"\n]+)"', m.group(1)))
    return names


def literals():
    """Every quoted string in the code: a SysCall handled by its start
    ("メンバー加入：" for any member joining) counts too."""
    out = set()
    for f in glob.glob(os.path.join(APP, "src", "*.rs")):
        out.update(x for x in re.findall(r'"([^"\n\\]{3,})"', open(f, encoding="utf-8").read()))
    return out


def tests():
    """Words the code looks for inside a name (name.contains("加入"),
    name.starts_with("控えに移動")): any name holding one counts."""
    out = set()
    for f in glob.glob(os.path.join(APP, "src", "*.rs")):
        src = open(f, encoding="utf-8").read()
        out.update(re.findall(r'name\.(?:contains|starts_with|ends_with)\("([^"\n]+)"\)', src))
    return {t for t in out if len(t) >= 2}


TESTS = None


def handled_by(name, ok, lits):
    global TESTS
    if TESTS is None:
        TESTS = tests()
    if name in ok or (isinstance(name, str) and any(t in name for t in TESTS if not t.isascii())):
        return True
    return any(len(l) >= 3 and (name.startswith(l) and (l[-1] in "：:" or not l.isascii())) for l in lits)


def mnemonics(files):
    used, where = Counter(), defaultdict(set)
    calls, cwhere = Counter(), defaultdict(set)
    for f in files:
        try:
            v = json.load(open(f, encoding="utf-8"))
        except (ValueError, OSError):
            continue
        ms = v.get("Mnemonics") if isinstance(v, dict) else None
        if not ms:
            continue
        name = os.path.basename(f)
        for m in ms:
            op = m.get("mnemonic", "")
            used[op] += 1
            where[op].add(name)
            if op == "SysCall":
                s = (m.get("operands", {}).get("sValues") or [""])[0]
                calls[s] += 1
                cwhere[s].add(name)
    return used, where, calls, cwhere


def apply_numbers():
    nums = set()
    for path, name in (("src/battle.rs", "fn apply("), ("src/six_moves.rs", "fn six_effect("), ("src/six_moves.rs", "fn six_once(")):
        src = open(os.path.join(APP, path), encoding="utf-8").read()
        a = src.index(name)
        body = src[a:src.index("\n    }\n", a + 10)]
        for m in re.finditer(r'^\s*((?:\d+\s*\|\s*)*\d+)\s*(?:if [^\n]*?)?=>', body, re.M):
            nums.update(int(x) for x in re.findall(r"\d+", m.group(1)))
    return nums


def functions(game):
    root = os.path.join(APP, "gamedata", f"ff{game}", "master")
    try:
        groups = {r["id"]: r for r in csv.DictReader(open(os.path.join(root, "function_group.csv"), encoding="utf-8"))}
    except OSError:
        return Counter()
    used = Counter()
    for table, col in (("ability", "battle_function_group_id"), ("item", "battle_function_group_id")):
        try:
            rows = list(csv.DictReader(open(os.path.join(root, f"{table}.csv"), encoding="utf-8")))
        except OSError:
            continue
        for r in rows:
            g = groups.get(r.get(col, "0"))
            if not g:
                continue
            for k in range(1, 4):
                f = g.get(f"function{k}_id", "0")
                if f and f != "0":
                    used[int(f)] += 1
    return used


def section(out, title, used, where, handled, note="", lits=()):
    gaps = [(k, used[k]) for k in used if k and not handled_by(k, handled, lits)]
    gaps.sort(key=lambda kv: (-len(where[kv[0]]), kv[0]))
    known = len(used) - len(gaps)
    out.append(f"### {title}\n")
    if note:
        out.append(note + "\n")
    out.append(f"{known} of {len(used)} kinds handled; {len(gaps)} not named in the code.\n")
    if gaps:
        out.append("| not handled | uses | files | e.g. |\n|---|---|---|---|")
        for k, n in gaps[:40]:
            ex = ", ".join(sorted(where[k])[:3])
            out.append(f"| {k} | {n} | {len(where[k])} | {ex} |")
        if len(gaps) > 40:
            out.append(f"| … {len(gaps) - 40} more | | | |")
    out.append("")
    return len(gaps)


def main():
    games = [int(a) for a in sys.argv[1:]] or [1, 2, 3, 4, 5, 6]
    scene_ok = set().union(*(arms(os.path.relpath(f, APP)) for f in glob.glob(os.path.join(APP, "src", "*.rs"))))
    lits = literals()
    battle_ok = arms("src/battle.rs") | arms("src/story_fight.rs") | arms("src/six_moves.rs")
    fn_ok = apply_numbers()
    out = ["# Data sweep: what the original's files use that the rebuild doesn't name", "",
           "Made by `python3 -I tools/sweep.py`. A name counts as handled when the code has it as a match arm; that is a first check, not proof that it behaves as in the original.", ""]
    summary = []
    for n in games:
        base = os.path.join(APP, "gamedata", f"ff{n}")
        if not os.path.isdir(base):
            continue
        out.append(f"## FF{['', 'I', 'II', 'III', 'IV', 'V', 'VI'][n]}\n")
        scenes = glob.glob(os.path.join(base, "map", "**", "sc_*.json"), recursive=True) + glob.glob(os.path.join(base, "map", "**", "ev_*.json"), recursive=True)
        u, w, c, cw = mnemonics(scenes)
        g1 = section(out, f"Scene scripts ({len(scenes)} files)", u, w, scene_ok)
        g1s = section(out, "Scene scripts' SysCalls", c, cw, scene_ok, lits=lits)
        bs = glob.glob(os.path.join(base, "ai", "sc_b_*.json"))
        u, w, c, cw = mnemonics(bs)
        g2 = section(out, f"Battle scripts ({len(bs)} files)", u, w, battle_ok) if bs else 0
        g2s = section(out, "Battle scripts' SysCalls", c, cw, battle_ok, lits=lits) if bs else 0
        ai = glob.glob(os.path.join(base, "ai", "sc_ai_*.json"))
        u, w, c, cw = mnemonics(ai)
        g3 = section(out, f"Monster AI ({len(ai)} files)", u, w, battle_ok) if ai else 0
        fu = functions(n)
        fw = {k: {"ability/item"} for k in fu}
        g4 = section(out, "Battle functions (function_group ids used by abilities and items)", fu, fw, fn_ok)
        summary.append(f"FF{n}: scene {g1} (+{g1s} SysCalls), battle scripts {g2} (+{g2s} SysCalls), AI {g3}, functions {g4} not handled")
    out.append("## Summary\n")
    out.extend(f"- {s}" for s in summary)
    os.makedirs(os.path.join(APP, "docs"), exist_ok=True)
    open(os.path.join(APP, "docs", "SWEEP.md"), "w", encoding="utf-8").write("\n".join(out) + "\n")
    print("\n".join(summary))
    print("written: docs/SWEEP.md")


if __name__ == "__main__":
    main()
