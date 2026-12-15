# rust-lessons

Small, runnable Rust lessons for someone who knows Scala, Python and TypeScript. Each lesson is one test file in
`tests/`. Run it, read what it prints, step through it in the debugger (breakpoint on every line marked
`<-BREAKPOINT`), and uncomment the `// TRY:` lines to see what the compiler says.

## Run
- One lesson: the green arrow at the top of the file in RustRover, or `cargo test --test l01_let_and_mut`.
- All lessons: `cargo test`.
- Output shows without extra flags: `.cargo/config.toml` turns on `--nocapture` and runs one test at a time.

## Studying on two machines
The repo is the only shared state: lessons, progress (`PROGRESS.md`) and the rules for Claude (`CLAUDE.md`).
Pull before you start, push when you stop. Claude does both if you ask it to (CLAUDE.md tells it to).

### Set up a Linux machine (once)
1. Install Rust with rustup: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`, then open a new
   terminal. You also need a C linker: `sudo apt install build-essential` (Debian/Ubuntu) or your distro's equivalent.
2. Install RustRover (JetBrains Toolbox is easiest). It finds the rustup toolchain in `~/.cargo/bin` by itself.
3. Clone with your personal GitHub SSH key: `git clone git@github.com:PatrickReynoldsCoding/rust-lessons.git`
4. Open the folder in RustRover. Check: a green arrow next to each `fn` in `tests/l01_let_and_mut.rs`.
5. Claude Code, so it writes in the same style as on the Mac:
   - `/plugin marketplace add PatrickReynoldsCoding/patrick-reynolds-skills`
   - `/plugin install patrick-reynolds-skills@patrick-reynolds-skills`
   - `echo low-cognitive-load > ~/.claude/writing-style`, then start a new Claude session in the repo.

## Lessons, in reading order

### basics: what looks like Scala
1. [let and mut](tests/l01_let_and_mut.rs): `val` vs `var`, and shadowing.
2. [Structs and methods](tests/l02_structs_and_methods.rs): case classes, `impl`, and why `;` matters.
3. [Enums and match](tests/l03_enums_and_match.rs): sealed traits, but shorter.
4. [Option, Result and `?`](tests/l04_option_result_and_question_mark.rs): no exceptions, no nulls.

### memory: what's new (no garbage collector)
5. [Stack and heap](tests/l05_stack_and_heap.rs): where values live, and why Rust cares.
6. Ownership and moves: every value has one owner.
7. Borrowing: `&` and `&mut`.
8. String vs &str.
9. Lifetimes.

### abstraction
10. Traits and generics: type classes, Rust style.
11. Closures and iterators: collection methods, but lazy.
12. Error types: `thiserror` and `anyhow`.
13. Modules and visibility.

### sharing
14. Box, Rc and RefCell.
15. Threads, Arc and Mutex.
16. Async with tokio, next to ZIO fibers.

### project
17. A small command-line tool (picked later).

## Adding a lesson
Ask Claude. It follows [`.claude/skills/write-rust-lesson/SKILL.md`](.claude/skills/write-rust-lesson/SKILL.md).
