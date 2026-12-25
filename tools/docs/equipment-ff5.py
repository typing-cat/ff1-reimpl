#!/usr/bin/env python3
"""Writes docs/ff5/EQUIPMENT.md, docs/ff5/JOB-TABLE.md and
docs/ff5/DATA-TABLES.md: FFV's weapons, armour, accessories, summons
("espers"), items, magic, jobs and their abilities, and every master table,
straight from the extracted master tables (gamedata/ff5/master) and the
English texts.  Run from app/:  python3 -I tools/docs/equipment-ff5.py"""
import csv
import glob
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
M = os.path.join(ROOT, "gamedata", "ff5", "master")
DOCS = os.path.join(ROOT, "docs", "ff5")


def rows(name):
    with open(os.path.join(M, name + ".csv"), encoding="utf-8") as f:
        return list(csv.DictReader(f))


def table(name):
    return {r["id"]: r for r in rows(name)}


msg = {}
for p in glob.glob(os.path.join(ROOT, "gamedata", "ff5", "message", "*_en.txt")):
    with open(p, encoding="utf-8-sig") as f:
        for line in f:
            if "\t" in line:
                k, v = line.rstrip("\n").split("\t", 1)
                msg[k] = v


def clean(s):
    return re.sub(r"<[^>]*>", "", s or "").replace("\\n", " ").replace("|", "/").strip()


content = table("content")
by_kind = {}
for c in content.values():
    by_kind.setdefault((c["type_id"], c["type_value"]), c)

# content type_id: 1 item, 2 weapon, 3 armour, 4 ability, 7 command.
KIND = {"item": 1, "weapon": 2, "armor": 3, "ability": 4, "command": 7}


def name(kind, v):
    c = by_kind.get((str(KIND[kind]), str(v)))
    n = clean(msg.get(c["mes_id_name"], "")) if c else ""
    return "" if n == "None" else n


def desc(kind, v):
    c = by_kind.get((str(KIND[kind]), str(v)))
    return clean(msg.get(c["mes_id_description"], "")) if c else ""


def cname(cid):
    c = content.get(str(cid))
    return clean(msg.get(c["mes_id_name"], "")) if c else ""


ability = table("ability")
fgroup = table("function_group")
item, weapon, armor = table("item"), table("weapon"), table("armor")
job = table("job")
command = table("command")
learning = rows("learning")
exp = rows("exp_table")


def funcs(g):
    r = fgroup.get(str(g))
    if not r:
        return ""
    out = []
    for n in (1, 2, 3):
        f = r.get(f"function{n}_id", "0")
        if f and f != "0":
            vals = [r.get(f"function{n}_value{k}", "0") for k in (1, 2, 3)]
            out.append(f"{f}:{','.join(v for v in vals if v != '0') or '0'}")
    return " ".join(out)


def stats(r):
    out = []
    for k, s in (("strength", "Str"), ("vitality", "Vit"), ("agility", "Agi"), ("magic", "Mag")):
        v = int(r.get(k, 0) or 0)
        if v:
            out.append(f"{s}{v:+d}")
    return " ".join(out)


def job_name(j):
    return clean(msg.get(job[str(j)]["mes_id_name"], "")) if str(j) in job else str(j)


CATEGORY = {"1": "Sword", "3": "Knight sword", "4": "Katana", "5": "Knife", "6": "Spear", "8": "Axe",
            "10": "Staff", "11": "Rod", "12": "Bow", "14": "Thrown", "15": "Shuriken", "16": "Harp",
            "17": "Bell", "19": "Whip", "20": "Flail"}
PART = {"2": "Shield", "3": "Body", "4": "Head", "5": "Accessory"}
GROUP = {"1": "White", "2": "Black", "3": "Time", "4": "Spellblade", "5": "Summon", "6": "Song",
         "7": "7", "8": "8", "9": "Blue"}

