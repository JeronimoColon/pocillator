# 0009: The oldest Rust is the oldest that runs the tests

**Status:** accepted

## Decision

`Cargo.toml` promises Rust 1.88: that's the oldest version of Rust we support. `./check` runs every test with
that version, and runs its other checks with the newer one named in `rust-toolchain.toml`.

## Why

- A promise that isn't tested is only a guess. The tests need proptest (see 0007), and proptest 1.12 needs
  Rust 1.88.
- Promising only the newest compiler shut out everyone who was a few weeks behind, for no good reason: the
  library doesn't need anything newer.
- Some rules of the linter and of Cargo itself need the newer compiler (the one against a dependency nobody
  uses, and the one that makes a new version wait 14 days), so we keep the two compilers apart.

## What it costs

- The library by itself would build with Rust 1.85, the first version that knows the 2024 edition, if we wrote
  one line the older way. We leave out those three versions (1.85 to 1.87), because the tests can't run on
  them.
- Anyone who works on the library needs two compilers.
