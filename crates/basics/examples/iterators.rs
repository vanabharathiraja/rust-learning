//! ## Iterators, Adapters & Lazy Evaluation
//!
//! Run: `cargo run --example iterators -p basics`

fn main() {
    basics();
    chaining();
    custom_iterator();
    collecting();
    zip_and_enumerate();
}

// ─── 1. Basics ────────────────────────────────────────────────
fn basics() {
    println!("\n── Iterator basics ──");
    let v = vec![1, 2, 3, 4, 5];
    let sum: i32 = v.iter().sum();
    let product: i32 = v.iter().product();
    println!("  sum={sum}  product={product}");
}

// ─── 2. Adapters (lazy, zero cost) ───────────────────────────
fn chaining() {
    println!("\n── Chained adapters ──");
    let result: Vec<String> = (1..=10)
        .filter(|n| n % 2 == 0)           // keep evens
        .map(|n| n * n)                    // square them
        .take(3)                           // only first 3
        .map(|n| format!("n²={n}"))        // format
        .collect();
    println!("  {result:?}");

    // flat_map — flatten one level
    let words = vec!["hello world", "foo bar"];
    let chars: Vec<&str> = words.iter()
        .flat_map(|s| s.split_whitespace())
        .collect();
    println!("  words → {chars:?}");

    // fold — general reduction
    let sentence = vec!["Rust", "is", "fast"];
    let joined = sentence.iter().fold(String::new(), |mut acc, w| {
        if !acc.is_empty() { acc.push(' '); }
        acc.push_str(w);
        acc
    });
    println!("  joined: \"{joined}\"");
}

// ─── 3. Custom iterator ───────────────────────────────────────
struct Fibonacci { a: u64, b: u64 }

impl Fibonacci {
    fn new() -> Self { Fibonacci { a: 0, b: 1 } }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let next = self.a + self.b;
        self.a = self.b;
        self.b = next;
        Some(self.a)     // infinite — use .take(n)
    }
}

fn custom_iterator() {
    println!("\n── Custom Fibonacci iterator ──");
    let fibs: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("  {fibs:?}");
}

// ─── 4. Collecting into different containers ─────────────────
fn collecting() {
    println!("\n── Collecting ──");
    use std::collections::{HashMap, HashSet};

    let pairs = vec![("name", "Rust"), ("type", "systems"), ("type", "wasm")];
    // HashMap keeps last value for duplicate keys
    let map: HashMap<&str, &str> = pairs.into_iter().collect();
    println!("  HashMap: {map:?}");

    let dupes = vec![1, 2, 2, 3, 3, 3];
    let unique: HashSet<i32> = dupes.into_iter().collect();
    let mut sorted: Vec<i32> = unique.into_iter().collect();
    sorted.sort();
    println!("  unique sorted: {sorted:?}");
}

// ─── 5. zip & enumerate ───────────────────────────────────────
fn zip_and_enumerate() {
    println!("\n── zip & enumerate ──");
    let names = ["Alice", "Bob", "Carol"];
    let scores = [95, 82, 78];
    for (name, score) in names.iter().zip(scores.iter()) {
        println!("  {name}: {score}");
    }

    for (i, ch) in "WASM".chars().enumerate() {
        println!("  [{i}] = '{ch}'");
    }
}
