//! ## Closures — Fn / FnMut / FnOnce
//!
//! Run: `cargo run --example closures -p basics`

fn main() {
    basics();
    capture_demo();
    higher_order();
    move_closures();
}

// ─── 1. Syntax & inference ────────────────────────────────────
fn basics() {
    println!("\n── Closure basics ──");
    let add = |a: i32, b: i32| -> i32 { a + b };
    let square = |x| x * x;                    // types inferred
    let greet = |name: &str| println!("  hello, {name}!");

    println!("  3 + 4 = {}", add(3, 4));
    println!("  5²  = {}", square(5_i32));
    greet("WASM");
}

// ─── 2. Environment capture ───────────────────────────────────
fn capture_demo() {
    println!("\n── Capture modes ──");

    let base = 10;
    let offset = 5;

    // Fn — immutable borrow
    let add_base = |x| x + base;
    println!("  Fn: add_base(3) = {}", add_base(3));

    // FnMut — mutable borrow
    let mut total = 0;
    let mut accumulate = |x: i32| { total += x; };
    for v in [1, 2, 3, 4, 5] { accumulate(v); }
    drop(accumulate); // release mutable borrow
    println!("  FnMut: total = {total}");

    // FnOnce — consumes captured value
    let message = String::from("consumed");
    let consume = || { println!("  FnOnce: '{message}' taken"); };
    consume(); // can call only once (String moved out)

    let _ = offset; // suppress unused warning
}

// ─── 3. Higher-order functions ────────────────────────────────
fn apply<F: Fn(i32) -> i32>(f: F, value: i32) -> i32 { f(value) }

fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor     // `move` captures `factor` by value
}

fn higher_order() {
    println!("\n── Higher-order functions ──");
    println!("  apply(|x| x+1, 9) = {}", apply(|x| x + 1, 9));

    let triple = make_multiplier(3);
    let quintuple = make_multiplier(5);
    println!("  triple(7)    = {}", triple(7));
    println!("  quintuple(4) = {}", quintuple(4));

    // Store closures in a Vec via Box<dyn Fn>
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
        Box::new(|x| x - 3),
    ];
    let result = ops.iter().fold(10, |acc, f| f(acc));
    println!("  pipeline(10) = {result}");   // ((10+1)*2)-3 = 19
}

// ─── 4. move closures (important for threads / async) ─────────
fn move_closures() {
    println!("\n── move closures ──");
    let prefix = String::from(">>"); // owned by this stack frame
    let formatter = move |s: &str| format!("{prefix} {s}"); // prefix moved in
    // `prefix` is no longer accessible here
    println!("  {}", formatter("rendering engine"));
    println!("  {}", formatter("WASM module"));
}
