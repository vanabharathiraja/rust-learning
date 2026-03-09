//! ## Error Handling — Result, Option & the ? operator
//!
//! Run: `cargo run --example error_handling -p basics`

use std::num::ParseIntError;
use std::fmt;

fn main() {
    option_demo();
    result_demo();
    question_mark_operator();
    custom_error_demo();
}

// ─── 1. Option<T> ─────────────────────────────────────────────
fn option_demo() {
    println!("\n── Option<T> ──");

    let names = vec!["Alice", "Bob"];
    // .get() returns Option — safe, no panic
    println!("  index 0 : {:?}", names.get(0));  // Some("Alice")
    println!("  index 5 : {:?}", names.get(5));  // None

    let maybe: Option<i32> = Some(42);
    // map, and_then, unwrap_or
    let doubled = maybe.map(|v| v * 2).unwrap_or(0);
    println!("  doubled : {doubled}");

    // if-let — ergonomic pattern match
    if let Some(name) = names.get(1) {
        println!("  found   : {name}");
    }
}

// ─── 2. Result<T, E> ─────────────────────────────────────────
fn parse_positive(s: &str) -> Result<u32, String> {
    let n: i64 = s.parse().map_err(|_| format!("'{s}' is not a number"))?;
    if n < 0 {
        Err(format!("{n} is negative"))
    } else {
        Ok(n as u32)
    }
}

fn result_demo() {
    println!("\n── Result<T, E> ──");
    for input in &["42", "-7", "abc"] {
        match parse_positive(input) {
            Ok(v)  => println!("  ok  : {v}"),
            Err(e) => println!("  err : {e}"),
        }
    }
}

// ─── 3. ? operator ────────────────────────────────────────────
fn read_and_double(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.trim().parse()?;  // ? = early-return on Err
    Ok(n * 2)
}

fn question_mark_operator() {
    println!("\n── ? operator ──");
    println!("  \"  21 \" → {:?}", read_and_double("  21 "));
    println!("  \"xyz\"   → {:?}", read_and_double("xyz"));
}

// ─── 4. Custom error type ─────────────────────────────────────
#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    OutOfRange { value: i32, min: i32, max: i32 },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "parse error: {e}"),
            AppError::OutOfRange { value, min, max } =>
                write!(f, "{value} out of range [{min}, {max}]"),
        }
    }
}

// Auto-convert ParseIntError → AppError
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self { AppError::Parse(e) }
}

fn parse_score(s: &str) -> Result<i32, AppError> {
    let n: i32 = s.trim().parse()?;          // From impl kicks in
    if !(0..=100).contains(&n) {
        return Err(AppError::OutOfRange { value: n, min: 0, max: 100 });
    }
    Ok(n)
}

fn custom_error_demo() {
    println!("\n── Custom error type ──");
    for s in &["75", "200", "bad"] {
        match parse_score(s) {
            Ok(v)  => println!("  score: {v}"),
            Err(e) => println!("  error: {e}"),
        }
    }
}
