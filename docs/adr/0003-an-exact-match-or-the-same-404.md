# 0003: An exact match, or the same 404

**Status:** accepted

## Decision

A request gets a file only if all of these are true:

- it's a `GET`, on 127.0.0.1;
- it has one `Host` header (the line that says which site it's for), and that is exactly the address and port
  the server is bound to;
- it asks for exactly a path we know.

Everything else gets one plain "not found" (a 404), with the very same bytes every time.

We URL-decode a path once, as UTF-8, and then compare it exactly. A path whose encoding is broken, or that has
a query, gets the 404. So does a path that contains, without encoding, a character that isn't visible ASCII,
and a path whose first slash is encoded (`%2F`) instead of written as it is.

## Why

- Checking the `Host` header stops a web page that reaches your computer under another name. That's a known
  trick, called DNS rebinding.
- One 404 for everything tells a client nothing about what's there.
- Browsers encode a space or an accented letter (a space becomes `%20`). Without decoding, nobody could ever
  ask for a file with such a name.
- Decoding is safe here. The files are all in memory, so no address can reach the disk, however it's spelled.
- We decode only once, so `%2541` is the name `%41`, and never `A`. After that we compare the exact bytes, so
  there's nothing else to think about.
- A correct request never has a space, a control character or a letter outside ASCII written as it is in its
  path. A request that does isn't what the server expects, so it gets the 404 like everything else.
- HTTP's rules say a path starts with a slash. An encoded slash is part of a name, and no file's name starts
  with a slash.

## What it costs

- The same file can be asked for with more than one spelling (`index.html` and `index%2Ehtml`, for example).
  Once decoded, though, the name still has to match exactly.
- A `HEAD` request (one that asks for only the headers) gets a 404.
- A client that writes a space as it is, without encoding it, gets a 404. A request typed by hand might do
  that.
