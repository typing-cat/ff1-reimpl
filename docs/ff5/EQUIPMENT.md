# FFV equipment, magic, summons and items

Made by `tools/docs/equipment-ff5.py` from the copied game data; do not edit by hand.

## How the tables fit together

- `content` names everything a party can own or learn: type 1 item, 2 weapon, 3 armour (shields, helmets, body armour and accessories), 4 ability (spells, songs, summons, support abilities), 7 command.
- `weapon.category_type` is the kind (the Equip Swords … supports go by it); `two_handed_flag` lets Two-Handed grip it; `back_flag` hits as hard from the back row; `throw_flag` can be thrown (Ninja).
- `armor.parts_group_id` is the place: 2 shield, 3 body, 4 head, 5 accessory.  `equip_job_group_id` names the jobs (`job_group`).
- `wear_function_group_id` (`function_group`) is what wearing it does; `trigger_ability_id` is the spell it casts when used as an item in battle.
- `ability.ability_group_id` is the spell's school: 1 White, 2 Black, 3 Time, 4 Spellblade, 5 Summon, 6 Song, 9 Blue.  A magic command (`command.ability_group_id`, `command_lv`) casts the schools `ability_group` lists for it, up to its level: White Magic Lv. 3 casts white spells to level 3; Red Magic white and black to 3.
- Spells are bought in shops (or learnt: Blue Magic from monsters with Learn) and then known by the whole party; the job decides who can cast them.

## Weapons (108)

