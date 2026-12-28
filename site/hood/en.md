rio is an interpreted, declarative language. This page is its technical README: what it is, what happens to a `.rio` file, what is generated from it and how the program was made.

## At a glance

| | |
|---|---|
| Paradigm | Declarative, with imperative blocks in `action` and `function` |
| Execution | Interpreted, walking the tree. No compilation and no bytecode |
| Types | Inferred from names when the file is read, checked while it runs |
| Written in | Rust. The interface is plain JavaScript and CSS |
| Source | One UTF-8 `.rio` file, structured by indentation |
| Data | SQLite, encrypted with SQLCipher |
| Runs on | Windows, Linux and the browser, with WebAssembly |

@map

## Does .rio become Rust?

No. No Rust is written and nothing is compiled when you open an app. The Rust was compiled once, when rio itself was built, and what it does is read `.rio` files.

Each line becomes a value of types that already exist inside the program. This line of an app:

@line

becomes this, in memory. It is the real output of the parser:

@memory

From then on, an interpreter walks that tree each time it needs the answer. It is what Python does with its bytecode, one step simpler: rio runs the tree itself.

## What is generated from a .rio file

| When | What appears | Where |
|---|---|---|
| The file opens | The tree of the app | Memory only |
| It first runs | A database, with a table for each `data`, and its key | The data folder of your user |
| A screen is drawn | JSON describing the screen, which becomes HTML and CSS | The window |
| You export for Windows | An `.exe`: rio with your code at the end | Where you choose |
| You export for Linux | An `.AppImage`, made the same way | Where you choose |
| You export for the web | HTML, CSS, JavaScript and the engine in WebAssembly | One file, or a `.zip` |

There is no project folder, no `node_modules` and no generated source code. Your code goes along as it is, and is interpreted there too.

## How it was made, and why

| Choice | Why |
|---|---|
| Interpreter instead of compiler | A change appears as soon as you save, and nobody needs to install a toolchain |
| Rust | One program without a runtime, with safe memory, that also compiles to WebAssembly |
| Parser written by hand | Error messages that say what to write instead, which is what an AI needs to correct itself |
| The web view of the system | Real text, forms and accessibility, without shipping a browser |
| SQLite in one file | Nothing to install or configure, and a power cut doesn't corrupt it |
| Kinds inferred from names | Fewer lines to write, and fewer to read |

## Architecture

The program has two halves. The engine only knows the language: it receives source code and records, and gives back a description of the screen. While it calculates, it reaches the outside only by one trait, `Host`, implemented by the session of the open app.

Under the session, four modules touch the computer: storage, keys, network and API. The browser version replaces those four and keeps everything else.

@source src/run.rs pub trait Host {

## Lines and tokens

Indentation is the structure. Each line becomes a node, and what is indented under it becomes its children. A line goes on while a bracket or a `"""` is open, so a long call needs no special mark.

Tabs are refused, and nesting has a limit, so a strange file ends in a message and not in a stack overflow.

At this stage there are no keywords: a `Word` may be a name or a keyword, and only its place decides.

@tokens
@source src/syntax.rs pub struct Line {

## The parser

It is written by hand, as recursive descent: one function for each level of precedence, from `or` down to `.name`. There is no generator and no parser library.

Comparisons don't chain, so `a < b < c` is an error instead of a surprise. A lone `=` inside a calculation has a message of its own.

@tree
@grammar
@source src/syntax.rs fn mul(&mut self)

## Inferred kinds

A second pass gives a kind to each field. An explicit kind wins. Without one, the last word of the name decides, in English or Portuguese: `due_date` and `data_vencimento` are dates.

A name that is the plural of another `data` becomes a relation. `tasks` in a project is a list of `task`, irregular plurals included.

@source src/lang.rs fn kind_from_name(
@source src/lang.rs fn is_plural(

## The interpreter

`eval` walks the tree and gives a `Value`. A calculated field has no column: reading it runs its expression with that record in sight, so it can't be out of date.

Relations use an index made the first time it is needed and dropped when the records change. That makes `sum(tasks.hours)` for every project linear, and not quadratic.

Two limits protect the window: 30 million steps for each run and 200 levels of calls. A field that depends on itself stops at the second one.

@source src/value.rs pub enum Value {
@source src/run.rs fn of_record(
@source src/run.rs fn children(

## From the tree to the screen

The page never receives code from the app. A button arrives with a number. The expression behind it and its local variables stay in Rust, in a table remade each time the screen is drawn. A number that isn't there is refused.

The page talks to Rust by a protocol of the window itself, so there is no port open. `X-Seen` says the last version the page has, and records only travel when there is a newer one.

There is no virtual DOM. The new screen is built and compared with the one on display, and what is being typed isn't touched.

@wire
@source src/ui/parts.js function morph(

## The database

Each app has a SQLite file. The `data` blocks are compared with the tables that exist, and only what is missing is created. Before changing a table, rio copies the file.

Columns have no type, because the kind belongs to the code and may change. A field taken out of the code leaves its column alone. A relation is a column with the name of the owner, like `_project`.

Records are read once and stay in memory. `PRAGMA data_version` tells when another window wrote to the file.

@tables
@source src/store.rs fn connect(

## Keys

SQLCipher encrypts the file with a random key of 256 bits. The key is kept next to it, in layers: Argon2id with 128 MB if there is a password, and then the protection of the system.

On Windows that is DPAPI, tied to the user. The extra entropy is a hash of the app, the file and the computer, so a key copied to another place doesn't open. On Linux, the last layer is a key that only the user can read, which is weaker.

A copy to take away is another format, that depends only on the password.

@lock
@source src/vault.rs fn seal_about(
@copy

## The network

`connects` is a list of hosts, checked on every request and not only on the first. Credentials in the address are refused, and plain HTTP only works for this computer.

The permission is kept with the exact list the person accepted. If the code asks for one more host, the answer no longer counts and rio asks again.

@source src/net.rs pub fn allowed(
@source src/session.rs fn wants(

## Exported files

An exported app is rio itself with the app at the end. When it starts, it reads its last 16 bytes: a size and a mark. If the mark is there, it opens that app instead of the editor.

An `.AppImage` usually has a runtime that mounts a disk with FUSE. Here the ELF is already the whole program, so nothing is mounted. The SquashFS only exists for the tools that look for an icon and a `.desktop`, and rio writes it byte by byte, even on Windows.

@exe
@image
@source src/program.rs pub fn embedded(

## WebAssembly

The engine is compiled to `wasm32-wasip1` from the same files, included by path. Only four modules are replaced: storage in memory, no vault, no API, and requests made by the browser.

There is no `wasm-bindgen`. The border is three functions and one line of JSON. The answer comes in a `u64`, with the address in the high half and the size in the low half.

@modules
@source site/engine/src/lib.rs pub unsafe extern "C" fn ask(
@call

## Dependencies

| Part | Uses |
|---|---|
| Window | `tao` and `wry`, over WebView2 and WebKitGTK |
| Database | `rusqlite` with SQLCipher |
| Encryption | `argon2`, `chacha20poly1305`, `sha2`, `getrandom` |
| HTTP | `ureq` to ask, `tiny_http` to answer |
| Interface | JavaScript and CSS, with no framework |

The source is at https://github.com/gustavocoimbradev/rio, under the MIT license.
