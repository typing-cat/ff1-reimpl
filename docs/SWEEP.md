# Data sweep: what the original's files use that the rebuild doesn't name

Made by `python3 -I tools/sweep.py`. A name counts as handled when the code has it as a match arm; that is a first check, not proof that it behaves as in the original.

## FFI

### Scene scripts (667 files)

69 of 69 kinds handled; 0 not named in the code.


### Scene scripts' SysCalls

33 of 44 kinds handled; 11 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| グラデーション非表示 | 2 | 2 | sc_e_0031_1.json, sc_e_0032_1.json |
| 水面固定 | 2 | 2 | sc_e_0005_2.json, sc_e_0005_6.json |
| 水面固定解除 | 2 | 2 | sc_e_0005_2.json, sc_e_0005_6.json |
| 潜水艦さらに浮上 | 1 | 1 | sc_e_0032_1.json |
| 潜水艦さらに潜る | 1 | 1 | sc_e_0031_1.json |
| 潜水艦浮上 | 1 | 1 | sc_e_0032_1.json |
| 潜水艦潜る | 1 | 1 | sc_e_0031_1.json |
| 緑色クリスタル点灯 | 1 | 1 | sc_e_0037_2.json |
| 赤色クリスタル点灯 | 1 | 1 | sc_e_0023_2.json |
| 青色クリスタル点灯 | 1 | 1 | sc_e_0036_2.json |
| 黄色クリスタル点灯 | 1 | 1 | sc_e_0021_2.json |

### Battle scripts (2 files)

8 of 9 kinds handled; 1 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| StopBGM | 1 | 1 | sc_b_0044.json |

### Battle scripts' SysCalls

0 of 3 kinds handled; 3 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| CheckBattleResult | 2 | 1 | sc_b_0044.json |
| DisableBattleEnd | 1 | 1 | sc_b_0044.json |
| EnableBattleEnd | 2 | 1 | sc_b_0044.json |

### Monster AI (49 files)

6 of 7 kinds handled; 1 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| SyncAI | 49 | 49 | sc_ai_001_goblin.json, sc_ai_006_winterwolf.json, sc_ai_008_firelizard.json |

### Battle functions (function_group ids used by abilities and items)

9 of 12 kinds handled; 3 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 15 | 1 | 1 | ability/item |
| 16 | 2 | 1 | ability/item |
| 18 | 1 | 1 | ability/item |

## FFII

### Scene scripts (823 files)

84 of 84 kinds handled; 0 not named in the code.


### Scene scripts' SysCalls

23 of 60 kinds handled; 37 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| NbrAsk | 63 | 61 | sc_e_0001_5.json, sc_e_0002.json, sc_e_0005.json |
| NbrItem | 63 | 61 | sc_e_0001_5.json, sc_e_0002.json, sc_e_0005.json |
| NbrMemory | 63 | 61 | sc_e_0001_5.json, sc_e_0002.json, sc_e_0005.json |
| NbrSelect | 63 | 61 | sc_e_0001_5.json, sc_e_0002.json, sc_e_0005.json |
| お金を払う | 14 | 13 | sc_air_ship_taxi_0001.json, sc_sty_20011_6.json, sc_sty_20021_1.json |
| 宿屋代金計算 | 12 | 12 | sc_sty_20011_6.json, sc_sty_20021_1.json, sc_sty_20031_7.json |
| OP⑤：これに対し… | 2 | 2 | sc_e_0001_1.json, sc_e_0001_13.json |
| OP⑥：帝国の総攻… | 2 | 2 | sc_e_0001_1.json, sc_e_0001_14.json |
| メニューを開いて終了 | 3 | 2 | sc_chu_0001.json, sc_chu_20011_3.json |
| 戦闘不能の人数確認 | 3 | 2 | sc_chu_0001.json, sc_chu_20011_3.json |
| 聖堂 | 3 | 2 | sc_chu_0001.json, sc_chu_20011_3.json |
| 船に乗る | 2 | 2 | sc_e_0044_3.json, sc_e_0073_1.json |
| ED①：ジェイド | 1 | 1 | sc_e_0089_4.json |
| ED②：フィンの町 | 1 | 1 | sc_e_0089_5.json |
| ED③：しかし、決… | 1 | 1 | sc_e_0089_3.json |
| ED④：世界を救っ… | 1 | 1 | sc_e_0089_3.json |
| OP①：長く続いて… | 1 | 1 | sc_e_0001_10.json |
| OP②：今、終わり… | 1 | 1 | sc_e_0001_11.json |
| OP③：パラメキア… | 1 | 1 | sc_e_0001_12.json |
| OP④：世界征服に… | 1 | 1 | sc_e_0001_12.json |
| OP⑦：辺境の町ア… | 1 | 1 | sc_e_0001_15.json |
| OP⑧：ここフィン… | 1 | 1 | sc_e_0001_16.json |
| OP⑨：敵の攻撃に… | 1 | 1 | sc_e_0001_16.json |
| OP⑩：執拗な敵の… | 1 | 1 | sc_e_0001_16.json |
| パーティ全員のすばやさを上げる | 1 | 1 | sc_e_0125.json |
| パーティ全員の力を上げる | 1 | 1 | sc_e_0122.json |
| パーティ全員の知性を上げる | 1 | 1 | sc_e_0124.json |
| パーティ全員の精神を上げる | 1 | 1 | sc_e_0123.json |
| リヴァイアサンの渦１ | 1 | 1 | sc_e_0070.json |
| リヴァイアサンの渦２ | 1 | 1 | sc_e_0070.json |
| 乗り物入手：カヌー | 1 | 1 | sc_e_0010.json |
| 乗り物入手：船 | 1 | 1 | sc_e_0044_2.json |
| 乗り物入手：雪上船 | 1 | 1 | sc_e_0026.json |
| 乗り物入手：飛空艇 | 1 | 1 | sc_e_0083.json |
| 飛空艇タクシー | 1 | 1 | sc_air_ship_taxi.json |
| 飛空艇タクシー駅表示 | 2 | 1 | sc_air_ship_taxi_0001.json |
| 飛行船に乗る | 1 | 1 | sc_par_telepo.json |

