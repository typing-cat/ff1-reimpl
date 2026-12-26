#!/usr/bin/env python3
"""Plays everything a game's data holds in ours, without a window, and lists
what goes wrong (steps 1 and 2 of docs/GUIDE.md).

  python3 -I tools/runall.py GAME scripts [NAME ...]   every scene script to its end
  python3 -I tools/runall.py GAME maps [ID ...]        every map: loads, shows something, hero not in a wall of black
  python3 -I tools/runall.py GAME battles [ID ...]     every formation: opens, nobody off the screen or on top of another
  python3 -I tools/runall.py GAME fights [ID ...]      every formation fought by itself to its end (the party can't fall)

Options: --part K/N does one part of N (run parts side by side), --secs S stops
after S seconds and says how far it got (default 55). Without a story behind
them some scenes wait for people who aren't there: a scene that stops here is
to be looked at with its flags set (tools/scene.py), not yet a bug.
Writes reference/runs/ffN/all-KIND[-K].txt, one line per finding.
"""
import json
import os
import re
import sys
import tempfile
import time
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import RUNS, binary, scripts, table, tour  # noqa: E402

WORKERS = int(os.environ.get("WORKERS") or max(2, (os.cpu_count() or 4) - 4))     # leaves the computer usable
START = "1:1"


def split(out):
    """The output by item: each starts with a line `ITEM name`."""
    got, now = {}, None
    for line in out.splitlines():
        m = re.match(r"ITEM (\S+)", line)
        if m:
            now = m[1]
            got[now] = []
        elif now:
            got[now].append(line)
    return got


def problems(lines):
    for l in lines:
        if "not handled:" in l or "is missing" in l or "TIMED OUT" in l or "panicked" in l or "no end:" in l:
            yield re.sub(r"^.*(not handled:|TIMED OUT|panicked|no end)", r"\1", l).strip()


def run(n, items, orders, end, secs, start=START):
    """Plays items one after another; when one brings the program down, the
    rest go on in a new one. Yields (item, output lines, finished)."""
    items = list(items)
    while items:
        todo = []
        for i in items:
            todo += [f"say ITEM {i}", *orders(i)]
        left = end - time.time()
        if left < 3:
            return
        code, out = tour(n, todo + ["say ITEM -"], start, timeout=min(secs * len(items) + 5, left), env={"FF1_TRACE": "1"})
        got = split(out)
        ended = "-" in got
        got.pop("-", None)
        names = list(got)
        for i in names if ended else names[:-1]:
            yield i, got[i], True
        if ended:
            return
        if not names and "panicked" not in out:
            return              # the time was up while the program started
        if not names:
            yield items[0], ["panicked before it began: " + out[-200:]], True
            items = items[1:]
            continue
        last = names[-1]
        if end - time.time() < 3 and code == -1:
            return                                # out of time, not its fault
        why = [l for l in got[last] if "panicked" in l] or ["no end: ran out of time" if code == -1 else "ended at the title screen (a lost fight, or the ending)" if code == 0 else f"panicked (code {code})"]
        yield last, got[last] + why, True
        items = items[items.index(last) + 1:]


def bodies(path):
    """Everyone's rectangle in each logged fight, by the log's last frame."""
    now, best = {}, {}
    with open(path, encoding="utf-8") as f:
        for raw in f:
            o = json.loads(raw)
            if o["k"] == "f":
                if now:
                    best = now
                now = {}
            elif o["k"] == "body":
                now[(o["side"], o["slot"])] = (o["scr"], o["name"])
    return now or best


def layout(b):
    foes = [(k[1], r, nm) for k, (r, nm) in b.items() if k[0] == "foe"]
    if not foes:
        yield "nobody to fight on the screen"
    for i, (x, y, w, h), nm in foes:
        # ours shows 320x240, the windows from 176 down
        if x < -8 or x + w > 328 or y < -8 or y + h > 196:
            yield f"off the screen: {nm} at {x},{y} size {w}x{h}"
    for a in range(len(foes)):
        for c in range(a + 1, len(foes)):
            (_, p, pn), (_, q, qn) = foes[a], foes[c]
            w = min(p[0] + p[2], q[0] + q[2]) - max(p[0], q[0])
            h = min(p[1] + p[3], q[1] + q[3]) - max(p[1], q[1])
            if w > 0 and h > 0 and w * h > 0.6 * min(p[2] * p[3], q[2] * q[3]):
                yield f"on top of each other: {pn} and {qn}"


