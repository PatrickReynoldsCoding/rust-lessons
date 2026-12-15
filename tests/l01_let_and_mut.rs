//! LESSON: `let` and `let mut`, how Rust names a value and when it lets you change it.
//! TLDR: `let` is Scala's `val` (can't change). `let mut` is `var`. Unlike Scala, you may `let` the same
//! name again ("shadowing"): that makes a NEW variable, it doesn't change the old one.
//!
//! THE MAIN IDEA
//! A variable is a label on a value. With plain `let` the label is glued down: the compiler refuses to
//! let you change the value. To change it, you must say so up front with `mut` (mutable). So when you
//! read Rust and see no `mut`, you know that value never changes. The safe choice is the default; the
//! risky one is the one you have to type.
//!
//! FROM SCALA
//! | Scala                     | Rust                        |
//! |---------------------------|-----------------------------|
//! | `val count: Int = 5`      | `let count: i32 = 5;`       |
//! | `var count: Int = 5`      | `let mut count: i32 = 5;`   |
//! | `s"count = $count"`       | `"count = {count}"`         |
//! | same name twice: error    | same name twice: shadowing  |
//! `i32` is a 32-bit whole number, like Scala's `Int`. Rust names number types by size: `i64`, `u8`
//! (u = unsigned, no minus), `f64` (a Double).
//!
//! THE SYNTAX
//! - `let name: Type = value;` a value you can't change.
//! - `let mut name: Type = value;` a value you can change.
//! - `println!("count = {count}")` prints. `{count:?}` prints the debug form (text gets quotes).
//! - `assert_eq!(left, right)` fails the test if they differ.
//!   The `!` means a macro (code that writes code). For now, read `!` as "built-in helper".
//!
//! WHAT YOU NEED TO KNOW FIRST
//! Nothing. This is the first lesson.
//!
//! HOW TO RUN AND DEBUG
//! - Green arrow next to a `fn` (one test) or at the top of the file (all three). Pick Debug to stop on
//!   breakpoints.
//! - Terminal: `cargo test --test l01_let_and_mut`
//! - Put a breakpoint on each line marked `<-BREAKPOINT`, then look at the Variables pane.
//!
//! TRY BREAKING IT
//! Lines marked `// TRY:` are commented out on purpose. Uncomment one, run, read the error, put it back.
//! The compiler is your main teacher in Rust. Its errors say what's wrong and often how to fix it.
//!
//! WANT MORE?
//! - `const` (a fixed value for the whole program)
//! - leaving the types out (Rust infers them, like Scala)
//! - what happens when a number gets too big for its type (overflow)

/// 1. Plain `let` gives you a value you can't change, like Scala's `val`.
#[test]
fn t1_let_cannot_change() {
    // Step 1: make a variable. No `mut`, so it's fixed.
    let count: i32 = 5;
    println!("count = {count}"); // <-BREAKPOINT

    // TRY: uncomment the next line. You'd think it sets count to 6. It doesn't even compile:
    // error E0384 "cannot assign twice to immutable variable `count`".
    // Read the help line too: it suggests the fix ("consider making this binding mutable").
    // count = 6;

    // assert_eq!(count, 5);
    // In short: no `mut`, no change. Same as `val`.
}

/// 2. `let mut` gives you a value you can change, like Scala's `var`.
#[test]
fn t2_let_mut_can_change() {
    // Step 1: `mut` says "this one will change".
    let mut count: i32 = 5;
    println!("start: count = {count}"); // <-BREAKPOINT

    // Step 2: change it twice. 5 + 1 = 6, then 6 * 10 = 60.
    count += 1;
    count *= 10;
    println!("after: count = {count}"); // <-BREAKPOINT
    assert_eq!(count, 60);

    // Note: if you write `mut` and never change the value, the compiler warns
    // "variable does not need to be mutable". It keeps `mut` honest, so `mut` always means something.

    // TRY: make a `let mut` that you never change, run, and find that warning in the output.

    // In short: `let mut` is `var`. You have to ask for it, and the compiler checks you needed it.
}

/// 3. `let` the same name again: a new variable, not a change ("shadowing").
#[test]
fn t3_let_again_makes_a_new_variable() {
    // Goal: see shadowing. In Scala, `val input` twice in the same block is an error. In Rust it's
    // allowed, and common.

    // Step 1: some text, as it came in from a user.
    // (`&str` is a piece of text. Lesson 8 explains the `&`.)
    let input: &str = "42";
    println!("input is text:     {input:?}"); // <-BREAKPOINT

    // Step 2: `let` the same name again. This is a NEW variable, and it has a new type: i32.
    // (`parse` turns text into a number. It can fail, so it gives back a Result, Rust's `Either`.
    // `unwrap` says "give me the number, crash if it failed". Lesson 4 handles failure properly.)
    let input: i32 = input.parse().unwrap();
    println!("input is a number: {input:?}"); // <-BREAKPOINT
    // See the quotes go? `{:?}` shows "42" for text and 42 for a number.
    assert_eq!(input + 1, 43);

    // Step 3: a shadow inside `{ }` only lasts until the `}`.
    {
        let input: i32 = input * 2;
        println!("inside the block:  {input}"); // <-BREAKPOINT
        assert_eq!(input, 84);
    }

    // You'd think input is 84 now. It's still 42! The block's `input` was a different variable,
    // and it ended at `}`. Nothing was changed, so nothing needed `mut`.
    println!("after the block:   {input}"); // <-BREAKPOINT
    assert_eq!(input, 42);

    // Why is this useful? You keep one good name while the value changes shape, instead of making up
    // `input_text` and `input_number`.

    // In short: `let` again = a new variable (it can even change type). `mut` = the same variable, changed.
}