### Battle scripts (4 files)

15 of 19 kinds handled; 4 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| FadeOut | 1 | 1 | sc_b_0089.json |
| PauseBGM | 1 | 1 | sc_b_46_1.json |
| PlayBGM | 1 | 1 | sc_b_46_1.json |
| StopBGM | 1 | 1 | sc_b_0089.json |

### Battle scripts' SysCalls

1 of 16 kinds handled; 15 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| CheckBattleResult | 2 | 1 | sc_b_0089.json |
| DisableBattleEnd | 1 | 1 | sc_b_0089.json |
| EnableBattleEnd | 2 | 1 | sc_b_0089.json |
| SystemCallBattlePlay | 1 | 1 | sc_b_46_1.json |
| SystemCallBattleStop | 2 | 1 | sc_b_46_1.json |
| SystemCallBlankTurn3 | 1 | 1 | sc_b_46_1.json |
| SystemCallInBattlePlayer | 1 | 1 | sc_b_46_1.json |
| SystemCallInBlankEnemyHp | 1 | 1 | sc_b_46_1.json |
| SystemCallUnableFighted | 1 | 1 | sc_b_46_1.json |
| SystemCallUseAbilityId16 | 1 | 1 | sc_b_46_1.json |
| SystemCallUseAbilityId19 | 1 | 1 | sc_b_46_1.json |
| SystemCallUseAbilityId20 | 1 | 1 | sc_b_46_1.json |
| SystemCallUseAbilityId21TargetId2 | 1 | 1 | sc_b_46_1.json |
| SystemCallUseAbilityId21TargetId3 | 1 | 1 | sc_b_46_1.json |
| SystemCallUseAbilityId22 | 1 | 1 | sc_b_46_1.json |

### Monster AI (64 files)

6 of 7 kinds handled; 1 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| SyncAI | 64 | 64 | sc_ai_001_legeater.json, sc_ai_015_ogremage.json, sc_ai_022_skull.json |

### Battle functions (function_group ids used by abilities and items)

9 of 18 kinds handled; 9 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 13 | 40 | 1 | ability/item |
| 15 | 1 | 1 | ability/item |
| 16 | 3 | 1 | ability/item |
| 17 | 1 | 1 | ability/item |
| 18 | 1 | 1 | ability/item |
| 34 | 35 | 1 | ability/item |
| 38 | 4 | 1 | ability/item |
| 46 | 57 | 1 | ability/item |
| 49 | 77 | 1 | ability/item |

## FFIII

### Scene scripts (1053 files)

80 of 81 kinds handled; 1 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| LoadBGM | 3 | 3 | sc_e_0001_3.json, sc_e_0008_1.json, sc_e_0284_2.json |

### Scene scripts' SysCalls

52 of 80 kinds handled; 28 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 霧を非表示に | 24 | 24 | sc_e_0017.json, sc_e_0091_1.json, sc_map_20020.json |
| 消費アイテム選択肢表示 | 33 | 21 | sc_e_0023.json, sc_e_0030.json, sc_e_0064.json |
| シーフがいるか | 13 | 13 | sc_key_20130_1.json, sc_key_20130_2.json, sc_key_30131_1_1.json |
| だいじなもの選択肢表示 | 6 | 6 | sc_e_0035.json, sc_e_0051.json, sc_e_0063.json |
| 状態異常：小人かどうか | 7 | 6 | sc_e_0032.json, sc_e_0057.json, sc_e_0317.json |
| 鏡のPC表示 | 6 | 6 | sc_e_0091.json, sc_e_0091_10.json, sc_e_0091_2.json |
| ノーチラス（潜水艦形態） | 4 | 4 | sc_e_0345_1.json, sc_e_0348_1.json, sc_e_0350_1.json |
| GPSの対象をインビンシブル(地上)に | 3 | 3 | sc_e_0083_2.json, sc_map_20301_1.json, sc_ship_0006_1.json |
| フェードメッセージ停止 | 3 | 3 | sc_e_0001_3.json, sc_e_0001_4.json, sc_e_0001_5.json |
| GPSの対象をインビンシブル(浮遊大陸)に | 2 | 2 | sc_map_20351_1.json, sc_ship_0003_1.json |
| マップのキャッシュクリア | 2 | 2 | sc_e_0101_11.json, sc_e_0101_19.json |
| 状態異常：カエルかどうか | 2 | 2 | sc_e_0040.json, sc_e_0047.json |
| EPL：メッセージ再生 | 1 | 1 | sc_e_0101_2.json |
| エンタープライズ改造 | 1 | 1 | sc_e_0063.json |
| カヌー入手 | 1 | 1 | sc_e_0018.json |
| ジョブ解放：土のクリスタル | 1 | 1 | sc_e_0319.json |
| ジョブ解放：水のクリスタル | 1 | 1 | sc_e_0067_1.json |
| ジョブ解放：火のクリスタル | 2 | 1 | sc_e_0053.json |
| ジョブ解放：長老の杖 | 1 | 1 | sc_e_0262_1.json |
| ジョブ解放：風のクリスタル | 1 | 1 | sc_e_0008.json |
| ネミングウェイ | 1 | 1 | sc_name_0001.json |
| ノーチラス改造 | 1 | 1 | sc_e_0079.json |
| 世界地図表示 | 1 | 1 | sc_sitelo.json |
| 乗り換え：船から飛空艇 | 1 | 1 | sc_v_0014.json |
| 乗り換え：船から飛空艇(水没) | 1 | 1 | sc_v_0016.json |
| 乗り換え：飛空艇から船 | 1 | 1 | sc_v_0006.json |
| 乗り換え：飛空艇から船(水没) | 1 | 1 | sc_v_0015.json |
| 鏡のPC消去 | 1 | 1 | sc_e_0091_10.json |

