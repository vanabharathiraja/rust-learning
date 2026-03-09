//! # SIMD Benchmark — 1 Million f32 Values
//!
//! Compares three implementations of a dot-product / sum-of-squares on 1 M floats:
//!
//!   1. Scalar loop            — no SIMD, no auto-vectorisation hints
//!   2. SSE2  (128-bit lanes)  — 4 × f32 per instruction  (always available on x86-64)
//!   3. AVX2  (256-bit lanes)  — 8 × f32 per instruction  (runtime-detected)
//!
//! Run:
//!   cargo run --example simd_bench -p basics --release
//!
//! The --release flag is essential: debug builds don't optimise SIMD well.

#![allow(unsafe_code)]

use std::time::Instant;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

const N: usize = 1_000_000;
const RUNS: u32 = 5; // average over several runs to smooth jitter

// ═══════════════════════════════════════════════════════════════
//  Data generation
// ═══════════════════════════════════════════════════════════════

/// Fill a Vec with a deterministic pseudo-random sequence (xorshift32).
fn generate_data(n: usize) -> Vec<f32> {
    let mut v = Vec::with_capacity(n);
    let mut state: u32 = 0xDEAD_BEEF;
    for _ in 0..n {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        // map to [0.0, 1.0)
        v.push((state as f32) / (u32::MAX as f32));
    }
    v
}

// ═══════════════════════════════════════════════════════════════
//  1. Scalar  (prevent auto-vectorisation with #[inline(never)])
// ═══════════════════════════════════════════════════════════════

/// Sum of squares — pure scalar, one element at a time.
#[inline(never)]
fn sum_of_squares_scalar(data: &[f32]) -> f32 {
    let mut acc = 0.0f32;
    for &x in data {
        acc += x * x;
    }
    acc
}

// ═══════════════════════════════════════════════════════════════
//  2. SSE2  — 4-wide  f32  (128-bit XMM registers)
// ═══════════════════════════════════════════════════════════════

/// Sum of squares — SSE2, 4 floats per cycle.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn sum_of_squares_sse2(data: &[f32]) -> f32 {
    const LANES: usize = 4; // _m128 holds 4 × f32
    let chunks = data.len() / LANES;
    let ptr = data.as_ptr();

    // Accumulate in 4 parallel lanes to reduce dependency chain
    let mut acc0 = _mm_setzero_ps();
    let mut acc1 = _mm_setzero_ps();
    let mut acc2 = _mm_setzero_ps();
    let mut acc3 = _mm_setzero_ps();

    let quad_chunks = chunks / 4;
    for i in 0..quad_chunks {
        let base = i * (LANES * 4);
        let v0 = _mm_loadu_ps(ptr.add(base));
        let v1 = _mm_loadu_ps(ptr.add(base + LANES));
        let v2 = _mm_loadu_ps(ptr.add(base + LANES * 2));
        let v3 = _mm_loadu_ps(ptr.add(base + LANES * 3));
        acc0 = _mm_add_ps(acc0, _mm_mul_ps(v0, v0));
        acc1 = _mm_add_ps(acc1, _mm_mul_ps(v1, v1));
        acc2 = _mm_add_ps(acc2, _mm_mul_ps(v2, v2));
        acc3 = _mm_add_ps(acc3, _mm_mul_ps(v3, v3));
    }

    // Combine accumulators
    acc0 = _mm_add_ps(_mm_add_ps(acc0, acc1), _mm_add_ps(acc2, acc3));

    // Horizontal add: sum the 4 lanes into one f32
    // hadd: [a0+a1, a2+a3, b0+b1, b2+b3]
    let hadd = _mm_hadd_ps(acc0, acc0);
    let hadd = _mm_hadd_ps(hadd, hadd);
    let mut result = _mm_cvtss_f32(hadd);

    // Scalar tail (remaining elements)
    for &x in &data[quad_chunks * LANES * 4..] {
        result += x * x;
    }
    result
}

#[cfg(not(target_arch = "x86_64"))]
unsafe fn sum_of_squares_sse2(data: &[f32]) -> f32 {
    sum_of_squares_scalar(data)
}

// ═══════════════════════════════════════════════════════════════
//  3. AVX2  — 8-wide  f32  (256-bit YMM registers)
// ═══════════════════════════════════════════════════════════════

/// Sum of squares — AVX2 + FMA, 8 floats per cycle.
/// FMA (fused multiply-add) combines mul+add into one instruction.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn sum_of_squares_avx2(data: &[f32]) -> f32 {
    const LANES: usize = 8; // _m256 holds 8 × f32
    let chunks = data.len() / LANES;
    let ptr = data.as_ptr();

    // 4 independent accumulators to fill the out-of-order execution window
    let mut acc0 = _mm256_setzero_ps();
    let mut acc1 = _mm256_setzero_ps();
    let mut acc2 = _mm256_setzero_ps();
    let mut acc3 = _mm256_setzero_ps();

    let quad_chunks = chunks / 4;
    for i in 0..quad_chunks {
        let base = i * (LANES * 4);
        let v0 = _mm256_loadu_ps(ptr.add(base));
        let v1 = _mm256_loadu_ps(ptr.add(base + LANES));
        let v2 = _mm256_loadu_ps(ptr.add(base + LANES * 2));
        let v3 = _mm256_loadu_ps(ptr.add(base + LANES * 3));
        acc0 = _mm256_fmadd_ps(v0, v0, acc0); // fused multiply-add: acc += v*v
        acc1 = _mm256_fmadd_ps(v1, v1, acc1);
        acc2 = _mm256_fmadd_ps(v2, v2, acc2);
        acc3 = _mm256_fmadd_ps(v3, v3, acc3);
    }

    // Reduce 4 × 256-bit → single f32
    let sum256 = _mm256_add_ps(_mm256_add_ps(acc0, acc1), _mm256_add_ps(acc2, acc3));

    // Extract low/high 128-bit halves and add
    let lo = _mm256_castps256_ps128(sum256);
    let hi = _mm256_extractf128_ps(sum256, 1);
    let sum128 = _mm_add_ps(lo, hi);
    let hadd = _mm_hadd_ps(sum128, sum128);
    let hadd = _mm_hadd_ps(hadd, hadd);
    let mut result = _mm_cvtss_f32(hadd);

    // Scalar tail
    for &x in &data[quad_chunks * LANES * 4..] {
        result += x * x;
    }
    result
}

