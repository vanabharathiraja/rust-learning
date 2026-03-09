//! # Parallelism Benchmark — 1 Million f64 Values
//!
//! Compares four approaches to processing 1 million doubles:
//!
//!   1. Sequential iterator   — single core, one element at a time
//!   2. Sequential with chunks — same core, manual 4-unrolled loop
//!   3. Rayon par_iter        — all cores, work-stealing thread pool
//!   4. Rayon par_chunks      — explicit chunk size, all cores
//!
//! Operations benchmarked:
//!   A. Sum                   Σ xᵢ
//!   B. Map + filter + sum    Σ sin(xᵢ)²  for xᵢ > 0.5
//!   C. Dot product           Σ aᵢ · bᵢ
//!
//! Run:
//!   cargo run --example parallel_bench -p basics --release

use rayon::prelude::*;
use std::time::Instant;

const N: usize = 1_000_000;
const RUNS: u32 = 5;

// ─── Data generation ────────────────────────────────────────────
fn generate(n: usize, seed: u64) -> Vec<f64> {
    let mut v = Vec::with_capacity(n);
    let mut s = seed;
    for _ in 0..n {
        // xorshift64
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        v.push((s as f64) / (u64::MAX as f64));
    }
    v
}

// ─── Timing helper ──────────────────────────────────────────────
fn bench<F: Fn() -> f64>(label: &str, runs: u32, f: F) -> (f64, f64) {
    let _ = f(); // warm up
    let mut total_ns = 0u128;
    let mut result = 0.0;
    for _ in 0..runs {
        let t = Instant::now();
        result = f();
        total_ns += t.elapsed().as_nanos();
    }
    let avg_ms = total_ns as f64 / runs as f64 / 1_000_000.0;
    let throughput = (N as f64 * 8.0) / (total_ns as f64 / runs as f64); // GB/s
    println!("    {label:<35} {avg_ms:>7.3} ms   {throughput:.2} GB/s");
    (avg_ms, result)
}

fn print_speedup(seq_ms: f64, par_ms: f64) {
    let speedup = seq_ms / par_ms;
    let bar_len = (speedup * 4.0).min(40.0) as usize;
    let bar = "█".repeat(bar_len);
    println!("    speedup: {speedup:>5.2}×  {bar}");
}

fn num_threads() -> usize {
    rayon::current_num_threads()
}

// ════════════════════════════════════════════════════════════════
//  A. Simple Sum
// ════════════════════════════════════════════════════════════════

fn bench_sum(a: &[f64]) {
    println!("\n  ── A. Simple Sum  Σ xᵢ ──────────────────────────────────────");

    let (seq_ms, _) = bench("Sequential iter().sum()", RUNS, || {
        a.iter().copied().sum::<f64>()
    });

    let (seq_fold_ms, _) = bench("Sequential fold (4-unrolled)", RUNS, || {
        let chunks = a.chunks_exact(4);
        let rem = chunks.remainder();
        let sum = chunks.fold([0.0f64; 4], |[a0, a1, a2, a3], c| {
            [a0 + c[0], a1 + c[1], a2 + c[2], a3 + c[3]]
        });
        let base: f64 = sum.iter().sum();
        let tail: f64 = rem.iter().copied().sum();
        base + tail
    });

    let (par_ms, _) = bench("Rayon par_iter().sum()", RUNS, || {
        a.par_iter().copied().sum::<f64>()
    });

    let (par_chunk_ms, _) = bench("Rayon par_chunks(8192).sum()", RUNS, || {
        a.par_chunks(8192)
            .map(|chunk| chunk.iter().copied().sum::<f64>())
            .sum::<f64>()
    });

    println!();
    print!("    seq vs par_iter   : "); print_speedup(seq_ms, par_ms);
    print!("    seq vs par_chunks : "); print_speedup(seq_ms, par_chunk_ms);
    print!("    unrolled vs par   : "); print_speedup(seq_fold_ms, par_ms);
}

// ════════════════════════════════════════════════════════════════
//  B. Map + Filter + Sum  (heavier per-element work)
// ════════════════════════════════════════════════════════════════