| id | name | kind | atk | hit | element | stats | 2H | back | throw | casts | wear fn | price |
|---:|---|---|---:|---:|---:|---|---|---|---|---|---|---:|
| 1 | Empty | 43 | 3 | 0 | 0 |  |  |  |  |  |  | 0 |
| 2 | Knife | Knife | 7 | 100 | 0 |  |  |  | yes |  |  | 150 |
| 3 | Dagger | Knife | 14 | 100 | 0 |  |  |  | yes |  |  | 300 |
| 4 | Mythril Knife | Knife | 23 | 100 | 0 |  |  |  | yes |  |  | 450 |
| 5 | Mage Masher | Knife | 31 | 100 | 0 | Mag+1 |  |  | yes |  |  | 900 |
| 6 | Main Gauche | Knife | 36 | 100 | 0 |  |  |  | yes |  |  | 2600 |
| 7 | Orichalcum Dirk | Knife | 41 | 100 | 0 |  |  |  | yes |  |  | 3400 |
| 8 | Dancing Dagger | Knife | 51 | 100 | 0 | Agi+1 Mag+1 |  |  |  |  |  | 5800 |
| 9 | Air Knife | Knife | 56 | 100 | 8 |  |  |  | yes |  |  | 6800 |
| 10 | Thief Knife | Knife | 66 | 100 | 0 | Agi+1 |  |  |  |  |  | 6800 |
| 11 | Assassin's Dagger | Knife | 81 | 100 | 0 | Agi+1 |  |  | yes |  |  | 20000 |
| 12 | Man-Eater | Knife | 89 | 100 | 0 | Str+2 Vit+2 Agi+2 Mag+2 |  |  |  |  |  | 2 |
| 14 | Chicken Knife | Knife | 0 | 100 | 0 | Agi+5 |  |  |  |  |  | 2 |
| 15 | Kunai | Katana | 29 | 100 | 0 | Agi+1 |  |  | yes |  |  | 600 |
| 16 | Kodachi | Katana | 46 | 100 | 0 | Agi+1 |  |  | yes |  |  | 5100 |
| 17 | Sasuke's Katana | Katana | 99 | 100 | 0 | Agi+1 |  |  | yes |  |  | 20000 |
| 19 | Broadsword | Sword | 15 | 100 | 0 |  |  |  | yes |  |  | 280 |
| 20 | Long Sword | Sword | 22 | 100 | 0 |  |  |  | yes |  |  | 480 |
| 21 | Mythril Sword | Sword | 31 | 100 | 0 |  |  |  | yes |  |  | 880 |
| 22 | Coral Sword | Sword | 37 | 100 | 3 |  |  |  | yes |  |  | 2800 |
| 23 | Ancient Sword | Sword | 43 | 100 | 0 |  |  |  | yes |  |  | 4200 |
| 24 | Sleep Blade | Sword | 49 | 100 | 0 |  |  |  | yes |  |  | 5600 |
| 25 | Rune Blade | Sword | 50 | 99 | 0 |  |  |  |  |  |  | 19000 |
| 26 | Great Sword | Sword | 57 | 100 | 0 |  |  |  | yes |  |  | 8400 |
| 27 | Excalipoor | Sword | 100 | 128 | 0 |  |  |  | yes |  |  | 2 |
| 28 | Enhancer | Sword | 102 | 100 | 0 | Mag+3 |  |  |  |  |  | 20000 |
| 30 | Flametongue | Knight sword | 63 | 100 | 1 |  |  |  |  |  |  | 10000 |
| 31 | Icebrand | Knight sword | 65 | 100 | 2 |  |  |  |  |  |  | 11000 |
| 32 | Blood Sword | Knight sword | 84 | 25 | 0 | Mag+5 |  |  |  |  |  | 16000 |
| 33 | Defender | Knight sword | 99 | 100 | 0 |  |  |  | yes | Protect |  | 11000 |
| 34 | Excalibur | Knight sword | 110 | 100 | 7 | Str+5 |  |  | yes |  |  | 20000 |
| 35 | Ragnarok | Knight sword | 140 | 100 | 0 |  |  |  | yes |  |  | 30000 |
| 37 | Brave Blade | Knight sword | 150 | 100 | 0 | Str+5 |  |  |  |  |  | 30000 |
| 38 | Spear | Spear | 25 | 100 | 0 | Agi+1 |  |  | yes |  |  | 100 |
| 39 | Mythril Spear | Spear | 30 | 100 | 0 |  |  |  | yes |  |  | 790 |
| 40 | Trident | Spear | 38 | 100 | 3 |  |  |  | yes |  |  | 2700 |
| 41 | Wind Spear | Spear | 44 | 100 | 8 |  |  |  | yes |  |  | 5400 |
| 42 | Heavy Lance | Spear | 54 | 100 | 0 |  |  |  | yes |  |  | 8100 |
| 43 | Javelin | Spear | 55 | 100 | 0 | Str+1 |  |  | yes |  |  | 100 |
| 44 | Twin Lance | Spear | 61 | 100 | 0 |  |  |  | yes |  |  | 10800 |
| 45 | Partisan | Spear | 62 | 100 | 0 |  |  |  | yes |  |  | 10200 |
| 46 | Holy Lance | Spear | 109 | 100 | 7 | Str+3 |  |  | yes |  |  | 20000 |
| 47 | Dragon Lance | Spear | 119 | 100 | 0 |  |  |  | yes |  |  | 30000 |
| 49 | Battle Axe | Axe | 23 | 80 | 0 |  |  |  | yes |  |  | 650 |
| 50 | Mythril Hammer | Axe | 28 | 80 | 0 |  |  |  |  |  |  | 1050 |
| 51 | Ogre Killer | Axe | 33 | 80 | 0 |  |  |  |  |  |  | 3200 |
| 52 | War Hammer | Axe | 38 | 80 | 0 |  |  |  | yes |  |  | 6400 |
| 53 | Death Sickle | Axe | 43 | 85 | 0 |  |  |  |  |  |  | 5900 |
| 54 | Poison Axe | Axe | 48 | 80 | 0 |  |  |  | yes |  |  | 9600 |
| 55 | Gaia Hammer | Axe | 58 | 80 | 0 |  |  |  | yes |  |  | 12800 |
| 56 | Rune Axe | Axe | 71 | 90 | 0 | Mag+3 |  |  | yes |  |  | 20000 |
| 57 | Thor's Hammer | Axe | 81 | 80 | 0 |  |  | yes |  |  |  | 30000 |
| 58 | Titan's Axe | Axe | 91 | 90 | 0 |  |  |  |  |  |  | 40000 |
| 60 | Ashura | Katana | 42 | 100 | 0 |  |  |  | yes |  |  | 5800 |
| 61 | Wind Slash | Katana | 44 | 100 | 0 |  |  |  | yes |  |  | 100 |
| 62 | Osafune | Katana | 51 | 100 | 0 |  |  |  | yes |  |  | 8800 |
| 63 | Kotetsu | Katana | 58 | 100 | 0 |  |  |  | yes |  |  | 11800 |
| 64 | Kikuichimonji | Katana | 87 | 100 | 0 |  |  |  | yes |  |  | 14800 |
| 65 | Murasame | Katana | 97 | 100 | 0 |  |  |  | yes |  |  | 20000 |
| 66 | Masamune | Katana | 107 | 100 | 0 |  |  |  | yes | Haste |  | 20000 |
| 67 | Murakumo | Katana | 117 | 100 | 0 |  |  |  | yes |  |  | 30000 |
| 69 | Rod | Rod | 8 | 70 | 0 | Mag+1 |  | yes |  |  |  | 200 |
| 70 | Flame Rod | Rod | 16 | 80 | 1 |  |  | yes |  | Firaga |  | 750 |
| 71 | Frost Rod | Rod | 16 | 80 | 2 |  |  | yes |  | Blizzaga |  | 750 |
| 72 | Thunder Rod | Rod | 16 | 80 | 3 |  |  | yes |  | Thundaga |  | 750 |
| 73 | Poison Rod | Rod | 32 | 80 | 6 |  |  | yes |  | Bio |  | 1500 |
| 74 | Lilith Rod | Rod | 30 | 80 | 0 | Mag+3 |  | yes |  |  |  | 3000 |
| 75 | Magus Rod | Rod | 40 | 80 | 1 |  |  | yes |  |  |  | 20000 |
| 76 | Wonder Wand | Rod | 0 | 100 | 0 | Mag+2 |  | yes |  | Return |  | 10000 |
| 78 | Staff | Staff | 9 | 95 | 0 |  |  |  |  |  |  | 200 |
| 79 | Healing Staff | Staff | 0 | 128 | 0 | Mag+2 |  | yes |  |  |  | 900 |
| 80 | Power Staff | Staff | 0 | 128 | 0 | Str+5 |  | yes |  |  |  | 1800 |
| 81 | Staff of Light | Staff | 45 | 128 | 7 | Mag+2 |  | yes |  | Holy |  | 2700 |
| 82 | Sage's Staff | Staff | 53 | 128 | 0 |  |  | yes |  | Raise |  | 20000 |
| 83 | Judgment Staff | Staff | 60 | 128 | 7 | Mag+3 |  | yes |  | Dispel |  | 30000 |
| 85 | Flail | Flail | 16 | 70 | 0 |  |  | yes |  |  |  | 780 |
| 86 | Morning Star | Flail | 50 | 90 | 0 |  |  | yes |  |  |  | 7800 |
| 87 | Silver Bow | Bow | 38 | 70 | 0 |  | yes | yes |  |  |  | 1500 |
| 88 | Flame Bow | Bow | 39 | 70 | 1 |  | yes | yes |  |  |  | 2500 |
| 89 | Frost Bow | Bow | 39 | 70 | 2 |  | yes | yes |  |  |  | 2500 |
| 90 | Thunder Bow | Bow | 39 | 70 | 3 |  | yes | yes |  |  |  | 2500 |
| 91 | Dark Bow | Bow | 43 | 70 | 0 |  | yes | yes |  |  |  | 3800 |
| 92 | Magic Bow | Bow | 0 | 100 | 0 |  |  | yes |  |  |  | 10000 |
| 93 | Killer Bow | Bow | 49 | 70 | 0 |  | yes | yes |  |  |  | 5000 |
| 94 | Elven Bow | Bow | 56 | 90 | 0 |  | yes | yes |  |  |  | 7500 |
| 95 | Hayate Bow | Bow | 69 | 80 | 0 |  | yes | yes |  |  |  | 8500 |
| 96 | Aevis Killer | Bow | 91 | 100 | 0 |  | yes | yes |  |  |  | 20000 |
| 97 | Yoichi's Bow | Bow | 101 | 90 | 0 | Str+3 Agi+3 | yes | yes |  |  |  | 20000 |
| 98 | Artemis's Bow | Bow | 111 | 100 | 0 |  | yes | yes |  |  |  | 30000 |
| 100 | Silver Harp | Harp | 15 | 100 | 0 |  | yes | yes |  |  |  | 800 |
| 101 | Dream Harp | Harp | 25 | 100 | 0 |  | yes | yes |  |  |  | 1600 |
| 102 | Lamia's Harp | Harp | 35 | 100 | 0 |  | yes | yes |  |  |  | 3200 |
| 103 | Apollo's Harp | Harp | 45 | 128 | 0 |  | yes | yes |  |  |  | 20000 |
| 104 | Whip | Whip | 26 | 90 | 0 |  |  | yes |  |  |  | 1100 |
| 105 | Blitz Whip | Whip | 42 | 90 | 0 |  |  | yes |  |  |  | 2200 |
| 106 | Chain Whip | Whip | 52 | 90 | 0 |  |  | yes |  |  |  | 3300 |
| 107 | Beast Killer | Whip | 72 | 100 | 0 |  |  | yes |  |  |  | 15000 |
| 108 | Fire Lash | Whip | 82 | 90 | 0 | Str+2 Agi+2 |  | yes |  |  |  | 20000 |
| 109 | Dragon's Whisker | Whip | 92 | 100 | 0 |  |  | yes |  |  |  | 4400 |
| 110 | Diamond Bell | Bell | 24 | 128 | 0 |  |  | yes |  |  |  | 500 |
| 111 | Gaia Bell | Bell | 35 | 99 | 0 |  |  | yes |  |  |  | 9000 |
| 112 | Rune Chime | Bell | 45 | 99 | 0 |  |  | yes |  |  |  | 20000 |
| 113 | Tinklebell | Bell | 55 | 128 | 0 |  |  | yes |  |  |  | 1500 |
| 114 | Moonring Blade | Thrown | 35 | 95 | 0 |  |  | yes |  |  |  | 1100 |
| 115 | Rising Sun | Thrown | 71 | 90 | 0 |  |  | yes |  |  |  | 11000 |
| 116 | Shuriken | Shuriken | 50 | 100 | 0 |  |  |  | yes |  |  | 2500 |
| 117 | Fuma Shuriken | Shuriken | 117 | 100 | 0 |  |  |  | yes |  |  | 25000 |
| 118 | Ash | Shuriken | 25 | 100 | 0 |  |  |  | yes |  |  | 2 |

