<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://github.com/JeronimoColon/pocillator/raw/HEAD/assets/logo-dark.svg?sanitize=true">
    <img src="assets/logo.svg" width="375" height="152" alt="Pocillator">
  </picture>
</h1>

<p align="center"><b>A small Rust library that serves files at your localhost (local loopback address 127.0.0.1), so only your own computer can reach them.</b></p>

<p align="center">
  <a href="https://github.com/JeronimoColon/pocillator/actions/workflows/check.yml"><img alt="Checks on main" src="https://img.shields.io/github/actions/workflow/status/JeronimoColon/pocillator/check.yml?branch=main&event=push&label=check&style=flat-square"></a>
  <a href="https://github.com/JeronimoColon/pocillator/blob/main/docs/measures.md#limits"><img alt="Line coverage: 98% or more" src="https://img.shields.io/badge/coverage-98%25%20or%20more-461B10?style=flat-square"></a>
  <a href="https://docs.rs/pocillator"><img alt="Documentation on docs.rs" src="https://img.shields.io/docsrs/pocillator?style=flat-square"></a>
  <a href="https://crates.io/crates/pocillator"><img alt="Latest version on crates.io" src="https://img.shields.io/crates/v/pocillator?color=461B10&style=flat-square"></a>
  <a href="https://crates.io/crates/pocillator"><img alt="Downloads from crates.io" src="https://img.shields.io/crates/d/pocillator?color=461B10&style=flat-square"></a>
  <br>
  <img alt="License: MIT or Apache-2.0" src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-461B10?style=flat-square">
  <img alt="No unsafe code" src="https://img.shields.io/badge/unsafe-forbidden-461B10?style=flat-square">
  <img alt="One dependency: tokio" src="https://img.shields.io/badge/dependencies-tokio%20alone-461B10?style=flat-square">
  <img alt="For Linux" src="https://img.shields.io/badge/platform-Linux-461B10?style=flat-square">
  <img alt="Rust 1.88 or newer" src="https://img.shields.io/badge/rust-1.88%2B-461B10?style=flat-square">
</p>

Pocillator lets a program on your computer show its own pages in your web browser, while keeping those pages
away from everyone else. This README explains what Pocillator is, helps you decide whether it fits what you're building, and then walks you through using it, step by step.

