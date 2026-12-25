# FFV's maps

- **Variants.** There are 190 map groups (`map/map_NNNNN`) with 642 variants. A variant is one place in another story state: `map_20011_1` … `_8` for Tule.
- **Layers and collision.** Each variant has `tilemap.json` (layers in the shared format), `collision.json` (walkable tiles per layer, with the shared up/down passage rules), `entity_default.json` (the map objects) and its scripts.
- **The world.** There are three worlds: Bartz's, Galuf's and the merged one. Each is one map (map 1 and its kin), with the bird's-eye view in the shared renderer. Four `route_instruction` files hold the walking routes.
- **Map objects.** These include people, treasure boxes (`treasure_box`), doors, the `product_group_id` shops, inns and save points.
  - 108 product groups. 89 are sold at a counter.
  - Six more are opened by people through SysCalls (SCRIPTS.md).
  - The rest (34, 101-113, 201) belong to no shop in the data.
- **Encounters.** `encount_area`/`encount_area_grid` give the formations for each grid square and terrain. `foot_information` gives the battle backdrop on the world map.
- **Vehicles** (`transportation`): Boko the chocobo (type 11, ridden from the opening), the pirate ship, the airship (which later dives as a submarine), the canoe, the black chocobo and the hiryu. Ours follows the chocobo, ship and airship. The others use the shared vehicle code.
- **Damage floors.** `tile_damage` row 1 does 50 HP; row 2 gives a condition (10).