## Shields (11)

| id | name | def | mdef | evade | m.evade | stats | wear fn | resists (attr/cond) | price |
|---:|---|---:|---:|---:|---:|---|---|---|---:|
| 5 | Leather Shield | 0 | 0 | 10 | 0 |  |  | 0/0 | 90 |
| 6 | Bronze Shield | 1 | 0 | 15 | 0 |  |  | 0/0 | 290 |
| 7 | Iron Shield | 2 | 0 | 20 | 0 |  |  | 0/0 | 390 |
| 8 | Mythril Shield | 3 | 0 | 25 | 0 |  |  | 0/0 | 590 |
| 9 | Golden Shield | 4 | 0 | 30 | 0 |  |  | 0/0 | 3000 |
| 10 | Aegis Shield | 5 | 0 | 33 | 0 | Mag+1 |  | 0/101 | 4500 |
| 11 | Diamond Shield | 6 | 0 | 35 | 0 |  |  | 101/0 | 6000 |
| 12 | Flame Shield | 7 | 5 | 40 | 5 |  |  | 102/0 | 40000 |
| 13 | Ice Shield | 7 | 5 | 40 | 5 |  |  | 103/0 | 40000 |
| 14 | Crystal Shield | 8 | 0 | 45 | 0 |  |  | 0/0 | 9000 |
| 15 | Genji Shield | 9 | 1 | 50 | 0 |  |  | 0/102 | 20000 |

