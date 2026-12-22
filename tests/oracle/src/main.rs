// Copyright 2026 The rand_pcg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes the file that tests/vector_test replays, with what the Rust crate `rand_pcg` gives.
//
// Each line is a case: numbers with a space between them, each below 2^64. A 128-bit number is two of them, the
// low one first. The first nine say what the case is:
//
//   GEN KIND A_LO A_HI B_LO B_HI OP N_LO N_HI
//
// GEN is 0 for Pcg32, 1 for Pcg64, 2 for Pcg64Mcg and 3 for Pcg64Dxsm. KIND says how the generator is made:
//
//   0   new(A, B), or new(A) for Pcg64Mcg
//   1   from_state(A, B); Pcg64Mcg has none, and uses new(A)
//   2   from_seed of the bytes of A_LO, A_HI, B_LO and B_HI, each lowest byte first, cut to the seed's length
//   3   seed_from_u64(A_LO)
//
// OP says what is done with it, and what the crate gave follows:
//
//   0   N next_u32: the words
//   1   N next_u64: the words
//   2   fill_bytes of N bytes that were 170: the bytes
//   3   advance(N), and then 3 next_u64: the words
//   4   N next_u64 on a clone, then 1 next_u64 on the original: 1 if it is the first of the clone's, else 0
//
// After that come the generator's state and stream, each as two numbers (the stream is 0 for Pcg64Mcg), and 1 if
// the generator equals one made again with `from_state` of them (or `new` of the state for Pcg64Mcg), else 0.

use rand_pcg::rand_core::{Rng, SeedableRng};
use rand_pcg::{Pcg32, Pcg64, Pcg64Dxsm, Pcg64Mcg};
use std::fmt::Write as _;

/// SplitMix64, to pick the cases.
struct Pick(u64);