fn bench_heavy_map(a: &[f64]) {
    println!("\n  ── B. Heavy map  Σ sin(xᵢ)²  where xᵢ > 0.5 ───────────────");

    let (seq_ms, seq_res) = bench("Sequential filter().map().sum()", RUNS, || {
        a.iter()
            .copied()
            .filter(|&x| x > 0.5)
            .map(|x| x.sin().powi(2))
            .sum::<f64>()
    });

    let (par_ms, par_res) = bench("Rayon par_iter filter map sum", RUNS, || {
        a.par_iter()
            .copied()
            .filter(|&x| x > 0.5)
            .map(|x| x.sin().powi(2))
            .sum::<f64>()
    });

    println!();
    println!("    numerical diff (seq vs par): {:.2e}   (float rounding only)",
        (seq_res - par_res).abs());
    print!("    speedup seq vs par_iter   : "); print_speedup(seq_ms, par_ms);
}

// ════════════════════════════════════════════════════════════════
//  C. Dot Product  Σ aᵢ · bᵢ  (two arrays, memory-bandwidth bound)
// ════════════════════════════════════════════════════════════════

fn bench_dot(a: &[f64], b: &[f64]) {
    println!("\n  ── C. Dot product  Σ aᵢ·bᵢ  (memory-bandwidth bound) ────────");

    let (seq_ms, _) = bench("Sequential zip().map().sum()", RUNS, || {
        a.iter().zip(b).map(|(&x, &y)| x * y).sum::<f64>()
    });

    let (par_ms, _) = bench("Rayon par_iter zip map sum", RUNS, || {
        a.par_iter()
            .zip(b.par_iter())
            .map(|(&x, &y)| x * y)
            .sum::<f64>()
    });

    println!();
    print!("    speedup seq vs par_iter   : "); print_speedup(seq_ms, par_ms);
    println!("    Note: memory-bandwidth bound ops show smaller speedup");
    println!("          because all cores share the same memory bus.");
}

// ════════════════════════════════════════════════════════════════
//  D. Parallel sort vs sequential sort
// ════════════════════════════════════════════════════════════════

fn bench_sort() {
    println!("\n  ── D. Sort 1M f64 values ────────────────────────────────────");

    let original = generate(N, 0xABCD_1234_5678_9ABC);

    let (seq_ms, _) = bench("Sequential sort_unstable", RUNS, || {
        let mut v = original.clone();
        v.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
        v[N / 2] // return median to prevent optimisation
    });

    let (par_ms, _) = bench("Rayon par_sort_unstable", RUNS, || {
        let mut v = original.clone();
        v.par_sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
        v[N / 2]
    });

    println!();
    print!("    speedup seq vs par_sort   : "); print_speedup(seq_ms, par_ms);
}

// ════════════════════════════════════════════════════════════════
//  main
// ════════════════════════════════════════════════════════════════

fn main() {
    let threads = num_threads();

    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║       Parallelism Benchmark — 1 000 000 f64 values       ║");
    println!("╚══════════════════════════════════════════════════════════╝");
    println!("  N            : {N}");
    println!("  Runs         : {RUNS} (averaged)");
    println!("  Rayon threads: {threads}  (logical cores on this machine)");
    println!("  Run with --release for meaningful timings!");
    println!();
    println!("  How Rayon works:");
    println!("  ┌─────────────────────────────────────────────────────────┐");
    println!("  │  Sequential: [─────────────────────────] 1 thread       │");
    println!("  │  Rayon     : [────────] 1               {threads} threads      │");
    println!("  │              [────────] 2                                │");
    println!("  │              ...                                         │");
    println!("  │              [────────] {threads}  ← work-stealing pool  │");
    println!("  └─────────────────────────────────────────────────────────┘");

    let a = generate(N, 0x1234_5678_9ABC_DEF0);
    let b = generate(N, 0xFEDC_BA98_7654_3210);

    bench_sum(&a);
    bench_heavy_map(&a);
    bench_dot(&a, &b);
    bench_sort();

    println!();
    println!("══════════════════════════════════════════════════════════════");
    println!("  Key takeaways:");
    println!("  • Simple sum is MEMORY-BANDWIDTH bound → small parallel gain");
    println!("  • Heavy map (sin²) is CPU bound → near-linear parallel gain");
    println!("  • Dot product: 2 arrays → 2× memory pressure → moderate gain");
    println!("  • Sort scales well (O(n log n) divides nicely across cores)");
    println!("  • Combine SIMD + Rayon for maximum throughput (see simd_bench)");
    println!("══════════════════════════════════════════════════════════════");
}