## Helmets (21)

| id | name | def | mdef | evade | m.evade | stats | wear fn | resists (attr/cond) | price |
|---:|---|---:|---:|---:|---:|---|---|---|---:|
| 39 | Thornlet | 20 | 5 | 0 | 10 | Mag-5 |  | 0/106 | 2 |
| 29 | Gold Hairpin | 0 | 2 | 0 | 5 |  |  | 0/0 | 30000 |
| 17 | Leather Cap | 1 | 1 | 0 | 0 |  |  | 0/0 | 50 |
| 31 | Bronze Helm | 2 | 2 | 0 | 0 |  |  | 0/0 | 250 |
| 18 | Plumed Hat | 2 | 2 | 0 | 5 |  |  | 0/0 | 350 |
| 21 | Green Beret | 3 | 2 | 0 | 0 | Str+1 Agi+1 |  | 0/0 | 2500 |
| 25 | Lamia's Tiara | 3 | 7 | 0 | 10 | Mag+3 |  | 0/103 | 2500 |
| 32 | Iron Helm | 4 | 2 | 0 | 0 |  |  | 0/0 | 350 |
| 26 | Wizard's Hat | 4 | 2 | 0 | 5 | Mag+1 |  | 0/0 | 1500 |
| 19 | Hypno Crown | 5 | 4 | 0 | 5 | Mag+1 |  | 0/0 | 75000 |
| 22 | Headband | 6 | 0 | 0 | 0 | Str+3 |  | 0/0 | 3500 |
| 33 | Mythril Helm | 6 | 2 | 0 | 0 |  |  | 0/0 | 550 |
| 27 | Sage's Miter | 6 | 2 | 0 | 5 | Mag+2 |  | 0/0 | 3000 |
| 34 | Golden Helm | 8 | 2 | 0 | 0 |  |  | 0/0 | 3500 |
| 23 | Tiger Mask | 9 | 2 | 0 | 0 |  |  | 0/0 | 5000 |
| 35 | Diamond Helm | 10 | 2 | 0 | 0 |  |  | 101/0 | 7000 |
| 28 | Circlet | 10 | 2 | 0 | 5 | Mag+3 |  | 0/0 | 4500 |
| 24 | Black Cowl | 12 | 2 | 0 | 0 | Agi+2 |  | 0/0 | 6500 |
| 30 | Ribbon | 12 | 2 | 0 | 5 | Str+5 Vit+5 Agi+5 Mag+5 |  | 0/104 | 2 |
| 36 | Crystal Helm | 13 | 2 | 0 | 0 |  |  | 0/0 | 10500 |
| 37 | Genji Helm | 15 | 2 | 0 | 0 |  |  | 0/105 | 25000 |

## Body armour (26)

| id | name | def | mdef | evade | m.evade | stats | wear fn | resists (attr/cond) | price |
|---:|---|---:|---:|---:|---:|---|---|---|---:|
| 52 | Bone Mail | 30 | 5 | 0 | 10 | Vit-5 |  | 107/108 | 2 |
| 40 | Leather Armor | 1 | 1 | 0 | 0 |  |  | 0/0 | 80 |
| 53 | Cotton Robe | 2 | 4 | 0 | 15 |  |  | 0/0 | 300 |
| 45 | Copper Cuirass | 3 | 2 | 0 | 0 |  |  | 0/0 | 350 |
| 61 | Bronze Armor | 4 | 2 | 0 | 0 |  |  | 0/0 | 400 |
| 54 | Silk Robe | 4 | 6 | 0 | 16 |  |  | 0/0 | 500 |
| 46 | Kenpo Gi | 5 | 2 | 0 | 0 | Str+1 |  | 0/0 | 450 |
| 62 | Iron Armor | 6 | 2 | 0 | 0 |  |  | 0/0 | 500 |
| 55 | Sage's Surplice | 6 | 8 | 0 | 17 |  |  | 0/109 | 1000 |
| 47 | Silver Plate | 7 | 2 | 0 | 0 |  |  | 0/0 | 600 |
| 56 | Gaia Gear | 8 | 10 | 0 | 18 |  |  | 0/0 | 2000 |
| 48 | Ninja Suit | 9 | 2 | 0 | 0 | Agi+1 |  | 0/0 | 3000 |
| 63 | Mythril Armor | 9 | 2 | 0 | 0 |  |  | 0/0 | 700 |
| 41 | Angel Robe | 10 | 11 | 0 | 25 | Vit+5 |  | 105/107 | 3000 |
| 49 | Power Sash | 11 | 0 | 0 | 0 | Str+3 |  | 0/0 | 4500 |
| 57 | Luminous Robe | 11 | 12 | 0 | 19 | Mag+2 |  | 0/0 | 4000 |
| 64 | Golden Armor | 12 | 2 | 0 | 0 |  |  | 0/0 | 4000 |
| 50 | Diamond Plate | 13 | 2 | 0 | 0 |  |  | 101/0 | 6000 |
| 42 | Mirage Vest | 14 | 4 | 0 | 3 |  |  | 0/0 | 100 |
| 58 | Black Robe | 14 | 14 | 0 | 20 | Mag+5 |  | 0/0 | 8000 |
| 59 | White Robe | 14 | 14 | 0 | 20 | Vit+3 Mag+3 |  | 0/0 | 8000 |
| 65 | Diamond Armor | 15 | 2 | 0 | 0 |  |  | 101/0 | 8000 |
| 51 | Black Garb | 17 | 2 | 0 | 0 | Str+1 Agi+1 |  | 0/0 | 9000 |
| 43 | Rainbow Dress | 18 | 3 | 0 | 4 |  |  | 0/103 | 5800 |
| 66 | Crystal Armor | 20 | 2 | 0 | 0 |  |  | 0/0 | 12000 |
| 67 | Genji Armor | 22 | 2 | 0 | 0 |  |  | 0/110 | 30000 |

