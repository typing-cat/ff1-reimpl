# FFV's graphics, shaders, effects and animations

- **Battle sprites change with the job.** `character_asset` gives every hero a sheet per job: `bc_ff5_p001_j00` (Bartz, Freelancer) … `_j28`. Note that the job number in the name is not the job id: job 9's sheet is `_j13`. That makes 337 sheets in all. Ours picks the sheet by member and job (`Data::char_asset`).
- **Field sprites don't.** Each character has one `mo_ff5_pNNN_c00` sheet (`field_character_asset`; all of a hero's jobs point at the same one), so a job change keeps the field look. The original's own bundles hold only `_c00` for each hero, and ours does the same.
- **Sheet layout.** These are 16×16 frames in a strip with a `.txt` frame list: Default, Walk, WalkB, AttackL, HandsUp, LookDown, Laugh, Surprise, DownL, Bind, KickL, RightHandUp and others. Battle sheets use the shared pose names (Default, Win, Damage, Chant, Attack …).
- **Weapon pictures.** There are 76 `wp_ff5_*` sheets, swung with the attack (`battle_equipment_asset`).
- **Effects.** 546 effect files, in the format all six games share. Ours plays them through `src/fx.rs`.
- **Screen filters:**
  - the sepia memories (`特殊セピア`, 230 uses), the same colour filter as FFVI's;
  - colour fades (`ColorFade`, 732 uses);
  - flashes (333);
  - screen shakes (802);
  - `ScreenEffect` (67).
- **UI.** 94 pictures in `ui/`, including the language-specific `c_enNN` title and help art. The menus use the shared window frame, hand and fonts.
- **Animations.** Characters' frames come from the sheets' frame lists. Scenes drive them with `PlayAnim`/`CueAnim` (4303/4236 uses).
