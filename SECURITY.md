# Security

Pocillator is a server, so a security problem in it matters.

## Reporting a security problem

Please don't open a public issue for it. Instead, report it privately on GitHub: on the repository's page, open
**Security**, then **Report a vulnerability**. Only the maintainer sees what you write there.

Please tell us which version you used, what you did, what happened, and what you expected to happen instead. A
request or a small program that shows the problem helps most.

## What counts

[docs/spec.md](docs/spec.md) describes what Pocillator promises. A security problem is anything that breaks one
of those promises in a way that could harm a program that uses it. For example:

- it serves a file it was never handed, or serves a file to a request that should get a "not found" (a 404);
- a response, an error or a printed value gives away the base path, or what's there;
- a client can make it crash, hang, or hold on to memory or connections past its limits.

Fixes go into the newest release only.