out = []
w = out.append
w("# FFV equipment, magic, summons and items\n")
w("Made by `tools/docs/equipment-ff5.py` from the copied game data; do not edit by hand.\n")
w("## How the tables fit together\n")
w("- `content` names everything a party can own or learn: type 1 item, 2 weapon, 3 armour (shields, helmets, body armour and accessories), 4 ability (spells, songs, summons, support abilities), 7 command.")
w("- `weapon.category_type` is the kind (the Equip Swords … supports go by it); `two_handed_flag` lets Two-Handed grip it; `back_flag` hits as hard from the back row; `throw_flag` can be thrown (Ninja).")
w("- `armor.parts_group_id` is the place: 2 shield, 3 body, 4 head, 5 accessory.  `equip_job_group_id` names the jobs (`job_group`).")
w("- `wear_function_group_id` (`function_group`) is what wearing it does; `trigger_ability_id` is the spell it casts when used as an item in battle.")
w("- `ability.ability_group_id` is the spell's school: 1 White, 2 Black, 3 Time, 4 Spellblade, 5 Summon, 6 Song, 9 Blue.  A magic command (`command.ability_group_id`, `command_lv`) casts the schools `ability_group` lists for it, up to its level: White Magic Lv. 3 casts white spells to level 3; Red Magic white and black to 3.")
w("- Spells are bought in shops (or learnt: Blue Magic from monsters with Learn) and then known by the whole party; the job decides who can cast them.\n")

w(f"## Weapons ({len(weapon)})\n")
w("| id | name | kind | atk | hit | element | stats | 2H | back | throw | casts | wear fn | price |")
w("|---:|---|---|---:|---:|---:|---|---|---|---|---|---|---:|")
for r in sorted(weapon.values(), key=lambda r: int(r["id"])):
    n = name("weapon", r["id"])
    if not n:
        continue
    t = r["trigger_ability_id"]
    w(f"| {r['id']} | {n} | {CATEGORY.get(r['category_type'], r['category_type'])} | {r['attack']} | {r['accuracy_rate']} | {r['attribute_id']} | {stats(r)} | {'yes' if r['two_handed_flag'] == '1' else ''} | {'yes' if r['back_flag'] == '1' else ''} | {'yes' if r['throw_flag'] == '1' else ''} | {name('ability', t) if t != '0' else ''} | {funcs(r['wear_function_group_id'])} | {r['buy']} |")
w("")

for part, title in (("2", "Shields"), ("4", "Helmets"), ("3", "Body armour"), ("5", "Accessories")):
    rs = [r for r in armor.values() if r["parts_group_id"] == part and name("armor", r["id"])]
    w(f"## {title} ({len(rs)})\n")
    w("| id | name | def | mdef | evade | m.evade | stats | wear fn | resists (attr/cond) | price |")
    w("|---:|---|---:|---:|---:|---:|---|---|---|---:|")
    for r in sorted(rs, key=lambda r: int(r["sort_id"])):
        w(f"| {r['id']} | {name('armor', r['id'])} | {r['defense']} | {r['ability_defense']} | {r['evasion_rate']} | {r['ability_evasion_rate']} | {stats(r)} | {funcs(r['wear_function_group_id'])} | {r['resistance_attribute']}/{r['resistance_condition']} | {r['buy']} |")
    w("")

w("## Summons (FFV's \"espers\")\n")
w("FFV has no magicite: summons are spells of school 5, bought (or won from the summon itself in battle) and cast with Summon (Summoner) or the Summon Lv. N abilities.\n")
w("| id | name | level | MP | power | element | description |")
w("|---:|---|---:|---:|---:|---:|---|")
for r in sorted(ability.values(), key=lambda r: (int(r["ability_lv"]), int(r["sort_id"]))):
    if r["ability_group_id"] == "5" and name("ability", r["id"]):
        w(f"| {r['id']} | {name('ability', r['id'])} | {r['ability_lv']} | {r['use_value']} | {r['standard_value']} | {r['attribute_id']} | {desc('ability', r['id'])} |")
w("")