### Battle scripts (3 files)

13 of 14 kinds handled; 1 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| StopBGM | 1 | 1 | sc_b_0101.json |

### Battle scripts' SysCalls

0 of 4 kinds handled; 4 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| CheckBattleResult | 2 | 1 | sc_b_0101.json |
| DisableBattleEnd | 1 | 1 | sc_b_0101.json |
| EnableBattleEnd | 2 | 1 | sc_b_0101.json |
| FireSupport | 1 | 1 | sc_b_0001.json |

### Monster AI (227 files)

11 of 12 kinds handled; 1 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| SyncAI | 227 | 227 | sc_ai_001_goblin.json, sc_ai_002_carbuncle.json, sc_ai_003_eyefang.json |

### Battle functions (function_group ids used by abilities and items)

8 of 26 kinds handled; 18 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 10 | 1 | 1 | ability/item |
| 13 | 3 | 1 | ability/item |
| 15 | 1 | 1 | ability/item |
| 16 | 4 | 1 | ability/item |
| 17 | 1 | 1 | ability/item |
| 18 | 1 | 1 | ability/item |
| 20 | 12 | 1 | ability/item |
| 34 | 3 | 1 | ability/item |
| 36 | 1 | 1 | ability/item |
| 38 | 5 | 1 | ability/item |
| 41 | 1 | 1 | ability/item |
| 43 | 1 | 1 | ability/item |
| 44 | 1 | 1 | ability/item |
| 46 | 11 | 1 | ability/item |
| 50 | 2 | 1 | ability/item |
| 51 | 1 | 1 | ability/item |
| 55 | 1 | 1 | ability/item |
| 301 | 2 | 1 | ability/item |

## FFIV

### Scene scripts (1267 files)

83 of 86 kinds handled; 3 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| Water | 6 | 4 | sc_e_0008.json, sc_e_0021_2.json, sc_e_0045.json |
| Border | 6 | 2 | sc_e_0029_1.json, sc_e_0029_2.json |
| LoadBGM | 2 | 1 | sc_e_0017_1.json |

### Scene scripts' SysCalls

50 of 119 kinds handled; 69 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| アイテム選択肢表示 | 10 | 10 | sc_e_0018.json, sc_e_0045.json, sc_e_0062.json |
| 消費アイテム選択肢表示 | 9 | 9 | sc_dchoco_0001.json, sc_dchoco_0002.json, sc_dchoco_0003.json |
| パーティを元に戻す | 8 | 8 | sc_e_0016_1.json, sc_e_0018_2.json, sc_e_0020_1.json |
| エンタープライズに乗る(BGMなし) | 3 | 3 | sc_e_0034_13.json, sc_e_0053_11.json, sc_e_0053_12.json |
| エンタープライズ入手 | 3 | 3 | sc_e_0034_13.json, sc_e_0044_2.json, sc_e_0053_11.json |
| エンタープライズ号を非表示 | 4 | 3 | sc_ctg.json, sc_map_10010.json, sc_tnt.json |
| シド自爆：遠景普通に | 3 | 3 | sc_e_0046_1.json, sc_e_0046_3.json, sc_e_0053_2.json |
| シド自爆：遠景速く | 3 | 3 | sc_e_0053_4.json, sc_e_0053_6.json, sc_e_0053_8.json |
| 魔導船に乗る | 3 | 3 | sc_e_0072_8.json, sc_ship_0004_3.json, sc_ship_0009_1.json |
| GPSの対象を魔導船(月面用)に | 2 | 2 | sc_ship_0002.json, sc_ship_0003_3.json |
| GPSの対象を魔導船に | 2 | 2 | sc_ship_0001.json, sc_ship_0004_3.json |
| シルフを習得 | 2 | 2 | sc_e_0112.json, sc_npc_30181_5_4.json |
| フースーヤ&ゴルベーザvsゼムス戦パーティ | 2 | 2 | sc_e_0074.json, sc_e_0074_1.json |
| ホバー船追従(地上) | 2 | 2 | sc_toground_0002.json, sc_tounder_0002_1.json |
| ホバー船追従解除(地上) | 2 | 2 | sc_toground_0002.json, sc_tounder_0002_1.json |
| ミシディアの伝承メッセージ | 2 | 2 | sc_e_0030_1.json, sc_e_0068_1.json |
| 魔導船(月面用)に乗る | 2 | 2 | sc_ship_0003_3.json, sc_ship_0010_1.json |
| すいとんを習得 | 1 | 1 | sc_e_0056_1.json |
| らいじんを習得 | 1 | 1 | sc_e_0056_1.json |
| アスラを習得 | 1 | 1 | sc_e_0120_1.json |
| エッジvsルビカンテ戦パーティ | 1 | 1 | sc_e_0055.json |
| エンタープライズの離陸(バブイルの塔) | 1 | 1 | sc_takeoff_en.json |
| エンタープライズ消失 | 1 | 1 | sc_e_0046_5.json |
| エンタープライズ（フック）に乗る | 1 | 1 | sc_e_0054_2.json |
| オーディンを習得 | 1 | 1 | sc_e_0108_1.json |
| オープニング：シーン準備待ち | 1 | 1 | sc_e_0001.json |
| オープニング：フェード待ち | 1 | 1 | sc_e_0001.json |
| ギルバートvsサハギン戦パーティ | 1 | 1 | sc_e_0018_1.json |
| セシルvsカイン戦パーティ | 1 | 1 | sc_e_0021_11.json |
| セシルvs暗黒セシル戦パーティ | 1 | 1 | sc_e_0029_1.json |
| セシル転職 | 1 | 1 | sc_e_0029_1.json |
| テラvsゴルベーザ戦パーティ | 1 | 1 | sc_e_0042.json |
| テラvs吟遊詩人戦パーティ | 1 | 1 | sc_e_0016.json |
| テラが魔法思い出す | 1 | 1 | sc_e_0029_2.json |
| トードをかけられる | 1 | 1 | sc_e_0152.json |
| ネミングウェイ | 1 | 1 | sc_name_0001.json |
| バハムートを習得 | 1 | 1 | sc_e_0125_1.json |
| ファイアを習得 | 1 | 1 | sc_e_0019.json |
| フィールドキャラ変更:パラディンセシル | 1 | 1 | sc_e_0029_3.json |
| フェードアウト：霧 | 1 | 1 | sc_e_0007.json |
| … 29 more | | | |

