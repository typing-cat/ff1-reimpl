#!/usr/bin/env python3
"""Writes docs/ff6/EQUIPMENT.md: FFVI's weapons, armour, relics, espers and
items, straight from the extracted master tables (gamedata/ff6/master) and
the English texts.  Run from app/:  python3 -I tools/docs/equipment-ff6.py"""
import csv
import glob
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
M = os.path.join(ROOT, "gamedata", "ff6", "master")


def table(name):
    with open(os.path.join(M, name + ".csv"), encoding="utf-8") as f:
        return {r["id"]: r for r in csv.DictReader(f)}


msg = {}
for p in glob.glob(os.path.join(ROOT, "gamedata", "ff6", "message", "*_en.txt")):
    with open(p, encoding="utf-8-sig") as f:
        for line in f:
            if "\t" in line:
                k, v = line.rstrip("\n").split("\t", 1)
                msg[k] = v

content = table("content")
by_kind = {}
for c in content.values():
    by_kind.setdefault((c["type_id"], c["type_value"]), c)


def clean(s):
    return re.sub(r"<[^>]*>", "", s or "").replace("\\n", " ").replace("|", "/").strip()


def name(kind, v):
    c = by_kind.get((str(kind), str(v)))
    return clean(msg.get(c["mes_id_name"], "")) if c else ""


def desc(kind, v):
    c = by_kind.get((str(kind), str(v)))
    return clean(msg.get(c["mes_id_description"], "")) if c else ""


ability = table("ability")
fgroup = table("function_group")
learning = list(table("learning").values())
item, weapon, armor = table("item"), table("weapon"), table("armor")


def funcs(g):
    r = fgroup.get(str(g))
    if not r:
        return ""
    out = []
    for n in (1, 2, 3):
        f = r[f"function{n}_id"]
        if f != "0":
            vals = [r[f"function{n}_value{k}"] for k in (1, 2, 3)]
            while vals and vals[-1] == "0":
                vals.pop()
            out.append(f + ("(" + ",".join(vals) + ")" if vals else ""))
    return " ".join(out)


def ab_name(a):
    return name(4, a) if a and a != "0" else ""


def teaches(content_id):
    rows = [r for r in learning if r["type_id"] == "4" and r["value1"] == content_id]
    return ", ".join(f"{ab_name(by_content(r['content_id']))} ×{r['value2']}" for r in rows)


def by_content(cid):
    c = content.get(str(cid))
    return c["type_value"] if c else "0"


def content_id(kind, v):
    c = by_kind.get((str(kind), str(v)))
    return c["id"] if c else ""


STATS = ("strength", "vitality", "agility", "intelligence", "spirit", "magic")
SHORT = dict(strength="Str", vitality="Vit", agility="Spd", intelligence="Int", spirit="Spr", magic="Mag")


def bonus(r):
    s = [f"{SHORT[k]}{int(r[k]):+d}" for k in STATS if r.get(k, "0") not in ("0", "")]
    for k, n in (("max_hp_up", "HP"), ("max_mp_up", "MP")):
        if r.get(k, "0") not in ("0", ""):
            s.append(f"{n}+{r[k]}%")
    return " ".join(s)


CATEGORY = {"1": "sword", "3": "great sword", "4": "katana", "5": "knife", "6": "spear", "11": "rod",
            "14": "throwing", "15": "shuriken", "18": "claw", "20": "flail", "21": "brush",
            "22": "card / dart", "50": "bow-gun (Hawkeye, Sniper)"}

out = []
w = out.append
w("# FFVI: weapons, armour, relics, espers and items\n")
w("Made by `tools/docs/equipment-ff6.py` from the extracted master tables and the English texts; "
  "run it again after a new extraction.  Numbers are the tables' own.  Columns not shown are "
  "listed in DATA-TABLES.md.\n")
