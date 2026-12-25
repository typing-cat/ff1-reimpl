# FFV's scene scripts

The language is the one all six remasters share: a JSON list of `Mnemonics`, each with `iValues`, `rValues` and `sValues` operands (`docs/ff6/SCRIPTS.md` describes it).

- FFV uses 102 command kinds in 207 067 commands over 2614 scripts.
- Its 642 SysCalls use 53 names.
- Ours knows every command and every SysCall name (SCRIPT-CATALOGUE.md, made by `tools/docs/survey.py ff5`).

## FFV's own commands

| Command | Operands | Ours |
|---|---|---|
| PitchBGM | speed, seconds | the tune plays at that speed (1.4 as the Ronka ruins fall, 1 again); samples are skipped, so the pitch rises too |
| PitchEnvSe | pitch | the place's sound at that pitch (0.5) |
| ExecDamageFloor | kind, x, y | the pyramid's trap floor: whoever stands there takes `tile_damage` row 1's harm (estimated reading) |

## FFV's own SysCalls

| SysCall (uses) | What it is | Ours |
|---|---|---|
| ジョブ開放：<job> (21) | A crystal hands out a job | opens it in the Jobs menu |
| 特殊セピア設定 / 解除 / (黒カラーフェードにかけない) (100/98/32) | Memories in sepia | the sepia filter on/off |
| BGMテンポアップ設定 / 解除 (31/12) | The escape countdowns' faster tune | speed 1.4 / 1 |
| トゥールの村：武器屋/防具屋, カルナック：武器屋/防具屋, 大海溝：武器屋/防具屋 | Shops opened by a person | the product groups no counter uses, matched by goods: Tule 1/16, Karnak's cut-price 4/19 (one at a time, `purchase_limit`), Great Trench 14/28 |
| エクスデス城ルーレット | Exdeath's castle's random doors | MapLocalVariable = 0-15 at random |
| コルナゴを捕まえてるか / コルナゴ消費 | Holding a caught Cornago, traded for the jar | from the Beastmaster's caught monster (97) |
| パーティ保存 / 復元 | The ending keeps and restores the party | kept and restored |
| 操作キャラ変更:<name> (3) | The leader changes | that member goes first |
| エンディングスクリプト分岐 | The ending's scene by who still stands | sc_e_0162_14, or b-o_14 by who fell (lines 33-36: Bartz, Lenna, Faris, Krile) |
| UIを非表示にする | Hide the map UI | hidden |
| チュートリアル：* (11) | The remaster's help pages | left out (no pages of their own in the data) |
| 長老の木近景 / 影非表示, エンディングオフセット変更/戻す１/２, 空中要塞爆発：*, ジャコール/ピラミッド ギミック設定/解除, 物知り爺さん表示, エピローグメッセージ | Close-ups, camera offsets, explosion loops, puzzle layers and pictures drawn by code | left out: nothing to show without the original's code; the scripts around them carry on |
| ギルガメ抽選 | Picks where the next gil pile appears in the doubling room | the piles stay where the map puts them (estimated) |

The SysCalls FFV shares with the others (party joins and leaves, vehicles, the staff roll, name entry, inns, churches …) work as for those games.
