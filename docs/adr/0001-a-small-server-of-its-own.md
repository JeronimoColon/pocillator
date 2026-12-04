# 0001: A small server of its own, on tokio

**Status:** accepted

## Decision

Pocillator handles HTTP itself, on top of tokio's sockets (its network connections). tokio is its only
dependency, and Pocillator has no `unsafe` code.

## Why

- It reads two things from a request: the first line, and the `Host` header (the line that says which site
  it's for). Anything that isn't exactly what it expects gets a plain "not found" (a 404). That takes very
  little code, so there's little in it that can go wrong.
- A general-purpose HTTP library would bring in several crates (Rust libraries) and many features we'd never
  use.
- The programs it's meant for already use tokio.

## What it costs

Any HTTP feature it doesn't have, we'd have to write ourselves. The spec (`docs/spec.md`) lists those features
as left out.
