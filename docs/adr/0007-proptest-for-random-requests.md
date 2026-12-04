# 0007: proptest makes the random requests

**Status:** accepted

## Decision

Our tests use the crate proptest to make random requests. Only the tests depend on it, so a program that uses
the library never gets it. We turn its default features off.

## Why

- Requests come from outside, so the code that reads them has to hold up against anything. A list of requests
  written by hand only has what its writer thought of.
- When a request fails, proptest shrinks it down to a short one, so the failure is easy to understand.
- It saves us from writing our own maker of random requests, with the shrinking, which would be much more code.
- The usual alternative, `cargo-fuzz`, needs a nightly compiler (a test build of Rust that comes out every
  day). Our checks run on a stable one.

## What it costs

Its crates get built and run on the computers of everyone who works on the library. `cargo deny` checks them
just like the rest.
