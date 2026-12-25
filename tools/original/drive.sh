#!/bin/sh
# Plays an original FINAL FANTASY Pixel Remaster game by itself, for self-tests:
# starts it through Steam, sends it commands (see the top of Driver.cs), prints
# what it answers, and closes it.  Screenshots and animation logs come from the
# logger in the same plugin.
#
#   drive.sh start GAME              start the game, wait until the plugin answers
#   drive.sh send GAME 'CMD; CMD'    send commands (or: send GAME -f FILE), wait until done
#   drive.sh stop GAME               close the game
#   drive.sh run GAME FILE           start, send the file's commands, close
#
# GAME is 1..6 (or ff1..ff6).  While the plugin drives, the game never saves;
# the save folder is also copied to ~/.cache/pr-driver/saves/ before each start.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
common="$HOME/.steam/root/steamapps/common"
compat="$HOME/.steam/root/steamapps/compatdata"

game() {
  n="${1#ff}"
  case "$n" in
    1) roman="" ;; 2) roman=" II" ;; 3) roman=" III" ;; 4) roman=" IV" ;; 5) roman=" V" ;; 6) roman=" VI" ;;
    *) echo "GAME must be 1..6" >&2; exit 1 ;;
  esac
  appid=$((1173760 + 10 * n))
  dir="$common/FINAL FANTASY$roman PR"
  exe="FINAL FANTASY$roman.ex[e]"
  drv="$dir/BepInEx/driver"
  saves="$compat/$appid/pfx/drive_c/users/steamuser/Documents/My Games/FINAL FANTASY$roman PR"
  [ -d "$dir" ] || { echo "Not installed: $dir" >&2; exit 1; }
  [ -f "$dir/BepInEx/plugins/AnimLogger/AnimLogger.dll" ] || { echo "The logger isn't installed in $dir: run install.sh first" >&2; exit 1; }
}

running() { pgrep -f "$exe" >/dev/null 2>&1; }

start() {
  if running; then
    grep -q "^waiting\|^idle\|^busy" "$drv/state.txt" 2>/dev/null && { echo "Already running."; return 0; }
  fi
  if [ -d "$saves" ]; then
    b="$HOME/.cache/pr-driver/saves/ff$n-$(date +%Y%m%d-%H%M%S)"
    mkdir -p "$b" && cp -a "$saves/." "$b/"
    # keep the last ten copies per game
    ls -1d "$HOME/.cache/pr-driver/saves/ff$n-"* 2>/dev/null | head -n -10 | xargs -r rm -rf
  fi
  mkdir -p "$drv"
  rm -f "$drv/state.txt" "$drv/in.txt"
  : > "$drv/out.txt"
  steam "steam://rungameid/$appid" >/dev/null 2>&1 &
  # A first start with BepInEx builds its interop folder: that takes minutes.
  i=0
  until [ -f "$drv/state.txt" ]; do
    i=$((i + 1)); [ $i -gt 900 ] && { echo "The game didn't start (or the plugin didn't load) in 15 minutes." >&2; exit 1; }
    sleep 1
  done
  echo "Started ($(cat "$drv/state.txt"))"
}

send() {
  tag="END-$$-$(date +%s)"
  lines=$(wc -l < "$drv/out.txt" 2>/dev/null || echo 0)
  { cat; echo "echo $tag"; } > "$drv/in.tmp"
  mv "$drv/in.tmp" "$drv/in.txt"
  i=0
  until grep -q "$tag" "$drv/out.txt" 2>/dev/null; do
    running || { echo "The game closed." >&2; tail -n +$((lines + 1)) "$drv/out.txt"; return 1; }
    i=$((i + 1)); [ $i -gt $((${LIMIT:-600} * 4)) ] && { echo "Not done after ${LIMIT:-600} s: $(cat "$drv/state.txt")" >&2; return 1; }
    sleep 0.25
  done
  tail -n +$((lines + 1)) "$drv/out.txt" | grep -v "$tag"
}

stop() {
  running || return 0
  echo quit > "$drv/in.txt"
  i=0
  while running; do
    i=$((i + 1)); [ $i -gt 20 ] && { pkill -f "$exe" || true; sleep 2; break; }
    sleep 1
  done
  echo "Closed."
}

cmd="${1:-}"; [ $# -ge 2 ] || { sed -n '2,13p' "$0"; exit 1; }
game "$2"
case "$cmd" in
  start) start ;;
  send)
    if [ "${3:-}" = "-f" ]; then send < "$4"; else printf '%s\n' "${3:-}" | tr ';' '\n' | send; fi ;;
  stop) stop ;;
  run) start; send < "$3" || true; stop ;;
  *) sed -n '2,13p' "$0"; exit 1 ;;
esac
