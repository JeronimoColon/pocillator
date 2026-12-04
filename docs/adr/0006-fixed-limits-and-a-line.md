# 0006: Limits, and one connection too many waits

**Status:** accepted

## Decision

There are limits on the size of the start of a request (its first line and headers), on how long a connection
can last, on how many connections can be open at once, and on how many clients can wait in the system's line.
The pause after accepting a connection fails has a set length too. Each of these has a default that you can
change. When the most connections are open, the server stops accepting new ones until one ends, so the next
client waits in the system's line of waiting clients.

Each limit has a method of its own on the settings. A default never changes within a major version, and a limit
that's added later changes nothing until you set it.

## Why

- Without limits, a single client could hold on to memory or connections for as long as it liked.
- A browser opens several connections at once. Making one wait is kinder than closing it. And since every
  connection ends within its time limit, the wait ends too.
- When accepting a connection fails (because too many files are open, for example), it usually fails again
  right away. The pause keeps the server from using up a whole processor trying again and again.
- The limits used to be one value with a field for each, which you could write out in full. A limit added later
  would then have broken your program, and so would have needed a new major version. With a method for each
  limit, a new one can be added in any version.

## What it costs

- If your program sets every limit itself, the compiler won't tell you when a new one is added. You'll read
  about it in the release notes. In the meantime, the promise about defaults keeps your server working as it
  did before.
- Clients that connect and say nothing make others wait: up to the time limit behind 16 of them, and longer
  behind more, if they keep coming back. We measured it with the default limits, on Linux 7.2: a wait of 4
  seconds behind 16 silent clients, and 9 seconds behind anywhere from 33 to 1,000. In one run out of ten, a
  client got no response within a minute.
- If a client hasn't finished reading a response within the connection's time limit, the response gets cut
  off. The library is meant for small files, which a client reads right away.
