//! # Rust Learning — Basics
//!
//! Entry point that gives an interactive overview of every example.
//! Run a specific concept:
//!
//! ```sh
//! cargo run --example ownership
//! cargo run --example traits
//! cargo run --example iterators
//! cargo run --example error_handling
//! cargo run --example concurrency
//! cargo run --example closures
//! ```

fn main() {
    env_logger::init();
    println!("=== Rust Learning Foundation ===");
    println!();
    println!("Available examples (run with `cargo run --example <name>`):");
    let examples = [
        ("ownership",      "Ownership, borrowing & lifetimes"),
        ("traits",         "Traits, generics & polymorphism"),
        ("iterators",      "Iterators, adapters & lazy evaluation"),
        ("error_handling", "Result, Option & the ? operator"),
        ("concurrency",    "Threads, channels & Arc<Mutex<T>>"),
        ("closures",       "Closures, Fn / FnMut / FnOnce"),
    ];
    for (name, desc) in &examples {
        println!("  {name:<18} — {desc}");
    }
    println!();
    println!("Next steps:");
    println!("  cargo build -p wasm-renderer --target wasm32-unknown-unknown");
    println!("  cargo build -p nlp-lab --target wasm32-unknown-unknown");
}