### Battle scripts (14 files)

20 of 28 kinds handled; 8 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ATBGaugeMax | 23 | 8 | sc_b_0001_3.json, sc_b_0001_4.json, sc_b_0016.json |
| BattleSleepEnemy | 2 | 2 | sc_b_0020.json, sc_b_0074_4.json |
| StopBGM | 2 | 2 | sc_b_0047_2.json, sc_b_0074_4.json |
| BattleAddEnemy | 1 | 1 | sc_b_0047_2.json |
| BattleAddFellow | 1 | 1 | sc_b_0047_2.json |
| BattleSyncAction | 3 | 1 | sc_b_0074_4.json |
| GetEnemyMode | 1 | 1 | sc_b_0047_2.json |
| PlayBGM | 1 | 1 | sc_b_0047_2.json |

### Battle scripts' SysCalls

0 of 5 kinds handled; 5 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ゼロムスを倒したか | 1 | 1 | sc_b_0074_4.json |
| ラストバトル回復：ギルバート・テラ | 1 | 1 | sc_b_0074_4.json |
| ラストバトル回復：ゴルベーザ・フースーヤ | 1 | 1 | sc_b_0074_4.json |
| ラストバトル回復：パロム・ポロム | 1 | 1 | sc_b_0074_4.json |
| ラストバトル回復：ヤン・シド | 1 | 1 | sc_b_0074_4.json |

### Monster AI (257 files)

27 of 35 kinds handled; 8 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| SyncAI | 262 | 257 | sc_ai_001_dummy.json, sc_ai_001_goblin.json, sc_ai_002_basilisk.json |
| CounterActAttributeAndForAiTypeId | 43 | 22 | sc_ai_033_li'lmurderer.json, sc_ai_035_spirit.json, sc_ai_047_soul.json |
| SpeackerSideRight | 9 | 9 | sc_ai_172_darkelf.json, sc_ai_177_golbez.json, sc_ai_186_kingofeblan.json |
| ForceExit | 4 | 4 | sc_ai_172_darkelf.json, sc_ai_203_dragoon.json, sc_ai_205_monk.json |
| IsAttackType | 4 | 4 | sc_ai_163_octomammoth.json, sc_ai_181_golbez.json, sc_ai_197_sahagin.json |
| IsReverseUnit | 3 | 3 | sc_ai_183_doctor.json, sc_ai_201_zeromus.json, sc_ai_217_zeromus.json |
| IsNotModeSelecting | 1 | 1 | sc_ai_181_golbez.json |
| SetModeByDataStorage | 1 | 1 | sc_ai_181_golbez.json |

### Battle functions (function_group ids used by abilities and items)

9 of 37 kinds handled; 28 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 10 | 4 | 1 | ability/item |
| 13 | 7 | 1 | ability/item |
| 15 | 1 | 1 | ability/item |
| 16 | 4 | 1 | ability/item |
| 17 | 1 | 1 | ability/item |
| 18 | 3 | 1 | ability/item |
| 19 | 27 | 1 | ability/item |
| 20 | 21 | 1 | ability/item |
| 26 | 6 | 1 | ability/item |
| 29 | 2 | 1 | ability/item |
| 33 | 30 | 1 | ability/item |
| 34 | 12 | 1 | ability/item |
| 35 | 1 | 1 | ability/item |
| 36 | 7 | 1 | ability/item |
| 37 | 11 | 1 | ability/item |
| 38 | 35 | 1 | ability/item |
| 40 | 1 | 1 | ability/item |
| 41 | 4 | 1 | ability/item |
| 42 | 3 | 1 | ability/item |
| 43 | 4 | 1 | ability/item |
| 44 | 2 | 1 | ability/item |
| 45 | 78 | 1 | ability/item |
| 46 | 6 | 1 | ability/item |
| 48 | 1 | 1 | ability/item |
| 49 | 1 | 1 | ability/item |
| 50 | 4 | 1 | ability/item |
| 51 | 1 | 1 | ability/item |
| 53 | 9 | 1 | ability/item |

