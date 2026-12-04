# 0008: Linux only, for now

**Status:** accepted

## Decision

Pocillator builds on Linux and nowhere else, and there only on Intel, AMD and ARM processors (32 and 64 bits).
On any other system or processor, the build stops with a message that says so. Other systems are left for a
later version.

## Why

- We've only run and tested it on Linux. If the library built somewhere else, people would assume it works
  there. (As for processors, we've only run it on 64-bit Intel and AMD. ARM is let through untested.)
- Reading a folder asks `/proc`, a special folder where Linux tells us where an open file really is (see
  0002). The tests and the measures read `/proc` too.
- `docs/future.md` lists what we know stands in the way on other systems.
- Reading a folder opens each file without waiting (see 0002), using a flag that Rust's standard library has no
  name for. Its number, 0o4000, is the one the Linux kernel uses for these processors
  (`include/uapi/asm-generic/fcntl.h`; neither ARM's files nor Intel's change it). MIPS, SPARC, Alpha and
  PA-RISC use a different number, and the library isn't for them.

## What it costs

A program for Mac or Windows can't use it yet, and neither can a program for another processor.
