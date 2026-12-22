<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">rand_pcg-rattle</h1>

<p align="center">
  <strong>PCG random number generators, proved to give exactly their numbers</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-random/rngs/tree/master/rand_pcg"><code>rand_pcg</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20rand__pcg%200.10.3-24%2C033%20cases-blue" alt="tested against rand_pcg 0.10.3: 24,033 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-random/rngs/tree/master/rand_pcg"><img src="https://img.shields.io/badge/port%20of-rand__pcg-dea584?logo=rust&amp;logoColor=white" alt="port of: rand_pcg" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Not for secrets.** PCG generators are fast and small, and their output can be predicted from a few words. The
> proofs say which numbers come out, not how random they are. `Debug` is tested, and has no contract.

Simulations, games and tests want random numbers that come out the same each time from the same seed. The Rust crate
`rand_pcg` has four PCG generators for that, with a jump ahead by any number of steps. This port has the same four, with
the crate's constants and output functions. It is proved that each call gives exactly the words or bytes that a short
definition says, and that `advance(n)` lands exactly where `n` steps do.

```rust
use rand_core::Rng;
use rand_pcg::Pcg32;

let mut rng = Pcg32::new(42, 54);
assert!(rng.next_u32() == 0xa15c02b7);
assert!(rng.next_u32() == 0x7b47f409);

let mut ahead = Pcg32::new(42, 54);
ahead.advance(2);
let mut stepped = Pcg32::new(42, 54);
stepped.next_u64();
assert!(ahead == stepped);
```

| Claim | Basis |
|:--|:--|
| `next_u32`, `next_u64` and `fill_bytes` of `Pcg32`, `Pcg64`, `Pcg64Mcg` and `Pcg64Dxsm` give exactly the words and bytes of the definition, and take its steps | **Proved**, for every state |
| `advance(n)` is `n` steps, for every `n` | **Proved** |
| `new`, `from_state`, `from_seed` and `seed_from_u64` give the state and stream of the definition | **Proved** |
| The numbers are good enough for your use | **No claim** |
| It gives the same results as the Rust crate in 24,033 cases | **Tested** |
| A word takes as long as in the Rust crate, give or take 10 %, `fill_bytes` is faster, and `Pcg64::advance` is 1.5 to 1.8 times slower | **Measured**, on one machine |

