#!/usr/bin/env python3
"""The linker for cross builds, called by cargo through tools/cross/build.sh:
zig's C compiler, with the few arguments changed that it doesn't take."""
import os
import sys

ZIG, target = os.environ["ZIG"], os.environ["ZTARGET"]
drop = {"-lmsvcrt", "-lgcc_s", "-lgcc", "-l:libpthread.a", "-lpthread"} if "windows" in target else set()
unwind = {"-lgcc_s", "-lgcc_eh"}
args = []
for x in sys.argv[1:]:
    if x.startswith("--target=") or x in drop or x.endswith(("rsbegin.o", "rsend.o")):
        continue
    args.append("-lunwind" if x in unwind else x)
os.execv(ZIG, [ZIG, "cc", "-target", target, *args])