w("## How the tables fit together\n")
w("- Every thing one can own is a `content` row: `type_id` 1 item, 2 weapon, 3 armour (relics "
  "included), 4 ability, 9 magicite; `type_value` is the row in its own table.  Shops, chests, "
  "`GetItem` in the scripts and the monsters' drops and steals all name content ids.")
w("- `function_group` rows hold up to three `functionN_id(value1,value2,value3)`: 1 heal "
  "(value1 1 fixed, 2 by formula), 3 damage, 9 add a condition (value1 = the `condition` row: "
  "5 KO, 6 Silence, 7 Sleep, 9 Darkness, 10 Poison, 11 Petrify, 12 Confuse, 13 Imp, 17 Float, "
  "18 Berserk, 20 Regen, 21 Haste, 22 Shell, 23 Protect, 24 Reflect, 25 Slow, 26 Stop, 31 "
  "Reraise, 33 Vanish), 12 cure the conditions of an `erase_condition_group`, 23 \"use "
  "`process_prog`\", 33 a fraction of HP, 38 a monster's special, 46 a monster-only change "
  "with the system text of value1 (\"Now immune to fire.\" is 52), 69 drain.")
w("- `learning`: type 1 a hero learns at a level, type 2 magicite teaches (value1 = the "
  "magicite's content id, value2 = the rate), type 3 Mog's dances, type 4 equipment teaches "
  "(value1 = the equipment's content id).  Rate × the battle's Magic AP is added to the spell's "
  "progress; at 100% it is known.")
w("- Equipment worn: `equip_job_group_id` says who may wear it; `wear_function_group_id` is a "
  "lasting effect (relics' Haste, Reflect …); `trigger_ability_id` is a spell the weapon casts "
  "(rods) or the armour gives; `resistance_*` name attribute, condition and species groups.\n")

# Weapons
w(f"## Weapons ({len(weapon)})\n")
w("Categories (`category_type`): " + ", ".join(f"{k} {v}" for k, v in CATEGORY.items()) + ".  "
  "`process_prog` names the original's own routine: ADD_MAGIC (casts `trigger_ability_id` now "
  "and then), ASSASIN_WEAPON, HAWK_EYE, THIEFS_KNIFE, SWORD_THAT_CUTS_IRON, DICE, CHEAT_DICE.  "
  "`throw_flag` 1: Shadow may throw it.  Flags: B back row does no harm less, 2 two-handed, T throwable.\n")
w("| id | name | kind | atk | hit | stats | casts | routine | flags | teaches |")
w("|---|---|---|---|---|---|---|---|---|---|")
for r in sorted(weapon.values(), key=lambda r: int(r["id"])):
    fl = ("B" if r["back_flag"] == "1" else "") + ("2" if r["two_handed_flag"] == "1" else "") + ("T" if r["throw_flag"] == "1" else "")
    prog = r["process_prog"] if r["process_prog"] != "None" else ""
    w(f"| {r['id']} | {name(2, r['id'])} | {CATEGORY.get(r['category_type'], r['category_type'])} | {r['attack']} | "
      f"{r['accuracy_rate']} | {bonus(r)} | {ab_name(r['trigger_ability_id'])} | {prog} | {fl} | {teaches(content_id(2, r['id']))} |")
w("")

# Armour and relics
KIND = {"2": "shield", "3": "helmet", "4": "armour", "5": "relic"}
types = sorted({r["parts_group_id"] for r in armor.values() if r["type_id"] == "1"}, key=int)
w(f"## Armour, shields, helmets and relics ({len(armor)})\n")
w("`parts_group_id`: " + ", ".join(f"{t} {KIND.get(t, '?')} ({sum(1 for r in armor.values() if r['parts_group_id'] == t and r['type_id'] == '1')})" for t in types) +
  "; `type_id` 2 rows are the empty \"None\" of each slot" +
  ".  Relics are armour rows: their stats are mostly 0 and their effect is the wear function group "
  "(and, for a few, code of their own in the original that the tables only name).\n")