def main():
    args = sys.argv[1:]
    opt = {}
    for k in ("--part", "--secs"):
        if k in args:
            i = args.index(k)
            opt[k] = args[i + 1]
            del args[i:i + 2]
    if len(args) < 2 or args[1] not in ("scripts", "maps", "battles", "fights"):
        sys.exit(__doc__)
    n, kind, only = int(args[0]), args[1], args[2:]
    secs = float(opt.get("--secs", 55))
    binary()
    tmp = tempfile.TemporaryDirectory(prefix="runall-")
    if kind == "scripts":
        # sc_b_ belong to fights and run with them
        items = sorted({b for b, _ in scripts(n) if not b.startswith("sc_b_")})
        def orders(i):
            # fights that belong to a scene are fought by themselves
            return ["strong", "undying", "auto 1", "frail", f"script {i}", "wait 2", "until walk 12000"]
        each = 12
    elif kind == "maps":
        items = [r["id"] for r in table(n, "map") if r["map_name"] not in ("", "None")]
        def orders(i):
            return [f"goto {i} 1", "wait 2", "until walk 3600", "wait 40", f"shot {tmp.name}/{i}.png", "where"]
        each = 5
    elif kind == "fights":
        items = [r["id"] for r in table(n, "monster_party")]
        four = ["party 1:40 5:40 6:40 3:40"] if n == 6 else []
        def orders(i):
            # twenty seconds as it comes, then the foes are nearly done for,
            # and the ones no blow finds fall by themselves; FFVI's last
            # battle (472) has four rounds
            return ["strong", "until walk 1200", *four, "strong", "undying", "auto 1", f"battle {i}", "await battle 600", "wait 1200", "foehp 1", "wait 2400", "fell 0", "wait 1500", "fell 0", *(["wait 2400", "fell 0"] * 2 if (n, i) == (6, "472") else []), "until walk 9000", "where"]
        each = 40
    else:
        items = [r["id"] for r in table(n, "monster_party")]
        def orders(i):
            return ["strong", "until walk 1200", f"battle {i}", "await battle 600", "wait 200", f"log {tmp.name}/{i}.jsonl", "wait 2", "log off"]
        each = 5
    if only:
        items = [i for i in items if i in only]
    tag = ""
    if "--part" in opt:
        k, m = map(int, opt["--part"].split("/"))
        items, tag = items[k - 1::m], f"-{k}"
    end = time.time() + secs
    # a formation is one short run of its own: a fight has no way out but its end
    size = 1 if kind in ("battles", "fights") else 6
    chunks = [items[i:i + size] for i in range(0, len(items), size)]
    done, found, count = set(), defaultdict(list), Counter()

    def work(chunk):
        # FFVI's fights from a town: its world map is slow to draw, and a long
        # wait there looked like a fight without an end
        return list(run(n, chunk, orders, end, each, "21:1" if n == 6 and kind in ("fights", "scripts") else START))
    with ThreadPoolExecutor(WORKERS) as ex:
        for res in ex.map(work, chunks):
            for i, lines, _ in res:
                done.add(i)
                bad = list(dict.fromkeys(problems(lines)))
                if kind == "battles" and os.path.exists(f"{tmp.name}/{i}.jsonl"):
                    bad += list(layout(bodies(f"{tmp.name}/{i}.jsonl")))
                if kind == "maps" and os.path.exists(f"{tmp.name}/{i}.png"):
                    if dark(f"{tmp.name}/{i}.png"):
                        bad.append("nothing but black around the hero")
                    at = next((l for l in lines if l.startswith("at ")), "")
                    if f"on map {i}," not in at:
                        bad.append("ended elsewhere: " + at[:60])
                for b in bad:
                    found[i].append(b)
                    count[re.sub(r"[\d.,-]+", "#", b)[:90]] += 1
    os.makedirs(os.path.join(RUNS, f"ff{n}"), exist_ok=True)
    path = os.path.join(RUNS, f"ff{n}", f"all-{kind}{tag}.txt")
    with open(path, "w", encoding="utf-8") as f:
        for i in items:
            if i in done:
                f.write(f"{i}: {'; '.join(found[i]) or 'ok'}\n")
            else:
                f.write(f"{i}: not reached\n")
    print(f"FF{n} {kind}{tag}: {len(done) - sum(1 for i in found if found[i])} fine, {sum(1 for i in found if found[i])} with findings, {len(items) - len(done)} not reached in {secs:g} s   {path}")
    for b, k in count.most_common(12):
        print(f"  {k:4}  {b}")


def dark(path):
    """The middle of a picture (the 640x480 field without its corners) is black."""
    with open(path, "rb") as f:
        raw = f.read()
    import zlib
    if raw[:4] == b"\x89PNG":
        w, h = int.from_bytes(raw[16:20], "big"), int.from_bytes(raw[20:24], "big")
        i, data = 8, b""
        while i < len(raw):
            k = int.from_bytes(raw[i:i + 4], "big")
            if raw[i + 4:i + 8] == b"IDAT":
                data += raw[i + 8:i + 8 + k]
            i += 12 + k
        rows = zlib.decompress(data)
        # colours vary somewhere in a picture that shows a map
        return len(rows) > 0 and len(data) < w * h * 0.03
    return False


if __name__ == "__main__":
    main()