## Accessories (21)

| id | name | def | mdef | evade | m.evade | stats | wear fn | resists (attr/cond) | price |
|---:|---|---:|---:|---:|---:|---|---|---|---:|
| 86 | Cursed Ring | 25 | 5 | 0 | 10 |  |  | 0/0 | 2 |
| 84 | Reflect Ring | 0 | 0 | 0 | 0 |  |  | 0/0 | 20000 |
| 93 | Kornago Gourd | 0 | 0 | 0 | 0 |  |  | 0/0 | 10000 |
| 79 | Hermes' Sandals | 0 | 3 | 0 | 5 |  |  | 0/113 | 50000 |
| 89 | Elven Mantle | 0 | 3 | 0 | 5 | Agi+1 Mag+1 |  | 0/0 | 4000 |
| 78 | Leather Shoes | 1 | 1 | 0 | 0 |  |  | 0/0 | 70 |
| 88 | Silver Specs | 1 | 1 | 0 | 3 |  |  | 0/115 | 250 |
| 74 | Silver Armlet | 2 | 3 | 0 | 5 |  |  | 0/0 | 500 |
| 69 | Mythril Gloves | 3 | 0 | 0 | 0 |  |  | 0/0 | 600 |
| 75 | Power Armlet | 3 | 0 | 0 | 0 | Str+3 |  | 0/0 | 2500 |
| 70 | Thief's Gloves | 4 | 0 | 0 | 0 | Agi+1 |  | 0/0 | 3000 |
| 76 | Diamond Armlet | 4 | 5 | 0 | 5 |  |  | 0/0 | 4000 |
| 82 | Flame Ring | 5 | 5 | 0 | 5 |  |  | 108/0 | 50000 |
| 83 | Coral Ring | 5 | 5 | 0 | 5 |  |  | 109/0 | 50000 |
| 81 | Angel Ring | 5 | 10 | 0 | 10 |  |  | 0/114 | 50000 |
| 71 | Gauntlets | 6 | 1 | 0 | 0 |  |  | 0/0 | 3000 |
| 87 | Kaiser Knuckles | 8 | 0 | 0 | 0 | Str+5 |  | 0/0 | 15000 |
| 72 | Titan's Gloves | 9 | 1 | 0 | 0 | Str+5 Vit+5 Agi-5 Mag-5 |  | 0/111 | 5000 |
| 85 | Protect Ring | 10 | 10 | 0 | 10 | Vit+5 |  | 0/0 | 30000 |
| 80 | Red Slippers | 11 | 2 | 0 | 3 |  |  | 0/103 | 9800 |
| 73 | Genji Gloves | 12 | 1 | 0 | 0 |  |  | 0/112 | 15000 |

## Summons (FFV's "espers")

FFV has no magicite: summons are spells of school 5, bought (or won from the summon itself in battle) and cast with Summon (Summoner) or the Summon Lv. N abilities.

| id | name | level | MP | power | element | description |
|---:|---|---:|---:|---:|---:|---|
| 162 | Chocobo | 1 | 4 | 0 | 0 | Triggers the "Choco Kick" attack against one enemy. Triggers the "Fat Chocobo" attack against all enemies. |
| 163 | Sylph | 1 | 8 | 0 | 0 | Absorbs HP from one enemy to heal all allies. Triggers "Whisperwind." |
| 164 | Remora | 1 | 2 | 0 | 0 | Paralyzes one enemy. Triggers "Constrict." |
| 165 | Shiva | 2 | 10 | 0 | 0 | Attacks all enemies with ice. Triggers "Diamond Dust." |
| 166 | Ramuh | 2 | 12 | 0 | 0 | Attacks all enemies with lightning. Triggers "Judgment Bolt." |
| 167 | Ifrit | 2 | 11 | 0 | 0 | Attacks all enemies with fire. Triggers "Hellfire." |
| 168 | Titan | 3 | 25 | 0 | 0 | Damages all enemies in an earthquake. Triggers "Gaia's Wrath." |
| 169 | Golem | 3 | 18 | 0 | 0 | Protects all allies from physical damage under a certain limit. Triggers "Earthen Wall." |
| 170 | Catoblepas | 3 | 33 | 0 | 0 | Petrifies one enemy. Triggers "Demon Eye." |
| 171 | Carbuncle | 4 | 45 | 0 | 0 | Deflects magical attacks with a barrier for all allies. Triggers "Ruby Light." |
| 172 | Syldra | 4 | 32 | 0 | 0 | Attacks all enemies with wind. Triggers "Thunderstorm." |
| 173 | Odin | 4 | 48 | 0 | 0 | Triggers the "Zantetsuken" attack which kills all enemies. Triggers the "Gungnir" attack which deals major damage to one enemy. |
| 174 | Phoenix | 5 | 99 | 0 | 0 | Revives one KO'd party member up to full health. Triggers "Flames of Rebirth" which attacks all enemies with fire. |
| 175 | Leviathan | 5 | 39 | 0 | 0 | Deals major water damage to all enemies. Triggers "Tsunami." |
| 176 | Bahamut | 5 | 66 | 0 | 0 | Deals major damage to all enemies with white-hot energy. Triggers "Mega Flare." |