## FFV

### Scene scripts (3303 files)

102 of 103 kinds handled; 1 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| Border | 8 | 6 | sc_e_0133_2.json, sc_e_0133_5.json, sc_e_0256.json |

### Scene scripts' SysCalls

96 of 107 kinds handled; 11 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| コンティニュー画面を表示 | 3 | 3 | sc_e_0047_5.json, sc_e_0445.json, sc_walse_time_over.json |
| 世界地図表示 | 1 | 1 | sc_sitelo.json |
| 乗り換え：船から飛空艇（ロンカ） | 1 | 1 | sc_ship_to_airship.json |
| 乗り換え：船から飛空艇（潜航可） | 1 | 1 | sc_ship_to_airship.json |
| 乗り換え：船から飛空艇（第一世界） | 1 | 1 | sc_ship_to_airship.json |
| 乗り換え：船から飛空艇（第三世界） | 1 | 1 | sc_ship_to_airship.json |
| 乗り換え：飛空艇から船（ロンカ） | 1 | 1 | sc_airship_to_ship.json |
| 乗り換え：飛空艇から船（潜航可） | 1 | 1 | sc_airship_to_ship.json |
| 乗り換え：飛空艇から船（第一世界） | 1 | 1 | sc_airship_to_ship.json |
| 乗り換え：飛空艇から船（第三世界） | 1 | 1 | sc_airship_to_ship.json |
| 飛空艇潜水 | 1 | 1 | sc_submarine_down.json |

### Battle scripts (43 files)

22 of 40 kinds handled; 18 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ATBGaugeMax | 13 | 5 | sc_b_0016.json, sc_b_0020.json, sc_b_0042.json |
| PlayBattleEffect | 9 | 5 | sc_b_0162_0.json, sc_b_0162_1.json, sc_b_0162_2.json |
| FadeOut | 4 | 4 | sc_b_0162_0.json, sc_b_0162_1.json, sc_b_0162_2.json |
| FinishTimer | 4 | 4 | sc_b_0285.json, sc_b_30531_01.json, sc_b_timer.json |
| BattleForceExitOnSave | 3 | 3 | sc_b_0285.json, sc_b_timer.json, sc_b_timer_01.json |
| PitchBGM | 3 | 3 | sc_b_0285.json, sc_b_timer.json, sc_b_timer_01.json |
| ReadyBGM | 3 | 3 | sc_b_0285.json, sc_b_timer.json, sc_b_timer_01.json |
| BattleAddEnemy | 1 | 1 | sc_b_0047_2.json |
| BattleAddFellow | 1 | 1 | sc_b_0047_2.json |
| BattleEndEnabled | 3 | 1 | sc_b_0085.json |
| BattleSleepEnemy | 1 | 1 | sc_b_0074_4.json |
| BattleStagingAct | 1 | 1 | sc_b_30601.json |
| BattleSyncAction | 3 | 1 | sc_b_0074_4.json |
| GetEnemyMode | 1 | 1 | sc_b_0047_2.json |
| LoadBGM | 1 | 1 | sc_b_30601.json |
| PlayBGM | 1 | 1 | sc_b_30601.json |
| StopBGM | 1 | 1 | sc_b_30601.json |
| StopSE | 1 | 1 | sc_b_30601.json |

### Battle scripts' SysCalls

