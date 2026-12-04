# Measures

This page explains what we measure Pocillator by, and how. Some of the numbers have limits, which you'll find
[below](#limits).

## In `./check`, on every change

| What | How | Where |
|---|---|---|
| Reliability | We send 3,000 random requests, some correct and some broken, cut into random pieces. Each one has to get the right response, and nothing may panic | `tests/reliability/` |
| A panic | We make one connection panic on purpose. Only that connection may end, and everything else carries on | `tests/panic_in_a_connection.rs` |
| Under attack | Clients that never say anything, clients that are very slow, clients that never stop sending, and 200 more clients than the server will take at once. The number of connections, open files and memory in use all have to stay small. An honest client has to wait its turn, but must get its answer once the attack is over | `tests/attack.rs` |
| Leaks | 12,000 connections of six different kinds. Afterward, every connection and file must be closed, and the program may use at most 256 KiB more memory than before | `tests/leaks.rs` |
| Set-up memory | While a server is being set up, a 64 MiB file must be in memory once, never twice. A long header must be kept once too, not once for each of 10,000 files | `tests/set_up_memory.rs` |
| Secrecy | The base path must never show up in an error, or in anything the settings or the server show about themselves. Lints (automatic checks on the code) stop the library from printing anything at all | `tests/server/secrecy.rs`, `tests/server/base_path.rs`, `tests/port_refused.rs`, `tests/accept_failures.rs`, `Cargo.toml`, `clippy.toml` |
| Public API | If a change would break programs written for the last release, the new version number must say so. Every git tag is a release | `cargo semver-checks` |
| Crates | tokio must be the only library we depend on directly. The total number of crates (Rust libraries) that a Linux user ends up with has a limit | `cargo tree` |
| Documentation in the code | Every public part of the library must be documented, its examples must run, and its links must work. We don't check the links in the `.md` files | `missing_docs`, `cargo test`, `cargo doc` |
| Oldest Rust | Every test must pass on the oldest version of Rust that `Cargo.toml` promises to support. The other checks use the newer version named in `rust-toolchain.toml` | `rustup run`, `cargo test` |
| Safety | No `unsafe` code, no known security problem, no license we haven't accepted, and no secrets, like keys or passwords, in the files or the git history | `Cargo.toml`, `cargo deny`, `gitleaks` |
| Scripts | `shellcheck`, a checker for shell scripts, must find nothing wrong | `shellcheck` |
| Coverage | How many lines of `src/` the tests actually run, and which lines none of them reach. If a line holds a small function that never runs while the rest of the line does, that line counts as missed but isn't listed | `cargo llvm-cov` |
| Code size | How many lines of code `src/` has, not counting comments and blank lines. We track it so the library stays small | `./check` itself |

These tests only count the memory the program fills in as it runs, not the memory its own code takes up (Linux
calls the first kind "anonymous memory"). A program also holds on to some memory after it's done with it, so
that it can use it again. That's why the leak test starts with 3,000 connections that it doesn't count.

## In `./measure`, when asked

`./measure` prints a table and adds the same numbers to `measurements.tsv`. Git ignores that file, because
numbers from two different computers can't be compared.

| What | How |
|---|---|
| Build | How long it takes to build the library and its dependencies from scratch, in release mode |
| Added to a program | How much bigger a small program gets when it serves one file, rounded up. The program already had a tokio runtime. Symbols are left out |
| Memory | How much memory that program really takes up (what Linux calls resident memory) while it serves a 1 KB file: first with no clients, then with 16 connected. Each of the 16 has sent the start of a request that the server may not have read yet, so up to about 8 KB per client may be missing from the number |
| Set-up | How long it takes to set up a server and get its port, with one 1 KB file |
| Answer | One client asks for a file over and over. We time each one from connecting to the last byte, and report the median and the time that only 1% of answers are slower than |
| Answers per second | 16 clients ask at the same time, each request on a new connection |
| Stopping | How long `run` takes to finish once it's told to stop, while 16 clients keep asking |

Here 1 KB is 1,024 bytes, and 1 MB is 1,024 times that. The programs live in `measures/`. We build them with the
extra tokio features that the tests use.

A single run can be off if the computer is busy. Before you trust a result, run it several times with nothing
else going on.

## Limits

`./check` and `./measure` read their limits from the table below, and it's the only place the limits are
written down. If your change pushes a number past its limit, please fix the change, not the limit. If a limit
really does need to move, that's fine: say why in your commit.

Some limits make the run fail. Others only print a warning, because speed depends on the computer, and we
picked those numbers on a laptop.

Code size has one limit of each kind. Past the lower one, the check warns you. Past the higher one, it fails,
so that we stop and look at the state and health of the library before it grows any further.

| Number | Limit | Past it |
|---|---|---|
| crates a Linux user gets | over 11 crates | fails |
| code in src/ | over 900 lines | warns |
| code in src/, at the most | over 1000 lines | fails |
| line coverage | under 98 % | fails |
| added to a program | over 200 KiB | fails |
| memory, idle | over 4096 KiB | fails |
| memory, 16 clients | over 4096 KiB | fails |
| build, release, clean | over 8000 ms | warns |
| set-up, median | over 10 us | warns |
| answer of 1 KB, median | over 50 us | warns |
| answer of 1 KB, slowest 1% | over 200 us | warns |
| answers of 1 KB, 16 clients | under 40000 per second | warns |
| answer of 1 MB, median | over 300 us | warns |
| answer of 1 MB, slowest 1% | over 1000 us | warns |
| answers of 1 MB, 16 clients | under 4000 per second | warns |
| stopping, 16 clients, median | over 1000 us | warns |

`./check` checks the first four, and `./measure` the rest. `us` means microseconds, or millionths of a second.
