---
name: write-rust-lesson
description: Write or change a lesson in the rust-lessons project — a runnable Rust test file that teaches one concept as a ladder of small steps, each a simple idea explained in 1–3 lines then code to play with, with <-BREAKPOINT markers and TRY lines that show compiler errors. Use whenever asked to add a lesson, explain a Rust concept "as a lesson/test", break a lesson down further, or rework an existing one.
---

# Writing a lesson

A lesson is **one test file that teaches one concept as a ladder of small steps**. The student learns best from a
simple idea explained briefly, then code to play with, then the next idea grown on top of it. Never a big block of
text followed by code. Readability always beats DRY. Example: `tests/l02_structs_and_methods.rs`.

## Where it goes
- `tests/l<NN>_<concept>.rs`, NN = the number in the README index (`l02_structs_and_methods.rs`). Each file is its
  own test crate, so it runs alone with `cargo test --test l<NN>_<concept>`.
- Add or update the lesson in the `README.md` index, in reading order.
- A dependency a lesson needs (e.g. `thiserror`) goes in `[dev-dependencies]`.
- **The project knows nothing outside itself.** No product names, services, tickets or company code. Use neutral
  examples (rooms and keys, jobs, documents, books, shops).

## The file header: short
A `//!` block of at most ~7 lines:
1. `LESSON <N>: <concept>.`
2. `TLDR:` 1–3 lines that make sense on their own later.
3. How to use: go test by test; green arrow (Debug for breakpoints); what `TRY:` lines are.

No tables, no syntax list, no "what you need to know first" essay. Those ideas go into the steps where they're used.

## The steps: one test each
- **One small idea per test.** Number them in order: `/// 3. mut on the variable lets you change fields.` above
  `fn t3_mut_on_the_variable_lets_fields_change()`. About 5 tests per lesson. Keep the pace up: a step can
  carry a little more (a couple of related lines), and nothing trivial gets a step of its own.
- **Explain the idea in 1–3 comment lines at the top of the test, then the code.** Plain words. If Scala (or
  Python/TypeScript) has the same thing, say so in a few words in that comment ("like a companion object's `apply`").
- **Grow the same concept.** Each test adds exactly one idea to the one before, until the whole concept is covered.
- **Each test stands alone.** Define the struct, `impl` or function it needs inside the test, with only the features
  learned so far, so the student sees it grow. Repeating a struct in several tests is fine.
- **Print the interesting value** with `println!` and mark that line `// <-BREAKPOINT`. 1–2 per test.
- **`assert_eq!` the values** that are the point of the step. Read every field somewhere, or the compiler warns
  "field is never read" (`Debug` and `==` don't count).
- **`TRY:` lines** after the code: what to change, the error code and its message as the compiler prints it (a struct
  inside a test is named `...::Order` in errors). Check each one is real: make the change in a scratch copy and run
  `cargo test --no-run --test ...`.
- **Using a later feature early** (e.g. `&self` before borrowing): one bracket line, naming the lesson that covers it.
- **End the file** with one `// WANT MORE? Ask for: ...` line listing what was left out.

## Code rules
- **Type annotations on every `let`** (`let count: i32 = 5;`) and on closure params, even where Rust can infer them.
  A lesson about type inference is the exception.
- `cargo test` and `cargo clippy --all-targets` must be clean (no warnings) before you hand a lesson over.

## Comment style
- Talk to the reader as "you". Short sentences, plain words.
- Ask the question the reader is asking, then answer it ("You'd think 84. It's still 42!").
- Give real values in comments ("250 * 4 = 1000").
- Explain jargon in brackets the first time.
