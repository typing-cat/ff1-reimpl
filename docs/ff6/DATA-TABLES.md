# FFVI data tables (master/*.csv)

Made from the copied game data (`gamedata/ff6/master`). Rows, and the first columns after `id`.

| Table | Rows | Columns |
|---|---:|---|
| ability | 1631 | sort_id, ability_lv, ability_group_id, type_id, attribute_id, attribute_group_id, system_id, use_value … |
| ability_group | 9 | group_id, type_id |
| ability_random_group | 2634 | group_id, ability_id, invocation_rate, condition_group_id |
| achievement | 185 | type, value, condition_value, achievment_id, platform_type |
| action | 9 | action_name |
| area | 77 | map_type, area_name |
| armor | 132 | sort_id, type_id, equip_job_group_id, parts_group_id, defense, ability_defense, weight, evasion_rate … |
| attribute | 8 |  |
| attribute_group | 421 | group_id, attribute_id, type_id, mes_id_name |
| battle_background_asset | 58 | asset_name, ability_random_group_id |
| battle_bgm_asset | 0 | asset_name |
| battle_effect_asset | 737 | asset_name, position_type, display_type, se_asset_id, se_asset_id_2, critical_se_asset_id |
| battle_equipment_asset | 113 | asset_name, type_id, motion_type, se_asset_id |
| battle_flag_group | 68 | group_id, battle_flag_id |
| battle_weapon_asset | 2 | asset_name |
| bgm_asset | 105 | bgm_name, asset_name |
| chanting | 79 | ability_type_id, for_ai_type_id, battle_effect_asset_id |
| character_asset | 2380 | character_id, job_id, asset_type, asset_name, size_type, field_character_asset_id |
| character_asset_posture | 756 | character_asset_size_type_id, battle_effect_asset_id, type_id, position_type, x_position, y_position, float_x_position, float_y_position … |
| character_default_name | 14 | character_id, tag_name, mes_id_name |
| character_status | 34 | gender, dominant_arm, lv, exp, growth_curve_group_id, job_id, mes_id_name, in_type_id … |
| command | 696 | command_lv, mes_id_name, mes_id_name2, mes_id_description, consume_type, command_type, execution_type, list_type … |
| command_group | 1032 | group_type, command_id |
| condition | 102 | condition_type, system_type, resistance_decision, overlapped_type, invalid_type, target_type, until_type, until_value … |
| condition_group | 3974 | group_id, condition_id, type_id, invocation_rate |
| content | 1820 | mes_id_name, mes_id_battle, mes_id_description, icon_id, type_id, type_value |
| content_flag_group | 31 | group_id, content_flag_id |
| content_type | 7 |  |
| encount_area | 188 | encount_area_grid_number, foot01_monster_set, foot02_monster_set, foot03_monster_set, foot04_monster_set, foot05_monster_set, foot06_monster_set, foot07_monster_set … |
| encount_area_grid | 3 | grid_width, grid_height, base_number, x_start_point, y_start_point |
| encount_effect | 8 | asset_name, se_asset_id |
| equipment_asset_posture | 25 | equipment_asset_type_id, shake_type_id, position_type, start_number, x_position, y_position, rotation |
| erase_condition_group | 91 | group_id, condition_id, type_id, erase_condition |
| exp_table | 99 | type_id, group_id, lv, total_exp |
| field_character_asset | 47 | character_id, asset_name, shadow_type, shadow_name |
| foot_information | 32 | type_id, subtract_steps, battle_background_asset_id |
| function | 72 | type_id, series_id |
| function_group | 473 | function1_id, function1_value1, function1_value2, function1_value3, function2_id, function2_value1, function2_value2, function2_value3 … |
| gallery_list | 158 | asset_group_name, asset_name, message_id |
| game_constant_int | 126 | key_name, value1, value2 |
| gps | 10 | map_id, gps_point_group_id, asset_name, gps_overlay, gps_screen, width, height |
| gps_point | 100 | area_id, parent_area_id, pos_x, pos_y, icon_type, map_flag, display_flag |
| gps_point_group | 2 | point_max, base_id |
| growth_curve | 99 | group_id, lv, insert_type_1, hp_value1, hp_value2, mp_value1, mp_value2, insert_type_2 … |
| habitat_asset | 6 | group_id, scenario_id, map_id, asset_group_name, asset_name |
| habitat_point | 832 | area_id, group_id, pos_x, pos_y |
| habitat_point_group | 461 | group_id, point_max, base_id, asset_group_id |
| icon | 44 | tag_name |
| initialize_data | 12 | key_name, value1, value2 |
| initialize_name | 0 | job_id, mes_id_name |
| intermediate_growth_curve | 33 | character_id, job_id, growth_curve_group_id, exp_table_group_id |
| item | 50 | sort_id, type_id, system_id, item_lv, attribute_id, accuracy_rate, destroy_rate, standard_value … |
| job | 22 | mes_id_name, mes_id_description, change_command_1, change_command_2, change_command_3, change_command_4, change_command_5, initial_condition … |
| job_group | 69 | job1_accept, job2_accept, job3_accept, job4_accept, job5_accept, job6_accept, job7_accept, job8_accept … |
| landing_group | 6 | type1, type2, type3, type_4, type_5, type_6, type_7, type_8 … |
| lang | 7 | lang_id |
| learning | 211 | type_id, value1, value2, job_id, content_id |
| map | 649 | map_name, asset_name, map_title, script_id, bgm_id, reverb_flag, environmental_se_id, required_steps_min … |
| map_script | 626 | script_name |
| mapobject | 410 | asset_name, shadow_type, shadow_name |
| message_conclusion | 609 | key_name, message_id |
| monster | 509 | mes_id_name, cursor_x_position, cursor_y_position, in_type_id, disappear_type_id, species, resistance_attribute, resistance_condition … |
| monster_ai_script | 474 | script_name |
| monster_asset | 365 | group_name, asset_name, face_x_position, face_y_position, mouth_x_position, mouth_y_position |
| monster_flag_group | 12 | group_id, monster_flag_id |
| monster_party | 1071 | battle_background_asset_id, battle_bgm_asset_id, appearance_production, script_name, battle_pattern1, battle_pattern2, battle_pattern3, battle_pattern4 … |
| monster_set | 361 | monster_set1, monster_set1_rate, monster_set2, monster_set2_rate, monster_set3, monster_set3_rate, monster_set4, monster_set4_rate … |
| name | 532 | ja |
| name_sort | 546 | content_id |
| npc | 3 | npc_name, asset_name, script_id |
| parameter | 25 | parameter_type_id, description_display |
| parameter_correction | 0 | type_id, type_value, strength, vitality, agility, magic |
| parameter_group | 0 | group_id, parameter_id, vertical_id, value |
| parameter_set | 0 | growth_curve_group_id, strength, vitality, agility, intelligence, spirit, magic, luck |
| parts_group | 5 | equip1_possible, equip2_possible, equip3_possible, equip4_possible, equip5_possible, equip6_possible |
| picture_book | 358 | monster_id, habitat_point_group_id, scenario_number, overwrite_asset_id, battle_backgroud_id, status_display |
| picture_book_group | 358 | group, picture_book_id, group_type |
| player_lines | 0 | type |
| product | 633 | content_id, group_id, coefficient, purchase_limit |
| product_group | 92 | mes_id_name |
| resident_mapobject | 1 | mapobject_id, entity_id, object_type |
| script | 1535 | script_name |
| se_asset | 655 | se_name, asset_name, resident |
| shop_sign | 71 | gps_area_id, sign_type, display_start, display_end |
| sound_npc_list | 191 | mapobject_id, npc_anime_type, pc_anime_type |
| sound_pc_list | 16 | mapobject_id |
| sound_player_list | 119 | bgm_asset_id, message_id, time, fadeout_flag |
| speaker_asset | 15 | message_id, color_code, asset_name |
| species_group | 4 | group_id, species_id |
| sub_command | 5 | type_id, command_id |
| tile_damage | 2 | damage_value, condition_id, field_se_asset_id |
| transportation | 8 | transportation_group_id, landing_group_id, asset_id, release_flag, bgm_id, se_id, type_id, encounter_flag … |
| transportation_group | 7 | type1, type2, type3, type_4, type_5, type_6, type_7, type_8 … |
| treasure_box | 271 | flag, gps_area_id, treasure_type, count |
| weapon | 91 | sort_id, type_id, category_type, attribute_id, attribute_group_id, equip_job_group_id, parts_group_id, attack … |
| weapon_group | 21 | group_id, weapon_id |