3 of 38 kinds handled; 35 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ビブロス処理 | 10 | 10 | sc_b_0220_1.json, sc_b_0220_10.json, sc_b_0220_2.json |
| CheckTimerIsUsing | 5 | 5 | sc_b_0285.json, sc_b_30531.json, sc_b_30531_01.json |
| FinishBattleByTimeOut | 6 | 5 | sc_b_0285.json, sc_b_30531.json, sc_b_30531_01.json |
| CheckBattleResult | 4 | 4 | sc_b_0085.json, sc_b_0285.json, sc_b_timer.json |
| EDバトル:アビリティ発動 | 4 | 4 | sc_b_0162_0.json, sc_b_0162_1.json, sc_b_0162_2.json |
| EDバトル:敵FO | 4 | 4 | sc_b_0162_0.json, sc_b_0162_1.json, sc_b_0162_2.json |
| 戦績表示終了 | 4 | 4 | sc_b_0162_0.json, sc_b_0162_1.json, sc_b_0162_2.json |
| SyncStartBattleBgm | 3 | 3 | sc_b_0285.json, sc_b_timer.json, sc_b_timer_01.json |
| EDバトル:背景リセット | 2 | 2 | sc_b_0162_0.json, sc_b_0162_3.json |
| ウォルスの塔シルエット | 2 | 2 | sc_b_30531.json, sc_b_30531_01.json |
| CheckFinalAttack | 1 | 1 | sc_b_0285.json |
| DefeatOdinJustTimeUp | 1 | 1 | sc_b_0285.json |
| EDバトル:背景変更 | 1 | 1 | sc_b_0162_0.json |
| アトモス戦ずるずる処理 | 1 | 1 | sc_b_0115.json |
| アルキュミア戦：？？？解除 | 1 | 1 | sc_b_alchymia.json |
| アルケオエイビス処理 | 1 | 1 | sc_b_0074.json |
| エクスデスのHPブランチ | 1 | 1 | sc_b_30601.json |
| ギルガメッシュチェンジ処理 | 1 | 1 | sc_b_0124.json |
| サンドウォーム戦敵座標の移動 | 1 | 1 | sc_b_0060.json |
| サンドウォーム戦消える前エフェクト再生 | 1 | 1 | sc_b_0060.json |
| サンドウォーム戦消える後エフェクト再生 | 1 | 1 | sc_b_0060.json |
| ストーカー事前準備 | 1 | 1 | sc_b_30471.json |
| ネオエクスデス全滅チェック | 1 | 1 | sc_b_30601.json |
| ネオエクスデス出現 | 1 | 1 | sc_b_30601.json |
| ネオエクスデス移動 | 1 | 1 | sc_b_30601.json |
| ネクロフォビアのHP管理 | 1 | 1 | sc_b_0352.json |
| パンテーラ事前準備 | 1 | 1 | sc_b_30471_2.json |
| ラストバトル回復：ギルバート・テラ | 1 | 1 | sc_b_0074_4.json |
| ラストバトル回復：ゴルベーザ・フースーヤ | 1 | 1 | sc_b_0074_4.json |
| ラストバトル回復：パロム・ポロム | 1 | 1 | sc_b_0074_4.json |
| ラストバトル回復：ヤン・シド | 1 | 1 | sc_b_0074_4.json |
| 戦績表示：クルル | 1 | 1 | sc_b_0162_3.json |
| 戦績表示：バッツ | 1 | 1 | sc_b_0162_0.json |
| 戦績表示：ファリス | 1 | 1 | sc_b_0162_2.json |
| 戦績表示：レナ | 1 | 1 | sc_b_0162_1.json |

### Monster AI (383 files)

42 of 50 kinds handled; 8 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| SyncAI | 385 | 383 | sc_ai_000_dummy.json, sc_ai_001_goblin.json, sc_ai_002_basilisk.json |
| SpeackerSideRight | 7 | 7 | sc_ai_040_ramuh.json, sc_ai_217_gilgamesh.json, sc_ai_357_exdeath.json |
| SysCallBattleAI | 6 | 5 | sc_ai_013_sucker.json, sc_ai_014_octokraken.json, sc_ai_071_lamia.json |
| ActForConditionTargetV2FinalAttack | 2 | 2 | sc_ai_123_hellraiser.json, sc_ai_308_purobolos.json |
| ForceExitOnSave | 2 | 2 | sc_ai_217_gilgamesh.json, sc_ai_398_mover.json |
| ActForConditionTargetOnTurn | 2 | 1 | sc_ai_366_calofisteri.json |
| IsAttackType | 1 | 1 | sc_ai_315_gilgamesh.json |
| TargetSumJump | 1 | 1 | sc_ai_352_wendigo.json |

### Battle functions (function_group ids used by abilities and items)

5 of 31 kinds handled; 26 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 10 | 34 | 1 | ability/item |
| 15 | 1 | 1 | ability/item |
| 16 | 9 | 1 | ability/item |
| 17 | 1 | 1 | ability/item |
| 18 | 3 | 1 | ability/item |
| 19 | 26 | 1 | ability/item |
| 20 | 44 | 1 | ability/item |
| 26 | 5 | 1 | ability/item |
| 29 | 4 | 1 | ability/item |
| 35 | 4 | 1 | ability/item |
| 37 | 23 | 1 | ability/item |
| 38 | 18 | 1 | ability/item |
| 41 | 3 | 1 | ability/item |
| 43 | 5 | 1 | ability/item |
| 45 | 67 | 1 | ability/item |
| 46 | 36 | 1 | ability/item |
| 50 | 4 | 1 | ability/item |
| 51 | 2 | 1 | ability/item |
| 53 | 3 | 1 | ability/item |
| 55 | 1 | 1 | ability/item |
| 58 | 1 | 1 | ability/item |
| 59 | 1 | 1 | ability/item |
| 71 | 5 | 1 | ability/item |
| 72 | 4 | 1 | ability/item |
| 73 | 32 | 1 | ability/item |
| 74 | 1 | 1 | ability/item |

## FFVI

### Scene scripts (3852 files)

116 of 120 kinds handled; 4 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| Water | 35 | 14 | sc_e_0118_1.json, sc_e_0118_2.json, sc_e_0684.json |
| BattleSyncAction | 2 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| PlayBattleEffect | 48 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| SyncBattleEffect | 14 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |

### Scene scripts' SysCalls