impl Pick {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[derive(Clone, Copy)]
struct Case {
    gen: u64,
    kind: u64,
    a: u128,
    b: u128,
    op: u64,
    n: u128,
}

fn lo(x: u128) -> u64 {
    x as u64
}

fn hi(x: u128) -> u64 {
    (x >> 64) as u64
}

fn seed_bytes(case: &Case) -> [u8; 32] {
    let mut seed = [0u8; 32];
    seed[..16].copy_from_slice(&case.a.to_le_bytes());
    seed[16..].copy_from_slice(&case.b.to_le_bytes());
    seed
}

/// What a generator does that the four have in common.
trait Pcg: Rng + Clone + PartialEq {
    fn make(case: &Case) -> Self;
    fn jump(&mut self, delta: u128);
    fn parts(&self) -> (u128, u128);
    fn again(&self) -> Self;
}

macro_rules! pcg {
    ($t:ty, $int:ty, $seed:literal) => {
        impl Pcg for $t {
            fn make(case: &Case) -> Self {
                match case.kind {
                    0 => <$t>::new(case.a as $int, case.b as $int),
                    1 => <$t>::from_state(case.a as $int, case.b as $int),
                    2 => {
                        let mut seed = [0u8; $seed];
                        seed.copy_from_slice(&seed_bytes(case)[..$seed]);
                        <$t>::from_seed(seed)
                    }
                    _ => <$t>::seed_from_u64(lo(case.a)),
                }
            }
            fn jump(&mut self, delta: u128) {
                self.advance(delta as $int)
            }
            fn parts(&self) -> (u128, u128) {
                (self.state() as u128, self.stream() as u128)
            }
            fn again(&self) -> Self {
                <$t>::from_state(self.state(), self.stream())
            }
        }
    };
}

pcg!(Pcg32, u64, 16);
pcg!(Pcg64, u128, 32);
pcg!(Pcg64Dxsm, u128, 32);

impl Pcg for Pcg64Mcg {
    fn make(case: &Case) -> Self {
        match case.kind {
            0 | 1 => Pcg64Mcg::new(case.a),
            2 => {
                let mut seed = [0u8; 16];
                seed.copy_from_slice(&seed_bytes(case)[..16]);
                Pcg64Mcg::from_seed(seed)
            }
            _ => Pcg64Mcg::seed_from_u64(lo(case.a)),
        }
    }
    fn jump(&mut self, delta: u128) {
        self.advance(delta)
    }
    fn parts(&self) -> (u128, u128) {
        (self.state(), 0)
    }
    fn again(&self) -> Self {
        Pcg64Mcg::new(self.state())
    }
}

fn run<R: Pcg>(case: &Case, out: &mut Vec<u64>) {
    let mut rng = R::make(case);
    let n = case.n;
    match case.op {
        0 => {
            for _ in 0..n {
                out.push(rng.next_u32() as u64);
            }
        }
        1 => {
            for _ in 0..n {
                out.push(rng.next_u64());
            }
        }
        2 => {
            let mut bytes = vec![170u8; n as usize];
            rng.fill_bytes(&mut bytes);
            out.extend(bytes.iter().map(|&b| b as u64));
        }
        3 => {
            rng.jump(n);
            for _ in 0..3 {
                out.push(rng.next_u64());
            }
        }
        _ => {
            let mut copy = rng.clone();
            let first = copy.next_u64();
            for _ in 1..n {
                copy.next_u64();
            }
            out.push((rng.next_u64() == first) as u64);
        }
    }
    let (state, stream) = rng.parts();
    out.extend([lo(state), hi(state), lo(stream), hi(stream), (rng.again() == rng) as u64]);
}

fn line(case: &Case, text: &mut String) {
    let mut out = vec![case.gen, case.kind, lo(case.a), hi(case.a), lo(case.b), hi(case.b), case.op, lo(case.n), hi(case.n)];
    match case.gen {
        0 => run::<Pcg32>(case, &mut out),
        1 => run::<Pcg64>(case, &mut out),
        2 => run::<Pcg64Mcg>(case, &mut out),
        _ => run::<Pcg64Dxsm>(case, &mut out),
    }
    let words: Vec<String> = out.iter().map(|x| x.to_string()).collect();
    writeln!(text, "{}", words.join(" ")).unwrap();
}

fn wide(pick: &mut Pick) -> u128 {
    match pick.below(6) {
        0 => pick.below(100) as u128,
        1 => pick.next() as u128,
        2 => u128::MAX - pick.below(3) as u128,
        3 => (1u128 << 64) - 1 + pick.below(3) as u128,
        _ => (pick.next() as u128) | ((pick.next() as u128) << 64),
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut text = String::new();
    let mut count = 0usize;
    // The reference values of the crate's tests, and every op with simple arguments.
    for gen in 0..4 {
        for kind in 0..4 {
            for (a, b) in [(42u128, 54u128), (0, 0), (1234, 567), (u128::MAX, u128::MAX)] {
                for (op, ns) in [
                    (0u64, vec![0u128, 1, 6, 100]),
                    (1, vec![1, 6, 100]),
                    (2, (0..=41).chain([63, 64, 65, 1000]).collect()),
                    (3, vec![0, 1, 2, 20, 1000, (1 << 64) - 1, 1 << 64, u128::MAX]),
                    (4, vec![1, 5]),
                ] {
                    for n in ns {
                        line(&Case { gen, kind, a, b, op, n }, &mut text);
                        count += 1;
                    }
                }
            }
        }
    }
    // Random cases.
    let mut pick = Pick(0x5EED);
    for _ in 0..20000 {
        let gen = pick.below(4);
        let kind = pick.below(4);
        let op = pick.below(5);
        let n = match op {
            0 | 1 => pick.below(40) as u128,
            2 => pick.below(300) as u128,
            3 => wide(&mut pick),
            _ => 1 + pick.below(20) as u128,
        };
        let case = Case { gen, kind, a: wide(&mut pick), b: wide(&mut pick), op, n };
        line(&case, &mut text);
        count += 1;
    }
    std::fs::write(&path, text).expect("cannot write the file");
    println!("{count} cases");
}
