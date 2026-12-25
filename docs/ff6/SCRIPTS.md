# Scene scripts

## The language

Each map variant folder holds:
- its scripts (`sc_e_NNNN[_k].json` for story events, `sc_map_<map>.json` run on entry);
- event objects (`ev_e_*.json`) and entity sets (`entity_default.json`, …);
- walking routes (`route_instruction_N.json`).

A script is a list of `Mnemonics`. Each has 8 integers, 8 reals and 8 strings. `Segments` name entry points:
- `Main`;
- one per puppet (`Puppet_0000` …), run side by side by `ExecPuppet`;
- labels that `Jump`/`Branch` go to.

Puppets are the people on the map. `SetPuppet who, entity, segment` gives a puppet its part, and `ExecPuppet` runs every part together until all are done.

`ScriptLocalVariable` and `ScenarioVariable` hold numbers. `Branch` compares them. `Select` puts the answer to a message choice into `MessageSelection`.

`BranchByOriginalAudioType` picks the timing for the arranged or the original soundtrack. The original then waits on the music (`WaitBgmTiming <seconds into the tune>`), so FFVI's opera and ending are cut to the music.

## Counts (from `tools/docs/survey.py`)

- 2832 scripts, 174 116 commands of 120 kinds. Ours knows 173 834 of them (99.8 %).
- 1500 SysCalls of 149 names. Ours knows about 714 of the uses.

[SCRIPT-CATALOGUE.md](SCRIPT-CATALOGUE.md) lists every name.

## Commands ours still doesn't do

| Command | Uses | What it is (from its operands and where it's used) |
|---|---:|---|
| ChangePartySlot | 105 | Moves someone between the parties of a multi-party scene (Narshe defence, Kefka's Tower, the opera) |
| OrganizePartySlot | 95 | Lines the parties up again after that |
| ChangeMapRenderArea | 41 | Limits the drawn part of a map (a room cut out of a bigger map) |
| SwitchVehicleActive | 12 | Shows or hides a parked vehicle (the airship, the Falcon) |
| ChangeGpsData | 11 | Moves a place's mark on the world map (Figaro Castle under the sand) |
| ChangeScriptAtOnTrigger | 8 | Swaps the script an object runs when touched |
| OnTheVehicle | 6 | Puts the party on a vehicle without the boarding scene |
| SetAnimOnlyJockey / ResetAnimOnlyJockey | 2 + 2 | Animates only the rider on a chocobo |

## Commands added or finished in this pass

| Command | What ours does now |
|---|---|
| AssignMoveRoute (213) | Loads `route_instruction_<i1>.json` and turns it into puppet steps: 1/7 walk to a cell (at its speed), 2 wait, 3 play a pose `loop_cnt` times, 4 hold a pose frame, 8 play a sound. Other step kinds are skipped. `i2` 1 makes it go round. Narshe's townsfolk now walk their beats. |
| WaitBgmTiming (89) | Waits until the tune has played `r0` seconds. It counts what the sound card has played, or uses the time since the tune began when there is no sound device. It used to be skipped, which cut the opera and the ending loose from their music. |
| PauseEnvSe (6) | `i1` 1 holds the place's own sound, 0 lets it go on |
| BackdropColor (4) | Sets the colour round the map (r, g, b) |
| AddAirshipUpDownMoveTask / AddAirShipFlightAltitudeChangeTask (27 + 92) | Take their time in the queued flight, as AddAirShipMoveTask does. The height itself is not shown. |
| ReadyBGM / LoadSE (2 + 2) | Nothing to do: music and sounds are read when played |
| ScreenEffect (18) | `[1, 0]` sepia on, `[1, 1]` off (Locke's memory of Rachel). Before, the off form left the screen sepia. Kind 3 (flashes) is still not done. |
| SetTimer (27) | `i0` 1 is a countdown that isn't shown. The countdown now carries on from map to map, as the escapes need. |

## SysCalls

The handled ones that matter for FFVI:

| SysCall | Ours |
|---|---|
| 名前入力：<name> (name entry, 14) | The naming screen with the default name and the game's name list; Back keeps the default |
| メンバー加入 / メンバー離脱 (join 84, leave 37) | Joins or leaves. FFVI's party is now four at most; anyone else who joins waits in reserve. Those who leave are marked as gone. |
| パーティ編成：… (form a party, 52) | **New:** the "Please form one party." screen. Pick up to four of everyone who hasn't gone. Two- and three-party forming (Narshe defence, Kefka's Tower, the final battle) is done as one party for now. |
| ショップを開く:<place> (open shop, 52) | **New:** Figaro Castle (three story stages, with and without Edgar leading), South Figaro and Mobliz after the fall, the Phantom Train and the lone peddler. Each is tied to its product group (see MAPS.md). |
| 戦闘結果取得 (battle result, 22) | Local 0 = 1 won, 2 lost, 3 fled. A lost battle with a follow-up script that reads this goes on instead of ending the game. |
| 全滅してたら蘇生 / 戦闘不能キャラを全て蘇生 | Revives fallen heroes at 1 HP (when all are down, or always) |
| タイマー一時停止 / 解除 (pause 43, resume 217) | **New:** the countdown holds still and goes on again |
| モノクロフィルターかける / はずす | **New:** a grey filter over the field |
| 乗り物に乗る / 乗り物から降りる | The Magitek armor (and FFV's chocobo) |
| スカイボックススクロール：OP | The march on Narshe with the staff roll |

Not done yet (uses in brackets):
- パペット入れ替え [120]: who leads on the field when parties change.
- RTS [54]: the multi-party battle at Narshe.
- レイヤースクロール [35], 全レイヤーのスクロールリセット [17]: layer scrolling.
- カメラターゲット変更 [34]: the camera follows someone else.
- 背景変更 [26], 近景１ [17], 瓦礫の塔頂上背景変更/近景変更 [18]: backgrounds and foreground layers.
- 時間切れでスクリプト変更 [23]: switch to the timeout script.
- セピア中めまい [42]: the dizzy swirl during sepia.
- UI非表示 [17]: hide the UI.
- 光の道ポリライン [32]: the path of light.
- ED名前 [68] and the staff roll [21]: the ending's names.
- 状態異常エフェクト [12]: condition effects on the field.
- 飛空艇目的地移動 [10], 蛇の道移動 [10] (the Serpent Trench), トロッコ移動 [14] (the mine cart).
- 顔グラ表示 [24]: faces in messages.
- シャドウタイマー / シドタイマー [9]: Shadow's wait on the Floating Continent, and Cid's days.
- Smaller ones.

## Routes

`route_instruction_N.json`: `{instructions: [{type, x, y, speed_id, anim_key, loop_cnt, frame, se_id, ...}]}`.

| Type | Meaning |
|---|---|
| 1 | Walk to cell |
| 2 | Wait |
| 3 | Pose, looped |
| 4 | Pose frame |
| 5, 6 | Turn (not done) |
| 7 | Jump to cell |
| 8 | Sound |
| 9, 10 | Flags (not done) |

## Monster AI scripts

See [BATTLE.md](BATTLE.md#monster-ai).
