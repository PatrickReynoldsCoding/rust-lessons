//! LESSON 3: enums and match.
//! TLDR: a Rust `enum` is a Scala sealed trait with all its cases in one block, and cases can carry data.
//! `match` takes it apart, and the compiler refuses to build if you forget a case.
//!
//! How to use: go test by test, top to bottom. Each one adds one idea to the one before.
//! Green arrow next to a `fn` runs it (Debug stops on `<-BREAKPOINT` lines).
//! `TRY:` lines say how to break it: do it, run, read the error, undo.

/// 1. An enum is a fixed set of cases, and `match` must cover them all.
#[test]
fn t1_an_enum_is_a_fixed_set_of_cases() {
    // Like Scala 3's `enum Size { case Small, Medium, Large }`. `match` is Scala's `match`,
    // with `=>` and commas instead of `case`.
    enum Size {
        Small,
        Medium,
        Large,
    }

    fn price_of(size: Size) -> u32 {
        match size {
            Size::Small => 200,
            Size::Medium => 250,
            Size::Large => 300,
        }
    }

    let medium_price: u32 = price_of(Size::Medium);
    println!("medium costs {medium_price}p"); // <-BREAKPOINT
    assert_eq!(medium_price, 250);
    assert_eq!(price_of(Size::Small) + price_of(Size::Large), 500);

    // TRY: delete the `Size::Large => 300,` line.
    // Error E0004 "non-exhaustive patterns: `Size::Large` not covered". Scala only warns; Rust won't build.
}

/// 2. Cases can carry data, and `match` pulls it out.
#[test]
fn t2_cases_can_carry_data() {
    // Like case classes in a sealed trait. A case's data is unnamed `( )`, like a tuple, or named `{ }`,
    // like a struct. In a `match`, you give the data names, like Scala's `case Square(side) =>`.
    #[derive(Debug)]
    enum Shape {
        Square(u32),
        Rectangle { width: u32, height: u32 },
    }

    fn area(shape: Shape) -> u32 {
        match shape {
            Shape::Square(side) => side * side,
            Shape::Rectangle { width, height } => width * height,
        }
    }

    let square: Shape = Shape::Square(3);
    let rectangle: Shape = Shape::Rectangle { width: 2, height: 5 };
    println!("{square:?} and {rectangle:?}"); // <-BREAKPOINT
    assert_eq!(area(square), 9); // 3 * 3
    assert_eq!(area(rectangle), 10); // 2 * 5
}

/// 3. `match` works on any value: ranges, `|`, `if` guards and `_`.
#[test]
fn t3_match_works_on_any_value() {
    // Not just enums. The first arm that fits wins. `1..=5` is 1 to 5 with both ends included, `6 | 7` is
    // "6 or 7", `w if ...` is a guard, and `_` is "anything else", like Scala's `case _`.
    fn delivery_cost(weight_kg: u32) -> u32 {
        match weight_kg {
            0 => 0,
            1..=5 => 300,
            6 | 7 => 500,
            w if w <= 20 => 900,
            _ => 2000,
        }
    }

    let costs: [u32; 5] = [delivery_cost(0), delivery_cost(3), delivery_cost(7), delivery_cost(15), delivery_cost(50)];
    println!("{costs:?}"); // <-BREAKPOINT  (`[u32; 5]`: a fixed list of 5 numbers)
    assert_eq!(costs, [0, 300, 500, 900, 2000]);

    // TRY: delete the `_ => 2000,` line.
    // Error E0004 "non-exhaustive patterns: `8_u32..=u32::MAX` not covered". You'd think 21 and up. It says 8 and up,
    // because the compiler doesn't look inside `if` guards: to it, the guard arm might match nothing.
}

/// 4. Enums get an `impl` too, with `match self` inside.
#[test]
fn t4_enums_get_methods_too() {
    // Same as a struct's `impl` (lesson 2). Inside a method, `match self` picks the case.
    #[derive(Debug)]
    enum Shape {
        Square(u32),
        Rectangle { width: u32, height: u32 },
    }

    impl Shape {
        fn area(&self) -> u32 {
            // With `&self`, `side` is borrowed (`&u32`). Rust still multiplies it like a number. Lesson 7.
            match self {
                Shape::Square(side) => side * side,
                Shape::Rectangle { width, height } => width * height,
            }
        }
    }

    let square: Shape = Shape::Square(4);
    let area: u32 = square.area();
    // You'd think `square` is used up, like `area(square)` in test 2. It isn't: `&self` only borrowed it.
    println!("{square:?} has area {area}"); // <-BREAKPOINT
    assert_eq!(area, 16);
    assert_eq!(Shape::Rectangle { width: 3, height: 4 }.area(), 12);
}

/// 5. `if let` when you only care about one case.
#[test]
fn t5_if_let_for_one_case() {
    // Read `if let Payment::Voucher(value) = payment` as "if payment is a Voucher, call its data `value`".
    // It's a `match` with one arm and an `else`. Like `if` in lesson 2, it gives a value.
    enum Payment {
        Cash,
        Voucher(u32),
    }

    fn voucher_value(payment: Payment) -> u32 {
        if let Payment::Voucher(value) = payment { value } else { 0 }
    }

    let from_voucher: u32 = voucher_value(Payment::Voucher(300));
    let from_cash: u32 = voucher_value(Payment::Cash);
    println!("voucher: {from_voucher}p, cash: {from_cash}p"); // <-BREAKPOINT
    assert_eq!((from_voucher, from_cash), (300, 0));
}

// WANT MORE? Ask for: `matches!`, `let ... else`, nested patterns, binding with `@`.
// Next lesson: Rust's `Option` and `Result` are enums just like these.
