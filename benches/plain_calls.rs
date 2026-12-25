//! Time per call of the three most used scalar functions: `ellipk`, `jacobi_sn_cn_dn` and `nome`.
//! Run: `cargo bench --offline --bench plain_calls`. No dependency: the clock is `std::time`.
use core::hint::black_box;
use std::io::Write as _;
use std::time::Instant;

use ricemath_elliptic_modular::{ellipk, jacobi_sn_cn_dn, nome};

const CALLS: u32 = 200_000;
const ROUNDS: usize = 7;

/// Median over `ROUNDS` rounds of the time of one call, in nanoseconds.
fn per_call_ns<F: FnMut(f64)>(mut f: F) -> f64 {
    let mut rounds = Vec::with_capacity(ROUNDS);
    for _ in 0..ROUNDS {
        let start = Instant::now();
        for i in 0..CALLS {
            // Arguments spread over (0.05, 0.95).
            f(0.05 + 0.9 * f64::from(i % 1000) / 1000.0);
        }
        rounds.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
    }
    rounds.sort_by(f64::total_cmp);
    rounds.get(ROUNDS / 2).copied().unwrap_or(f64::NAN)
}

fn main() {
    let k = per_call_ns(|m| {
        black_box(ellipk(black_box(m)).ok());
    });
    let j = per_call_ns(|m| {
        black_box(jacobi_sn_cn_dn(black_box(0.7), black_box(m)).ok());
    });
    let n = per_call_ns(|m| {
        black_box(nome(black_box(m)).ok());
    });
    let mut out = std::io::stdout().lock();
    for (name, v) in [("ellipk", k), ("jacobi_sn_cn_dn", j), ("nome", n)] {
        if writeln!(out, "{name}_f64_ns {v:.1}").is_err() {
            return;
        }
    }
}
