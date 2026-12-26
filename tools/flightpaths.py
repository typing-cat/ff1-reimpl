#!/usr/bin/env python3
"""Flights of FFVI's airship in its scenes, from logs of the original.

    python3 -I tools/flightpaths.py LOG...  > src/flight_paths.rs

LOG is what the driver's `birdlog` wrote while a scene ran.  Each flight to a
destination is cut out and kept as the few points between which it goes straight.
"""
import math
import re
import sys

SPAN = 4096.0


def flights(path):
    rows = [l.split() for l in open(path)][1:]
    out = {}
    for r in rows:
        m = re.search(r"飛空艇目的地移動：(\w+?)_0,0", r[13] if len(r) > 13 else "")
        if not m or (r[9], r[10]) == ("0", "0"):
            continue
        t, pitch = float(r[0]), math.radians(float(r[4]))
        out.setdefault(m[1], []).append([t, (float(r[9]) + 2040) / 16, (2040 - float(r[10])) / 16, float(r[1]),
                                         (float(r[6]) - 35) / 25, max(0.0, float(r[3]) - 311.77 * math.sin(pitch)) / 2])
    for k, v in out.items():
        t0 = v[0][0]
        for a, b in zip(v, v[1:]):
            for i, turn in ((1, SPAN / 16), (2, SPAN / 16), (3, 360)):
                b[i] += turn * round((a[i] - b[i]) / turn)
        for p in v:
            p[0] -= t0
    return out


def off(p, a, b):
    k = (p[0] - a[0]) / max(b[0] - a[0], 1e-6)
    m = [x + (y - x) * k for x, y in zip(a, b)]
    return max(abs(p[1] - m[1]) / 0.2, abs(p[2] - m[2]) / 0.2, abs(p[3] - m[3]) / 1.5, abs(p[4] - m[4]) / 0.03, abs(p[5] - m[5]) / 0.8)


def thin(v):
    if len(v) < 3:
        return v
    worst, i = max((off(p, v[0], v[-1]), n) for n, p in enumerate(v[1:-1], 1))
    return thin(v[:i + 1])[:-1] + thin(v[i:]) if worst > 1 else [v[0], v[-1]]


def main():
    found = {}
    for path in sys.argv[1:]:
        for k, v in flights(path).items():
            if len(v) > len(found.get(k, [])):
                found[k] = v
    print("//! FFVI's flights to a destination, made by tools/flightpaths.py from logs\n//! of the original (driver order `birdlog`).\nuse crate::flight::Path;\n")
    print("pub fn path(name: &str) -> Option<&'static Path> {\n    PATHS.iter().find(|p| p.0 == name).map(|p| &p.1)\n}\nstatic PATHS: &[(&str, Path)] = &[")
    for k, v in sorted(found.items()):
        print(f'    ("{k}", Path(&[')
        for p in thin(v):
            print("        (" + ", ".join(f"{x:.2f}" for x in p) + "),")
        print("    ])),")
    print("];")


main()
