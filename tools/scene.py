#!/usr/bin/env python3
"""What a scene script needs: which story flags it looks at, what it sets, whom
it fights, where it leads and what leads to it. For writing a test case
(tools/sidebyside.py) that starts right before it.

  python3 -I tools/scene.py GAME NAME        e.g.  6 sc_e_0011
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import mnemonics, scripts, table  # noqa: E402


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    n, name = int(sys.argv[1]), sys.argv[2]
    maps = {r["map_name"].lower(): r["id"] for r in table(n, "map")}
    every = list(scripts(n))
    hits = [f for b, f in every if b == name]
    if not hits:
        sys.exit(f"No scene {name} in FF{n}")
    for f in hits:
        folder = os.path.basename(os.path.dirname(f))
        print(f"{name}: map {maps.get(folder.lower(), '?')} ({folder})")
        for m in mnemonics(f):
            op, o = m["mnemonic"], m.get("operands") or {}
            s, i = [x for x in o.get("sValues", []) if x], o.get("iValues", [0] * 8)
            if op == "Branch" and s and "Flag" in s[0]:
                print(f"  reads  {s[0].replace('ScenarioFlag', 'S')}:{i[0]} {' '.join(s[1:])} {i[1]}")
            elif op in ("SetFlag", "ResetFlag") and s:
                print(f"  {'sets ' if op == 'SetFlag' else 'clears'} {s[0].replace('ScenarioFlag', 'S')}:{i[0]}")
            elif op in ("Encount", "EncountBoss"):
                print(f"  fights monster_party {i[0]}, then {' '.join(s) or 'goes on'}")
            elif op == "ChangeMap":
                print(f"  goes to map {i[0]} point {i[1]}, then {' '.join(s) or 'ends'}")
    froms = {b for b, f in every for m in mnemonics(f) if b != name and name in ((m.get("operands") or {}).get("sValues") or [])}
    print("  comes after", ", ".join(sorted(froms)[:12]) or "nothing by name (a tile, a person or the map starts it)")


if __name__ == "__main__":
    main()
