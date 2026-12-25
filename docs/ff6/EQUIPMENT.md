# FFVI: weapons, armour, relics, espers and items

Made by `tools/docs/equipment-ff6.py` from the extracted master tables and the English texts; run it again after a new extraction.  Numbers are the tables' own.  Columns not shown are listed in DATA-TABLES.md.

## How the tables fit together

- Every thing one can own is a `content` row: `type_id` 1 item, 2 weapon, 3 armour (relics included), 4 ability, 9 magicite; `type_value` is the row in its own table.  Shops, chests, `GetItem` in the scripts and the monsters' drops and steals all name content ids.
- `function_group` rows hold up to three `functionN_id(value1,value2,value3)`: 1 heal (value1 1 fixed, 2 by formula), 3 damage, 9 add a condition (value1 = the `condition` row: 5 KO, 6 Silence, 7 Sleep, 9 Darkness, 10 Poison, 11 Petrify, 12 Confuse, 13 Imp, 17 Float, 18 Berserk, 20 Regen, 21 Haste, 22 Shell, 23 Protect, 24 Reflect, 25 Slow, 26 Stop, 31 Reraise, 33 Vanish), 12 cure the conditions of an `erase_condition_group`, 23 "use `process_prog`", 33 a fraction of HP, 38 a monster's special, 46 a monster-only change with the system text of value1 ("Now immune to fire." is 52), 69 drain.
- `learning`: type 1 a hero learns at a level, type 2 magicite teaches (value1 = the magicite's content id, value2 = the rate), type 3 Mog's dances, type 4 equipment teaches (value1 = the equipment's content id).  Rate × the battle's Magic AP is added to the spell's progress; at 100% it is known.
- Equipment worn: `equip_job_group_id` says who may wear it; `wear_function_group_id` is a lasting effect (relics' Haste, Reflect …); `trigger_ability_id` is a spell the weapon casts (rods) or the armour gives; `resistance_*` name attribute, condition and species groups.

## Weapons (91)

Categories (`category_type`): 1 sword, 3 great sword, 4 katana, 5 knife, 6 spear, 11 rod, 14 throwing, 15 shuriken, 18 claw, 20 flail, 21 brush, 22 card / dart, 50 bow-gun (Hawkeye, Sniper).  `process_prog` names the original's own routine: ADD_MAGIC (casts `trigger_ability_id` now and then), ASSASIN_WEAPON, HAWK_EYE, THIEFS_KNIFE, SWORD_THAT_CUTS_IRON, DICE, CHEAT_DICE.  `throw_flag` 1: Shadow may throw it.  Flags: B back row does no harm less, 2 two-handed, T throwable.

| id | name | kind | atk | hit | stats | casts | routine | flags | teaches |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Empty | 43 | 0 | 100 |  |  |  |  |  |
| 2 | Dagger | knife | 26 | 100 |  |  |  | T |  |
| 3 | Mythril Knife | knife | 30 | 100 |  |  |  | T |  |
| 4 | Main Gauche | knife | 59 | 100 | Spd+4 |  |  | T |  |
| 5 | Air Knife | knife | 76 | 100 |  |  |  | T |  |
| 6 | Thief's Knife | knife | 88 | 100 | Spd+3 |  | THIEFS_KNIFE | T |  |
| 7 | Assassin's Dagger | knife | 106 | 100 | Spd+3 Mag+2 |  | ASSASIN_WEAPON | T |  |
| 8 | Man-Eater | knife | 146 | 100 |  |  |  | T |  |
| 9 | Swordbreaker | knife | 164 | 100 |  |  |  | T |  |
| 10 | Gladius | knife | 204 | 100 |  |  |  | T |  |
| 11 | Valiant Knife | knife | 145 | 100 |  |  |  |  |  |
| 12 | Mythril Sword | sword | 38 | 100 |  |  |  | T |  |
| 13 | Great Sword | great sword | 54 | 100 |  |  |  | T |  |
| 14 | Rune Blade | great sword | 55 | 100 |  |  |  | T |  |
| 15 | Flametongue | sword | 108 | 100 | Mag+2 |  | ADD_MAGIC | T |  |
| 16 | Icebrand | sword | 108 | 100 | Mag+2 |  | ADD_MAGIC | T |  |
| 17 | Thunder Blade | sword | 108 | 100 | Mag+2 |  | ADD_MAGIC | T |  |
| 18 | Bastard Sword | great sword | 98 | 100 |  |  |  | T |  |
| 19 | Stoneblade | great sword | 117 | 100 |  |  | ADD_MAGIC | T |  |
| 20 | Blood Sword | sword | 121 | 100 |  |  |  | T |  |
| 21 | Enhancer | great sword | 135 | 100 | Mag+7 |  |  | T |  |
| 22 | Crystal Sword | great sword | 167 | 100 |  |  |  | T |  |
| 23 | Falchion | sword | 176 | 100 |  |  |  | T |  |
| 24 | Soul Saber | sword | 125 | 100 |  |  | ADD_MAGIC | T |  |
| 25 | Organyx | great sword | 182 | 100 |  |  |  | T |  |
| 26 | Excalibur | sword | 217 | 100 | Str+2 Vit+1 Spd+2 Mag+1 |  |  | T |  |
| 27 | Zantetsuken | great sword | 208 | 100 |  |  | SWORD_THAT_CUTS_IRON | T |  |
| 28 | Lightbringer | sword | 255 | 255 | Str+7 Vit+7 Spd+7 Mag+7 |  | ADD_MAGIC | BT |  |
| 29 | Ragnarok | sword | 255 | 100 | Str+7 Vit+7 Spd+3 Mag+7 |  | ADD_MAGIC | T |  |
| 30 | Ultima Weapon | sword | 255 | 100 |  |  |  |  |  |
| 31 | Mythril Spear | spear | 70 | 100 |  |  |  | T |  |
| 32 | Trident | spear | 93 | 100 |  |  |  | T |  |
| 33 | Heavy Lance | spear | 112 | 100 |  |  |  | T |  |
| 34 | Partisan | spear | 150 | 100 |  |  |  | T |  |
| 35 | Holy Lance | spear | 194 | 100 | Mag+3 |  | ADD_MAGIC | T |  |
| 36 | Golden Spear | spear | 139 | 100 |  |  |  | T |  |
| 37 | Radiant Lance | spear | 227 | 100 | Str+3 Vit+1 Spd+2 Mag+3 |  |  | T |  |
| 38 | Impartisan | spear | 253 | 100 |  |  |  | T |  |
| 39 | Kunai | knife | 82 | 100 |  |  |  | T |  |
| 40 | Kodachi | knife | 93 | 100 |  |  |  | T |  |
| 41 | Sakura | knife | 112 | 100 |  |  |  | T |  |
| 42 | Sasuke | knife | 121 | 100 |  |  |  | T |  |
| 43 | Ichigeki | knife | 190 | 100 |  |  | ASSASIN_WEAPON | T |  |
| 44 | Kagenui | knife | 220 | 100 |  |  | ADD_MAGIC | T |  |
| 45 | Ashura | katana | 57 | 100 |  |  |  | T |  |
| 46 | Kotetsu | katana | 66 | 100 |  |  |  | T |  |
| 47 | Kikuichimonji | katana | 81 | 100 |  |  |  | T |  |
| 48 | Kazekiri | katana | 101 | 100 |  |  | ADD_MAGIC | T |  |
| 49 | Murasame | katana | 110 | 100 |  |  |  | T |  |
| 50 | Masamune | katana | 162 | 100 |  |  |  | T |  |
| 51 | Murakumo | katana | 199 | 100 |  |  |  | T |  |
| 52 | Mutsunokami | katana | 215 | 100 |  |  |  | T |  |
| 53 | Healing Rod | rod | 200 | 100 |  |  |  | T |  |
| 54 | Mythril Rod | rod | 60 | 100 | Mag+2 |  |  | T |  |
| 55 | Flame Rod | rod | 79 | 100 |  |  | ADD_MAGIC |  |  |
| 56 | Ice Rod | rod | 79 | 100 |  |  | ADD_MAGIC |  |  |
| 57 | Thunder Rod | rod | 79 | 100 |  |  | ADD_MAGIC |  |  |
| 58 | Poison Rod | rod | 86 | 100 |  |  | ADD_MAGIC | T |  |
| 59 | Holy Rod | rod | 124 | 100 |  |  | ADD_MAGIC | T |  |
| 60 | Gravity Rod | rod | 120 | 100 |  |  | ADD_MAGIC | T |  |
| 61 | Punisher | rod | 111 | 100 |  |  |  | T |  |
| 62 | Magus Rod | rod | 168 | 100 | Mag+7 |  |  | T |  |
| 63 | Chocobo Brush | brush | 60 | 100 | Mag+1 |  |  |  |  |
| 64 | Da Vinci Brush | brush | 100 | 100 | Spd+1 Mag+1 |  |  |  |  |
| 65 | Magical Brush | brush | 130 | 100 | Vit+1 Spd+1 Mag+1 |  |  |  |  |
| 66 | Rainbow Brush | brush | 146 | 100 | Str+1 Vit+1 Spd+2 Mag+2 |  |  |  |  |
| 67 | Shuriken | shuriken | 86 | 100 |  |  |  | BT |  |
| 68 | Fuma Shuriken | shuriken | 132 | 100 |  |  |  | BT |  |
| 69 | Pinwheel | shuriken | 190 | 100 |  |  |  | BT |  |
| 70 | Chain Flail | flail | 86 | 100 |  |  |  | B |  |
| 71 | Moonring Blade | throwing | 95 | 100 |  |  |  | BT |  |
| 72 | Morning Star | flail | 109 | 100 |  |  |  | B |  |
| 73 | Boomerang | throwing | 102 | 100 |  |  |  | BT |  |
| 74 | Rising Sun | throwing | 117 | 100 |  |  |  | BT |  |
| 75 | Hawkeye | bow-gun (Hawkeye, Sniper) | 111 | 100 |  |  | HAWK_EYE | BT |  |
| 76 | Bone Club | flail | 151 | 100 |  |  |  |  |  |
| 77 | Sniper | bow-gun (Hawkeye, Sniper) | 172 | 100 |  |  | HAWK_EYE | BT |  |
| 78 | Wing Edge | throwing | 198 | 100 | Str+7 Vit+1 Spd+7 Mag+2 |  | ASSASIN_WEAPON | BT |  |
| 79 | Cards | card / dart | 104 | 100 |  |  |  | BT |  |
| 80 | Darts | card / dart | 115 | 100 |  |  |  | BT |  |
| 81 | Death Tarot | card / dart | 187 | 100 |  |  | ADD_MAGIC | BT |  |
| 82 | Viper Darts | card / dart | 133 | 100 |  |  | ASSASIN_WEAPON | BT |  |
| 83 | Dice | card / dart | 1 | 100 |  |  | DICE | B |  |
| 84 | Fixed Dice | card / dart | 1 | 100 |  |  | CHEAT_DICE | B |  |
| 85 | Metal Knuckles | claw | 55 | 100 |  |  |  |  |  |
| 86 | Mythril Claws | claw | 65 | 100 |  |  |  |  |  |
| 87 | Kaiser Knuckles | claw | 83 | 100 |  |  |  |  |  |
| 88 | Venom Claws | claw | 95 | 100 |  |  | ADD_MAGIC |  |  |
| 89 | Burning Fist | claw | 122 | 100 |  |  | ADD_MAGIC |  |  |
| 90 | Dragon Claws | claw | 188 | 100 | Str+2 Mag+1 |  |  |  |  |
| 91 | Tigerfang | claw | 215 | 100 | Str+3 Vit+2 Spd+2 Mag+3 |  |  |  |  |

## Armour, shields, helmets and relics (132)

`parts_group_id`: 2 shield (15), 3 helmet (31), 4 armour (27), 5 relic (55); `type_id` 2 rows are the empty "None" of each slot.  Relics are armour rows: their stats are mostly 0 and their effect is the wear function group (and, for a few, code of their own in the original that the tables only name).

| id | name | kind | def | mdef | evade | m.evade | stats | wear fn | resists (attr/cond/species group) | teaches |
|---|---|---|---|---|---|---|---|---|---|---|
| 5 | Buckler | shield | 16 | 10 | 10 | 0 |  |  | 0/0/0 |  |
| 6 | Heavy Shield | shield | 22 | 14 | 10 | 0 |  |  | 0/0/0 |  |
| 7 | Mythril Shield | shield | 27 | 18 | 10 | 0 |  |  | 0/0/0 |  |
| 8 | Golden Shield | shield | 34 | 23 | 10 | 0 |  |  | 0/0/0 |  |
| 9 | Aegis Shield | shield | 46 | 52 | 20 | 40 |  |  | 0/0/0 |  |
| 10 | Diamond Shield | shield | 40 | 27 | 10 | 0 |  |  | 0/0/0 |  |
| 11 | Flame Shield | shield | 41 | 28 | 20 | 10 |  |  | 15/0/0 | Fira ×5 |
| 12 | Ice Shield | shield | 42 | 28 | 20 | 10 |  |  | 16/0/0 | Blizzara ×5 |
| 13 | Thunder Shield | shield | 43 | 28 | 20 | 10 |  |  | 17/0/0 | Thundara ×5 |
| 14 | Crystal Shield | shield | 50 | 34 | 10 | 0 |  |  | 0/0/0 |  |
| 15 | Genji Shield | shield | 54 | 50 | 20 | 20 |  |  | 0/0/0 |  |
| 16 | Tortoise Shield | shield | 66 | 66 | 30 | 30 |  |  | 18/0/0 | Imp ×1 |
| 17 | Cursed Shield | shield | 0 | 0 | 0 | 0 | Str-7 Vit-7 Spd-7 Mag-7 |  | 19/0/0 |  |
| 18 | Paladin's Shield | shield | 59 | 59 | 40 | 40 |  |  | 20/214/0 | Ultima ×1 |
| 19 | Force Shield | shield | 0 | 70 | 0 | 50 |  |  | 21/0/0 | Shell ×5 |
| 48 | Leather Armor | helmet | 28 | 19 | 0 | 0 |  |  | 0/0/0 |  |
| 49 | Cotton Robe | helmet | 32 | 21 | 0 | 0 |  |  | 0/0/0 |  |
| 50 | Kenpo Gi | helmet | 34 | 23 | 0 | 0 |  |  | 0/0/0 |  |
| 51 | Iron Armor | helmet | 40 | 27 | 0 | 0 | Spd-2 |  | 0/0/0 |  |
| 52 | Silk Robe | helmet | 39 | 29 | 0 | 0 | Mag+1 |  | 0/0/0 |  |
| 53 | Mythril Vest | helmet | 45 | 30 | 0 | 0 |  |  | 0/0/0 |  |
| 54 | Ninja Gear | helmet | 47 | 32 | 0 | 0 | Spd+2 |  | 0/0/0 |  |
| 55 | White Dress | helmet | 47 | 35 | 0 | 0 | Mag+5 |  | 0/0/0 |  |
| 56 | Mythril Mail | helmet | 51 | 34 | 0 | 0 |  |  | 0/0/0 |  |
| 57 | Gaia Gear | helmet | 53 | 43 | 0 | 0 |  |  | 24/0/0 |  |
| 58 | Mirage Vest | helmet | 48 | 36 | 0 | 10 | Spd+6 |  | 0/0/0 |  |
| 59 | Golden Armor | helmet | 55 | 37 | 0 | 0 |  |  | 0/0/0 |  |
| 60 | Power Sash | helmet | 52 | 35 | 0 | 0 | Str+5 Vit+5 Spd+1 |  | 0/0/0 |  |
| 61 | Luminous Robe | helmet | 60 | 43 | 0 | 0 | Mag+2 |  | 0/0/0 |  |
| 62 | Diamond Vest | helmet | 65 | 44 | 0 | 0 |  |  | 0/0/0 |  |
| 63 | Red Jacket | helmet | 78 | 55 | 0 | 0 | Str+5 Vit+4 Spd+2 Mag+1 |  | 25/0/0 |  |
| 64 | Force Armor | helmet | 69 | 68 | 0 | 30 |  |  | 26/0/0 |  |
| 65 | Diamond Armor | helmet | 70 | 47 | 0 | 0 |  |  | 0/0/0 |  |
| 66 | Black Garb | helmet | 68 | 46 | 0 | 0 | Spd+6 |  | 0/0/0 |  |
| 67 | Magus Robe | helmet | 68 | 50 | 0 | 10 | Mag+5 |  | 0/0/0 |  |
| 68 | Crystal Mail | helmet | 72 | 49 | 0 | 0 |  |  | 0/0/0 |  |
| 69 | Regal Gown | helmet | 70 | 64 | 0 | 0 | Str+1 Vit+2 Spd+2 Mag+3 |  | 0/0/0 |  |
| 70 | Genji Armor | helmet | 90 | 80 | 0 | 0 | Str+5 Vit+2 Spd+3 Mag+3 |  | 0/0/0 |  |
| 71 | Reed Cloak | helmet | 100 | 100 | 0 | 0 |  |  | 27/0/0 | Imp ×1 |
| 72 | Minerva Bustier | helmet | 88 | 70 | 0 | 10 | Str+1 Vit+1 Spd+2 Mag+4 | 62(287) | 28/0/0 |  |
| 73 | Tabby Suit | helmet | 54 | 36 | 0 | 0 | Str+2 Vit+2 Spd+2 Mag+2 |  | 29/214/0 |  |
| 74 | Chocobo Suit | helmet | 56 | 38 | 0 | 0 | Str+3 Vit+2 Spd+6 |  | 29/214/0 |  |
| 75 | Moogle Suit | helmet | 58 | 52 | 0 | 0 | Mag+5 |  | 29/214/0 |  |
| 76 | Nutkin Suit | helmet | 86 | 67 | 0 | 0 | Spd+7 Mag+3 |  | 0/0/0 |  |
| 77 | Behemoth Suit | helmet | 94 | 73 | 0 | 0 | Str+6 Vit+6 Spd+6 Mag+6 |  | 0/0/0 |  |
| 78 | Snow Scarf | helmet | 128 | 90 | 10 | 10 |  |  | 30/0/0 |  |
| 20 | Leather Cap | armour | 11 | 7 | 0 | 0 |  |  | 0/0/0 |  |
| 21 | Hairband | armour | 12 | 8 | 0 | 0 |  |  | 0/0/0 |  |
| 22 | Plumed Hat | armour | 14 | 9 | 0 | 0 |  |  | 0/0/0 |  |
| 23 | Beret | armour | 21 | 21 | 0 | 0 | Mag+3 |  | 0/0/0 |  |
| 24 | Magus Hat | armour | 15 | 16 | 0 | 0 | Mag+5 |  | 0/0/0 |  |
| 25 | Bandana | armour | 16 | 10 | 0 | 0 |  |  | 0/0/0 |  |
| 26 | Iron Helm | armour | 18 | 12 | 0 | 0 |  |  | 0/0/0 |  |
| 27 | Hypno Crown | armour | 23 | 23 | 0 | 0 | Spd+2 Mag+4 |  | 0/0/0 |  |
| 28 | Priest's Miter | armour | 19 | 21 | 0 | 10 |  | 62(244) | 0/0/0 |  |
| 29 | Green Beret | armour | 19 | 13 | 10 | 0 |  | 62(245) | 0/0/0 |  |
| 30 | Twist Headband | armour | 16 | 10 | 0 | 0 | Str+3 Vit+2 Spd+1 |  | 0/0/0 |  |
| 31 | Mythril Helm | armour | 20 | 13 | 0 | 0 |  |  | 0/0/0 |  |
| 32 | Tiara | armour | 22 | 20 | 0 | 0 | Mag+2 |  | 0/0/0 |  |
| 33 | Golden Helm | armour | 22 | 15 | 0 | 0 |  |  | 0/0/0 |  |
| 34 | Tiger Mask | armour | 21 | 13 | 0 | 0 | Str+3 Vit+1 Spd+2 |  | 0/0/0 |  |
| 35 | Red Cap | armour | 24 | 17 | 0 | 0 | Str+4 Vit+2 Spd+3 | 62(286) | 0/0/0 |  |
| 36 | Mystery Veil | armour | 24 | 25 | 0 | 10 | Spd+1 Mag+3 |  | 0/0/0 |  |
| 37 | Circlet | armour | 25 | 19 | 0 | 0 | Str+2 Vit+3 Spd+1 Mag+4 |  | 0/0/0 |  |
| 38 | Royal Crown | armour | 28 | 23 | 0 | 0 | Str+1 Vit+1 Spd+1 Mag+1 |  | 0/0/0 |  |
| 39 | Diamond Helm | armour | 27 | 18 | 0 | 0 |  |  | 0/0/0 |  |
| 40 | Black Cowl | armour | 26 | 17 | 0 | 0 |  |  | 0/0/0 |  |
| 41 | Crystal Helm | armour | 29 | 19 | 0 | 0 |  |  | 0/0/0 |  |
| 42 | Oath Veil | armour | 32 | 31 | 0 | 0 |  |  | 0/0/0 |  |
| 43 | Cat-Ear Hood | armour | 33 | 33 | 10 | 10 | Spd+2 Mag+4 |  | 22/0/0 |  |
| 44 | Genji Helm | armour | 36 | 38 | 0 | 0 |  |  | 0/0/0 |  |
| 45 | Thornlet | armour | 38 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 46 | Saucer | armour | 42 | 42 | 0 | 0 |  |  | 23/0/0 | Imp ×1 |
| 79 | Silver Spectacles | relic | 0 | 0 | 0 | 0 |  |  | 0/213/0 |  |
| 80 | Star Pendant | relic | 0 | 0 | 0 | 0 |  |  | 0/214/0 |  |
| 81 | Peace Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/215/0 |  |
| 82 | Amulet | relic | 0 | 0 | 0 | 0 |  |  | 0/216/0 |  |
| 83 | White Cape | relic | 5 | 5 | 0 | 10 |  |  | 0/217/0 |  |
| 84 | Jeweled Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/218/0 |  |
| 85 | Fairy Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/219/0 |  |
| 86 | Barrier Ring | relic | 0 | 0 | 0 | 0 | Mag+2 |  | 0/0/0 |  |
| 87 | Mythril Glove | relic | 6 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 88 | Protect Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 89 | Hermes Sandals | relic | 0 | 0 | 0 | 0 |  |  | 0/228/0 |  |
| 90 | Reflect Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 91 | Angel Wings | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 92 | Angel Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 93 | Knight's Code | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 94 | Dragoon Boots | relic | 0 | 0 | 0 | 0 |  | 61(1,30) | 0/0/0 |  |
| 95 | Zephyr Cloak | relic | 0 | 0 | 10 | 10 |  |  | 0/0/0 |  |
| 96 | Princess Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 97 | Cursed Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 | Banish ×5 |
| 98 | Earring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 99 | Gigas Glove | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 100 | Blizzard Orb | relic | 0 | 0 | 0 | 0 | Mag+5 |  | 31/0/0 |  |
| 101 | Berserker Ring | relic | 0 | 0 | 0 | 0 | Str+5 |  | 32/0/0 |  |
| 102 | Thief's Bracer | relic | 0 | 0 | 0 | 0 | Spd+5 |  | 0/0/0 |  |
| 103 | Guard Bracelet | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 104 | Hero's Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 105 | Ribbon | relic | 0 | 0 | 0 | 0 |  |  | 0/220/0 |  |
| 106 | Muscle Belt | relic | 0 | 0 | 0 | 0 |  | 62(288) | 0/0/0 |  |
| 107 | Crystal Orb | relic | 0 | 0 | 0 | 0 |  | 62(289) | 0/0/0 |  |
| 108 | Gold Hairpin | relic | 0 | 0 | 0 | 0 |  | 62(291) | 0/0/0 |  |
| 109 | Celestriad | relic | 0 | 0 | 0 | 0 |  | 62(292) | 0/0/0 |  |
| 110 | Brigand's Glove | relic | 0 | 0 | 0 | 0 |  | 61(10,11) | 0/0/0 |  |
| 111 | Gauntlet | relic | 5 | 0 | 0 | 0 |  | 62(251) | 0/0/0 |  |
| 112 | Genji Glove | relic | 5 | 0 | 0 | 0 |  | 62(252) | 0/0/0 |  |
| 113 | Hyper Wrist | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 114 | Master's Scroll | relic | 0 | 0 | 0 | 0 |  | 62(253) | 0/0/0 |  |
| 115 | Prayer Beads | relic | 0 | 0 | 20 | 0 |  |  | 0/0/0 |  |
| 116 | Black Belt | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 117 | Heiji's Jitte | relic | 0 | 0 | 0 | 0 |  | 61(20,21) | 0/0/0 |  |
| 118 | Fake Mustache | relic | 0 | 0 | 0 | 0 |  | 61(18,19) | 0/0/0 |  |
| 119 | Soul of Thamasa | relic | 0 | 0 | 0 | 0 |  | 61(7,31) | 0/0/0 |  |
| 120 | Dragon Horn | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 121 | Merit Award | relic | 0 | 0 | 0 | 0 |  | 62(254) | 0/0/0 |  |
| 122 | Memento Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/221/0 |  |
| 123 | Safety Bit | relic | 0 | 0 | 0 | 0 |  |  | 0/221/0 |  |
| 124 | Lich Ring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 125 | Molulu's Charm | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 126 | Ward Bangle | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 127 | Miracle Shoes | relic | 0 | 0 | 0 | 0 |  |  | 0/228/0 |  |
| 128 | Alarm Earring | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 129 | Gale Hairpin | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 130 | Sniper Eye | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 131 | Growth Egg | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 132 | Tintinnabulum | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |
| 133 | Sprint Shoes | relic | 0 | 0 | 0 | 0 |  |  | 0/0/0 |  |

## Espers (magicite)

Content type 9, `type_value` 1–27 is the esper's number; the scripts hand it over with `GetItem`.  The summon is the ability of `ability_group_id` 2 with the esper's name; in battle it is announced by the content's `mes_id_battle` (Ramuh: "Judgment Bolt").  Each esper may be called once per battle per hero.  The level-up bonus is in the original's native code (`MagicStoneData.GetBonusBaseValue`), not in the tables; ours follows the SNES list and is marked estimated in mechanics.json.  Magic AP per battle is `monster_party.get_value` (`get_ap` is 0 in every row).

| # | esper | summon (battle name) | MP | power | teaches |
|---|---|---|---|---|---|
| 1 | Ramuh | Judgment Bolt | 25 | 50 | Thunder ×10, Thundara ×2, Poison ×5 |
| 2 | Kirin | Holy Aura | 18 | 0 | Cure ×5, Cura ×1, Regen ×3, Poisona ×4, Libra ×5 |
| 3 | Siren | Lunatic Voice | 16 | 0 | Sleep ×10, Silence ×8, Slow ×7, Fire ×6 |
| 4 | Cait Sith | Cat Rain | 28 | 0 | Confuse ×7, Imp ×5, Float ×2 |
| 5 | Ifrit | Hellfire | 26 | 51 | Fire ×10, Fira ×5, Drain ×1 |
| 6 | Shiva | Diamond Dust | 27 | 52 | Blizzard ×10, Blizzara ×5, Rasp ×4, Osmose ×4, Cure ×3 |
| 7 | Unicorn | Healing Horn | 30 | 0 | Cura ×4, Esuna ×3, Dispel ×2, Protect ×1, Shell ×1 |
| 8 | Maduin | Chaos Wave | 44 | 55 | Fira ×3, Blizzara ×3, Thundara ×3 |
| 9 | Catoblepas | Demon Eye | 45 | 0 | Bio ×8, Break ×5, Death ×2 |
| 10 | Phantom | Ghostly Veil | 38 | 0 | Berserk ×3, Vanish ×3, Gravity ×5 |
| 11 | Carbuncle | Ruby Light | 36 | 0 | Reflect ×5, Haste ×3, Shell ×2, Protect ×2, Teleport ×2 |
| 12 | Bismarck | Breach Blast | 50 | 58 | Fire ×20, Blizzard ×20, Thunder ×20, Raise ×2 |
| 13 | Golem | Earthen Wall | 33 | 0 | Protect ×5, Stop ×5, Cura ×5 |
| 14 | Zona Seeker | Magic Shield | 30 | 0 | Rasp ×20, Osmose ×15, Shell ×5 |
| 15 | Seraph | Angel Feathers | 40 | 18 | Raise ×5, Cura ×8, Cure ×20, Regen ×10, Esuna ×4 |
| 16 | Quetzalli | Sonic Dive | 61 | 0 | Haste ×20, Slow ×20, Hastega ×2, Slowga ×2, Float ×5 |
| 17 | Fenrir | Howling Moon | 70 | 0 | Teleport ×10, Banish ×5, Stop ×3 |
| 18 | Valigarmanda | Tri-Disaster | 68 | 110 | Firaga ×1, Blizzaga ×1, Thundaga ×1 |
| 19 | Midgardsormr | Abyssal Maw | 40 | 93 | Quake ×3, Graviga ×1, Tornado ×1 |
| 20 | Lakshmi | Alluring Embrace | 74 | 34 | Cure ×25, Cura ×16, Curaga ×1, Regen ×20, Esuna ×20 |
| 21 | Alexander | Divine Judgment | 90 | 114 | Holy ×2, Shell ×10, Protect ×10, Dispel ×10, Esuna ×15 |
| 22 | Phoenix | Flames of Rebirth | 110 | 4 | Raise ×10, Arise ×2, Reraise ×1, Curaga ×2, Firaga ×3 |
| 23 | Odin | Zantetsuken | 70 | 0 | Meteor ×1 |
| 24 | Bahamut | Mega Flare | 86 | 92 | Flare ×2 |
| 25 | Ragnarok | Metamorphose | 6 | 0 | Ultima ×1 |
| 26 | Crusader | Cleansing | 96 | 190 | Meltdown ×1, Meteor ×10 |
| 27 | Raiden | Shin-Zantetsuken | 80 | 0 | Quick ×1 |

## Items (50)

Flags: T throwable (Throw), D a drink (Mix-free; the original's `drink_flag`), M a machine for Edgar's Tools (`machine_flag`, kept after use).  `battle fn` is the function group used in battle; `range` is `battle_renge_id` (1 one ally, 2 all allies, 3 one foe, 4 all foes, 5 self …).

| id | name | power | range | battle fn | menu fn | flags | price | description |
|---|---|---|---|---|---|---|---|---|
| 1 | Potion | 50 | 7 | 1(1,2) | 1(1,2) |  | 50 | Restores 50 HP. |
| 2 | Hi-Potion | 250 | 7 | 1(1,2) | 1(1,2) |  | 300 | Restores 250 HP. |
| 3 | X-Potion | 9999 | 7 | 1(1,2) | 1(1,2) |  | 0 | Fully restores HP. |
| 4 | Ether | 50 | 7 | 1(1,3) | 1(1,3) |  | 1500 | Restores 50 MP. |
| 5 | Hi-Ether | 150 | 7 | 1(1,3) | 1(1,3) |  | 0 | Restores 150 MP. |
| 6 | X-Ether | 999 | 7 | 1(1,3) | 1(1,3) |  | 0 | Fully restores MP. |
| 7 | Elixir | 9999 | 7 | 1(1,2) 1(1,3) | 1(1,2) 1(1,3) |  | 0 | Fully restores HP and MP. |
| 8 | Megalixir | 9999 | 2 | 1(1,2) 1(1,3) |  |  | 0 | Fully restores the entire party's HP and MP. |
| 9 | Phoenix Down | 0 | 7 | 12(428) 34(2,5,8) | 12(428) 34(2,5,8) |  | 500 | Cures the KO status. |
| 10 | Holy Water | 0 | 7 | 11(15) 34(2,5,8) | 11(15) 34(2,5,8) |  | 300 | Cures the zombie status. |
| 11 | Antidote | 0 | 7 | 12(8) | 12(8) |  | 50 | Cures poison. |
| 12 | Eye Drops | 0 | 7 | 12(9) | 12(9) |  | 50 | Cures darkness. |
| 13 | Gold Needle | 0 | 7 | 11(11) | 11(11) |  | 200 | Cures petrification. |
| 14 | Remedy | 0 | 7 | 12(1) | 12(1) |  | 1000 | Cures the status ailments of petrification, imp, silence, darkness, sap, and poison. |
| 15 | Sleeping Bag | 9999 | 0 |  | 1(1,2) 1(1,3) 12(6) |  | 500 | Fully restores one person's HP and MP. Can be used outdoors. |
| 16 | Tent | 9999 | 0 |  | 28(5000) 1(1,2) 1(1,3) |  | 1200 | Fully restores the entire party's HP and MP. Can be used outdoors. |
| 17 | Green Cherry | 0 | 7 | 11(13) | 11(13) |  | 150 | Cures the imp status. |
| 18 | Magicite Shard | 0 | 3 | 46(13,0,1) |  |  | 0 | Summons a random Esper. May even summon Espers not in the party's possession. |
| 19 | Super Ball | 100 | 4 | 23 |  |  | 10000 | Bounces around the battlefield when thrown. Deals damage to all enemies. |
| 20 | Echo Screen | 0 | 7 | 11(6) |  |  | 120 | Cures silence. |
| 21 | Smoke Bomb | 0 | 2 | 16(2) |  |  | 300 | Releases a cloud of thick smoke when thrown. Allows the party to escape from battle. |
| 22 | Teleport Stone | 0 | 2 | 16(2) | 28(5001) |  | 700 | Enchanted with the Teleport spell. Removes the party from a dungeon or battle. |
| 23 | Dried Meat | 150 | 7 | 1(1,2) | 1(1,2) |  | 150 | Cures an empty stomach. |
| 24 | Rename Card | 0 | 7 |  | 76(5002) |  | 0 | A secret item. Allows one ally to change their name. |
| 25 | Flame Scroll | 100 | 4 | 3(1) |  | T | 500 | Deals fire damage to all enemies. Use with the Throw command. |
| 26 | Water Scroll | 100 | 4 | 3(1) |  | T | 500 | Deals water damage to all enemies. Use with the Throw command. |
| 27 | Lightning Scroll | 100 | 4 | 3(1) |  | T | 500 | Deals lightning damage to all enemies. Use with the Throw command. |
| 28 | Invisibility Scroll | 0 | 5 | 9(33,1) |  | T | 200 | Grants invisibility to the thrower. Use with the Throw command. |
| 29 | Shadow Scroll | 0 | 5 | 9(19,1) |  | T | 400 | Creates illusionary images of the thrower. Use with the Throw command. |
| 30 | Noiseblaster | 0 | 16 | 9(12) |  | M | 500 | Confuses all enemies with a blast of sound. Use with the Tools command. |
| 31 | Bioblaster | 20 | 16 | 3(1) 9(10) |  | M | 750 | Attacks and inflicts poison damage to all enemies. Use with the Tools command. |
| 32 | Flash | 42 | 16 | 3(1) 9(9) |  | M | 1000 | Attacks and inflicts darkness on all enemies. Use with the Tools command. |
| 33 | Chainsaw | 252 | 3 | 46(10) |  | M | 0 | Damages or instantly dispatches an enemy. Use with the Tools command. |
| 34 | Debilitator | 0 | 3 | 9(44) |  | M | 5000 | Assigns a random elemental weakness to an enemy. Use with the Tools command. |
| 35 | Drill | 191 | 3 | 2 |  | M | 3000 | Penetrates an enemy's armor to deal severe damage. Use with the Tools command. |
| 36 | Air Anchor | 128 | 3 | 9(50) 2 |  | M | 0 | Causes an enemy to self-destruct upon moving. Use with the Tools command. |
| 37 | Auto Crossbow | 125 | 16 | 2 |  | M | 250 | Strikes all enemies with a spray of crossbow bolts. Use with the Tools command. |
| 38 | Cider | 0 | 0 |  |  |  | 0 | A bottle of cider stolen from a merchant. |
| 39 | Old Clock Key | 0 | 0 |  |  |  | 0 | An antique clock key found on a soldier. |
| 40 | Fish | 0 | 0 |  |  |  | 0 | A delicious fish. |
| 41 | Fish | 0 | 0 |  |  |  | 0 | An ordinary fish. |
| 42 | Fish | 0 | 0 |  |  |  | 0 | A foul-tasting fish. |
| 43 | Fish | 0 | 0 |  |  |  | 0 | A fish. |
| 44 | Lump of Metal | 0 | 0 |  |  |  | 0 | A heavy chunk of iron. Put it in a chest and something might happen. |
| 45 | Lola's Letter | 0 | 0 |  |  |  | 0 | "Thank you for always sending me flowers! How are you feeling? I'm worried about you..." |
| 46 | Coral | 0 | 0 |  |  |  | 0 | A piece of coral found in the cave at Ebot's Rock. |
| 47 | Books | 0 | 0 |  |  |  | 0 | Several simple books on machinery, and one on special samurai techniques. |
| 48 | Emperor's Letter | 0 | 0 |  |  |  | 0 | "Where the mountains form a star." |
| 49 | Rust-Rid | 0 | 0 |  |  |  | 0 | A rust-removing solvent spray. |
| 57 | Pendant | 0 | 0 |  |  |  | 0 | A pendant worn by the girl who pilots the Magitek armor. |

## What ours does with them

See AUDIT.md ("Equipment, espers and items") for what is made and what is not.
