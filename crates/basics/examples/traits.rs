//! ## Traits, Generics & Polymorphism
//!
//! Run: `cargo run --example traits -p basics`

// ─── 1. Define a trait ────────────────────────────────────────
trait Describe {
    fn describe(&self) -> String;
    // Default method
    fn short_desc(&self) -> String {
        format!("[{}]", self.describe())
    }
}

// ─── 2. Implement the trait for multiple types ────────────────
struct Point { x: f64, y: f64 }
struct Circle { center: Point, radius: f64 }
struct Rect { width: f64, height: f64 }

impl Describe for Point {
    fn describe(&self) -> String {
        format!("Point({:.2}, {:.2})", self.x, self.y)
    }
}

impl Describe for Circle {
    fn describe(&self) -> String {
        format!("Circle @ ({:.2},{:.2}) r={:.2}",
            self.center.x, self.center.y, self.radius)
    }
}

impl Describe for Rect {
    fn describe(&self) -> String {
        format!("Rect {}x{}", self.width, self.height)
    }
}

// ─── 3. Generics — static dispatch (monomorphisation) ─────────
fn print_desc<T: Describe>(item: &T) {
    println!("  static  → {}", item.describe());
}

// ─── 4. Trait objects — dynamic dispatch (vtable) ─────────────
fn print_desc_dyn(item: &dyn Describe) {
    println!("  dynamic → {}", item.short_desc());
}

// ─── 5. Trait bounds with where clause ────────────────────────
fn largest<T>(list: &[T]) -> &T
where
    T: PartialOrd,
{
    let mut biggest = &list[0];
    for item in list {
        if item > biggest {
            biggest = item;
        }
    }
    biggest
}

// ─── 6. Operator overloading via std traits ───────────────────
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Vec2 { x: f32, y: f32 }

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

impl std::fmt::Display for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:.2}, {:.2})", self.x, self.y)
    }
}

fn main() {
    println!("\n── Traits ──");
    let p = Point { x: 1.0, y: 2.0 };
    let c = Circle { center: Point { x: 0.0, y: 0.0 }, radius: 5.0 };
    let r = Rect { width: 4.0, height: 3.0 };

    print_desc(&p);
    print_desc(&c);
    print_desc(&r);

    println!("\n── Dynamic Dispatch (trait objects) ──");
    let shapes: Vec<&dyn Describe> = vec![&p, &c, &r];
    for s in &shapes { print_desc_dyn(*s); }

    println!("\n── Generics: largest ──");
    let nums = vec![34, 50, 25, 100, 65];
    println!("  largest number: {}", largest(&nums));
    let chars = vec!['y', 'm', 'a', 'q'];
    println!("  largest char:   {}", largest(&chars));

    println!("\n── Operator Overloading ──");
    let a = Vec2 { x: 1.0, y: 2.0 };
    let b = Vec2 { x: 3.0, y: 4.0 };
    println!("  {} + {} = {}", a, b, a + b);
}
