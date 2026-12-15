---
name: write-rust-lesson
description: Write or change a lesson in the rust-lessons project — a runnable Rust test file that teaches one concept with a header, step-by-step comments, <-BREAKPOINT markers, TRY lines that show compiler errors, and typed bindings. Use whenever asked to add a lesson, explain a Rust concept "as a lesson/test", break a lesson down further, or rework an existing one.
---

# Writing a lesson

A lesson is **one test file that teaches one concept**. The student runs it, reads what it prints, steps through it
in the RustRover debugger, and uncomments `// TRY:` lines to see compiler errors. Readability always beats DRY.

## Where it goes
- `tests/l<NN>_<concept>.rs`, NN = the number in the README index (`l01_let_and_mut.rs`). Each file is its own test
  crate, so it runs alone with `cargo test --test l<NN>_<concept>`.
- Add or update the lesson in the `README.md` index, in reading order.
- A dependency a lesson needs (e.g. `thiserror`) goes in `[dev-dependencies]`.
- **The project knows nothing outside itself.** No product names, services, tickets or company code. Use neutral
  examples (rooms and keys, jobs, documents, books, shops).

## The file header (a `//!` block at the top)
Sections, in this order:
1. `LESSON: <concept>, <one line on what it's for>`, then `TLDR: ...`: 1–2 lines that make sense on their own later.
2. `THE MAIN IDEA`: the concept in plain words, an everyday picture, and why you'd use it.
3. `FROM SCALA`: a small table or a few lines mapping it to Scala (or Python/TypeScript when that fits better). Say
   where the analogy breaks. Skip it if nothing maps.
4. `THE SYNTAX`: each keyword, method or macro the lesson uses, as written, with one line on what it does.
5. `WHAT YOU NEED TO KNOW FIRST`: earlier lessons, by file name (`l06_ownership.rs`), and which bits matter. If it's
   small and only needed here, explain it in this file instead.
6. `HOW TO RUN AND DEBUG`: green arrow (Debug for breakpoints), the `cargo test --test ...` command, and "put a
   breakpoint on each line marked <-BREAKPOINT".
7. `TRY BREAKING IT`: how the `// TRY:` lines work (only if the lesson has some).
8. `WANT MORE?` (optional): scenarios left out on purpose, as things the student can ask for.

## The tests
- **Few scenarios.** 1–3 tests, simplest first, each adding one thing. The rest goes under `WANT MORE?`.
- **Name tests by what they show, numbered** so they sort in order: `fn t1_let_cannot_change()`, with a `///` line
  above: `/// 1. Plain let gives you a value you can't change.`
- **Comment every step**: what it does and why. Use `// Step 1:` for the main beats.
- **Print values as they change** with `println!`. Output shows by default (`.cargo/config.toml`).
- **Mark breakpoints** with `// <-BREAKPOINT` on the print lines that show a new value or a surprise. 2–5 per test.
- **TRY lines** are Rust's best teacher: a commented-out line that doesn't compile (or warns), with the error code and
  message quoted above it (`error E0382 "borrow of moved value"`). Check the quoted error is real: uncomment it, run
  `cargo test --test ...`, put it back.
- **Asserts only when they teach.** If the values are the lesson (5 → 6 → 60), `assert_eq!` them.
- **End each test with the lesson in one line**: `// In short: ...`.
- **No hidden logic.** No shared helper modules. A small local `fn` or `struct` inside the test, right above where it's
  used, is fine. Say so in its comment ("written out here so you can see all of it").

## Code rules
- **Type annotations on every `let`** (`let count: i32 = 5;`) and on closure params, even where Rust can infer them.
  The student is learning the types. A lesson about type inference is the exception.
- `cargo test` and `cargo clippy --all-targets` must be clean before you hand a lesson over.
- Use a feature only after the lesson that teaches it. If you must use one early (e.g. `unwrap` in lesson 1), explain
  it in brackets in one line and name the lesson that covers it.

## Comment style
- Talk to the reader as "you". Start a test with its goal.
- Ask the question the reader is asking, then answer it ("You'd think 84. It's still 42!").
- Say why. Give real values ("5 + 1 = 6, then 6 * 10 = 60").
- Flag traps with "Note:" or "Be careful". Explain jargon in brackets the first time.
- Link back to earlier steps and lessons ("remember step 1?", "(l06_ownership.rs)").
- End with "In short:".
