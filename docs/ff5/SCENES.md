# FFV's story scenes

- **The opening.** Bartz rides Boko (`乗り物に乗る：チョコボ`) and the meteorite falls. On the world map he gets off and on again (`乗り物から降りる`).
- **Joining and leaving.** `パーティ加入：<name>` / `離脱` bring Lenna, Galuf, Faris and later Krile in and out. Krile takes over Galuf's jobs, ABP and abilities.
- **Crystals.** `ジョブ開放：<job>` hands out jobs, crystal by crystal (21 calls). The PR shows a tutorial page the first time (`チュートリアル：ジョブ`); ours skips it.
- **Memories.** The flashbacks are in sepia (`特殊セピア設定/解除`).
- **Countdowns.** The Karnak castle escape and the Ronka ruins fall run a timer (`SetTimer`) and speed up the tune (`BGMテンポアップ設定`, `PitchBGM 1.4`). The timer keeps running and showing in fights. If it runs out, its script plays.
- **Exdeath's castle.** The roulette sends the party through one of 16 doors' worth of places (`エクスデス城ルーレット`).
- **The ending.**
  - The party is kept (`パーティ保存`), the staff roll plays (`スタッフロール*`, shared with FFVI), and the party is brought back (`パーティ復元`).
  - After Neo Exdeath, the escape scene depends on who still stands: 15 versions, sc_e_0162_14 and b-o_14 (`エンディングスクリプト分岐`).
  - The epilogue's pictures and camera offsets are drawn by code and are left out.