## Magic by school

| school | id | name | level | MP | power | price |
|---|---:|---|---:|---:|---:|---:|
| White | 108 | Cure | 1 | 4 | 15 | 180 |
| White | 109 | Libra | 1 | 1 | 0 | 80 |
| White | 110 | Poisona | 1 | 2 | 0 | 90 |
| White | 111 | Silence | 2 | 2 | 0 | 280 |
| White | 112 | Protect | 2 | 3 | 0 | 280 |
| White | 113 | Mini | 2 | 5 | 0 | 300 |
| White | 114 | Cura | 3 | 9 | 45 | 620 |
| White | 115 | Raise | 3 | 29 | 1 | 700 |
| White | 116 | Confuse | 3 | 4 | 0 | 650 |
| White | 117 | Blink | 4 | 6 | 0 | 3000 |
| White | 118 | Shell | 4 | 5 | 0 | 3000 |
| White | 119 | Esuna | 4 | 10 | 0 | 3000 |
| White | 120 | Curaga | 5 | 27 | 180 | 6000 |
| White | 121 | Reflect | 5 | 15 | 0 | 6000 |
| White | 122 | Berserk | 5 | 8 | 0 | 6000 |
| White | 123 | Arise | 6 | 50 | 16 | 10000 |
| White | 124 | Holy | 6 | 20 | 241 | 10000 |
| White | 125 | Dispel | 6 | 12 | 0 | 10000 |
| Black | 126 | Fire | 1 | 4 | 15 | 150 |
| Black | 127 | Blizzard | 1 | 4 | 15 | 150 |
| Black | 128 | Thunder | 1 | 4 | 15 | 150 |
| Black | 129 | Poison | 2 | 2 | 0 | 290 |
| Black | 130 | Sleep | 2 | 3 | 0 | 300 |
| Black | 131 | Toad | 2 | 8 | 0 | 300 |
| Black | 132 | Fira | 3 | 10 | 50 | 600 |
| Black | 133 | Blizzara | 3 | 10 | 50 | 600 |
| Black | 134 | Thundara | 3 | 10 | 50 | 600 |
| Black | 135 | Drain | 4 | 13 | 45 | 3000 |
| Black | 136 | Break | 4 | 15 | 0 | 3000 |
| Black | 137 | Bio | 4 | 16 | 105 | 3000 |
| Black | 138 | Firaga | 5 | 25 | 185 | 6000 |
| Black | 139 | Blizzaga | 5 | 25 | 185 | 6000 |
| Black | 140 | Thundaga | 5 | 25 | 185 | 6000 |
| Black | 141 | Flare | 6 | 39 | 254 | 10000 |
| Black | 142 | Death | 6 | 29 | 0 | 10000 |
| Black | 143 | Osmose | 6 | 1 | 8 | 10000 |
| Time | 144 | Speed | 1 | 1 | 0 | 30 |
| Time | 145 | Slow | 1 | 3 | 0 | 80 |
| Time | 146 | Regen | 1 | 3 | 0 | 100 |
| Time | 147 | Mute | 2 | 3 | 0 | 320 |
| Time | 148 | Haste | 2 | 5 | 0 | 320 |
| Time | 149 | Float | 2 | 10 | 0 | 300 |
| Time | 150 | Gravity | 3 | 9 | 8 | 620 |
| Time | 151 | Stop | 3 | 8 | 0 | 580 |
| Time | 152 | Teleport | 3 | 15 | 0 | 600 |
| Time | 153 | Comet | 4 | 7 | 0 | 3000 |
| Time | 154 | Slowga | 4 | 9 | 0 | 3000 |
| Time | 155 | Return | 4 | 1 | 0 | 3000 |
| Time | 156 | Graviga | 5 | 18 | 14 | 6000 |
| Time | 157 | Hastega | 5 | 15 | 0 | 6000 |
| Time | 158 | Old | 5 | 4 | 0 | 6000 |
| Time | 159 | Meteor | 6 | 42 | 4 | 10000 |
| Time | 160 | Quick | 6 | 77 | 0 | 10000 |
| Time | 161 | Banish | 6 | 20 | 0 | 10000 |
| Spellblade | 90 | Fire | 1 | 2 | 0 | 0 |
| Spellblade | 91 | Blizzard | 1 | 2 | 0 | 0 |
| Spellblade | 92 | Thunder | 1 | 2 | 0 | 0 |
| Spellblade | 93 | Poison | 2 | 1 | 0 | 0 |
| Spellblade | 94 | Silence | 2 | 1 | 0 | 0 |
| Spellblade | 95 | Sleep | 2 | 2 | 0 | 0 |
| Spellblade | 96 | Fira | 3 | 5 | 1 | 0 |
| Spellblade | 97 | Blizzara | 3 | 5 | 1 | 0 |
| Spellblade | 98 | Thundara | 3 | 5 | 1 | 0 |
| Spellblade | 99 | Drain | 4 | 6 | 4 | 0 |
| Spellblade | 100 | Break | 4 | 8 | 0 | 0 |
| Spellblade | 101 | Bio | 4 | 3 | 2 | 0 |
| Spellblade | 102 | Firaga | 5 | 15 | 2 | 0 |
| Spellblade | 103 | Blizzaga | 5 | 15 | 2 | 0 |
| Spellblade | 104 | Thundaga | 5 | 15 | 2 | 0 |
| Spellblade | 105 | Holy | 6 | 10 | 2 | 0 |
| Spellblade | 106 | Flare | 6 | 30 | 2 | 0 |
| Spellblade | 107 | Osmose | 6 | 1 | 5 | 0 |
| Song | 195 | Sinewy Etude | 0 | 0 | 0 | 0 |
| Song | 196 | Swift Song | 0 | 0 | 0 | 0 |
| Song | 197 | Mighty March | 0 | 0 | 0 | 0 |
| Song | 198 | Mana's Paean | 0 | 0 | 0 | 0 |
| Song | 199 | Hero's Rime | 0 | 0 | 0 | 0 |
| Song | 200 | Requiem | 0 | 0 | 225 | 0 |
| Song | 201 | Romeo's Ballad | 0 | 0 | 0 | 0 |
| Song | 202 | Alluring Air | 0 | 0 | 0 | 0 |
| Blue | 383 | Doom | 0 | 10 | 0 | 0 |
| Blue | 384 | Roulette | 0 | 1 | 0 | 0 |
| Blue | 385 | Aqua Breath | 0 | 38 | 75 | 0 |
| Blue | 386 | Level 5 Death | 0 | 22 | 0 | 0 |
| Blue | 387 | Level 4 Graviga | 0 | 9 | 12 | 0 |
| Blue | 388 | Level 2 Old | 0 | 11 | 0 | 0 |
| Blue | 389 | Level 3 Flare | 0 | 18 | 254 | 0 |
| Blue | 390 | Pond's Chorus | 0 | 5 | 0 | 0 |
| Blue | 391 | Lilliputian Lyric | 0 | 5 | 0 | 0 |
| Blue | 392 | Flash | 0 | 7 | 0 | 0 |
| Blue | 393 | Time Slip | 0 | 9 | 0 | 0 |
| Blue | 394 | Moon Flute | 0 | 3 | 0 | 0 |
| Blue | 395 | Death Claw | 0 | 21 | 0 | 0 |
| Blue | 396 | Aero | 0 | 4 | 20 | 0 |
| Blue | 397 | Aera | 0 | 10 | 50 | 0 |
| Blue | 398 | Aeroga | 0 | 24 | 140 | 0 |
| Blue | 399 | Flame Thrower | 0 | 5 | 50 | 0 |
| Blue | 400 | Goblin Punch | 0 | 0 | 0 | 0 |
| Blue | 401 | Dark Spark | 0 | 27 | 0 | 0 |
| Blue | 402 | Off-Guard | 0 | 19 | 0 | 0 |
| Blue | 403 | Transfusion | 0 | 13 | 0 | 0 |
| Blue | 404 | Mind Blast | 0 | 6 | 80 | 0 |
| Blue | 405 | Vampire | 0 | 2 | 0 | 0 |
| Blue | 406 | Magic Hammer | 0 | 3 | 8 | 0 |
| Blue | 407 | Mighty Guard | 0 | 72 | 0 | 0 |
| Blue | 408 | Self-Destruct | 0 | 1 | 16 | 0 |
| Blue | 409 | ??? | 0 | 3 | 0 | 0 |
| Blue | 410 | 1000 Needles | 0 | 25 | 1000 | 0 |
| Blue | 411 | White Wind | 0 | 28 | 16 | 0 |
| Blue | 412 | Missile | 0 | 7 | 12 | 0 |