383 of 406 kinds handled; 23 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| RTS：エンカウントパーティ切替 | 18 | 18 | sc_e_0257.json, sc_e_1081.json, sc_e_1082.json |
| RTS：エンカウント前パーティ復元 | 36 | 18 | sc_e_0257_1.json, sc_e_1081_1.json, sc_e_1082_1.json |
| ATBゲージ取得(sc_b_0036) | 2 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| ATBゲージ設定(sc_b_0036) | 2 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| イベントバトル後見た目を状態異常に | 2 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| コロシアム回復 | 2 | 2 | sc_e_0676_1.json, sc_e_0750.json |
| プレイヤーZ値変更：0036 | 2 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| 状態異常解除：イベントバトル | 2 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| AndYou表示 | 1 | 1 | sc_e_1030_0.json |
| RTS：マップスクリプト実行 | 1 | 1 | sc_sht_corps_after.json |
| RTS：他パーティと会話 | 1 | 1 | sc_party.json |
| sc_b_0036のイベント起動 | 1 | 1 | sc_b_0036_battle.json |
| アドバタイズデモからタイトル遷移 | 1 | 1 | sc_e_0001_4.json |
| イベントチェック：0036 | 1 | 1 | sc_b_0036_battle.json |
| コロシアム開始 | 1 | 1 | sc_e_0676.json |
| コンティニュー表示 | 1 | 1 | sc_e_0258_1.json |
| スカイボックススクロール：帝国へ | 1 | 1 | sc_e_0347_2.json |
| ティナが魔法を使用したか | 1 | 1 | sc_b_0036_battle.json |
| リネームカード | 1 | 1 | sc_rnc.json |
| 一定時間後メッセージ消去 | 1 | 1 | sc_e_0670.json |
| 現在マップのBGM再生 | 1 | 1 | sc_sht_corps_after.json |
| 謎の幻獣戦バトルUI初期化 | 1 | 1 | sc_e_0012.json |
| 謎の幻獣戦バトルUI表示 | 1 | 1 | sc_e_0012_b.json |

### Battle scripts (53 files)

22 of 40 kinds handled; 18 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| PlayBattleEffect | 143 | 13 | sc_b_0017.json, sc_b_0036.json, sc_b_0055.json |
| BattleSyncAction | 17 | 12 | sc_b_0036.json, sc_b_0065.json, sc_b_0067.json |
| GetEnemyMode | 14 | 11 | sc_b_0055.json, sc_b_0065.json, sc_b_0067.json |
| SyncBattleEffect | 41 | 11 | sc_b_0036.json, sc_b_0055.json, sc_b_0065.json |
| BattleForceExitOnSave | 23 | 9 | sc_b_0055.json, sc_b_0115.json, sc_b_0239.json |
| FadeOut | 8 | 8 | sc_b_0017.json, sc_b_0239.json, sc_b_0460_1.json |
| BattleEndEnabled | 19 | 7 | sc_b_0239.json, sc_b_0738.json, sc_b_2006.json |
| PlayBGM | 6 | 6 | sc_b_0055.json, sc_b_0065.json, sc_b_0460_1.json |
| BattleSleepEnemy | 5 | 5 | sc_b_0036.json, sc_b_0067.json, sc_b_0071.json |
| StopBGM | 5 | 5 | sc_b_0055.json, sc_b_0065.json, sc_b_0547.json |
| BattleAddEnemy | 25 | 3 | sc_b_2004.json, sc_b_2008.json, sc_b_2027.json |
| BattleAddFellow | 2 | 2 | sc_b_0017.json, sc_b_0460_2.json |
| ResetFlag | 2 | 2 | sc_b_0067.json, sc_b_0071.json |
| SetFlag | 2 | 2 | sc_b_0067.json, sc_b_0071.json |
| StopSE | 2 | 2 | sc_b_0055.json, sc_b_0460_1.json |
| LoadSE | 1 | 1 | sc_b_2022.json |
| StopEnvSe | 1 | 1 | sc_b_0460_1.json |
| SyncBGM | 1 | 1 | sc_b_2022.json |

### Battle scripts' SysCalls

