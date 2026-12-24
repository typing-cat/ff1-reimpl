#!/bin/sh
# Builds the animation logger once and puts it in the BepInEx/plugins folder of
# every FINAL FANTASY Pixel Remaster game it finds (all six run the same Unity
# and BepInEx, so one build serves them all).  It also points the screenshots
# (F6, F7) at the rebuild's reference/screenshots/<ff1..ff6>/ folder.
#
# Usage: app/tools/anim-logger/install.sh                 every game in Steam's usual folder
#        app/tools/anim-logger/install.sh "/path/to/FINAL FANTASY IV PR" ...   only these
# Set SHOTS=/some/folder to send screenshots elsewhere.
set -e
here="$(cd "$(dirname "$0")" && pwd)"
common="$HOME/.steam/root/steamapps/common"
shots="${SHOTS:-$(cd "$here/../../.." && pwd)/reference/screenshots}"

if [ $# -eq 0 ]; then
  for n in "" " II" " III" " IV" " V" " VI"; do
    [ -d "$common/FINAL FANTASY$n PR" ] && set -- "$@" "$common/FINAL FANTASY$n PR"
  done
fi
[ $# -gt 0 ] || { echo "No FINAL FANTASY Pixel Remaster games found in $common." >&2; echo "Name the game folders: $0 \"/path/to/FINAL FANTASY PR\" ..." >&2; exit 1; }
command -v dotnet >/dev/null || { echo "The .NET SDK (dotnet) is needed to build the logger." >&2; exit 1; }

# Build against the first game whose BepInEx has made its interop folder.
ref=""
for g in "$@"; do
  [ -d "$g/BepInEx/interop" ] && { ref="$g"; break; }
done
if [ -z "$ref" ]; then
  echo "BepInEx hasn't finished its first start in any of these games (no BepInEx/interop folder)." >&2
  echo "Start one game once with BepInEx, wait for the title screen, close it, then run this again." >&2
  exit 1
fi
out="$here/build"
rm -rf "$out"
dotnet build "$here/AnimLogger.csproj" -c Release -nologo -v q -p:GameDir="$ref" -o "$out"

# Sets one value in a BepInEx .cfg file, inside its [section]; adds what is missing.
set_cfg() { # file section key value
  f="$1"; [ -f "$f" ] || : > "$f"
  awk -v sec="[$2]" -v key="$3" -v val="$4" '
    BEGIN { done = 0; in_sec = 0 }
    /^\[/ { if (in_sec && !done) { print key " = " val; print ""; done = 1 } in_sec = ($0 == sec) }
    in_sec && $0 ~ "^" key " *=" { if (!done) print key " = " val; done = 1; next }
    { print }
    END { if (!done) { if (!in_sec) { print ""; print sec } print key " = " val } }
  ' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
}

# Under Proton the game sees this computer's folders on drive Z:.
win_shots="Z:$shots"
echo
for g in "$@"; do
  if [ ! -d "$g/BepInEx/core" ]; then
    echo "Skipped (BepInEx isn't installed): $g"
    continue
  fi
  dest="$g/BepInEx/plugins/AnimLogger"
  mkdir -p "$dest" "$g/BepInEx/config"
  cp "$out/AnimLogger.dll" "$dest/"
  set_cfg "$g/BepInEx/config/craftanything.animlogger.cfg" Screenshots Folder "$win_shots"
  note=""
  [ -d "$g/BepInEx/interop" ] || note="  (BepInEx will finish its first start the next time this game runs)"
  echo "Installed: $dest/AnimLogger.dll$note"
done
echo
echo "In any of the games: F9 starts/stops recording, F10 drops a marker, F11 writes a full snapshot,"
echo "F6 takes a screenshot, F7 starts/stops a burst of screenshots (one every frame)."
echo "Logs go to <game>/BepInEx/anim-logs/; screenshots to $shots/<ff1..ff6>/"