**Related work.** [rand_core-rattle](https://github.com/jiayaoqijia/rand_core-rattle) is the port of the traits that
these generators implement, and this repository has a copy of it.

## Features

- **Proved from the definition**, for every state, stream and length.
- **Jump ahead, proved.** The crate's loop over the bits of the distance, with its proof that it composes the steps.
- **The crate's interface**: `Pcg32` (`Lcg64Xsh32`), `Pcg64` (`Lcg128Xsl64`), `Pcg64Mcg` (`Mcg128Xsl64`) and
  `Pcg64Dxsm` (`Lcg128CmDxsm64`), with `new`, `from_state`, `advance`, `state`, `stream`, `Clone`, `PartialEq`, `Eq`,
  `Debug`, `Rng`, `TryRng` and `SeedableRng`.
- **Laws for callers**: the generators' `TryRng` laws say what each call gives, and `run-add` says that jumps add up.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/rand_pcg-rattle.git
cd rand_pcg-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/rand_pcg.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/rand_pcg.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

The crate needs Rust 1.85 or newer for the oracle and the benchmark. The first build also checks the proofs of
Rattle's standard library, which took about 25 minutes here. This library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rand_pcg_rattle")
local_path_override(module_name = "rand_pcg_rattle", path = "../rand_pcg-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@rand_pcg_rattle//rand_core",
        "@rand_pcg_rattle//rand_pcg",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`rand_pcg/specs/Lib.antt`](rand_pcg/specs/Lib.antt), with the numbers of `Pcg32`:

```
lcg size mul inc state = (state * mul + inc) % size        -- one step
run size mul inc k state = …                               -- k steps

increment size stream = bit_or (stream * 2 % size) 1       -- always odd
start64 state inc = lcg size64 mul64 inc ((state + inc) % size64)

xsh_rr state = rotate_right 32 (bit_xor (state / 2^18) state / 2^27 % 2^32) (state / 2^59)
```

`Pcg64` and `Pcg64Mcg` use `xsl_rr` of the state after the step, with 128 bits of state; `Pcg64Mcg` has the increment
0. `Pcg64Dxsm` uses `dxsm` of the state before the step, with a 64-bit multiplier.

```mermaid
flowchart LR
    src["<b>rand_pcg/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>rand_pcg/specs</b><br/>the steps and outputs"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>rand_pcg/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `next_u32` | The output of the state (for the 128-bit ones, its low 32 bits), and one step |
| `next_u64` | `Pcg32`: two words, the first one low, and two steps. The others: one output and one step |
| `fill_bytes` | The bytes of the next `⌈len / word⌉` words, lowest byte first, and that many steps |
| `advance(delta)` | The state is `run` of `delta` steps, and the stream is the same |
| `new`, `from_state` | The increment of the stream, and the state of the definition |
| `from_seed`, `seed_from_u64` | The state and increment from the seed's words, lowest byte first |
| `state`, `stream` | The state, and half the increment |

Nothing panics, and every call ends. The proof checker computes the crate's own test values from the definition, in
[`rand_pcg/proofs/Examples.antt`](rand_pcg/proofs/Examples.antt). [`example`](example) proves for a caller that
`advance(n)` and `n` calls of `next_u32` leave two generators alike.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`rand_pcg/src`](rand_pcg/src), and the definition above.
- **The port of `rand_core`**, in [`rand_core`](rand_core), which has its own proofs and is checked by each build.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how random the numbers are. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 468 | 285 | 613 |

The code counts the copied package `rand_core` out. Most of the proof is about `advance`: the loop keeps a pair
`(mult, plus)` that stands for `2^i` steps and one for the steps done so far, and the proof shows that composing them
over the bits of the distance gives `run` of it. The rest is the bytes that `fill_bytes` writes, through a loop copied
from `rand_core`.

## Design

**A step** is `state * mul + inc`, which wraps around at 2^64 or 2^128. The output function mixes the high bits into the
word that comes out. **`advance`** is fast exponentiation for affine maps: `k` steps are `x ↦ A·x + C`, two such maps
compose to another, and the loop squares the map for each bit of the distance.

```mermaid
flowchart LR
    d["delta"] --> bit{"lowest bit<br/>of delta"}
    bit -- "1" --> acc["acc ∘= cur"]
    bit -- "0" --> sq
    acc --> sq["cur ∘= cur<br/>delta /= 2"]
    sq --> more{"delta > 0"}
    more -- "yes" --> bit
    more -- "no" --> out["state = acc(state)"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class acc,sq step
    class out done
```

The bytes of `fill_bytes` come from one generic loop over the words of any generator, proved once for all four.

## API

| Part | Available |
|:--|:--|
| Types | `Lcg64Xsh32`, `Lcg128Xsl64`, `Mcg128Xsl64`, `Lcg128CmDxsm64`, and the aliases `Pcg32`, `Pcg64`, `Pcg64Mcg`, `Pcg64Dxsm` |
| Methods | `new`, `from_state` (not for `Mcg128Xsl64`), `advance`, `state`, `stream` (not for `Mcg128Xsl64`) |
| Traits | `Clone`, `PartialEq`, `Eq`, `Debug`, `TryRng` (and so `Rng`), `SeedableRng` |
| Re-export | `rand_pcg::rand_core` |

### What is missing

- The `serde` feature.
- A `no_std` build.

## Layout

| Folder | Contents |
|:--|:--|
| [`rand_pcg/src`](rand_pcg/src) | The code, with its contracts |
| [`rand_pcg/specs`](rand_pcg/specs) | The definition of the steps and outputs, and laws for callers |
| [`rand_pcg/proofs`](rand_pcg/proofs) | The proofs |
| [`rand_core`](rand_core) | The traits, copied from rand_core-rattle with their proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 24,033 cases, and compares each with what the Rust crate 0.10.3 gave. Each makes one of the
four generators in one of four ways (`new`, `from_state`, `from_seed` or `seed_from_u64`), then draws words with
`next_u32` or `next_u64`, fills 0 to 1000 bytes, jumps with `advance` by up to 2^128 - 1 and draws three words, or
clones it, and then compares the state, the stream and `==`. 4,032 cases have chosen values, among them the crate's
own tests and the edges of every length and distance, and 20,000 are random. One more checks the text of `Debug`. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Fifteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `Pcg32`'s output rotates by the wrong bits of the state
- `Pcg32::next_u64` flips a bit
- `Pcg32::fill_bytes` steps twice for each word
- `Pcg32::advance` jumps in another stream
- `Pcg32::new` shifts the stream one bit too far
- `Pcg32::stream` drops two bits
- `Pcg32::from_seed` sets two bits of the increment
- `Pcg32::state` gives the increment
- `Pcg64` multiplies by a wrong constant
- XSL RR rotates by the wrong bits
- `Pcg64Mcg::next_u32` takes the high half of the word
- `Pcg64Mcg::new` sets two bits of the state
- `Pcg64::from_state` sets two bits of the increment
- DXSM folds the high half by the wrong number of bits
- `Pcg64Dxsm::advance` jumps with another multiplier

Each time the build stopped with a goal that was open or false for some value, and made no executable. Bugs that the
build refused only because a proof no longer fit the code aren't counted.

</details>

## Benchmarks

One call, and the lower the better; `next_u32` and `next_u64` are timed over 1,024 calls in a row. `Rust` is `rand_pcg`
0.10.3, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc
assume it too. Each figure is the best of three runs of nine.

| Generator | Call | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `Pcg32` | `next_u32` | 2.35 ns | 2.23 ns | 2.26 ns |
|  | `next_u64` | 5.02 ns | 6.39 ns | 4.61 ns |
|  | `fill_bytes`, 1 KiB | 484 ns | 597 ns | 616 ns |
| `Pcg64` | `next_u32` | 3.12 ns | 2.86 ns | 2.95 ns |
|  | `next_u64` | 3.11 ns | 2.84 ns | 2.89 ns |
|  | `fill_bytes`, 1 KiB | 403 ns | 733 ns | 449 ns |
| `Pcg64Mcg` | `next_u32` | 2.73 ns | 2.58 ns | 2.6 ns |
|  | `next_u64` | 2.83 ns | 2.75 ns | 2.67 ns |
|  | `fill_bytes`, 1 KiB | 335 ns | 366 ns | 443 ns |
| `Pcg64Dxsm` | `next_u32` | 3.08 ns | 3.02 ns | 2.97 ns |
|  | `next_u64` | 3.14 ns | 6.12 ns | 2.98 ns |
|  | `fill_bytes`, 1 KiB | 399 ns | 418 ns | 426 ns |
| `Pcg32` | `advance`, a random distance | 169 ns | 168 ns | 222 ns |
| `Pcg64` | `advance`, a random distance | 1.66 µs | 1.14 µs | 904 ns |

A single word takes about as long here as in Rust: up to 1.1 times longer for `next_u32` and `next_u64`, which is a
fraction of a nanosecond, and less for `Pcg32::next_u64` and `Pcg64Dxsm::next_u64` without AVX2. `fill_bytes` is faster
here than in both. `advance` is the slowest part: for `Pcg64` it is 1.5 times slower than Rust and 1.8 times slower
than Rust with AVX2, since its 128-bit products are not made as fast. The machine was running other work, so the
figures move by a few percent from run to run.

## Use it with an AI model

[`skills/rand_pcg-rattle`](skills/rand_pcg-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/rand_pcg-rattle
/plugin install rand_pcg-rattle@rand_pcg-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/rand_pcg-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Shuffle a deck with Pcg64 from a fixed seed, and prove that the same seed always gives the same order.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## FAQ

**Can I use it for keys or tokens?** No. PCG is not a cryptographic generator, and the proofs don't say otherwise.

**Why does `stream` not give back what I passed to `new`?** The increment is `2 * stream + 1`, so the highest bit of
the stream is lost, as in the crate, whose documentation says so.

**Can `advance` go backwards?** Yes, the long way round: `advance(2^64 - 1)` on `Pcg32` is 2^64 - 1 steps, which
come to one step back since the steps repeat after 2^64. The proof is about the steps, so it covers any distance, but
it doesn't prove that they repeat.

**Which of the crate's advisories does this rule out?** RustSec lists none for `rand_pcg`.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/rand_pcg-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface, the constants and the algorithms are those of the Rust crate
[`rand_pcg`](https://github.com/rust-random/rngs/tree/master/rand_pcg) by the Rand project developers, Paul Dicker,
Melissa O'Neill and PCG Project contributors, under MIT or Apache-2.0, whose notices are in
[`licenses/rand_pcg`](licenses/rand_pcg). [THIRD_PARTY.md](THIRD_PARTY.md) has the details.
