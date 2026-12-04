# 0005: Headers are the caller's, with five safe defaults

**Status:** accepted

## Decision

You can pass any headers. Five are sent unless you replace them: `Cache-Control: no-store`,
`X-Content-Type-Options: nosniff`, `Referrer-Policy: origin`, `Cross-Origin-Resource-Policy: same-origin` and
`X-Frame-Options: SAMEORIGIN`. We refuse headers that aren't legal, and also the four that only the server
decides: `Content-Type`, `Content-Length`, `Connection` and `Transfer-Encoding`. We refuse a header given twice,
too. There's no configuration file.

## Why

- The right headers depend on the pages being served, and only you know those.
- The defaults are the careful choice for pages served at 127.0.0.1, the address a computer uses to talk to
  itself.
- Without `Cross-Origin-Resource-Policy`, any page that knows a file's address can load it as its own script,
  picture or style sheet. We saw this in Chrome 158. A page served from another port on the same computer ran
  the server's script when the header was missing. With the header, it was refused all three, while the
  server's own page still loaded everything. A page from a public website was held back either way, by a
  question Chrome itself asks the user.
- Without `X-Frame-Options`, a page from another origin (another site, or another port) can show one of these
  pages inside itself, and lay something over it for a user to click on. It can also tell a file apart from the
  404, which no response is ever meant to reveal: an `<object>` tag loads the one and not the other. We saw
  this in Chromium 158. With the header, a page served from another port on the same computer gets an empty
  frame, and its `<object>` fails for both, while the server's own page can still show another of its pages in
  a frame.
- We use that header rather than `Content-Security-Policy: frame-ancestors`, which does the same job. If you
  gave a content security policy of your own, it would replace a default with that name, and you'd lose this
  protection without any warning.
- `Referrer-Policy` is `origin`, not `no-referrer`, because a sign-in in another window may only hand its
  result back to a page whose origin it has been told. The origin tells another site the port, and nothing
  about the path.
- A line break inside a header could be used to fake the rest of a response.
- With two headers of the same name, it isn't clear which one is meant, and the programs that read them don't
  agree on it. To replace a default, you give it once.
- A configuration file would be one more thing to find, parse and document. Your program can read one itself.

## What it costs

- If you want caching, you have to ask for it.
- If your program has pages that this server doesn't serve, it has to replace `Cross-Origin-Resource-Policy`.
  And if such a page shows your pages in a frame, it has to replace `X-Frame-Options` too.
- You can't send two headers with the same name. For most headers you can join the values into one, separated
  by commas. That doesn't work for `Set-Cookie`. Letting you give it more than once may come later (see
  `docs/future.md`).
