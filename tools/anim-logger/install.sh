#!/bin/sh
# Builds the animation logger against your BepInEx install and puts it in the game's
# BepInEx/plugins folder.
# Usage: app/tools/anim-logger/install.sh ["/path/to/FINAL FANTASY PR"]
set -e
here="$(cd "$(dirname "$0")" && pwd)"
game="${1:-$HOME/.steam/root/steamapps/common/FINAL FANTASY PR}"

[ -d "$game" ] || { echo "Can't find the game at: $game" >&2; echo "Run it as: $0 \"/path/to/FINAL FANTASY PR\"" >&2; exit 1; }
[ -d "$game/BepInEx/core" ] || { echo "BepInEx isn't installed in $game (no BepInEx/core folder)." >&2; exit 1; }
if [ ! -d "$game/BepInEx/interop" ]; then
  echo "BepInEx hasn't finished its first start yet (no BepInEx/interop folder)." >&2
  echo "Start the game once with BepInEx, wait for the title screen, close it, then run this again." >&2
  exit 1
fi
command -v dotnet >/dev/null || { echo "The .NET SDK (dotnet) is needed to build the logger." >&2; exit 1; }

out="$here/build"
rm -rf "$out"
dotnet build "$here/AnimLogger.csproj" -c Release -nologo -v q -p:GameDir="$game" -o "$out"

dest="$game/BepInEx/plugins/AnimLogger"
mkdir -p "$dest"
cp "$out/AnimLogger.dll" "$dest/"
echo
echo "Installed: $dest/AnimLogger.dll"
echo "In the game: F9 starts/stops recording, F10 drops a marker, F11 writes a full snapshot."
echo "Logs go to: $game/BepInEx/anim-logs/"
