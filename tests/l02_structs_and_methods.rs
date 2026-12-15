//! LESSON 2: structs and methods.
//! TLDR: a `struct` is a case class without the freebies. Methods go in a separate `impl` block.
//! The last line of a function, without a `;`, is its result.
//!
//! How to use: go test by test, top to bottom. Each one adds one small idea to the one before.
//! Green arrow next to a `fn` runs it (Debug stops on `<-BREAKPOINT` lines).
//! `TRY:` lines say how to break it: do it, run, read the error, undo.

/// 1. A struct is a bundle of named fields.
#[test]
fn t1_a_struct_is_a_bundle_of_fields() {
    // Like a case class: a type with named fields. To make one, you fill in every field.
    struct Order {
        unit_price: u32, // in pence
        quantity: u32,
    }

    let order: Order = Order { unit_price: 250, quantity: 4 };
    println!("{} items at {}p each", order.quantity, order.unit_price); // <-BREAKPOINT
    assert_eq!(order.quantity, 4);

    // TRY: delete `quantity: 4` from the line that makes the order.
    // Error E0063 "missing field `quantity` in initializer of `...::Order`".
    // (The `...` is the test's name: the struct lives inside the test, so that's its full name.)
}

/// 2. `derive` gives you printing and `==`.
#[test]
fn t2_derive_gives_printing_and_equals() {
    // A case class gives you toString and == for free. A struct doesn't: you ask for them.
    // `#[derive(Debug, PartialEq)]` tells the compiler to write that code for you.
    #[derive(Debug, PartialEq)]
    struct Order {
        unit_price: u32,
        quantity: u32,
    }

    let order: Order = Order { unit_price: 250, quantity: 4 };
    println!("{order:?}"); // <-BREAKPOINT  (`{:?}` needs Debug)

    let same: Order = Order { unit_price: 250, quantity: 4 };
    assert!(order == same); // `==` needs PartialEq. It compares field by field, like a case class.

    // TRY: remove `PartialEq` from the derive. Error E0369 "binary operation `==` cannot be applied to type `...::Order`".
    // TRY: remove `Debug` instead. Error E0277 "`...::Order` doesn't implement `Debug`".
}

/// 3. `mut` on the variable lets you change fields.
#[test]
fn t3_mut_on_the_variable_lets_fields_change() {
    // A case class's fields never change. A struct's can, if the VARIABLE is `mut` (lesson 1).
    // There's no `mut` on a field: the variable decides for all of them.
    #[derive(Debug)]
    struct Order {
        unit_price: u32,
        quantity: u32,
    }

    let mut order: Order = Order { unit_price: 250, quantity: 4 };
    order.quantity = 10;
    println!("{order:?}"); // <-BREAKPOINT
    assert_eq!(order.quantity, 10);
    assert_eq!(order.unit_price, 250); // the other field is untouched

    // TRY: remove the `mut`. Error E0594 "cannot assign to `order.quantity`, as `order` is not declared as mutable".
}

/// 4. `impl` holds the functions that belong to a type.
#[test]
fn t4_impl_holds_functions() {
    // Data goes in `struct`, functions go in a separate `impl` block.
    // A function without `self` is called on the type with `::`, like a companion object's `apply`.
    // `new` is only a habit: Rust has no constructors.
    #[derive(Debug)]
    struct Order {
        unit_price: u32,
        quantity: u32,
    }

    impl Order {
        fn new(unit_price: u32, quantity: u32) -> Order {
            Order { unit_price, quantity } // short for `unit_price: unit_price, ...`. No `;`: test 6 says why.
        }
    }

    let order: Order = Order::new(250, 4);
    println!("{order:?}"); // <-BREAKPOINT
    assert_eq!(order.unit_price, 250);
    assert_eq!(order.quantity, 4);
}

/// 5. Methods take `self`: `&self` reads, `&mut self` changes.
#[test]
fn t5_methods_take_self() {
    // A function with `self` is a method: call it on a value with a dot.
    // `&self` reads the order. `&mut self` changes it, so the variable must be `mut`.
    // (`&` means "borrow": use it without taking it. Lesson 7.)
    #[derive(Debug)]
    struct Order {
        unit_price: u32,
        quantity: u32,
    }

    impl Order {
        fn total(&self) -> u32 {
            self.unit_price * self.quantity
        }

        fn add_one(&mut self) {
            self.quantity += 1;
        }
    }

    let mut order: Order = Order { unit_price: 250, quantity: 4 };
    println!("total = {}", order.total()); // <-BREAKPOINT  250 * 4 = 1000
    assert_eq!(order.total(), 1000);

    order.add_one();
    println!("after add_one: {order:?}, total = {}", order.total()); // <-BREAKPOINT  250 * 5 = 1250
    assert_eq!(order.total(), 1250);

    // TRY: remove the `mut` from `let mut order`.
    // Error E0596 "cannot borrow `order` as mutable, as it is not declared as mutable".
}

/// 6. The last line without `;` is the result.
#[test]
fn t6_the_last_line_without_semicolon_is_the_result() {
    // Like Scala, a function's last line is its result. No `return` needed.
    // Rust's twist: only if that line has no `;`. A `;` throws the value away and you get `()`, Rust's `Unit`.
    fn double(number: u32) -> u32 {
        number * 2
    }

    let doubled: u32 = double(21);
    println!("double(21) = {doubled}"); // <-BREAKPOINT
    assert_eq!(doubled, 42);

    // TRY: add a `;` after `number * 2`. Error E0308 "mismatched types": expected `u32`, found `()`.
    // Read the help line: "remove this semicolon to return this value".
}

/// 7. `if` and `{ }` blocks give a value the same way.
#[test]
fn t7_if_and_blocks_give_values_too() {
    // The rule from test 6 works everywhere: an `if` or a `{ }` block gives the value of its last line.
    let total: u32 = 1000;

    let size: &str = if total >= 1000 { "big" } else { "small" }; // (`&str`: a piece of text. Lesson 8.)
    println!("{total} is {size}"); // <-BREAKPOINT
    assert_eq!(size, "big");

    let with_postage: u32 = {
        let postage: u32 = 300;
        total + postage
    };
    println!("with postage: {with_postage}"); // <-BREAKPOINT
    assert_eq!(with_postage, 1300);
}

// WANT MORE? Ask for: Scala's `copy` (`Order { quantity: 5, ..order }`), `Self` inside `impl`, tuple structs.
