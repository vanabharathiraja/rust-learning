//! ## Concurrency — Threads, Channels & Arc<Mutex<T>>
//!
//! Run: `cargo run --example concurrency -p basics`

use std::sync::{Arc, Mutex};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    spawn_demo();
    channel_demo();
    shared_state_demo();
    scoped_threads_demo();
}

// ─── 1. spawn / join ──────────────────────────────────────────
fn spawn_demo() {
    println!("\n── spawn & join ──");
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("  worker: {i}");
            thread::sleep(Duration::from_millis(1));
        }
    });
    // main continues while worker runs
    handle.join().expect("thread panicked");
    println!("  done");
}

// ─── 2. mpsc channels (message passing) ──────────────────────
fn channel_demo() {
    println!("\n── mpsc channel ──");
    let (tx, rx) = mpsc::channel::<String>();

    let tx2 = tx.clone(); // multiple producers
    thread::spawn(move || {
        for word in ["hello", "from", "thread-1"] {
            tx.send(word.to_string()).unwrap();
        }
    });
    thread::spawn(move || {
        for word in ["hi", "from", "thread-2"] {
            tx2.send(word.to_string()).unwrap();
        }
    });

    // rx.iter() ends when all senders are dropped
    let mut messages: Vec<String> = rx.iter().collect();
    messages.sort(); // order is non-deterministic; sort for stable output
    println!("  received: {messages:?}");
}

// ─── 3. Arc<Mutex<T>> — shared mutable state ─────────────────
fn shared_state_demo() {
    println!("\n── Arc<Mutex<T>> ──");
    let counter = Arc::new(Mutex::new(0u32));
    let mut handles = vec![];

    for _ in 0..8 {
        let ctr = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut n = ctr.lock().unwrap();
            *n += 1;
        }));
    }
    for h in handles { h.join().unwrap(); }
    println!("  counter = {}", *counter.lock().unwrap()); // 8
}

// ─── 4. Scoped threads (Rust 1.63+) ──────────────────────────
fn scoped_threads_demo() {
    println!("\n── Scoped threads (borrow from stack) ──");
    let data = vec![10, 20, 30, 40];
    // Scoped threads can borrow `data` without cloning/Arc
    thread::scope(|s| {
        s.spawn(|| println!("  thread sees data: {data:?}"));
        s.spawn(|| println!("  sum = {}", data.iter().sum::<i32>()));
    }); // all scoped threads join here automatically
}
