# 0002: Files are read once and held in memory

**Status:** accepted

## Decision

Pocillator reads every file once, at the start, and keeps it in memory. You give it the files either as a list
or as a folder. If it's a folder, we read the whole thing while the server is being set up. After that, we
never read from the disk again.

When we read a folder, we skip symlinks (shortcuts to other files) and hidden files. We also don't follow a
symlink that someone puts in place of a file while we're reading. We check that each file we open is the same
one we saw when we listed the folder, and if one isn't, we refuse the whole folder.

If you pass a list, you decide each file's type yourself. Only files from a folder get a type based on the end
of their name, such as `.html`.

## Why

- A path in a request never reaches the file system, so no request can climb out of the folder.
- A file that's there at the start stays there for the whole run, and every client gets the same one.
- A symlink can point somewhere outside the folder, and hidden files are rarely meant to be served.
- There's a short gap between listing a folder and opening its files. The listing tells us whether each entry
  is a file, a folder or a symlink, but we open the file a moment later. Anyone who can write to the folder
  could slip a symlink in during that gap, pointing to a file they aren't allowed to read themselves. Or they
  could slip in a named pipe, a special file that one program writes into and another reads from. Opening a
  pipe waits forever if nobody writes to it. So we open each file in a way that never waits, and then refuse a
  pipe like anything else that isn't the file we listed.

## What it costs

- Every file takes up memory, and you have to restart to see a change. That's why the library is meant for
  small files. We keep only one copy of each file. The start of each response (its status line and headers) is
  kept apart from the file itself, and the two go out to the system in one write, the start first. The header
  lines that every response shares are kept only once too, not once for each file.
- We only read folders up to 64 levels deep, and refuse anything deeper. Our folder reader works its way down
  one folder at a time, and each level uses a little more of the program's stack memory. A folder tree a
  thousand levels deep would use it all up and crash the program. Real websites never come close to 64 levels.
  When we measured it (Rust 1.100, a release build), reading 64 levels deep took about 80 KiB of stack, and an
  ordinary thread has megabytes.
- A hard link is a second name for the same file, and there's no way to tell it apart from the original. So we
  serve it like any other file. That means someone who can write to the folder could add a second name there
  for a file they aren't allowed to read. Linux refuses to make such a link when its setting
  `fs.protected_hardlinks` is 1, which is how common Linux systems have it. If it's 0, nothing in Pocillator
  stands in the way. We could refuse every file that has a second name, but that would also refuse folders
  where files were given extra names on purpose to save space, by a package manager, for example.
- Reading a folder needs `/proc`, a special folder where Linux tells us where an open file really is. Rust's
  standard library doesn't yet have a finished way to open a file inside a folder that's already open, which
  would let us do without `/proc`. There's more on that in `docs/future.md`.
