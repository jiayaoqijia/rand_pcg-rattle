// Copyright 2026 The rand_pcg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the four generators. This file also compiles against the Rust crate `rand_pcg`, with which it compares:
// see README.md.

use rand_pcg::rand_core::Rng;
use rand_pcg::{Pcg32, Pcg64, Pcg64Dxsm, Pcg64Mcg};
use std::hint::black_box;
use std::time::Instant;

// `best` is the time of all rounds together, and each round makes `calls` calls.
fn report(name: &str, what: &str, best: u64, rounds: usize, calls: usize) {
    let hundredths = best * 100 / (rounds * calls) as u64;
    println!("{:<10} {:<14} {:>7}.{:02} ns", name, what, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 9;

fn words<R: Rng + Clone>(name: &str, rng: R) {
    let rounds = 20000;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = rng.clone();
        let start = Instant::now();
        for _ in 0..rounds {
            let mut sum: u32 = 0;
            for _ in 0..1024 {
                sum = sum.wrapping_add(rng.next_u32());
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, "next_u32", best, rounds, 1024);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = rng.clone();
        let start = Instant::now();
        for _ in 0..rounds {
            let mut sum: u64 = 0;
            for _ in 0..1024 {
                sum = sum.wrapping_add(rng.next_u64());
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, "next_u64", best, rounds, 1024);

    let mut best = u64::MAX;
    let mut bytes = vec![0u8; 1024];
    for _ in 0..RUNS {
        let mut rng = rng.clone();
        let start = Instant::now();
        for _ in 0..rounds {
            rng.fill_bytes(&mut bytes);
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, "fill_bytes 1KiB", best, rounds, 1);
}

pub fn all() {
    // A first round, not reported, so that the processor is up to speed for the first line.
    let mut warm = Pcg32::new(black_box(1), 2);
    let start = Instant::now();
    while start.elapsed().as_millis() < 500 {
        black_box(warm.next_u32());
    }

    words("Pcg32", Pcg32::new(black_box(42), 54));
    words("Pcg64", Pcg64::new(black_box(42), 54));
    words("Pcg64Mcg", Pcg64Mcg::new(black_box(42)));
    words("Pcg64Dxsm", Pcg64Dxsm::new(black_box(42), 54));

    let rounds = 200000;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = Pcg32::new(black_box(42), 54);
        let start = Instant::now();
        for i in 0..rounds {
            rng.advance(black_box(0x9E37_79B9_7F4A_7C15 ^ i as u64));
        }
        black_box(rng.next_u32());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Pcg32", "advance", best, rounds, 1);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = Pcg64::new(black_box(42), 54);
        let start = Instant::now();
        for i in 0..rounds {
            rng.advance(black_box(0x9E37_79B9_7F4A_7C15_F39C_C060_5CED_C834 ^ i as u128));
        }
        black_box(rng.next_u64());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Pcg64", "advance", best, rounds, 1);
}
