//! ## Ownership, Borrowing & Lifetimes
//!
//! Run: `cargo run --example ownership -p basics`

fn main() {
    ownership_demo();
    borrowing_demo();
    lifetime_demo();
    clone_vs_copy();
}

// ─────────────────────────────────────────────── 1. Ownership
fn ownership_demo() {
    println!("\n── Ownership ──");

    let s1 = String::from("hello");  // s1 owns heap data
    let s2 = s1;                     // ownership MOVED to s2; s1 is invalid
    // println!("{s1}");             // ← compile error: value moved
    println!("s2 owns the string: {s2}");

    let s3 = String::from("world");
    takes_ownership(s3);             // s3 moved into function
    // println!("{s3}");             // ← compile error again

    let s4 = gives_ownership();      // ownership returned from function
    println!("s4 = {s4}");
}

fn takes_ownership(s: String) {
    println!("got: {s}");
} // s is dropped here

fn gives_ownership() -> String {
    String::from("owned")
}

// ─────────────────────────────────────────────── 2. Borrowing
fn borrowing_demo() {
    println!("\n── Borrowing ──");

    let s = String::from("hello borrowing");

    // Immutable borrow — many readers are fine at the same time
    let len = calculate_len(&s);
    println!("'{s}' has length {len}");

    // Mutable borrow — only ONE mutable reference at a time
    let mut s2 = String::from("hello");
    append_world(&mut s2);
    println!("{s2}");
}

fn calculate_len(s: &String) -> usize {
    s.len()
} // s is NOT dropped — we only borrowed it

fn append_world(s: &mut String) {
    s.push_str(", world");
}

// ─────────────────────────────────────────────── 3. Lifetimes
fn lifetime_demo() {
    println!("\n── Lifetimes ──");

    let s1 = String::from("long string");
    let result;
    {
        let s2 = String::from("xyz");
        // The explicit lifetime annotation 'a ties the return to
        // the shorter of the two input lifetimes.
        result = longest(s1.as_str(), s2.as_str());
        println!("Longest: {result}");
    }
    // `result` can only be used while s2 is alive (inside the inner block).
}

// 'a = "live as long as both inputs"
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

// ─────────────────────────────────────────────── 4. Clone vs Copy
fn clone_vs_copy() {
    println!("\n── Clone vs Copy ──");

    // Scalar types implement Copy — values are duplicated on the stack
    let x: i32 = 5;
    let y = x;                // copy, NOT move
    println!("x={x}, y={y}"); // both valid

    // Heap types do NOT implement Copy by default — use .clone()
    let a = String::from("hello");
    let b = a.clone();        // deep copy
    println!("a={a}, b={b}"); // both valid
}
