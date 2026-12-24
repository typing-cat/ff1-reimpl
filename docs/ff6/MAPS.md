# Maps

## Layout

- `map` has 649 rows: one per map variant.
  - Each row has the asset folder, the title message, the script id, the music and the place's own sound.
  - Steps between encounters (2625–4375 in Narshe's rows), the monster set, and the encounter grid and effect.
  - The area, whether the party may move, sleep (tents) and save, and the floor.
- 209 map groups hold 636 variants: one place in different story states. Narshe has `map_20011_1` … `_14`.
- Each variant folder holds:
  - `tilemap.json`: a `TileGroup` with `BottomLayer`, `GroundLayer`, `UpperLayer` and `CeilLayer`. Its `backdrop` property is the colour round the map.
  - `collision.json`: `GroundCollision`, one tile layer of wall bits by direction and layer.
  - `entity_default.json` and `ev_e_*.json`: object groups.
  - `sc_*.json` scripts and `route_instruction_*.json` routes.
  - The tile pictures are the `mapNNN.png` sheets in the group folder.

## Map objects (`object_type`)

There are 15 957 objects in all. Their properties include `action_id`, `direction`, `entity_id`, `link_object_id`, `map_id`, `object_id`, `point_id` and `script_id`.

The kinds ours uses, with how often they occur in FFVI:

| Type | Count | Meaning (as ours uses it) |
|---:|---:|---|
| 0 | 1559 | Arrival point (`PointIn…`) |
| 1 | 1197 | Door or opening area that reveals what is behind it |
| 2 | 1242 | Touch event (runs a script) |
| 3 | 2383 | Exit to another map |
| 4, 8 | 796, 453 | Stairs and layer changes |
| 5 | 849 | Person shown in the bird view |
| 6 | 2137 | Person or thing; `pushed` ones can be pushed |
| 7 | 320 | Region, opened by a script |
| 10 | 1409 | Map piece drawn as a sprite |
| 13 | 163 | Walking area for people who wander |
| 16 | 151 | Counter: talk across it |
| 17 | 77 | Person who idles in place |
| 18 | 916 | Mini-map mark |
| 19 | 697 | Hidden-passage pieces |
| 20 | 21 | Way back (gate) |
| 23 | 13 | No-encounter area |
| 11, 27, 9, 14, 21, 29, 30, 22, 12, 25 | rest | Not used by ours (treasure, signs and others, read through their own tables) |

## Encounters

- `encount_area` has 188 rows and `encount_area_grid` 3.
- `monster_set` (361) lists formations with rates.
- `encount_effect` (8) gives the swirl.
- FFVI's World of Ruin monsters sit in `NonEncountArea` until the world falls. Ours respects this, so Narshe's World of Ruin monsters don't appear in the opening.

## Vehicles

- `transportation` (8) and `transportation_group` (7).
- Type 12 is the Magitek armor, which ours treats as something worn on any map.
- The airship (Blackjack, later the Falcon) and the chocobo are also there.
- Ours does the armor. The FFVI airship's flight scenes queue their moves and take their time, but the height changes aren't shown.
- Still not done in ours: SwitchVehicleActive, OnTheVehicle, and the destination flights (飛空艇目的地移動).

## Shops

- `product` (633) lists what each group sells. A shop object's `product_group_id` names the group. `coefficient` changes the price: **Edgar leading halves Figaro's prices**, as their coefficient is −½ of the price.
- The groups from 101 up have only content 0 and hold inn prices (`gil_group`).
- 26 groups are used by no shop object. They are the ones the original opens by name (SysCall `ショップを開く:<place>`). Ours ties them by what they sell and by their prices:

| Place (SysCall) | Group |
|---|---|
| フィガロ城(初期) 道具屋 左 / 右 (Figaro Castle, first visit: tools / items) | 1 / 2 |
| …(初期_エドガー先頭) (Edgar leading, half price) | 83 / 84 |
| フィガロ城(城移動可能後) (after the castle can move) | 22 / 23 |
| …(城移動可能後_エドガー先頭) | 85 / 86 |
| フィガロ城(崩壊後) (World of Ruin) | 68 / 69 |
| …(崩壊後_エドガー先頭) | 87 / 88 |
| サウスフィガロの町(崩壊後) weapons / armor / relics / items | 64 / 65 / 66 / 67 |
| …(崩壊後_エドガー先頭) | 89 / 90 / 91 / 92 |
| モブリズの村 weapons / armor / relics / items | 10 / 11 / 12 / 9 |
| 魔列車 (Phantom Train) | 13 |
| 一軒家_行商 (lone peddler) | 8 |

Left = tools and right = items in Figaro Castle is taken from what each group sells. Which counter is which is not yet checked against the original.

## Treasure and the rest

- `treasure_box` has 271 rows.
- Shop signs come from `shop_sign` (71).
- The world map's places come from `gps` and `gps_point` (10 and 100). ChangeGpsData moves them; ours doesn't do that yet.
