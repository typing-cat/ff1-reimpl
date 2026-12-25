#!/bin/sh
# Builds the programs of a release; the ARM and Windows ones with zig as linker.
#   tools/cross/build.sh linux      target/x86_64-unknown-linux-gnu/release/ff1
#   tools/cross/build.sh arm        target/aarch64-unknown-linux-gnu/release/ff1  (glibc 2.17 or newer)
#   tools/cross/build.sh windows    target/x86_64-pc-windows-gnu/release/ff1.exe
# The first time it fetches zig into ~/.cache/ff1-cross (python's ziglang package).
# Needs `rustup target add` for the target. SDL2 is loaded when the game
# starts, so there is nothing else to link.
set -e
# keep the builder's home folder out of the program's panic messages
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
here=$(cd "$(dirname "$0")" && pwd)
if [ "$1" = linux ]; then cd "$here/../.."; exec cargo build --release --target x86_64-unknown-linux-gnu; fi
env=$HOME/.cache/ff1-cross
[ -x "$env/bin/python3" ] || python3 -m venv "$env"
zig() { "$env/bin/python3" -c 'import ziglang, os; print(os.path.join(os.path.dirname(ziglang.__file__), "zig"))' 2>/dev/null; }
ZIG=$(zig) || { "$env/bin/pip" install -q ziglang; ZIG=$(zig); }
export ZIG
cd "$here/../.."
case "$1" in
  arm) export ZTARGET=aarch64-linux-gnu.2.17 CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="$here/zcc.py"
       cargo build --release --target aarch64-unknown-linux-gnu ;;
  windows) export ZTARGET=x86_64-windows-gnu CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$here/zcc.py"
       cargo build --release --target x86_64-pc-windows-gnu ;;
  *) sed -n '2,9p' "$0"; exit 2 ;;
esac
