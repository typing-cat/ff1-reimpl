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
| ExecBattleAI | 2 | 2 | sc_b_0044.json, sc_b_none.json |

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

10 of 12 kinds handled; 2 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 15 | 1 | 1 | ability/item |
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

16 of 19 kinds handled; 3 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ExecBattleAI | 3 | 3 | sc_b_0089.json, sc_b_01_1.json, sc_b_none.json |
| BattleInteractive | 1 | 1 | sc_b_01_1.json |
| PauseBGM | 1 | 1 | sc_b_46_1.json |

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

15 of 18 kinds handled; 3 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 15 | 1 | 1 | ability/item |
| 18 | 1 | 1 | ability/item |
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

12 of 14 kinds handled; 2 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ExecBattleAI | 3 | 3 | sc_b_0001.json, sc_b_0101.json, sc_b_none.json |
| BattleInteractive | 2 | 1 | sc_b_0001.json |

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

17 of 26 kinds handled; 9 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 15 | 1 | 1 | ability/item |
| 18 | 1 | 1 | ability/item |
| 36 | 1 | 1 | ability/item |
| 41 | 1 | 1 | ability/item |
| 44 | 1 | 1 | ability/item |
| 50 | 2 | 1 | ability/item |
| 51 | 1 | 1 | ability/item |
| 55 | 1 | 1 | ability/item |
| 301 | 2 | 1 | ability/item |

## FFIV

### Scene scripts (1267 files)

84 of 86 kinds handled; 2 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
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

24 of 28 kinds handled; 4 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ExecBattleAI | 14 | 14 | sc_b_0001_3.json, sc_b_0001_4.json, sc_b_0016.json |
| BattleInteractive | 14 | 12 | sc_b_0001_3.json, sc_b_0001_4.json, sc_b_0016.json |
| ATBGaugeMax | 23 | 8 | sc_b_0001_3.json, sc_b_0001_4.json, sc_b_0016.json |
| BattleSleepEnemy | 2 | 2 | sc_b_0020.json, sc_b_0074_4.json |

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

28 of 35 kinds handled; 7 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| SyncAI | 262 | 257 | sc_ai_001_dummy.json, sc_ai_001_goblin.json, sc_ai_002_basilisk.json |
| CounterActAttributeAndForAiTypeId | 43 | 22 | sc_ai_033_li'lmurderer.json, sc_ai_035_spirit.json, sc_ai_047_soul.json |
| SpeackerSideRight | 9 | 9 | sc_ai_172_darkelf.json, sc_ai_177_golbez.json, sc_ai_186_kingofeblan.json |
| ForceExit | 4 | 4 | sc_ai_172_darkelf.json, sc_ai_203_dragoon.json, sc_ai_205_monk.json |
| IsAttackType | 4 | 4 | sc_ai_163_octomammoth.json, sc_ai_181_golbez.json, sc_ai_197_sahagin.json |
| IsNotModeSelecting | 1 | 1 | sc_ai_181_golbez.json |
| SetModeByDataStorage | 1 | 1 | sc_ai_181_golbez.json |

### Battle functions (function_group ids used by abilities and items)

20 of 37 kinds handled; 17 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 15 | 1 | 1 | ability/item |
| 18 | 3 | 1 | ability/item |
| 26 | 6 | 1 | ability/item |
| 29 | 2 | 1 | ability/item |
| 35 | 1 | 1 | ability/item |
| 36 | 7 | 1 | ability/item |
| 37 | 11 | 1 | ability/item |
| 40 | 1 | 1 | ability/item |
| 41 | 4 | 1 | ability/item |
| 42 | 3 | 1 | ability/item |
| 44 | 2 | 1 | ability/item |
| 45 | 78 | 1 | ability/item |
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

31 of 40 kinds handled; 9 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ExecBattleAI | 39 | 39 | sc_b_0001_3.json, sc_b_0001_4.json, sc_b_0016.json |
| BattleInteractive | 24 | 20 | sc_b_0001_3.json, sc_b_0001_4.json, sc_b_0016.json |
| ATBGaugeMax | 13 | 5 | sc_b_0016.json, sc_b_0020.json, sc_b_0042.json |
| FinishTimer | 4 | 4 | sc_b_0285.json, sc_b_30531_01.json, sc_b_timer.json |
| PitchBGM | 3 | 3 | sc_b_0285.json, sc_b_timer.json, sc_b_timer_01.json |
| ReadyBGM | 3 | 3 | sc_b_0285.json, sc_b_timer.json, sc_b_timer_01.json |
| BattleSleepEnemy | 1 | 1 | sc_b_0074_4.json |
| BattleStagingAct | 1 | 1 | sc_b_30601.json |
| LoadBGM | 1 | 1 | sc_b_30601.json |

