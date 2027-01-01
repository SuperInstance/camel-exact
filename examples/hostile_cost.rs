//! Hostile-input orient cost: exact `camel_exact::orient` versus f64 cross-product sign.
//!
//! Frozen corpus: 32 triples in four classes of 8. Warmup 200 passes. Timed 2000 passes.
//! Host/`std` example. Not part of the `no_std` kernel.

use camel_exact::{orient, Pt2, Rat};
use std::hint::black_box;
use std::time::Instant;

const CASES: usize = 32;
const WARMUP: usize = 200;
const PASSES: usize = 2000;

fn r(n: i128, d: i128) -> Rat {
    Rat::new(n, d).expect("frozen corpus rational")
}

fn p(x: Rat, y: Rat) -> Pt2 {
    Pt2::new(x, y)
}

fn pi(x: i128, y: i128) -> Pt2 {
    Pt2::new(Rat::from_int(x), Rat::from_int(y))
}

fn corpus() -> [(Pt2, Pt2, Pt2); CASES] {
    [
        // Class A: near-collinear integers in 0..=1_000_000.
        (pi(0, 0), pi(1_000_000, 1_000_000), pi(500_000, 500_000)),
        (pi(0, 0), pi(1_000_000, 1_000_000), pi(1_000_000, 999_999)),
        (pi(0, 0), pi(1_000_000, 1_000_000), pi(999_999, 1_000_000)),
        (pi(1, 1), pi(999_999, 999_999), pi(500_000, 500_001)),
        (pi(10, 10), pi(999_990, 999_990), pi(500_000, 500_000)),
        (pi(0, 0), pi(1_000_000, 0), pi(500_000, 1)),
        (pi(0, 1), pi(1_000_000, 1), pi(250_000, 2)),
        (pi(2, 2), pi(888_888, 888_888), pi(444_444, 444_445)),
        // Class B: integer coordinates strictly above 2^53.
        (
            pi(9_007_199_254_740_993, 9_007_199_254_740_993),
            pi(9_007_199_254_740_995, 9_007_199_254_740_994),
            pi(9_007_199_254_740_997, 9_007_199_254_740_996),
        ),
        (
            pi(9_007_199_254_740_993, 1),
            pi(9_007_199_254_740_995, 2),
            pi(9_007_199_254_740_997, 3),
        ),
        (
            pi(9_007_199_254_740_992 + 1, 9_007_199_254_740_992 + 3),
            pi(9_007_199_254_740_992 + 5, 9_007_199_254_740_992 + 7),
            pi(9_007_199_254_740_992 + 11, 9_007_199_254_740_992 + 13),
        ),
        (
            pi(-9_007_199_254_740_993, 9_007_199_254_740_995),
            pi(-9_007_199_254_740_997, 9_007_199_254_740_999),
            pi(-9_007_199_254_741_001, 9_007_199_254_741_003),
        ),
        (
            pi(9_007_199_254_740_993, -9_007_199_254_740_995),
            pi(9_007_199_254_740_997, -9_007_199_254_740_999),
            pi(9_007_199_254_741_009, -9_007_199_254_741_001),
        ),
        (
            pi(10_000_000_000_000_000, 10_000_000_000_000_001),
            pi(10_000_000_000_000_002, 10_000_000_000_000_003),
            pi(10_000_000_000_000_004, 10_000_000_000_000_006),
        ),
        (
            pi(9_007_199_254_740_993, 0),
            pi(0, 9_007_199_254_740_995),
            pi(9_007_199_254_740_997, 9_007_199_254_740_997),
        ),
        (
            pi(9_007_199_254_740_993, 9_007_199_254_740_993),
            pi(9_007_199_254_740_994, 9_007_199_254_740_995),
            pi(9_007_199_254_740_996, 9_007_199_254_740_998),
        ),
        // Class C: non-integer rationals, denominators in 3..=97.
        (
            p(r(1, 3), r(1, 5)),
            p(r(2, 3), r(3, 5)),
            p(r(4, 7), r(5, 7)),
        ),
        (
            p(r(1, 7), r(2, 7)),
            p(r(3, 11), r(4, 11)),
            p(r(5, 13), r(6, 13)),
        ),
        (
            p(r(-1, 9), r(1, 9)),
            p(r(2, 9), r(-2, 9)),
            p(r(1, 17), r(3, 17)),
        ),
        (
            p(r(8, 15), r(7, 15)),
            p(r(11, 19), r(13, 19)),
            p(r(17, 23), r(19, 23)),
        ),
        (
            p(r(1, 29), r(2, 31)),
            p(r(3, 37), r(4, 41)),
            p(r(5, 43), r(6, 47)),
        ),
        (
            p(r(10, 53), r(11, 59)),
            p(r(12, 61), r(13, 67)),
            p(r(14, 71), r(15, 73)),
        ),
        (
            p(r(-3, 79), r(5, 83)),
            p(r(7, 89), r(-11, 97)),
            p(r(13, 97), r(17, 89)),
        ),
        (
            p(r(1, 97), r(96, 97)),
            p(r(2, 89), r(87, 89)),
            p(r(3, 83), r(80, 83)),
        ),
        // Class D: non-unit denominators and large numerators so the unreduced
        // i128 fast path can overflow, while the reduced Rat path still returns a sign.
        // i128::MAX/8 numerators overflow the reduced path too; those fail closed
        // and are not timed.
        (
            p(r(1_000_000_000_000, 3), r(1_000_000_000_000, 5)),
            p(r(1_000_000_000_011, 3), r(1_000_000_000_013, 5)),
            p(r(1_000_000_000_017, 7), r(1_000_000_000_019, 11)),
        ),
        (
            p(r(1_000_000_000_000, 7), r(1_000_000_000_000, 11)),
            p(r(1_000_000_000_023, 7), r(-1_000_000_000_029, 11)),
            p(r(-1_000_000_000_031, 13), r(1_000_000_000_037, 17)),
        ),
        (
            p(r(2_000_000_000_000, 9), r(2_000_000_000_000, 9)),
            p(r(2_000_000_000_001, 9), r(2_000_000_000_000, 9)),
            p(r(2_000_000_000_000, 9), r(2_000_000_000_001, 9)),
        ),
        (
            p(r(1_000_000_000_000, 97), r(1_000_000_000_000, 89)),
            p(r(1_000_000_000_041, 97), r(1_000_000_000_043, 89)),
            p(r(1_000_000_000_047, 83), r(1_000_000_000_053, 79)),
        ),
        (
            p(r(-1_000_000_000_000, 5), r(1_000_000_000_000, 7)),
            p(r(-1_000_000_000_059, 5), r(1_000_000_000_061, 7)),
            p(r(-1_000_000_000_067, 11), r(1_000_000_000_071, 13)),
        ),
        (
            p(r(3_000_000_000_000, 1), r(0, 1)),
            p(r(0, 1), r(3_000_000_000_000, 1)),
            p(r(3_000_000_000_000, 3), r(3_000_000_000_000, 3)),
        ),
        (
            p(r(1_000_000_000_000, 15), r(1_000_000_000_000, 21)),
            p(r(1_000_000_000_073, 15), r(1_000_000_000_079, 21)),
            p(r(1_000_000_000_083, 27), r(1_000_000_000_089, 33)),
        ),
        (
            p(r(1_000_000_000_097, 3), r(-1_000_000_000_101, 5)),
            p(r(1_000_000_000_103, 7), r(-1_000_000_000_107, 11)),
            p(r(1_000_000_000_109, 13), r(-1_000_000_000_113, 17)),
        ),
    ]
}

