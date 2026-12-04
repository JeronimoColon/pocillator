# 0004: The base path stays in the caller's own type

**Status:** accepted

## Decision

The base path, the folder at the start of every address, is handed in as a type of your own that can be read
as text. Pocillator holds on to that value and compares requests with it, but never copies or prints its text.

## Why

You may want addresses that nobody can guess, by putting a random value there. Your type can then hide it from
logs and wipe it from memory. Pocillator doesn't need to know that it's a secret.

## What it costs

- A request that carries the path still passes through ordinary memory, like any request.
- A type that wipes itself should keep its text on the heap. That's because handing a value over moves it, and
  a move leaves behind a copy of whatever is stored inside the value itself.
