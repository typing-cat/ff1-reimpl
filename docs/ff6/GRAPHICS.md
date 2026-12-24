# Graphics, shaders, effects and animations

## Pictures

- **Field people.** `field_character_asset` (47 rows) and `character_asset` (2380 rows) give each look its sprite sheet and poses. `character_asset_posture` (756) names the poses: Nod, HandsUpB, LeftHandUpB …
- **Battle people.** Each hero's battle sheet. `equipment_asset_posture` (25) gives the weapon in hand. `battle_equipment_asset` (113) gives the weapon pictures.
- **Monsters.** `monster_asset` (365) gives one picture each. The same picture is used for several monsters with different palettes in the data.
- **Backdrops.** `battle_background_asset` has 58 (`bg_ff6_01` …).
- **Faces.** `face/fa_ff6_pNNN_default_00` for the menus and the party-forming screen.
- **UI** (`ui/`, 110 pictures):
  - `ui_common_*` is shared by the six games: the window frames, cursor, gauges and the ATB gauge 01–04.
  - FFVI's own: `ui_ff6_attributeicon` (8 elements), `ui_ff6_abilityicon`, and the Slot reels (`ui_ff6_slot_seven`, `_bar`, `_chocobo`, `_diamond`, `_airship`, `_bahamut`).
  - The title logo and the language-specific `c_en`/`m_en` pictures.
- **Bird view.** Skybox pictures (`nalshe_op` …), `skyfogtex`, `fogtex` and `bird_view_fogtex_*`.

Ours reads all of these from the copied data. The party-forming screen uses the faces; heroes without a face of their own (Biggs, Wedge) get a dark square.

## Shaders and screen filters

The original does these with Unity materials. Ours does each in software:

| Original | Where | Ours |
|---|---|---|
| Sepia (ScreenEffect `[1, 0]` / `[1, 1]`) | Locke's memory of Rachel; flashbacks | `gfx::sepia` over the map, with people in colour on top. The off form now works too. |
| Mono filter (SysCall モノクロフィルターかける / はずす) | Flashbacks | **New:** `gfx::grey` (Rec. 601 brightness) over the whole field |
| Colour fades (FadeIn/FadeOut, ColorFade) | Everywhere | `Img::fade` |
| Colour wash (map tint) | Scenes | Map only, as the original |
| Water (Water op, 35) | Rivers, the Serpent Trench, Lete River | Our water ripple (`water.rs`) for map water. The Water op itself isn't done yet. |
| Dizzy swirl during sepia (セピア中めまい) | Flashbacks | Not done yet |
| Layer scrolling (レイヤースクロール) | Falling, flying, the Phantom Train | Not done yet |
| ScreenEffect kind 3 (flashes) | Battles in scenes | Not done yet |

## Effects

There are 823 effect files. Each is a timeline of sprite nodes (`mats`, `nodes`) with positions, scale, colour, rotation and sounds. They fall into groups:

| Group | Examples |
|---|---|
| Spells | fire, fira, firaga, cure …, ultima, meteor, quake |
| Espers (esp…) | espdiamonddust (Shiva), esphellfire (Ifrit), espmegaflare (Bahamut) … |
| Hero skills | bushi… (Cyan's Bushido, with left and right versions), blitz…, dance… (Mog's 33), throw…, tool… (Edgar), slot… (Setzer), sketch, runic, steal, mug, giltoss |
| Desperation attacks (dsp…) | dspriotblade, dsproyalshock, dspshadowfang … |
| Enemy skills (eskill…) and monster acts (rac…) | |
| Weapon hits and trails | hit…, trail…, in colours |
| Battle starts (startaction…) | One per hero |
| Story scenes | `ef_ff6_<scene>_<who>_<n>`, e.g. 0036, 0055, 0555 (the banquet), 0547 (Relm's portrait) |
| Map effects | `ef_ff6_e_*` (50, such as e_014, the opening's snow), `ef_ff6_m_*` (16, such as Narshe's chimney smoke) |
| Shared | `ef_ff0_*` items and statuses; FFI/IV/V effects FFVI borrows |

Ours plays the effect timelines in `fx.rs` for spells, items, Magitek and the map effects. The hero skills that aren't commands yet (Tools, Throw, Slot, desperation attacks) have their effects copied but unused.

## Animations

- People animate by pose keys from `character_asset_posture`. Scripts use them through PlayAnim (looped), CueAnim (frame) and the route steps 3 and 4.
- People walk on 16-dot tiles at speeds from `speed_id`. Locke's speed numbers are in MECHANICS.md, "Movement and camera".
- Ours plays all the field poses the scripts name, and the rider seated in the Magitek armor. In battle it plays FFVI's attack, cast, hurt and fallen poses.
- Ours has no animated battle "ready" stance with a full gauge, and no desperation-attack animations yet.
