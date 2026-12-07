# Contributing to Pocillator

Thanks for wanting to help. Pocillator is small on purpose, so this page is short too. The
[Working on it](README.md#working-on-it) part of the README covers the tools.

## Before you start

Pocillator has one job: it serves files at 127.0.0.1. [docs/spec.md](docs/spec.md) says exactly what it does,
and ends with what it leaves out on purpose. A change that gives it another job, such as an API, uploads,
templates or HTTPS, won't be taken, however well it's written.

Some changes need a talk first, in [Discussions](https://github.com/JeronimoColon/pocillator/discussions),
before you write the code:

- a new feature, or a change to a default or a limit;
- anything that would break programs that already use the library;
- a new dependency. Pocillator depends on tokio alone (the tests also use proptest). Every crate we add is
  code that each of our users builds and runs, so we add very few.

If you aren't sure whether an idea fits, ask there too. It's quicker for everyone than a pull request we
can't take.

## Making a change

1. **Start with a test** that fails without your change and passes with it. For a bug, that's a test that
   shows the bug. The tests talk to a real server through real connections; most of them are in
   `tests/server/`, with one file for each subject.
2. **Run `./check`** from the project's folder. It runs every test, on our version of Rust and on the oldest
   one we support, along with the linter, a formatting check, coverage, a scan for secrets and more. It has to
   end with `ok: every check passed`. If a tool is missing, it tells you which one and where it comes from:
   install that, and run it again. If only the layout is off, `cargo fmt` fixes it.
3. **Keep the documents true.** If your change alters anything that people who use the library can see,
   update [docs/spec.md](docs/spec.md) in the same pull request. If it changes a decision recorded in
   [docs/adr/](docs/adr/), rewrite that record, and if it makes a new one, add a record
   ([docs/adr/README.md](docs/adr/README.md) says when).
4. **Make small commits**, with messages in the [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)
   form, such as `fix: answer 404 when a path has a query` or `docs: explain the base path`.

When you open a pull request, `./check` runs again on GitHub.

## Questions, bugs and security problems

- **Questions and ideas** go to [Discussions](https://github.com/JeronimoColon/pocillator/discussions).
- **Bugs** go in an [issue](https://github.com/JeronimoColon/pocillator/issues/new/choose). The form asks for
  what we need to reproduce it.
- **Security problems never go in a public issue, discussion or pull request.** Please report them privately,
  as [SECURITY.md](SECURITY.md) explains.

Everyone who takes part follows our [code of conduct](CODE_OF_CONDUCT.md).

Unless you say otherwise, any contribution you send us for inclusion in Pocillator is licensed under both the
[Apache License 2.0](LICENSE-APACHE) and the [MIT license](LICENSE-MIT), like the rest of the project, with no
other terms.
