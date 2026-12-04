# Pocillator: what it does

Pocillator serves files over HTTP at 127.0.0.1, the address a computer uses to talk to itself. Your program
hands it the files, and it answers requests for them. That's its only job. It's meant to be part of a program
that shows its own pages on the same computer, not to be a web server for a network. It only works on Linux,
on Intel, AMD and ARM processors, and it won't build anywhere else.

## What a program hands it

| What | Details |
|---|---|
| Files | A list, where each file has its name, its type and its bytes; or a folder (see below) |
| Ports | Tried in order, and the first free one is used. An empty list means any free port |
| A base path | The folder that every address starts with, such as `app` or `app/v1`: one part or more, given without the slashes at its ends. Without one, the files are right at the top, as in `/index.html` |
| Headers | Sent with every response, even with a plain "not found" (a 404). See below |
| Limits | Each has a default (see below), and you can change each one on its own |
| A function | Called when accepting a connection fails, once for each run of failures in a row |

**A list of files.** A file's type is sent exactly as you give it. It's never guessed from the name. Two files
with the same name are refused.

**A folder.** The whole folder is read into memory before the server is set up, and from then on it's served
just like a list. So if a file changes later, the server won't notice.

- Subfolders are included. Left out are symlinks (shortcuts to other files), hidden files and folders (those
  whose names start with a dot), and anything that is neither a file nor a folder. The folder you name may
  itself be hidden, or a symlink.
- A symlink is left out even if someone puts it in place of a file while the folder is being read. We check
  that each file we open is the same one we saw when we listed the folder, and if one isn't, we refuse the
  whole folder. To check, we ask Linux where the open file really is. Linux tells us through `/proc`, a special
  folder, so `/proc` must be there. A named pipe, a special file that one program writes into and another reads
  from, is refused the same way if it takes a file's place, and we never wait on it.
- A hard link is a second name for the same file. It counts as a file, and it's served. Nothing in Pocillator
  stops someone from adding a second name in the folder for a file they aren't allowed to read. That's left to
  Linux, which refuses to make such a link when its setting `fs.protected_hardlinks` is 1.
- Each file gets a type based on the end of its name, such as `.html`. An ending we don't know gets
  `application/octet-stream`.
- There's no limit on how large a file can be, or on how many there are. All of them are read into memory.
- If a folder or file can't be read, or its name isn't UTF-8, you get an error that names it. The same goes for
  a folder more than 64 folders deep: a file may sit that deep, but no deeper.
- There are no folder listings and no index pages: a request for a folder gets a 404.

**Names.** A file's name and the base path are refused if they're empty, start or end with a slash, or have two
slashes in a row.

**Headers.** There are five defaults. To replace one, give a header with the same name:

| Header | Default |
|---|---|
| `Cache-Control` | `no-store` |
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `origin` |
| `Cross-Origin-Resource-Policy` | `same-origin` |
| `X-Frame-Options` | `SAMEORIGIN` |

With the last two, a browser lets only the server's own pages load a file as a script, a picture, a style sheet
and so on, or show it inside a frame. If your program's pages come from somewhere else (another port, for
example), it needs to replace those two.

A header that isn't legal (one with a line break in it, for example) is refused. So are the four headers that
only the server decides: `Content-Type`, `Content-Length`, `Connection` and `Transfer-Encoding`. So is a header
given twice, even with different upper and lower case (`Cache-Control` and `cache-control`), because there's no
way to know which of the two you meant. A file's type follows the same rule as a header's value: only visible
ASCII characters, with spaces and tabs allowed inside but not at either end. Unlike a header's value, though, a
file's type can't be empty.

**The base path** stays in your own type. Pocillator never copies its text and never prints it, so you can keep
a secret there, in a type that hides the text and wipes it from memory. Such a type should keep its text on the
heap. That's because handing a value over moves it, and a move leaves behind a copy of whatever is stored
inside the value itself. Keep in mind that a request that asks for the path holds the same text, and it passes
through ordinary memory.

**Limits:**

| Limit | Default |
|---|---|
| The start of a request (its first line and headers) | 8,192 bytes |
| A connection, from the moment it's accepted until it's closed | 5 seconds |
| Connections at once | 16. The next one waits in the system's line of waiting clients until one ends |
| Clients waiting in the system's line | 16. Linux lets one more than this number wait |
| The pause after accepting a connection fails | 250 ms |

The defaults are part of what Pocillator promises. From version 1.0 on, none of them will change, and a limit
that's added later will change nothing until you set it. Anything else needs a new major version.

A connection's time limit covers all of it, including sending the response. If the client hasn't finished
reading the response by then, the response gets cut off. Pocillator is meant for small files: every file is
kept in memory, and a client reads a small one right away. Large files aren't supported.

## What it gives back

- The port it's on.
- Or, if it can't be set up, the reason: all the given ports are in use, a port was refused for another reason
  (it tells you which port, and the system's reason), or something is wrong with what you handed it.

## How it answers

- It only listens on 127.0.0.1. A port that was just let go can be taken again right away.
- A file is sent when all three of these are true:
  - the request is a `GET` in HTTP/1.1;
  - it has one `Host` header (the line that says which site it's for), and that is exactly `127.0.0.1:<port>`;
  - its path, once decoded, is exactly the base path and the file's name.
- A path is URL-decoded once, as UTF-8 (so `%20` becomes a space), and then compared byte for byte. A `+` stays
  a `+`. A path matches nothing if its encoding is broken, or if it has a query (a `?`). It also matches nothing
  if it contains, without encoding, a character that isn't visible ASCII: a space, a tab, a line break, a
  letter with an accent. A request has to encode those (`%20` for a space), the way browsers do. The slash at
  the start of a path is the other way around: it has to be written as it is, and a path that starts with
  `%2F` matches nothing.
- Other headers aren't looked at, and may hold any bytes. But each one must have a colon, and no space or tab
  in its name, or the request gets the 404.
- Everything else gets the same 404, so a response never gives away what's there.
- If a client hasn't sent the whole start of its request by the time its connection's time is up, it gets no
  response at all: the connection is closed without a word. A client that stops sending before the start of its
  request is complete gets the 404.
- On port 80, a browser leaves the port out of its `Host` header, so it gets the 404. Browsers need another
  port.
- The name `localhost` doesn't count as `127.0.0.1`. A browser sent to `http://localhost:<port>/` puts that name
  in its `Host` header, so it gets the 404. Write your addresses with `127.0.0.1` instead.
- Each connection gets one response, and then it's closed. Anything a client sends after the start of its
  request is read and thrown away.

## Starting and stopping

- Setting up checks what you handed over, and takes the port. You call it inside a tokio runtime, with one
  thread or several.
- Running happens in that same runtime, which must still be there. If a server was set up in a runtime that
  has ended since, it answers nobody: accepting fails, and your function is told so.
- Running serves until your program says stop. It needs the runtime's timer, and panics right away without it.
  Each connection is a task of its own, so a fault in one ends only that one.
- Stopping closes the port and every connection right away, and doesn't wait for any client.
- Dropping the run (the future that `run` returns) closes the port right away, and its connections soon after.
- If your function panics, that ends the run.

## What it leaves out, on purpose

TLS (https), HTTP/2, any method but `GET`, partial downloads (range requests), compression, caching, folder
listings, index pages, uploads, templates, logging, a configuration file, large files, and any address but
127.0.0.1.