w("## Magic by school\n")
w("| school | id | name | level | MP | power | price |")
w("|---|---:|---|---:|---:|---:|---:|")
for g in ("1", "2", "3", "4", "6", "9"):
    for r in sorted(ability.values(), key=lambda r: (int(r["ability_lv"]), int(r["sort_id"]))):
        if r["ability_group_id"] == g and name("ability", r["id"]):
            w(f"| {GROUP[g]} | {r['id']} | {name('ability', r['id'])} | {r['ability_lv']} | {r['use_value']} | {r['standard_value']} | {r['buy']} |")
w("")

w(f"## Items ({len(item)})\n")
w("| id | name | power | battle fn | menu fn | throw | drink | price | description |")
w("|---:|---|---:|---|---|---|---|---:|---|")
for r in sorted(item.values(), key=lambda r: int(r["sort_id"])):
    n = name("item", r["id"])
    if n:
        w(f"| {r['id']} | {n} | {r['standard_value']} | {funcs(r['battle_function_group_id'])} | {funcs(r['menu_function_group_id'])} | {'yes' if r['throw_flag'] == '1' else ''} | {'yes' if r['drink_flag'] == '1' else ''} | {r['buy']} | {desc('item', r['id'])} |")
w("")
with open(os.path.join(DOCS, "EQUIPMENT.md"), "w", encoding="utf-8") as f:
    f.write("\n".join(out) + "\n")

# Jobs: stats, commands, levels and what each level teaches.
out = []
w = out.append
w("# FFV jobs and their abilities\n")
w("Made by `tools/docs/equipment-ff5.py`; do not edit by hand.  Stats are added to the member's own (`job.csv`); commands are `change_command_1-4` (0 a free place for a learnt ability; the Berserker's second place is empty, not free); ABP totals per level are `exp_table` type 101; each level teaches `learning` type 5's content.\n")
for jid in sorted(job, key=int):
    j = job[jid]
    cmds = []
    for k in range(1, 5):
        c = j[f"change_command_{k}"]
        cmds.append("(free)" if c == "0" else clean(msg.get(command.get(c, {}).get("mes_id_name", ""), c)))
    steps = sorted((int(r["lv"]), int(r["total_exp"])) for r in exp if r["type_id"] == "101" and r["group_id"] == jid)
    teach = {int(r["value1"]): r["content_id"] for r in learning if r["type_id"] == "5" and r["job_id"] == jid}
    w(f"## {job_name(jid)} (job {jid})\n")
    w(f"Str {j['strength']}, Vit {j['vitality']}, Agi {j['agility']}, Mag {j['magic']}.  Commands: {', '.join(cmds)}.\n")
    if steps:
        w("| level | ABP total | teaches |")
        w("|---:|---:|---|")
        for lv, total in steps:
            w(f"| {lv} | {total} | {cname(teach.get(lv, ''))} |")
        w("")
with open(os.path.join(DOCS, "JOB-TABLE.md"), "w", encoding="utf-8") as f:
    f.write("\n".join(out) + "\n")

# Every master table.
out = ["# FFV data tables (master/*.csv)\n", "Made by `tools/docs/equipment-ff5.py` from the copied game data (`gamedata/ff5/master`). Rows, and the first columns after `id`.\n", "| Table | Rows | Columns |", "|---|---:|---|"]
for p in sorted(glob.glob(os.path.join(M, "*.csv"))):
    with open(p, encoding="utf-8") as f:
        rd = csv.reader(f)
        head = next(rd, [])
        n = sum(1 for _ in rd)
    cols = [c for c in head if c != "id"]
    more = " …" if len(cols) > 8 else ""
    out.append(f"| {os.path.basename(p)[:-4]} | {n} | {', '.join(cols[:8])}{more} |")
with open(os.path.join(DOCS, "DATA-TABLES.md"), "w", encoding="utf-8") as f:
    f.write("\n".join(out) + "\n")
print("wrote docs/ff5/EQUIPMENT.md, JOB-TABLE.md, DATA-TABLES.md", file=sys.stderr)
