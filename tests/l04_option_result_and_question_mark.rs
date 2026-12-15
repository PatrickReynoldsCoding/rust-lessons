//! LESSON 4: Option, Result and `?`.
//! TLDR: no null and no exceptions. A value that might be missing is an `Option` (Some / None), a call that
//! might fail returns a `Result` (Ok / Err). `?` passes an error straight up, like a for-comprehension.
//!
//! How to use: go test by test, top to bottom. Each one adds one idea to the one before.
//! Green arrow next to a `fn` runs it (Debug stops on `<-BREAKPOINT` lines).
//! `TRY:` lines say how to break it: do it, run, read the error, undo.

/// 1. `Option`: Rust has no null.
#[test]
fn t1_option_instead_of_null() {
    // A value that might be missing is `Some(value)` or `None`. It's Scala's `Option`, and it's an ordinary
    // enum like lesson 3's: `enum Option<T> { Some(T), None }`. (`<T>`: "of any type". Lesson 10.)
    fn price_of(item_id: u32) -> Option<u32> {
        match item_id {
            1 => Some(250),
            2 => Some(400),
            _ => None,
        }
    }

    let found: Option<u32> = price_of(1);
    let missing: Option<u32> = price_of(9);
    println!("{found:?} and {missing:?}"); // <-BREAKPOINT

    match found {
        Some(price) => println!("item 1 costs {price}p"),
        None => println!("no item 1"),
    }
    assert_eq!(found, Some(250));
    assert_eq!(missing, None);

    // TRY: add `let doubled: u32 = found * 2;`. Error E0369 "cannot multiply `Option<u32>` by `{integer}`".
    // You must get the value out first. That's the point: you can't forget the None case.
}

/// 2. Option helpers: Scala's names, mostly.
#[test]
fn t2_option_helpers() {
    // You don't always need a `match`. `getOrElse` is `unwrap_or`, `map` is `map`, `isDefined` is `is_some`.
    // `|price: u32| price * 2` is a closure, Scala's `(price: Int) => price * 2`. Lesson 11.
    fn price_of(item_id: u32) -> Option<u32> {
        if item_id == 1 { Some(250) } else { None }
    }

    let price_or_zero: u32 = price_of(9).unwrap_or(0);
    let doubled: Option<u32> = price_of(1).map(|price: u32| price * 2);
    println!("{price_or_zero} and {doubled:?}"); // <-BREAKPOINT
    assert_eq!(price_or_zero, 0);
    assert_eq!(doubled, Some(500));
    assert!(price_of(1).is_some());
}

/// 3. `Result`: Rust has no exceptions.
#[test]
fn t3_result_instead_of_exceptions() {
    // A call that can fail returns `Ok(value)` or `Err(error)`. It's Scala's `Either`: `Ok` is `Right`,
    // `Err` is `Left`. The error is a normal value, often your own enum.
    #[derive(Debug, PartialEq)]
    enum StockError {
        NoneLeft,
        TooMany { asked: u32, left: u32 },
    }

    // Takes `asked` items from a shelf with `left` items. Gives back how many are left after.
    fn take(asked: u32, left: u32) -> Result<u32, StockError> {
        if left == 0 {
            Err(StockError::NoneLeft)
        } else if asked > left {
            Err(StockError::TooMany { asked, left })
        } else {
            Ok(left - asked)
        }
    }

    let results: [Result<u32, StockError>; 3] = [take(3, 10), take(20, 10), take(1, 0)];
    for result in results {
        // (`for x in list`: like Scala's `for (x <- list)`.)
        match result {
            Ok(left_after) => println!("ok, {left_after} left"), // <-BREAKPOINT
            Err(StockError::TooMany { asked, left }) => println!("asked for {asked}, only {left} left"),
            Err(StockError::NoneLeft) => println!("none left"),
        }
    }
    assert_eq!(take(3, 10), Ok(7));
    assert_eq!(take(20, 10), Err(StockError::TooMany { asked: 20, left: 10 }));

    // TRY: add `take(3, 10);` on a line of its own. Warning "unused `Result` that must be used".
    // Rust won't let an error vanish quietly.
}

/// 4. `?`: on an error, return it now.
#[test]
fn t4_question_mark_passes_errors_up() {
    // `take(...)?` means: if it's `Err`, return that error from this function right now; if it's `Ok`,
    // give me the value. Like a Scala for-comprehension over `Either`:
    // `for { afterFirst <- take(first, left); afterSecond <- take(second, afterFirst) } yield afterSecond`
    #[derive(Debug, PartialEq)]
    enum StockError {
        NotEnough,
    }

    fn take(asked: u32, left: u32) -> Result<u32, StockError> {
        if asked > left { Err(StockError::NotEnough) } else { Ok(left - asked) }
    }

    fn take_twice(first: u32, second: u32, left: u32) -> Result<u32, StockError> {
        let after_first: u32 = take(first, left)?;
        let after_second: u32 = take(second, after_first)?;
        Ok(after_second)
    }

    let both_fit: Result<u32, StockError> = take_twice(3, 4, 10); // 10 - 3 = 7, 7 - 4 = 3
    let second_fails: Result<u32, StockError> = take_twice(3, 9, 10); // 7 left, 9 asked: stops here
    println!("{both_fit:?} and {second_fails:?}"); // <-BREAKPOINT
    assert_eq!(both_fit, Ok(3));
    assert_eq!(second_fails, Err(StockError::NotEnough));

    // TRY: remove the `?` after `take(first, left)`.
    // Error E0308 "mismatched types": expected `u32`, found `Result<u32, ...StockError>`.
}

/// 5. `unwrap` and `expect`: get the value or crash.
#[test]
#[should_panic(expected = "the shelf is never empty")]
fn t5_unwrap_and_expect_crash_on_errors() {
    // `unwrap()` means "give me the value, crash if there isn't one" (you saw it in lesson 1). A crash in Rust
    // is a "panic". `expect("...")` is the same, with your message. Fine in tests and quick scripts.
    // `#[should_panic]` above makes this test pass only if it crashes with that message.
    #[derive(Debug)]
    enum StockError {
        NotEnough,
    }

    fn take(asked: u32, left: u32) -> Result<u32, StockError> {
        if asked > left { Err(StockError::NotEnough) } else { Ok(left - asked) }
    }

    let left_after: u32 = take(2, 5).unwrap();
    println!("unwrap on Ok gives {left_after}"); // <-BREAKPOINT

    let never: u32 = take(9, 5).expect("the shelf is never empty"); // panics: "the shelf is never empty: NotEnough"
    println!("you never see this: {never}");
}

// WANT MORE? Ask for: `?` on `Option`, `ok_or` (Option to Result), `and_then` (Scala's `flatMap`), `if let Some(x)`.
