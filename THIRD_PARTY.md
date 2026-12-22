# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `rand_pcg`

Copyright 2018 Developers of the Rand project, 2017 Paul Dicker, and 2014-2017 Melissa O'Neill and PCG Project
contributors, under the [MIT](licenses/rand_pcg/LICENSE-MIT) or [Apache-2.0](licenses/rand_pcg/LICENSE-APACHE) license,
as you choose. [`licenses/rand_pcg/COPYRIGHT`](licenses/rand_pcg/COPYRIGHT) is the project's own notice.

| Files | Follow |
|:--|:--|
| `rand_pcg/src/lib.rt`, `pcg64.rt`, `pcg128.rt`, `pcg128cm.rt` | Version 0.10.3: the names, the signatures, the constants, the output functions, the seeding and the documentation comments, which are kept where they still hold |
| `rand_pcg/src/jump.rt` | The loop of the crate's `advance`, from Brown's "Random Number Generation with Arbitrary Stride" (1994), as a function of its own |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The Rust crate `rand_core`, and its port

The package [`rand_core`](rand_core) is a copy of the one in
[rand_core-rattle](https://github.com/jiayaoqijia/rand_core-rattle) at commit `74a3f5b`, with its proofs, unchanged.
That repository is under the same license and has the same authors. It is a port of the Rust crate `rand_core` 0.10.1 by
the Rand Project Developers and the Rust Project Developers, under MIT or Apache-2.0, whose notices are in
[`licenses/rand_core`](licenses/rand_core).

`rand_pcg/src/words.rt` has the loop of `rand_core`'s `fill_bytes_via_next_word`. `rand_pcg/proofs/Lists.antt` is
copied from rand_core-rattle, and `rand_pcg/proofs/Bytes.antt` from its `Blocks.antt`.

## The definition

`rand_pcg/specs/Lib.antt` follows Melissa O'Neill's "PCG: A Family of Simple Fast Space-Efficient Statistically Good
Algorithms for Random Number Generation" (2014) and the crate. It copies no text from either. The examples in
`rand_pcg/proofs/Examples.antt` are those of the crate's tests.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