The goal is to allow even non-devs to follow along. When a technical word comes up for the first time,
we explain it in simple terms. The [glossary](#glossary) near the end defines most technical terms.

## Where to start

You don't have to read the whole page. Jump to the topic you're interested in via the links below:

| If you want to... | Read |
|---|---|
| Find out what this project is all about and whether it's right for you | From [The problem it solves](#the-problem-it-solves) to [Is this for me?](#is-this-for-me) |
| Set it up on your computer | [Getting started, step by step](#getting-started-step-by-step) |
| Serve all the files in a folder | [A second example: serving a folder](#a-second-example-serving-a-folder) |
| Fix something that doesn't work | [Common questions and stumbling blocks](#common-questions-and-stumbling-blocks) |
| Change how it behaves | [Changing the settings](#changing-the-settings) |
| Look up a word | [Glossary](#glossary) |
| Contribute to the code for this project | [Working on it](#working-on-it) |

## The problem it solves

If you're looking for a way to serve files from within your application and don't want to have a separate **web server** (via a separate **process**) running, then this library might be for you. It allows you to spin up a web server hosted right inside your application (in-process). A web server is a piece of software that waits for a browser to ask for a page and then sends it back. A process is a program while it runs, so a separate process is a second program running next to yours.

A Pocillator web server also has another feature that separates it from typical web servers. It will not serve pages to anything not on the computer it's running on. This means other computers on your local network or the internet cannot access its content. The browser's question is called a **request** and the web server's answer a **response**, and they talk in a shared language called **HTTP** (short for HyperText Transfer Protocol), the one websites use too.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://github.com/JeronimoColon/pocillator/raw/HEAD/assets/diagram-big-picture-dark.svg?sanitize=true">
    <img src="assets/diagram-big-picture.svg" width="700" height="317" alt="A diagram. A large box labeled
    'Your computer, its own address: 127.0.0.1' holds two smaller boxes: 'Your browser' and 'Your program'.
    Inside 'Your program' is a box labeled 'Pocillator, holds your files and answers requests'. An arrow
    labeled '1. Request' goes from the browser to Pocillator, and an arrow labeled '2. Response (the file)'
    comes back. Outside the big box are 'Other computers on your network' and 'The internet', each with a
    dashed line that ends in a cross before it reaches the computer, under the words 'cannot reach in'.">
  </picture>
</p>

## What Pocillator is

Pocillator is a **library**: a ready-made piece of code that you fold into your own program, so that you don't have
to write that part yourself. It isn't an app that you open on its own, but a part of your program.

Written in **Rust** (a programming language), Pocillator is meant for programs that are also written in Rust.

Your program hands Pocillator some files: web pages, pictures, **style sheets** (files that set how a page
looks, such as its colors, fonts and spacing) and so on. Your program can hand them over one by one, or as a whole folder.
Pocillator keeps them in **memory** (the computer's fast working space, where a running program keeps what it's
using) and answers requests for them from there.

### Where it answers: the address and the port

Each computer on a network has an **IP address**, a number that other computers use to reach it, a bit like a
street address. More specifically, all computers have one special address, the **loopback address**, that always means "this very
computer": **`127.0.0.1`**. Because Pocillator only answers **GET** requests (which mean "please send me this") at `127.0.0.1`, only requests that come from your own computer
can reach it. Other computers, though, whether on your home network or on the internet, can't. This address is often called **localhost**, after a name that points at it. But when you type an address into your browser, write `127.0.0.1`, not the word `localhost`: Pocillator doesn't answer to the name, as the [common questions](#why-doesnt-localhost-work-when-it-means-the-same-computer) explain.

A computer runs many programs that talk over the network at the same time, so each program listens at its own
**port**, a number from 1 to 65535. Think of the address as a building and the ports as its apartment numbers: the
address finds the computer, and the port finds the program listening on it. You can choose the port for Pocillator
yourself, or let your computer pick an unused one.

A **URL** is the full address you type into your browser's address bar, and the address and the port are two of
its parts:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://github.com/JeronimoColon/pocillator/raw/HEAD/assets/diagram-address-dark.svg?sanitize=true">
    <img src="assets/diagram-address.svg" width="700" height="203" alt="A diagram of the URL
    http://127.0.0.1:8080/index.html taken apart into four labeled pieces: 'http://' is the way of talking
    (HTTP), '127.0.0.1' is the address of your own computer, ':8080' is the port (apartment number), and
    '/index.html' is the file you ask for.">
  </picture>
</p>

The last part, `/index.html`, is called the **path**: it says which file you want. (`index.html` is a
common name for a site's main page.)

## What it protects you from

Even pages that only you look at need some care. The websites you visit can run small programs, called
**scripts**, inside your browser. Since your browser runs on the same computer as your pages, a careless web
server would let those scripts read your pages too. Pocillator is built to stop that.

- **Other computers can't reach Pocillator,** because it only answers at `127.0.0.1`.
- **Other websites can't get in by pointing their own name at your computer.** Each request carries a few extra
  lines of information, called **headers**. One of them, the `Host` header, says which site the request is
  meant for, and Pocillator only answers when that header says exactly `127.0.0.1` and Pocillator's own port. This blocks
  a known attack called **DNS rebinding**. (**DNS**, the Domain Name System, turns names like `example.com` into
  number addresses.) In this attack, a website you visit quietly changes where its own name points, from its own
  computer to yours, so that your browser sends that website's requests to your program. But those requests
  still carry the website's name in their `Host` header, so Pocillator turns them away.
- **It doesn't reveal what files it has.** Pocillator sends a file only when a request asks for exactly that
  file. Any other request gets one short answer: **"not found"**, also known by its number, **404**. (An HTTP
  response starts with a number, its **status code**, that says how it went: 200 means "here it is", and 404 means "not found".)
  Since all the misses look alike, a website can't learn what else is there by guessing.
- **A request can't make Pocillator read your disk.** (The **disk** is your file storage where your computer stores files for good.) Your
  files are already in memory before the first request comes in, so a request has no way to make Pocillator
  read anything else on your computer. Tricking a server into that is an attack called **path traversal**.
- **Safe headers on each response.** Pocillator also adds five headers to each response by default. They ask the browser to be careful: for example, not to **cache** your pages (keep copies of them), and not to let
  other websites use your files or show your pages inside their own. You can replace them, as
  [Changing the settings](#changing-the-settings) explains.
- **Addresses that are hard to guess, if you want them.** You can set a **base path**: a first part that each
  address must begin with, like `my-dashboard` in `http://127.0.0.1:8080/my-dashboard/index.html`. A long,
  random base path is hard to guess. Pocillator never copies it or prints it.
- **Limits.** Each time a browser talks to a server, the browser first opens a **connection** to the server, then
  sends its request and gets the response back over that connection. Pocillator limits how long a connection may last,
  how long the **head** of a request (its first line plus its headers) may be, and how many connections it
  handles at once. Each limit has a safe default, which you can change.
- **One dependency, and no unsafe code.** Pocillator relies on just one other library, tokio (explained in
  [step 3](#step-3-add-pocillator-and-tokio)). A library that your code relies on is called a **dependency**.
  When Rust builds a program, it checks for many kinds of mistakes in how the program uses memory. Those
  checks are how Rust makes programs **memory safe**. Pocillator never uses **`unsafe`**, the keyword that tells Rust to turn some of those checks off.

### What happens to a request

Here are the checks that a request goes through. A GET request means "please
send me this". **HTTP/1.1** is the version of HTTP that Pocillator speaks, and the one browsers use for a plain
`http://` address.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://github.com/JeronimoColon/pocillator/raw/HEAD/assets/diagram-request-dark.svg?sanitize=true">
    <img src="assets/diagram-request.svg" width="600" height="480" alt="A flow chart. 'A request arrives', then
    four questions, one after the other. One: is the start of the request complete, correctly written, and not
    too long? Two: is it a GET request in HTTP/1.1? Three: does it have one Host line that says exactly
    127.0.0.1 and this port? Four: is its path exactly one of your files, after the base path if you set one?
    If all four answers are yes, Pocillator sends that file. A no to any of them leads to the same 'Not found'
    (a 404), the same answer every time. A note below says that if the start of a request has not arrived by
    the end of the time limit, 5 seconds unless you change it, the connection is closed with no answer at
    all.">
  </picture>
</p>

## What it isn't for

- **Showing pages to other computers.** Pocillator isn't a web server for a website or a network: only programs on your
  own computer can reach it.
- **Large files**, such as long videos. Pocillator keeps each file in memory. Each connection also has a time
  limit (5 seconds unless you change it). If the browser hasn't finished receiving a file by then, the file
  gets cut off.
- **Files that change while your program runs.** Files are read once, at the start, so a change shows up only
  after your program starts again.
- **Anything besides sending files.** Pocillator has no forms that send data back to your program, no uploads, no
  **HTTPS** (the kind of web address whose traffic is encrypted, or scrambled so that only the two ends can
  read it), no **directory listings** (pages that list a folder's contents), and no **range requests** (downloading
  a file in parts).
  [docs/spec.md](docs/spec.md) has the full list of what we leave out on purpose.
- **No Mac or Windows, for now.** Pocillator only works on **Linux**, which, like Windows or macOS, is an
  **operating system**: the base software that runs a computer. Pocillator also needs one of the common kinds of
  **processor** (the chip that runs programs): those made by Intel and AMD, found in most desktops and laptops,
  or ARM, found in many small boards such as the Raspberry Pi. Anywhere else, it won't **build** (turn its code
  into something the computer can run). [docs/future.md](docs/future.md) lists what may come in a future update.

## Is this for me?

Pocillator is a good fit when:

- your program is written in Rust, or you're happy to start one in Rust;
- it runs on Linux, on an Intel, AMD or ARM processor;
- you want to show pages, pictures and other files to yourself, in a browser on the same computer;
- your files are small (pages, style sheets, scripts, icons), and **static** (they don't change while your program runs);
- you want something small, strict and purpose-built rather than something with many features.

Look for something else when:

- other people should see your pages from their own computers or phones;
- you need forms, logins, uploads or anything that sends data back to your program;
- you need to serve large files, such as videos or big downloads;
- your program has to run on Mac or Windows.

## Getting started, step by step

In these steps you'll build a tiny program that shows a page in your browser, then stop it.

You'll use a **terminal**: a text-based window where you type instructions for your computer, instead of clicking. On
Linux, look for an app called "Terminal" or "Console". Each instruction you type is a **command**, which you
run by pressing Enter. On this page, commands are shown in boxes like the one in step 1. Type them exactly as
shown (or copy and paste them), one line at a time.

### Step 1: Install Rust

You need Rust 1.88 or newer. Go to [rustup.rs](https://rustup.rs) and follow the instruction there, which
installs three things:

- **rustup**, which installs Rust and keeps it up to date;
- the Rust **compiler**, the tool that turns code into a program your computer can run;
- **Cargo**, Rust's tool for managing projects: it makes new projects, downloads the libraries you use, and
  builds and runs your program.

To check that the install worked, run this command:

```sh
cargo --version
```

**What you should see:** a line that starts with `cargo` and a version number, such as:

```text
cargo 1.100.0 (3acc79c0c 2026-11-05)
```

Your numbers will likely be different, but any version from 1.88 on is fine. If you see "command not found"
instead, close the terminal, open a new one, and try again.

### Step 2: Make a new project

```sh
cargo new my-pages
cd my-pages
```

`cargo new` makes a new folder named `my-pages` with a small starter project in it. Then `cd` ("change
directory"; a **directory** is another word for a folder) moves your terminal into that folder, which is where
you'll run the rest of the commands.

**What you should see** after `cargo new` is something like this (other versions of Cargo word it a little
differently):

```text
    Creating binary (application) `my-pages` package
note: see more `Cargo.toml` keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html
```

The new folder holds two files that matter here:

| File | What it is |
|---|---|
| `Cargo.toml` | Your project's **manifest**, which describes it: its name, and the libraries it uses |
| `src/main.rs` | Your program's code (`src` is short for **source code**: a program's text, as people write it) |

### Step 3: Add Pocillator and tokio

```sh
cargo add pocillator
cargo add tokio --features rt-multi-thread,macros,signal
```

Each of these commands adds a library to `Cargo.toml` as a dependency, which Cargo downloads the next time it
builds your program. **What you should see:** Cargo says it's `Adding` each one. For tokio, Cargo then also
lists tokio's optional parts, with a `+` in front of each one that's turned on.

Pocillator needs **tokio**, a widely used Rust library that lets a program wait for many things at once (say,
several browser requests) without freezing while it waits. Code written this way is called **async**, short for
"asynchronous", because its jobs don't have to wait in line for each other. To run, async code needs a part
that switches between the waiting jobs. That part is called an **async runtime**. Pocillator runs inside the one
that tokio provides.

tokio is split into optional parts, called **features**, so that a program includes only what it uses.
Pocillator turns on the parts it needs for its own work, but your program has to ask for three more:

| Feature | What it gives your program |
|---|---|
| `rt-multi-thread` | The runtime itself, the kind that can work on several jobs at the same time |
| `macros` | The `#[tokio::main]` line in the program below, which starts that runtime |
| `signal` | A way to notice when you press Ctrl+C, so that the program can stop cleanly (a graceful shutdown) |

### Step 4: Write the program

Open the file `src/main.rs` in any text editor, delete everything in it, and paste in this program:

```rust
// Bring in the two parts of Pocillator that this program uses.
use pocillator::File;
use pocillator::Settings;

// Start tokio's runtime, and run `main` inside it.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The page to show: its name, its file type, and what is in it.
    let page = File::new(
        "index.html",
        "text/html; charset=utf-8",
        "<h1>Hello</h1><p>This page came from my own program.</p>",
    );

    // Set up the server. Try port 8080 first, then 8081, then 8082.
    let server = Settings::new([page]).ports([8080, 8081, 8082]).bind()?;

    // Tell the person at the terminal where to look, and how to stop.
    println!("Open this address: http://127.0.0.1:{}/index.html", server.port());
    println!("Press Ctrl+C to stop.");

    // Answer requests until someone presses Ctrl+C.
    server.run(tokio::signal::ctrl_c()).await;

    // Say goodbye, and end without an error.
    println!("Stopped.");
    Ok(())
}
```

The lines that start with `//` are **comments**: notes for people, which Rust ignores. Here's what the rest
does, part by part.

- **`use ...`** names the two parts of Pocillator that the program uses: `File` (one file to serve) and
  `Settings` (what to serve, and how).
- **`#[tokio::main]`** starts tokio's runtime and runs `main` inside it. A Rust program starts at `main`, which
  is a **function**: a named piece of code that does one job. The word `async` marks `main` as async code. The
  `Result<...>` part means that `main` may end with an error instead. If it does, the error is printed in the
  terminal and the program stops.
- **`File::new(...)`** makes one file out of three things:
  - its name, `index.html`, which becomes its path in the address;
  - its **file type** (also called its **content type**), which tells the browser what kind of file it is.
    `text/html; charset=utf-8` means "a web page, with its letters stored the usual way". (**UTF-8** is the
    usual **character encoding**, the way of storing letters as **bytes**, the small units that computers store data in. One plain letter
    takes one byte.) Pocillator sends the type exactly as you write it;
  - what's in it: here, a tiny web page in **HTML** (the language web pages are written in), where `<h1>` marks a big heading and `<p>` a paragraph.
- **`Settings::new([page])`** says what to serve: this one page. **`.ports([8080, 8081, 8082])`** says to try
  port 8080, and if another program is already using it, 8081, then 8082. **`.bind()`** checks the settings and
  takes the first free port. The **`?`** after `.bind()` means "if this failed, stop `main` here and report why".
- **`println!`** prints a line in the terminal. `server.port()` is the port the server got.
- **`server.run(...)`** answers requests until you press Ctrl+C. **`.await`** means "wait here until that's
  done".
- After that, the program prints `Stopped.`, and **`Ok(())`** ends `main` without an error.

### Step 5: Run it

```sh
cargo run
```

`cargo run` builds your program and then starts it. The first time, this takes a minute or so, because Cargo
also downloads and builds Pocillator and tokio, so you'll see many lines that start with `Compiling`.

**What you should see** at the end:

```text
     Running `target/debug/my-pages`
Open this address: http://127.0.0.1:8080/index.html
Press Ctrl+C to stop.
```

If another program was already using 8080, the port will be 8081 or 8082 instead. The terminal now stays busy
while your program runs and waits for requests, so leave it open.

### Step 6: Open the page

In your browser, go to the address your program printed, such as <http://127.0.0.1:8080/index.html>. Type the
address with `127.0.0.1`, not with the word `localhost`; the [common questions](#common-questions-and-stumbling-blocks)
explain why.

**What you should see:** a big "Hello", and under it "This page came from my own program."

<details>
<summary>Optional: check it from the terminal with curl</summary>

**curl** is a command that makes a request and prints the response. Many Linux systems already have it. If
yours does, open a second terminal and run:

```sh
curl -s -i http://127.0.0.1:8080/index.html
```

`-s` keeps curl quiet about its progress, and `-i` asks curl to print the response's headers too. **What you
should see:**

```text
HTTP/1.1 200 OK
Content-Type: text/html; charset=utf-8
Content-Length: 56
Cache-Control: no-store
X-Content-Type-Options: nosniff
Referrer-Policy: origin
Cross-Origin-Resource-Policy: same-origin
X-Frame-Options: SAMEORIGIN
Connection: close

<h1>Hello</h1><p>This page came from my own program.</p>
```

The first line says the request worked (`200 OK`). After it come the headers, one per line, then an empty line,
and then the file itself.

</details>

### Step 7: Stop it

Go back to the terminal where your program is running, and press **Ctrl+C** (hold down the Control key and
press C).

**What you should see:**

```text
Stopped.
```

(Your terminal may show `^C` just before `Stopped.`, which is how the terminal writes Ctrl+C.) Your program has now ended. The
page may still be on your browser's screen, but if you reload the page, the browser can't connect, because no program
is answering anymore. To start your program again, run `cargo run`; the program can take the same port again right away.

## A second example: serving a folder

Real pages are often made of several files: a page, a style sheet (in a CSS file), some pictures. Instead of
writing each file into your code, you can put them all in a folder and let Pocillator read the whole folder.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://github.com/JeronimoColon/pocillator/raw/HEAD/assets/diagram-memory-dark.svg?sanitize=true">
    <img src="assets/diagram-memory.svg" width="700" height="256" alt="A diagram of three boxes in a row. On the
    left, 'The disk, your public folder', with three files. An arrow labeled 'Read once, at the start' leads to
    the middle box, 'Memory, inside your program', with the same three files. A dashed, crossed-out line from
    the disk says 'Never read again while it runs'. On the right, 'Your browser' sends a request to memory and
    gets an answer, from memory. Below: 'A file you change or add later shows up only after your program starts
    again.'">
  </picture>
</p>

This example uses the `my-pages` project from the steps above.

1. Make a folder named `public` inside `my-pages`, next to `Cargo.toml`. In the terminal, from the `my-pages`
   folder, run:

   ```sh
   mkdir public
   ```

   `mkdir` stands for "make directory".

2. In the `public` folder, make a file named `index.html`, with this in it:

   ```html
   <!DOCTYPE html>
   <html>
     <head>
       <title>My dashboard</title>
       <link rel="stylesheet" href="style.css">
     </head>
     <body>
       <h1>My dashboard</h1>
       <p>This page and its colors came from the public folder.</p>
     </body>
   </html>
   ```

   The `<link>` line tells the browser to fetch the style sheet `style.css` as well.

3. Next to `index.html`, in the same `public` folder, make a file named `style.css`, with this in it:

   ```css
   body {
     font-family: sans-serif;
     background: #fff5e9;
     color: #461b10;
   }
   ```

4. Open `src/main.rs`, delete everything in it, and paste in this program:

   ```rust
   // Bring in the two parts of Pocillator that this program uses.
   use pocillator::Settings;
   use pocillator::files_in;

   // Start tokio's runtime, and run `main` inside it.
   #[tokio::main]
   async fn main() -> Result<(), Box<dyn std::error::Error>> {
       // Read every file in the folder named "public" into memory, once.
       let files = files_in("public")?;

       // Set up the server with those files. Try port 8080 first, then 8081, then 8082.
       let server = Settings::new(files).ports([8080, 8081, 8082]).bind()?;

       // Tell the person at the terminal where to look, and how to stop.
       println!("Open this address: http://127.0.0.1:{}/index.html", server.port());
       println!("Press Ctrl+C to stop.");

       // Answer requests until someone presses Ctrl+C.
       server.run(tokio::signal::ctrl_c()).await;

       // Say goodbye, and end without an error.
       println!("Stopped.");
       Ok(())
   }
   ```

   The only new part is `files_in("public")`, which reads the folder.

5. Run `cargo run` from the `my-pages` folder, and open the address it prints.

   **What you should see:** the heading "My dashboard" in dark brown, on a cream background. To show the
   page, your browser made two requests: first one for `index.html`, and then, when it read the `<link>` line, one for
   `style.css`.

6. Press Ctrl+C to stop the program.

### How a folder is read

- **All the files, once, at the start.** `files_in` reads the files in the folder, and in the folders inside
  it, into memory before the server starts. After that, Pocillator doesn't read the disk again.
- **A file's path is its place in the folder.** `public/index.html` is at `/index.html`, and
  `public/pictures/cat.png` would be at `/pictures/cat.png`. Paths are **case-sensitive**: upper and lower case must match exactly.
- **A file's type comes from the end of its name**, its **extension**, such as `.html` or `.png`. When
  Pocillator doesn't know an extension, it gives the file the type `application/octet-stream`, which just means "some bytes".
- **Some things are left out:**
  - hidden files and folders, whose names start with a dot, such as `.env`;
  - **symlinks** (short for "symbolic links"): shortcuts that point to a file somewhere else. Pocillator never
    follows one, so it only serves files that are really inside the folder;
  - anything that is neither a file nor a folder.
- **The folder is looked for in the current directory.** `files_in("public")` looks for `public` in the
  **current directory**: the folder your terminal is in when you start the program. That's why you run `cargo run` from `my-pages`.
- **There are no index pages.** Many web servers send a folder's `index.html` when you ask for the folder
  itself, but Pocillator doesn't, so asking for `http://127.0.0.1:8080/` gets "not found". Always ask for the
  file itself, such as `/index.html`.

<details>
<summary>The file extensions Pocillator knows, and the type it sends for each</summary>

Upper and lower case in the extension don't matter here: `.PNG` gets the same type as `.png`.

| Extension | Type |
|---|---|
| `.html`, `.htm` | `text/html; charset=utf-8` |
| `.css` | `text/css; charset=utf-8` |
| `.js`, `.mjs` | `text/javascript; charset=utf-8` |
| `.txt` | `text/plain; charset=utf-8` |
| `.md` | `text/markdown; charset=utf-8` |
| `.csv` | `text/csv; charset=utf-8` |
| `.json`, `.map` | `application/json` |
| `.webmanifest` | `application/manifest+json` |
| `.xml` | `application/xml` |
| `.pdf` | `application/pdf` |
| `.wasm` | `application/wasm` |
| `.svg` | `image/svg+xml` |
| `.png` | `image/png` |
| `.jpg`, `.jpeg` | `image/jpeg` |
| `.gif` | `image/gif` |
| `.webp` | `image/webp` |
| `.avif` | `image/avif` |
| `.ico` | `image/vnd.microsoft.icon` |
| `.woff` | `font/woff` |
| `.woff2` | `font/woff2` |
| `.ttf` | `font/ttf` |
| `.otf` | `font/otf` |
| `.mp3` | `audio/mpeg` |
| `.m4a` | `audio/mp4` |
| `.ogg` | `audio/ogg` |
| `.wav` | `audio/wav` |
| `.mp4` | `video/mp4` |
| `.webm` | `video/webm` |
| anything else | `application/octet-stream` |

</details>

## Changing the settings

`Settings::new(files)` starts with safe defaults, but you can change them. To change one, add a line between `Settings::new(...)` and
`.bind()`, the way the examples add `.ports(...)`.

| Setting | What it does | Default |
|---|---|---|
| `ports` | The ports to try, in order. The first free one is used. | None: your computer picks any free port |
| `base_path` | A first part that every address must begin with, such as `my-dashboard`. It can have more than one part (`app/v1`), with no slash at either end. | None: files are right at the top, as in `/index.html` |
| `header` | Adds a header to every response, or replaces a default one that has the same name. | Five safe headers (see below) |
| `max_head_bytes` | The longest head of a request, in bytes. A longer one gets "not found". | 8,192 bytes |
| `max_connection_time` | How long a connection may last, from start to end, including sending the response. | 5 seconds |
| `max_connections` | The most connections handled at once. The next one waits in line until one ends. | 16 |
| `client_backlog` | How many connections may wait in that line. Linux lets one more than this number wait. | 16 |
| `accept_retry_pause` | How long to pause when Linux fails to accept a new connection, before trying again. | 250 milliseconds |
| `on_accept_failure` | A function of yours to call when accepting a connection fails. | None |

From version 1.0 on, these defaults won't change.

<details>
<summary>An example that changes three settings</summary>

This version of the folder example sets the ports, a base path and a longer time limit. Paste it into
`src/main.rs`, run `cargo run`, and open the address it prints.

```rust
// Bring in what this program uses: a way to write lengths of time, and two parts of Pocillator.
use std::time::Duration;

use pocillator::Settings;
use pocillator::files_in;

// Start tokio's runtime, and run `main` inside it.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read every file in the folder named "public" into memory, once.
    let files = files_in("public")?;

    // Set up the server, with three settings changed.
    let server = Settings::new(files)
        // Try port 8080 first, then 8081, then 8082.
        .ports([8080, 8081, 8082])
        // Every address must start with /my-dashboard/.
        .base_path("my-dashboard")
        // Let each connection last up to 30 seconds, instead of 5.
        .max_connection_time(Duration::from_secs(30))
        .bind()?;

    // Tell the person at the terminal where to look, and how to stop.
    println!("Open this address: http://127.0.0.1:{}/my-dashboard/index.html", server.port());
    println!("Press Ctrl+C to stop.");

    // Answer requests until someone presses Ctrl+C.
    server.run(tokio::signal::ctrl_c()).await;

    // Say goodbye, and end without an error.
    println!("Stopped.");
    Ok(())
}
```

Now the page is at `/my-dashboard/index.html`, and `/index.html` gets "not found".

</details>

<details>
<summary>The five default headers, and what they ask of the browser</summary>

An **origin** is the first part of a URL, up to and including the port, such as `http://127.0.0.1:8080`. A
different port makes a different origin, even on the same computer.

| Header | Default | What it asks |
|---|---|---|
| `Cache-Control` | `no-store` | Don't keep a copy of this file. Ask for it again each time. |
| `X-Content-Type-Options` | `nosniff` | Trust the file type the server gave. Don't guess it from what's in the file. |
| `Referrer-Policy` | `origin` | When a page links somewhere else, tell that site only the origin, not the full address. |
| `Cross-Origin-Resource-Policy` | `same-origin` | Only pages from this same origin may use this file as a picture, a script, a style sheet and so on. |
| `X-Frame-Options` | `SAMEORIGIN` | Only pages from this same origin may show this page inside a **frame** (a page shown inside another page). |

If pages from another origin (another port, for example) need to use your files or show your pages in a frame,
your program has to replace the last two.

`bind` refuses a header that isn't legal (one with a line break in it, for example), a header given twice (even
with different upper and lower case), and the four headers that only Pocillator decides: `Content-Type`,
`Content-Length`, `Connection` and `Transfer-Encoding`.

</details>

To read the full documentation of each setting, run this from your project folder. The command opens the
documentation in your browser:

```sh
cargo doc --open --package pocillator
```

## Common questions and stumbling blocks

### When something doesn't work

| What you see | Why | What to do |
|---|---|---|
| "Not found", or an empty page, at `http://localhost:8080/...` | The browser puts the name `localhost` in the `Host` header, and Pocillator only answers to `127.0.0.1` | Use `http://127.0.0.1:8080/...` instead |
| "Not found" at `http://127.0.0.1:8080/` | There are no index pages: a bare `/` isn't a file | Add the file's name: `/index.html` |
| A file you added or changed doesn't show up | Files are read once, at the start | Stop the program (Ctrl+C) and run it again |
| The program stops with `Error: AllPortsTaken` | Other programs are using every port in your list. Maybe a copy of your own program is still running in another terminal. | Stop the other program, add more ports to the list, or leave out `.ports(...)` to let your computer pick a free one |
| The program stops with `Error: FolderError { path: "public", cause: Os { code: 2, kind: NotFound, message: "No such file or directory" } }` | There is no folder named `public` in the folder your terminal is in | Run `cd my-pages` first, or check the folder's name |
| A page shows, but without its picture or its colors | The browser asked for a file that isn't there under that exact name: a typo, a different upper or lower case, or a file that was left out (hidden, or a symlink) | Check the name in your page against the file in the folder |
| A large file stops partway | Each connection has a time limit, 5 seconds unless you change it | Keep files small, or raise `max_connection_time` |
| Building fails with "Pocillator only supports Linux for now" | Your computer runs Mac or Windows | It only works on Linux for now |

### Why doesn't `localhost` work, when it means the same computer?

`localhost` is a name that usually points at `127.0.0.1`. But a browser sent to `http://localhost:8080/` writes
the name `localhost` in its `Host` header, and Pocillator only answers when the `Host` header says exactly
`127.0.0.1` and its port. We made this check strict on purpose, because that's what turns away the DNS rebinding attack
described in [What it protects you from](#what-it-protects-you-from). So always write your addresses with
`127.0.0.1`.

### Why doesn't a file I added to the folder show up?

Pocillator reads the folder once, when your program sets up the server, and keeps the files in memory. Since it
never looks at the disk again, it doesn't notice new or changed files, so stop your program and run it again.
Pocillator tells the browser not to keep copies (not to cache, through the `Cache-Control` header), so a reload then shows the
new version.

### Can I use port 80?

Not with a browser. Port 80 is the usual port for `http://`, so browsers leave it out of the `Host` header. The
header then says just `127.0.0.1`, without the port, and Pocillator answers "not found". Pick another port
instead, such as 8080.

### What happens if the port I asked for is already taken?

Pocillator tries the ports in your list in order, and uses the first one that's free. If all of them are taken,
`bind` returns an error that says so, and the example programs stop with `Error: AllPortsTaken`. If you give no
ports at all, your computer picks any free one, and `server.port()` tells you which.

### My file's name has a space in it. How do I ask for it?

In a URL, a space is written `%20`, so `my notes.txt` is at `/my%20notes.txt`. (This is called
**percent-encoding**.) Browsers do this for you: you can type the space, or write a link with it, and the
browser sends `%20`. Letters with accents are handled the same way. But a request that sends a plain space gets
"not found". A `+` stays a `+`; it doesn't stand for a space.

### Can I serve large files, like videos?

Pocillator isn't made for that. It keeps each file in memory the whole time. Each connection also has a time
limit, so if the browser hasn't received the whole file by then, the file gets cut off. It's meant for small
files: pages, style sheets, scripts, icons and pictures.

### Which computers does it run on?

Only on Linux, and only on Intel, AMD and ARM processors, for now; on any other system it won't build. Pocillator does
build for ARM, but so far we've only run it on Intel and AMD, so if you try it on ARM, please tell us how it
goes. [docs/future.md](docs/future.md) lists what may come later.

### Why does every mistake get the same "not found"?

So that the answer never gives anything away. A wrong address, a wrong `Host` header, a request that isn't a
`GET`, a request for a folder: they all get the very same answer. That way, someone trying addresses one by one
can't tell "there's something here, but you can't have it" from "there's nothing here".

### Can other people on my Wi-Fi see my pages?

No. Pocillator only answers at `127.0.0.1`, which other computers can't reach.

## Glossary

| Word | What it means |
|---|---|
| 127.0.0.1 | The address every computer uses to talk to itself |
| 404 | The number of the "not found" answer |
| Address (IP address) | The number other computers use to reach a computer |
| Async | Code that can wait for many things at once without freezing |
| Async runtime | The part that runs async code and switches between its waiting jobs; tokio provides one |
| Base path | A first part that every address must begin with, such as `my-dashboard` |
| Browser | The app you visit websites with, such as Firefox, Chrome or Safari |
| Build | Turn code into something the computer can run |
| Byte | The small unit that computers store data in; one plain letter takes one |
| Cache | Keep a copy of a file to use again instead of asking for it again |
| Cargo | Rust's tool for managing projects: it makes, builds and runs them, and downloads libraries |
| Case-sensitive | When upper and lower case must match exactly |
| Character encoding | A way of storing letters as bytes; UTF-8 is the usual one |
| Command | An instruction you type into a terminal and run with Enter |
| Comment | A note for people in the code, after `//`; Rust ignores it |
| Compiler | The tool that turns code into a program your computer can run |
| Connection | What a browser opens to a server before it sends a request; the request and the response go over it |
| curl | A command that makes a request and prints the response |
| Current directory | The folder your terminal is in when you start a program |
| Dependency | A library that your code relies on |
| Directory | Another word for a folder |
| Directory listing | A page that lists a folder's contents; Pocillator never makes one |
| Disk | Where your computer stores files for good |
| DNS | The Domain Name System, which turns names like `example.com` into number addresses |
| DNS rebinding | An attack where a website points its own name at your computer |
| Extension | The end of a file's name, such as `.html`, which tells Pocillator its type |
| Feature | An optional part of a library that you can turn on |
| File type (content type) | A label that tells the browser what kind of file it's getting |
| Frame | A page shown inside another page |
| Function | A named piece of code that does one job |
| GET | A request that means "please send me this" |
| Head of a request | Its first line plus its headers |
| Header | An extra line of information in a request or a response |
| HTML | The language web pages are written in |
| HTTP | The language browsers and web servers use to talk |
| HTTPS | The kind of web address whose traffic is encrypted, so that only the two ends can read it |
| Library | Ready-made code that you add to your own program |
| Linux | An operating system, like Windows or macOS |
| localhost | The everyday name for your computer's own address, 127.0.0.1. Pocillator doesn't answer to the name itself: in an address, write `127.0.0.1` |
| Loopback address | The address that always means "this very computer": 127.0.0.1 |
| Manifest | A project's description; for a Rust project, its `Cargo.toml` |
| Memory | The computer's fast working space, where running programs keep what they use |
| Memory safety | Being free of mistakes in how a program uses memory; Rust's checks give programs this |
| MSRV | Minimum supported Rust version: the oldest Rust a library works with |
| Operating system | The base software that runs a computer |
| Origin | The first part of a URL, up to and including the port |
| Path | The part of a URL that says which file you want |
| Path traversal | An attack that tricks a server into reading files it shouldn't |
| Percent-encoding | How a URL writes characters such as a space: a space becomes `%20` |
| Port | A number from 1 to 65535 that picks out one program on a computer |
| Process | A program while it runs |
| Processor | The chip that runs programs |
| Range request | A request for only part of a file |
| Request | A browser's question: "please send me this" |
| Response | A web server's answer |
| Rust | The programming language Pocillator is written in |
| rustup | The tool that installs Rust and keeps it up to date |
| Script | A small program that runs inside a web page |
| Source code | A program's text, as people write it |
| Static | Of files: they don't change while your program runs |
| Status code | The number a response starts with, such as 200 or 404 |
| Style sheet | A file (a CSS file) that sets how a page looks |
| Symlink | A shortcut that points to a file somewhere else |
| Terminal | A text-based window where you type commands |
| tokio | A Rust library that provides an async runtime |
| `unsafe` | The keyword that tells Rust to turn off some of its checks on how a program uses memory |
| URL | The full address you type into a browser |
| UTF-8 | The usual way of storing letters as bytes |
| Web server | Software that answers requests for pages |

## Why it's called Pocillator

"Pocillator" is Latin for a cupbearer: the servant who brings each guest their cup. As such, Pocillator is a small, simple helper that serves files from inside a program, so a servant is the right namesake. Just as a cupbearer serves only the guests at the table, Pocillator hands files only to programs on your own computer. The
logo shows this too: a servant's hand holding out a tray, with a browser window on it.

## Read more

| | |
|---|---|
| [docs/spec.md](docs/spec.md) | Everything it does, and what it leaves out |
| [docs/adr/](docs/adr/) | Why it works the way it does, with one short note for each decision |
| [docs/measures.md](docs/measures.md) | How we measure it: size, memory, speed, and how well it holds up under attack |
| [docs/future.md](docs/future.md) | What may come later. None of it is promised |
| [SECURITY.md](SECURITY.md) | How to report a security problem |

## Working on it

This part is for people who want to change Pocillator itself, not just use it.

Before you send a change, please run `./check` from the project's folder. The script runs all the **tests** (small
programs that check that the code does what it should) and our other checks, including the tests on the oldest
version of Rust we support (our **MSRV**, or minimum supported Rust version). If you're missing a tool that `./check` needs, it tells you which one.
When all is well, it ends with `ok: every check passed`.

`./measure` measures how large Pocillator is, how much memory it uses, and how fast it is.

You don't need to pick a version of Rust yourself, because the file `rust-toolchain.toml` names the one we use
and rustup installs it for you.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