w("| id | name | kind | def | mdef | evade | m.evade | stats | wear fn | resists (attr/cond/species group) | teaches |")
w("|---|---|---|---|---|---|---|---|---|---|---|")
for r in sorted((r for r in armor.values() if r["type_id"] == "1"), key=lambda r: (int(r["parts_group_id"]), int(r["id"]))):
    res = "/".join(r[k] for k in ("resistance_attribute", "resistance_condition", "resistance_species"))
    w(f"| {r['id']} | {name(3, r['id'])} | {KIND.get(r['parts_group_id'], r['parts_group_id'])} | {r['defense']} | {r['ability_defense']} | "
      f"{r['evasion_rate']} | {r['ability_evasion_rate']} | {bonus(r)} | {funcs(r['wear_function_group_id'])} | {res} | {teaches(content_id(3, r['id']))} |")
w("")

# Espers
w("## Espers (magicite)\n")
w("Content type 9, `type_value` 1–27 is the esper's number; the scripts hand it over with "
  "`GetItem`.  The summon is the ability of `ability_group_id` 2 with the esper's name; in battle "
  "it is announced by the content's `mes_id_battle` (Ramuh: \"Judgment Bolt\").  Each esper "
  "may be called once per battle per hero.  The level-up bonus is in the original's native code "
  "(`MagicStoneData.GetBonusBaseValue`), not in the tables; ours follows the SNES list and is "
  "marked estimated in mechanics.json.  Magic AP per battle is `monster_party.get_value` "
  "(`get_ap` is 0 in every row).\n")
w("| # | esper | summon (battle name) | MP | power | teaches |")
w("|---|---|---|---|---|---|")
summons = {clean(msg.get(by_kind.get(("4", a["id"]), {}).get("mes_id_name", ""), "")): a for a in ability.values() if a["ability_group_id"] == "2"}
for n in range(1, 28):
    cid = content_id(9, n)
    en = name(9, n)
    rows = [r for r in learning if r["type_id"] == "2" and r["value1"] == cid]
    t = ", ".join(f"{ab_name(by_content(r['content_id']))} ×{r['value2']}" for r in rows)
    a = summons.get(en)
    if a:
        c = by_kind.get(("4", a["id"]))
        battle = clean(msg.get(c.get("mes_id_battle", ""), "")) if c else ""
        w(f"| {n} | {en} | {battle} | {a['use_value']} | {a['standard_value']} | {t} |")
    else:
        w(f"| {n} | {en} |  |  |  | {t} |")
w("")

# Items
w(f"## Items ({len(item)})\n")
w("Flags: T throwable (Throw), D a drink (Mix-free; the original's `drink_flag`), M a machine "
  "for Edgar's Tools (`machine_flag`, kept after use).  `battle fn` is the function group used "
  "in battle; `range` is `battle_renge_id` (1 one ally, 2 all allies, 3 one foe, 4 all foes, 5 self …).\n")
w("| id | name | power | range | battle fn | menu fn | flags | price | description |")
w("|---|---|---|---|---|---|---|---|---|")
for r in sorted(item.values(), key=lambda r: int(r["id"])):
    fl = ("T" if r["throw_flag"] == "1" else "") + ("D" if r["drink_flag"] == "1" else "") + ("M" if r["machine_flag"] == "1" else "")
    w(f"| {r['id']} | {name(1, r['id'])} | {r['standard_value']} | {r['battle_renge_id']} | {funcs(r['battle_function_group_id'])} | "
      f"{funcs(r['menu_function_group_id'])} | {fl} | {r['buy']} | {desc(1, r['id'])[:90]} |")
w("")
w("## What ours does with them\n")
w("See AUDIT.md (\"Equipment, espers and items\") for what is made and what is not.\n")

with open(os.path.join(ROOT, "docs", "ff6", "EQUIPMENT.md"), "w", encoding="utf-8") as f:
    f.write("\n".join(out))
print("wrote docs/ff6/EQUIPMENT.md", file=sys.stderr)