fn to_f64(pt: Pt2) -> (f64, f64) {
    (
        pt.x.num() as f64 / pt.x.den() as f64,
        pt.y.num() as f64 / pt.y.den() as f64,
    )
}

fn orient_f64(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> i8 {
    let v = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

fn median_p99(samples: &mut [u128]) -> (u128, u128) {
    samples.sort_unstable();
    let n = samples.len();
    let median = samples[n / 2];
    let p99 = samples[(n * 99) / 100];
    (median, p99)
}

fn main() {
    let cases = corpus();
    let mut truth = [0i8; CASES];
    for (i, (a, b, c)) in cases.iter().copied().enumerate() {
        truth[i] = orient(a, b, c).unwrap_or_else(|e| {
            panic!("frozen corpus case {i} exact orient failed: {e}");
        });
    }

    for _ in 0..WARMUP {
        for (a, b, c) in cases {
            black_box(orient(black_box(a), black_box(b), black_box(c)).unwrap());
            let af = to_f64(a);
            let bf = to_f64(b);
            let cf = to_f64(c);
            black_box(orient_f64(black_box(af), black_box(bf), black_box(cf)));
        }
    }

    let mut exact_ns = vec![0u128; PASSES];
    let mut f64_ns = vec![0u128; PASSES];
    let mut exact_misclass = 0u64;
    let mut f64_misclass = 0u64;
    let orient_calls = (CASES * PASSES) as u64;

    for pass in 0..PASSES {
        let t0 = Instant::now();
        for (i, (a, b, c)) in cases.iter().copied().enumerate() {
            let got = orient(black_box(a), black_box(b), black_box(c)).unwrap();
            if got != truth[i] {
                exact_misclass += 1;
            }
            black_box(got);
        }
        exact_ns[pass] = t0.elapsed().as_nanos();

        let t1 = Instant::now();
        for (i, (a, b, c)) in cases.iter().copied().enumerate() {
            let got = orient_f64(
                black_box(to_f64(a)),
                black_box(to_f64(b)),
                black_box(to_f64(c)),
            );
            if got != truth[i] {
                f64_misclass += 1;
            }
            black_box(got);
        }
        f64_ns[pass] = t1.elapsed().as_nanos();
    }

    let (exact_median_ns, exact_p99_ns) = median_p99(&mut exact_ns);
    let (f64_median_ns, f64_p99_ns) = median_p99(&mut f64_ns);
    let ratio_milli = exact_median_ns
        .saturating_mul(1000)
        .checked_div(f64_median_ns)
        .unwrap_or(0);

    println!("cases={CASES}");
    println!("warmup_passes={WARMUP}");
    println!("passes={PASSES}");
    println!("orient_calls={orient_calls}");
    println!("exact_median_ns={exact_median_ns}");
    println!("exact_p99_ns={exact_p99_ns}");
    println!("f64_median_ns={f64_median_ns}");
    println!("f64_p99_ns={f64_p99_ns}");
    println!("ratio_milli={ratio_milli}");
    println!("exact_misclass={exact_misclass}/{orient_calls}");
    println!("f64_misclass={f64_misclass}/{orient_calls}");
    println!("median_index=n/2");
    println!("p99_index=(n*99)/100");
}