## Items (47)

| id | name | power | battle fn | menu fn | throw | drink | price | description |
|---:|---|---:|---|---|---|---|---:|---|
| 1 | Potion | 100 | 23:0 | 23:0 |  |  | 40 | Recovers HP. |
| 2 | Hi-Potion | 100 | 23:0 | 23:0 |  |  | 360 | Recovers HP. |
| 3 | Phoenix Down | 100 | 23:0 | 23:0 |  |  | 1000 | Revives an ally from the KO status. |
| 4 | Ether | 100 | 23:0 | 23:0 |  |  | 1500 | Recovers MP. |
| 5 | Antidote | 100 | 23:0 11:10 | 23:0 11:10 |  |  | 30 | Cures an ally of poison. |
| 6 | Eye Drops | 100 | 23:0 11:9 | 23:0 11:9 |  |  | 20 | Cures an ally of darkness. |
| 7 | Gold Needle | 100 | 23:0 11:11 9:83 | 23:0 11:11 |  |  | 150 | Cures an ally of petrification. |
| 8 | Maiden's Kiss | 100 | 23:0 11:14 | 23:0 11:14 |  |  | 60 | Cures an ally of the toad status. |
| 9 | Mallet | 100 | 23:0 11:13 | 23:0 11:13 |  |  | 50 | Cures an ally of the mini status. |
| 10 | Holy Water | 100 | 23:0 11:38 | 23:0 11:38 |  |  | 150 | Cures an ally of the zombie status. |
| 11 | Tent | 100 |  | 28:800 |  |  | 250 | Recovers all members' HP and MP. Can be used outdoors. |
| 12 | Cottage | 100 |  | 28:801 |  |  | 600 | Recovers all members' HP and MP. Can be used outdoors. |
| 13 | Elixir | 100 | 23:0 | 23:0 |  |  | 50000 | Fully recovers HP and MP. |
| 14 | Goliath Tonic | 100 | 9:95 |  |  | yes | 110 | Temporarily doubles maximum HP. Consumed with the Drink command. |
| 15 | Power Drink | 100 | 9:96 |  |  | yes | 110 | Temporarily increases attack. Consumed with the Drink command. |
| 16 | Speed Shake | 100 | 23:0 9:23 |  |  | yes | 110 | Replicates the effect of the Haste spell. Consumed with the Drink command. |
| 17 | Iron Draft | 100 | 23:0 9:25 |  |  | yes | 110 | Replicates the effect of the Protect spell. Consumed with the Drink command. |
| 18 | Hero Cocktail | 100 | 23:0 9:107 |  |  | yes | 110 | Temporarily increases level. Consumed with the Drink command. |
| 19 | Turtle Shell | 100 |  |  |  |  | 150 | A chemist's mixing ingredient. |
| 20 | Dragon Fang | 100 |  |  |  |  | 5000 | A chemist's mixing ingredient. |
| 21 | Dark Matter | 100 |  |  |  |  | 100000 | A chemist's mixing ingredient. |
| 22 | Magic Lamp | 100 | 23:0 |  |  |  | 10000 | A lamp that summons a random monster when used in battle. Its magic weakens the more you use it. |
| 23 | Flame Scroll | 100 | 23:0 |  | yes |  | 200 | Strikes all enemies with fire elemental damage. Used with the Throw command. |
| 24 | Water Scroll | 100 | 23:0 |  | yes |  | 200 | Strikes all enemies with water elemental damage. Used with the Throw command. |
| 25 | Lightning Scroll | 100 | 23:0 |  | yes |  | 200 | Strikes all enemies with thunder elemental damage. Used with the Throw command. |
| 32 | Ramuh | 100 |  | 47:166,325 |  |  | 5000 | Teaches the summon magic Ramuh. |
| 33 | Catoblepas | 100 |  | 47:170,325 |  |  | 5000 | Teaches the summon magic Catoblepas. |
| 34 | Golem | 100 |  | 47:169,325 |  |  | 5000 | Teaches the summon magic Golem. |
| 55 | World Map | 0 |  | 28:852 |  |  | 0 | A map of the world. |
| 35 | Dragon Seal | 100 |  |  |  |  | 2 | "Signifying the valor of one who has slain the strongest of all dragons." |
| 36 | Omega Badge | 100 |  |  |  |  | 2 | "Recognizing wisdom, strength, and courage surpassing that of the Ancients." |
| 38 | Galuf's Bangle | 0 |  |  |  |  | 0 | A memento of Galuf. |
| 39 | Memento | 0 |  |  |  |  | 0 | A keepsake from (BARTZ)'s father. |
| 41 | Pendant | 0 |  |  |  |  | 0 | Lenna's pendant. |
| 42 | Pendant | 0 |  |  |  |  | 0 | Faris's pendant. |
| 43 | Canal Key | 0 |  |  |  |  | 0 | The key that opens the gate to Torna Canal. |
| 44 | Dragon Grass | 0 |  |  |  |  | 0 | A plant that can heal a wind drake's wounds. |
| 46 | Adamantite | 0 |  |  |  |  | 0 | A particularly hard precious metal. |
| 48 | Whisperweed | 0 |  |  |  |  | 0 | A mysterious grass that can transmit sound over long distances. |
| 49 | Guardian Branch | 0 |  |  |  |  | 0 | A branch from the Guardian Tree in the Great Forest of Moore. |
| 50 | Sealed Tome | 0 |  |  |  |  | 0 | A book describing where to locate the four tablets that destroy the seals on the legendary weapons. |
| 51 | First Tablet | 0 |  |  |  |  | 0 | A tablet that can break the seal on the legendary weapons. |
| 52 | Second Tablet | 0 |  |  |  |  | 0 | A tablet that can break the seal on the legendary weapons. |
| 53 | Third Tablet | 0 |  |  |  |  | 0 | A tablet that can break the seal on the legendary weapons. |
| 54 | Fourth Tablet | 0 |  |  |  |  | 0 | A tablet that can break the seal on the legendary weapons. |
| 56 | Splinter | 0 |  |  |  |  | 0 | A splinter from some type of plant. |
| 57 | Dungeon Key | 0 |  |  |  |  | 0 | The key to the cells beneath the Sealed Temple. |

