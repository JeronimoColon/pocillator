# What may come later

These are ideas for later. None of them is promised.

- **Mac and Windows.** Today the library only builds on Linux. We haven't tested it on either of them.
  - On Windows, another program can take over a port that's already in use, unless the port is made exclusive.
    tokio doesn't offer a way to do that.
- **Reading a folder without `/proc`.** To keep symlinks (shortcuts to other files) out, we check each file we
  open through `/proc`, a special folder where Linux tells us where an open file really is. Not every system
  has it. Rust's standard library is getting a way to open a file inside a folder that's already open
  (`std::fs::Dir`, issue 120426 of rust-lang/rust). It isn't stable yet in Rust 1.100. Once it is, we should
  see whether the check can use it and leave `/proc` alone.
- **Telling apart the reasons a folder is refused.** A folder can be refused because a file was replaced while
  we were reading it, which may be worth another try, or because it's too deep, which isn't. Today only the
  error's text tells them apart. We can give the error a kind (a value your program can check) in any later
  version without breaking anyone's program.
- **`Set-Cookie` more than once.** Today a header given twice is refused. But `Set-Cookie` is the one header
  whose values can't be joined into one line, so we may let it through as the exception.
