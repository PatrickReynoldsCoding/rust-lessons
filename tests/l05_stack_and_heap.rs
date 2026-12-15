//! LESSON 5: the stack and the heap.
//! TLDR: values of a fixed size live on the stack, and are freed when their function ends. Things that can grow
//! (Vec, String) keep a small fixed handle on the stack and their contents on the heap. Rust frees heap memory
//! the moment its variable goes away: no garbage collector.
//!
//! How to use: go test by test, top to bottom. Each one adds one idea to the one before.
//! Green arrow next to a `fn` runs it (Debug stops on `<-BREAKPOINT` lines). Sizes are for a 64-bit machine.

/// 1. The stack: fixed-size values, cleared when the function ends.
#[test]
fn t1_the_stack_holds_fixed_size_values() {
    // Each function call gets a block of memory for its local variables, stacked on top of its caller's, like
    // plates. When the function returns, its plate is cleared. Very fast, but each value's size must be known
    // before the program runs. `size_of::<T>()` gives a type's size in bytes (1 byte = 8 bits).
    let sizes: [usize; 4] = [size_of::<u8>(), size_of::<u32>(), size_of::<u64>(), size_of::<(u32, u32)>()];
    println!("u8, u32, u64, (u32, u32): {sizes:?} bytes"); // <-BREAKPOINT
    assert_eq!(sizes, [1, 4, 8, 8]);

    // Every value has an address: where in memory it lives. `&count` gives it, `{:p}` prints it.
    let count: u32 = 7;
    println!("count lives on the stack at {:p}", &count); // <-BREAKPOINT
}

/// 2. The heap: room for things that grow.
#[test]
fn t2_a_vec_keeps_its_items_on_the_heap() {
    // A `Vec` is a list that can grow, like Scala's `ArrayBuffer`. Its size isn't known up front, so its items
    // go on the heap: a big area where the program asks for memory of any size while it runs.
    // On the stack, a Vec is a fixed 24-byte handle: the items' address (a "pointer"), their count and the room.
    let mut numbers: Vec<u32> = Vec::new();
    let empty_handle: usize = size_of_val(&numbers); // (`size_of_val(&x)`: the size of x itself)

    for number in 0..1000 {
        // (`0..1000`: 0 up to 999, like Scala's `0 until 1000`)
        numbers.push(number);
    }
    let full_handle: usize = size_of_val(&numbers);
    println!("handle: {empty_handle} bytes empty, {full_handle} bytes with {} items", numbers.len()); // <-BREAKPOINT
    assert_eq!((empty_handle, full_handle), (24, 24));

    // The handle and the items live in different places. On a Mac, heap addresses usually look quite different.
    println!("handle on the stack at {:p}, items on the heap at {:p}", &numbers, numbers.as_ptr()); // <-BREAKPOINT
}

/// 3. A `String` is built the same way.
#[test]
fn t3_a_string_keeps_its_text_on_the_heap() {
    // `String` is text that can grow, so it's a Vec of bytes underneath: a 24-byte handle, the letters on the heap.
    let mut greeting: String = String::from("hello");
    greeting.push_str(" world");
    println!("{greeting:?}: {} letters, handle {} bytes", greeting.len(), size_of_val(&greeting)); // <-BREAKPOINT
    assert_eq!(greeting.len(), 11);
    assert_eq!(size_of_val(&greeting), 24);
}

/// 4. `Box`: one value on the heap, on purpose.
#[test]
fn t4_a_box_puts_one_value_on_the_heap() {
    // `Box::new(value)` puts a value on the heap. On the stack, the box is just a pointer: 8 bytes holding the
    // heap address. `*boxed` follows the pointer to the value ("dereferencing"). Later lessons use a Box for
    // values whose size isn't known up front.
    let boxed: Box<u64> = Box::new(42);
    let value: u64 = *boxed;
    println!("the box is {} bytes and points to {:p}, which holds {value}", size_of_val(&boxed), boxed); // <-BREAKPOINT
    assert_eq!(size_of_val(&boxed), 8);
    assert_eq!(value, 42);
}

/// 5. Freed at the `}`: no garbage collector.
#[test]
fn t5_heap_memory_is_freed_at_the_closing_brace() {
    // Scala's garbage collector looks for unused memory now and then. Rust has none: a value is cleaned up the
    // moment its variable goes out of scope, at the closing `}`. For a Box, Vec or String that frees its heap memory.
    // To watch it, `Noisy` prints when it's cleaned up. (`impl Drop`: code Rust runs at clean-up. Lesson 10.)
    struct Noisy {
        id: u32,
    }

    impl Drop for Noisy {
        fn drop(&mut self) {
            println!("  freeing noisy {}", self.id); // <-BREAKPOINT
        }
    }

    println!("before the block");
    {
        let boxed: Box<Noisy> = Box::new(Noisy { id: 1 });
        println!("inside the block, noisy {} is on the heap", boxed.id);
    } // noisy 1 is freed here
    println!("after the block"); // <-BREAKPOINT

    // Look at the output. You'd think it's freed "some time later", like with a GC. It's freed exactly at the `}`.
    // Next lesson: how does Rust know which `}` that is? Every value has one owner.
}

// WANT MORE? Ask for: why `Option<Box<T>>` is still 8 bytes, `Vec::with_capacity`, what a stack overflow is.