#[cfg(not(target_arch = "x86_64"))]
unsafe fn sum_of_squares_avx2(data: &[f32]) -> f32 {
    sum_of_squares_scalar(data)
}

// ═══════════════════════════════════════════════════════════════
//  Timing helper
// ═══════════════════════════════════════════════════════════════

/// Returns (avg_ms, result)
fn bench<F: Fn() -> f32>(label: &str, runs: u32, f: F) -> (f64, f32) {
    // Warm-up (2 rounds)
    let _ = f(); let _ = f();
    let mut total_ns = 0u128;
    let mut result = 0.0f32;
    for _ in 0..runs {
        let t = Instant::now();
        result = f();
        total_ns += t.elapsed().as_nanos();
    }
    let avg_ms = total_ns as f64 / runs as f64 / 1_000_000.0;
    let throughput_gbs = (N as f64 * 4.0) / (total_ns as f64 / runs as f64); // GB/s
    println!("  {label:<28} avg {avg_ms:>7.3} ms   ({throughput_gbs:.2} GB/s)   result={result:.2}");
    (avg_ms, result)
}

// ═══════════════════════════════════════════════════════════════
//  main
// ═══════════════════════════════════════════════════════════════

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║           SIMD Benchmark — 1 000 000 f32 values          ║");
    println!("╚══════════════════════════════════════════════════════════╝");
    println!("  Operation : sum of squares  Σ(xᵢ²)");
    println!("  N         : {N}");
    println!("  Runs      : {RUNS} (average)");
    println!();

    // CPU feature detection
    #[cfg(target_arch = "x86_64")]
    {
        println!("  CPU features detected:");
        println!("    SSE2  : {}", is_x86_feature_detected!("sse2"));
        println!("    SSE4.1: {}", is_x86_feature_detected!("sse4.1"));
        println!("    AVX   : {}", is_x86_feature_detected!("avx"));
        println!("    AVX2  : {}", is_x86_feature_detected!("avx2"));
        println!("    FMA   : {}", is_x86_feature_detected!("fma"));
    }
    println!();

    let data = generate_data(N);

    println!("  Results (run with --release for meaningful numbers):");
    println!("  {}", "─".repeat(65));

    let (scalar_ms, scalar_result) = bench("Scalar (no SIMD)", RUNS, || sum_of_squares_scalar(&data));

    #[cfg(target_arch = "x86_64")]
    let (sse2_ms, sse2_result) = bench("SSE2  (4× f32, 128-bit)", RUNS, || unsafe {
        sum_of_squares_sse2(&data)
    });

    #[cfg(target_arch = "x86_64")]
    let (avx2_ms, avx2_result) = if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
        bench("AVX2+FMA (8× f32, 256-bit)", RUNS, || unsafe {
            sum_of_squares_avx2(&data)
        })
    } else {
        println!("  AVX2: not available on this CPU — skipped");
        (f64::NAN, f32::NAN)
    };

    println!("  {}", "─".repeat(65));
    println!();

    // Speedup analysis (uses ms values from the bench calls above — no re-timing)
    #[cfg(target_arch = "x86_64")]
    {
        println!("  Speedup summary (relative to scalar):");
        println!("    SSE2  vs Scalar : {:.2}×", scalar_ms / sse2_ms);
        if avx2_result.is_finite() {
            println!("    AVX2  vs Scalar : {:.2}×", scalar_ms / avx2_ms);
            println!("    AVX2  vs SSE2   : {:.2}×", sse2_ms   / avx2_ms);
        }
        println!();
        println!("  Numerical difference (scalar vs SSE2):  {:.2}", (scalar_result - sse2_result).abs());
        println!("  (expected: floats reorder differently across SIMD lanes)");
        let _ = avx2_result; // suppress unused warning when avx2 skipped
    }
    let _ = scalar_result;

    println!();
    println!("  What SIMD does:");
    println!("  ┌─────────────────────────────────────────────────────┐");
    println!("  │ Scalar :  [x0]  [x1]  [x2]  [x3]  ... 1 op/cycle  │");
    println!("  │ SSE2   :  [x0  x1  x2  x3]          ... 4 ops/cyc  │");
    println!("  │ AVX2   :  [x0  x1  x2  x3  x4  x5  x6  x7]  8 ops │");
    println!("  └─────────────────────────────────────────────────────┘");
}