20 of 146 kinds handled; 126 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 血塗られた盾 | 19 | 19 | sc_b_0239.json, sc_b_0709_1.json, sc_b_0939.json |
| WaitBattleEndEnemyDisappear | 13 | 13 | sc_b_0709_1.json, sc_b_0939.json, sc_b_0977.json |
| プレイヤーの状況で戦闘終了 | 10 | 10 | sc_b_0239.json, sc_b_0555_1.json, sc_b_0738.json |
| 状態異常解除：イベントバトル | 8 | 8 | sc_b_0036.json, sc_b_0055.json, sc_b_0065.json |
| バトルイベント向き変更：右 | 7 | 7 | sc_b_0055.json, sc_b_0115.json, sc_b_0239.json |
| ガウバトルモード設定 | 5 | 5 | sc_b_0239.json, sc_b_0738.json, sc_b_2006.json |
| 敵パーティをガウに | 5 | 5 | sc_b_0239.json, sc_b_0738.json, sc_b_2006.json |
| ガウ初回予約 | 4 | 4 | sc_b_0239.json, sc_b_2006.json, sc_b_2008.json |
| ガウ登場アニメ | 4 | 4 | sc_b_0239.json, sc_b_2006.json, sc_b_2008.json |
| 参戦待ち表示 | 4 | 4 | sc_b_0055.json, sc_b_0460_1.json, sc_b_0547.json |
| CheckTimerIsUsing | 3 | 3 | sc_b_2006.json, sc_b_2019.json, sc_b_timer.json |
| FinishBattleByTimeOut | 3 | 3 | sc_b_2006.json, sc_b_2019.json, sc_b_timer.json |
| sc_b_0036のバトル起動 | 3 | 3 | sc_b_0036.json, sc_b_0239.json, sc_b_none.json |
| イベントバトル後見た目を状態異常に | 3 | 3 | sc_b_0036.json, sc_b_0460_1.json, sc_b_0547.json |
| バトルイベント向き変更：左 | 3 | 3 | sc_b_0055.json, sc_b_0460_1.json, sc_b_0547.json |
| プレイヤーZ値変更：0065ティナ | 2 | 2 | sc_b_0065.json, sc_b_0460_1.json |
| ロックの変装チェック | 2 | 2 | sc_b_0067.json, sc_b_0071.json |
| ロック変装 | 6 | 2 | sc_b_0067.json, sc_b_0071.json |
| 全滅でタイマー停止 | 2 | 2 | sc_b_2019.json, sc_b_timer.json |
| 商人・兵士回復 | 2 | 2 | sc_b_0067.json, sc_b_0071.json |
| ATBゲージ取得(sc_b_0036) | 1 | 1 | sc_b_0036.json |
| ATBゲージ設定(sc_b_0036) | 1 | 1 | sc_b_0036.json |
| ATBリセット(ディッグアーマー) | 1 | 1 | sc_b_0086.json |
| LB:2戦目BGMリクエスト | 1 | 1 | sc_b_2022.json |
| LB:3戦目BGMリクエスト | 1 | 1 | sc_b_2022.json |
| LB:BGM変更 | 1 | 1 | sc_b_2022.json |
| LB:ケフカ降臨 | 1 | 1 | sc_b_2022.json |
| LB:バトル移行準備 | 1 | 1 | sc_b_2022.json |
| LB:バトル行動データ保存 | 1 | 1 | sc_b_2022.json |
| LB:バトル行動データ保存解除 | 2 | 1 | sc_b_2022.json |
| LB:バトル行動データ復元 | 3 | 1 | sc_b_2022.json |
| LB:プレイヤーパーティ変更 | 3 | 1 | sc_b_2022.json |
| LB:プレイヤー消去 | 3 | 1 | sc_b_2022.json |
| LB:プレイヤー表示 | 3 | 1 | sc_b_2022.json |
| LB:敵パーティラウンド2 | 1 | 1 | sc_b_2022.json |
| LB:敵パーティラウンド3 | 1 | 1 | sc_b_2022.json |
| LB:敵パーティラウンド4 | 1 | 1 | sc_b_2022.json |
| LB:死の宣告解除 | 3 | 1 | sc_b_2022.json |
| LB:画面揺れ停止 | 3 | 1 | sc_b_2022.json |
| LB:画面揺れ再生 | 3 | 1 | sc_b_2022.json |
| … 86 more | | | |

### Monster AI (430 files)

66 of 72 kinds handled; 6 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| SyncAI | 447 | 430 | sc_ai_000_guard.json, sc_ai_001_imperialsoldier.json, sc_ai_002_templar.json |
| IsUnitAddCondition | 3 | 3 | sc_ai_13a_merchant.json, sc_ai_175_cadet.json, sc_ai_175_cadetmain.json |
| MonsterActRemove | 6 | 3 | sc_ai_107_dadaluma.json, sc_ai_11f_curlax.json, sc_ai_121_moebius.json |
| IsReverseUnit | 2 | 2 | sc_ai_11f_curlax.json, sc_ai_121_moebius.json |
| ActForConditionTargetOnTurn | 1 | 1 | sc_ai_163_level80magic.json |
| IsUsedConditionTargetAct | 1 | 1 | sc_ai_127_fiend.json |

### Battle functions (function_group ids used by abilities and items)

8 of 36 kinds handled; 28 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 10 | 18 | 1 | ability/item |
| 13 | 14 | 1 | ability/item |
| 15 | 1 | 1 | ability/item |
| 16 | 8 | 1 | ability/item |
| 17 | 3 | 1 | ability/item |
| 18 | 3 | 1 | ability/item |
| 19 | 287 | 1 | ability/item |
| 20 | 60 | 1 | ability/item |
| 32 | 2 | 1 | ability/item |
| 33 | 22 | 1 | ability/item |
| 34 | 6 | 1 | ability/item |
| 38 | 15 | 1 | ability/item |
| 41 | 3 | 1 | ability/item |
| 43 | 3 | 1 | ability/item |
| 46 | 64 | 1 | ability/item |
| 50 | 2 | 1 | ability/item |
| 51 | 1 | 1 | ability/item |
| 54 | 1 | 1 | ability/item |
| 56 | 1 | 1 | ability/item |
| 59 | 1 | 1 | ability/item |
| 63 | 2 | 1 | ability/item |
| 64 | 1 | 1 | ability/item |
| 66 | 1 | 1 | ability/item |
| 69 | 9 | 1 | ability/item |
| 70 | 3 | 1 | ability/item |
| 71 | 56 | 1 | ability/item |
| 77 | 5 | 1 | ability/item |
| 78 | 1 | 1 | ability/item |

## Summary

- FF1: scene 0 (+11 SysCalls), battle scripts 1 (+3 SysCalls), AI 1, functions 3 not handled
- FF2: scene 0 (+37 SysCalls), battle scripts 4 (+15 SysCalls), AI 1, functions 9 not handled
- FF3: scene 1 (+28 SysCalls), battle scripts 1 (+4 SysCalls), AI 1, functions 18 not handled
- FF4: scene 3 (+69 SysCalls), battle scripts 8 (+5 SysCalls), AI 8, functions 28 not handled
- FF5: scene 1 (+11 SysCalls), battle scripts 18 (+35 SysCalls), AI 8, functions 26 not handled
- FF6: scene 4 (+23 SysCalls), battle scripts 18 (+126 SysCalls), AI 6, functions 28 not handled
