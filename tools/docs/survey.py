#!/usr/bin/env python3
"""Counts what FFVI's scene scripts use and whether our engine knows it.

Reads the copied game data (gamedata/ff6) and our source (src/), and writes
docs/ff6/SCRIPT-CATALOGUE.md: every script command and every SysCall name,
how often the original's scripts use it, and whether src/ mentions it.

    python3 -I tools/docs/survey.py            (run in app/)

"Handled" only means the name is written in our source; docs/ff6/SCRIPTS.md
says what each one does and how faithfully.
"""
import collections
import glob
import json
import os
import re
import sys

APP = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME = sys.argv[1] if len(sys.argv) > 1 else "ff6"
DATA = os.path.join(APP, "gamedata", GAME)


def ops_of(node, out):
    if isinstance(node, dict):
        if "mnemonic" in node:
            out.append(node)
        for v in node.values():
            ops_of(v, out)
    elif isinstance(node, list):
        for v in node:
            ops_of(v, out)


def main():
    ops = collections.Counter()
    sys_calls = collections.Counter()
    files = sorted(glob.glob(os.path.join(DATA, "map", "*", "*", "sc_*.json")))
    for f in files:
        try:
            doc = json.load(open(f, encoding="utf-8"))
        except (OSError, ValueError):
            continue
        found = []
        ops_of(doc, found)
        for op in found:
            m = op["mnemonic"]
            ops[m] += 1
            if m == "SysCall":
                s = (op.get("operands", {}).get("sValues") or [""])[0]
                # The name before any ":" argument (名前入力：ティナ).
                sys_calls[re.split("[:：]", s)[0]] += 1
    src = ""
    for f in glob.glob(os.path.join(APP, "src", "*.rs")):
        src += open(f, encoding="utf-8").read()

    # SysCalls matched by their start or a word in them (名前入力：…, …加入).
    starts = set(re.findall(r'(?:starts_with|strip_prefix)\("([^"]+)"\)', src))
    words = set(re.findall(r'contains\("([^"]+)"\)', src))

    def known(name):
        return f'"{name}' in src

    def known_call(name):
        return known(name) or any(name.startswith(p.rstrip(":：")) for p in starts) or any(w in name for w in words if len(w) >= 2 and not w.isascii())

    total = sum(ops.values())
    done = sum(n for m, n in ops.items() if known(m))
    lines = [
        f"# {GAME.upper()} script catalogue",
        "",
        "Made by `tools/docs/survey.py` from the copied game data; do not edit by hand.",
        "",
        f"{len(files)} scripts, {total} commands of {len(ops)} kinds, {len(sys_calls)} SysCall names.",
        f"Commands whose name our source knows: {done} of {total} ({100 * done / max(total, 1):.1f}%).",
        f"SysCalls our source knows: {sum(n for m, n in sys_calls.items() if known_call(m))} of {sum(sys_calls.values())}.",
        "",
        "## Commands",
        "",
        "| Command | Uses | In our source |",
        "|---|---:|---|",
    ]
    for m, n in ops.most_common():
        lines.append(f"| {m} | {n} | {'yes' if known(m) else '**no**'} |")
    lines += ["", "## SysCall names", "", "| SysCall | Uses | In our source |", "|---|---:|---|"]
    for m, n in sys_calls.most_common():
        lines.append(f"| {m or '(empty)'} | {n} | {'yes' if known_call(m) else '**no**'} |")
    out = os.path.join(APP, "docs", GAME, "SCRIPT-CATALOGUE.md")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    open(out, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    missing = [(m, n) for m, n in ops.most_common() if not known(m)]
    print(f"{done}/{total} commands known; not known: {missing[:30]}")
    sk = sum(n for m, n in sys_calls.items() if known_call(m))
    print(f"SysCalls known {sk}/{sum(sys_calls.values())}; not known:", [(m, n) for m, n in sys_calls.most_common() if not known_call(m)][:45])


main()