### Battle scripts' SysCalls

5 of 38 kinds handled; 33 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ビブロス処理 | 10 | 10 | sc_b_0220_1.json, sc_b_0220_10.json, sc_b_0220_2.json |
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

14 of 31 kinds handled; 17 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 15 | 1 | 1 | ability/item |
| 18 | 3 | 1 | ability/item |
| 26 | 5 | 1 | ability/item |
| 29 | 4 | 1 | ability/item |
| 35 | 4 | 1 | ability/item |
| 37 | 23 | 1 | ability/item |
| 41 | 3 | 1 | ability/item |
| 45 | 67 | 1 | ability/item |
| 50 | 4 | 1 | ability/item |
| 51 | 2 | 1 | ability/item |
| 53 | 3 | 1 | ability/item |
| 55 | 1 | 1 | ability/item |
| 58 | 1 | 1 | ability/item |
| 59 | 1 | 1 | ability/item |
| 72 | 4 | 1 | ability/item |
| 73 | 32 | 1 | ability/item |
| 74 | 1 | 1 | ability/item |

## FFVI

### Scene scripts (3852 files)

119 of 120 kinds handled; 1 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| BattleInteractive | 4 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |

### Scene scripts' SysCalls

395 of 406 kinds handled; 11 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| PauseEscapeManipulate | 2 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| ResumeEscapeManipulate | 2 | 2 | sc_b_0036_event.json, sc_b_0036_event_back.json |
| AndYou表示 | 1 | 1 | sc_e_1030_0.json |
| GPSの対象をブラックジャック号に | 1 | 1 | sc_e_bjinboard_1.json |
| RTS：マップスクリプト実行 | 1 | 1 | sc_sht_corps_after.json |
| sc_b_0036のイベント起動 | 1 | 1 | sc_b_0036_battle.json |
| アドバタイズデモからタイトル遷移 | 1 | 1 | sc_e_0001_4.json |
| コンティニュー表示 | 1 | 1 | sc_e_0258_1.json |
| 現在マップのBGM再生 | 1 | 1 | sc_sht_corps_after.json |
| 謎の幻獣戦バトルUI初期化 | 1 | 1 | sc_e_0012.json |
| 謎の幻獣戦バトルUI表示 | 1 | 1 | sc_e_0012_b.json |

### Battle scripts (53 files)

36 of 40 kinds handled; 4 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| ExecBattleAI | 53 | 52 | sc_b_0011.json, sc_b_0017.json, sc_b_0036.json |
| BattleInteractive | 95 | 44 | sc_b_0011.json, sc_b_0017.json, sc_b_0036.json |
| BattleSleepEnemy | 5 | 5 | sc_b_0036.json, sc_b_0067.json, sc_b_0071.json |
| LoadSE | 1 | 1 | sc_b_2022.json |

### Battle scripts' SysCalls

144 of 146 kinds handled; 2 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| PauseEscapeManipulate | 19 | 15 | sc_b_0011.json, sc_b_0017.json, sc_b_0036.json |
| ResumeEscapeManipulate | 11 | 10 | sc_b_0011.json, sc_b_0036.json, sc_b_0055.json |

### Monster AI (430 files)

70 of 72 kinds handled; 2 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| SyncAI | 447 | 430 | sc_ai_000_guard.json, sc_ai_001_imperialsoldier.json, sc_ai_002_templar.json |
| ActForConditionTargetOnTurn | 1 | 1 | sc_ai_163_level80magic.json |

### Battle functions (function_group ids used by abilities and items)

29 of 36 kinds handled; 7 not named in the code.

| not handled | uses | files | e.g. |
|---|---|---|---|
| 15 | 1 | 1 | ability/item |
| 18 | 3 | 1 | ability/item |
| 41 | 3 | 1 | ability/item |
| 50 | 2 | 1 | ability/item |
| 51 | 1 | 1 | ability/item |
| 59 | 1 | 1 | ability/item |
| 78 | 1 | 1 | ability/item |

## Summary

- FF1: scene 0 (+11 SysCalls), battle scripts 1 (+3 SysCalls), AI 1, functions 2 not handled
- FF2: scene 0 (+37 SysCalls), battle scripts 3 (+15 SysCalls), AI 1, functions 3 not handled
- FF3: scene 1 (+28 SysCalls), battle scripts 2 (+4 SysCalls), AI 1, functions 9 not handled
- FF4: scene 2 (+69 SysCalls), battle scripts 4 (+5 SysCalls), AI 7, functions 17 not handled
- FF5: scene 1 (+11 SysCalls), battle scripts 9 (+33 SysCalls), AI 8, functions 17 not handled
- FF6: scene 1 (+11 SysCalls), battle scripts 4 (+2 SysCalls), AI 2, functions 7 not handled
