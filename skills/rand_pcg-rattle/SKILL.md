---
name: rand_pcg-rattle
description: "Use rand_pcg-rattle, proved PCG random number generators for Rattle (Pcg32, Pcg64, Pcg64Mcg, Pcg64Dxsm). Use when Rattle code (.rt files) needs reproducible random numbers from a seed, jumps a generator ahead, when porting Rust code that uses the `rand_pcg` crate, or when a proof has to say which numbers a generator gives."
license: GPL-3.0-only
---

# rand_pcg-rattle

The four PCG generators of the Rust crate `rand_pcg` 0.10.3, with the traits of `rand_core`. Their contracts are
proved: each call gives exactly the words or bytes of a short definition, and `advance(n)` is `n` steps. They are
**not** for secrets: PCG output can be predicted, and the proofs say nothing about how random it is.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `rand_pcg-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/rand_pcg-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "rand_pcg_rattle")
   local_path_override(module_name = "rand_pcg_rattle", path = "../rand_pcg-rattle")
   ```

3. Add `"@rand_pcg_rattle//rand_core"` and `"@rand_pcg_rattle//rand_pcg"` to the `deps` of the target in `BUILD.bazel`,
   beside `"@rattle//library/std"`. Use this `rand_core`, not another copy, so that the traits are the same.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use rand_core::{Rng, SeedableRng};
use rand_pcg::{Pcg32, Pcg64, Pcg64Dxsm, Pcg64Mcg};

let mut a = Pcg32::new(42, 54);            // state, stream
let w = a.next_u32();                      // 0xa15c02b7
let mut b = Pcg64::seed_from_u64(7);
let x = b.next_u64();
let mut bytes = [0u8; 10];
b.fill_bytes(&mut bytes);                  // two words of 8 bytes, the last 6 bytes dropped
a.advance(1000);                           // as 1000 calls of next_u32
let c = Pcg64Mcg::new(5);                  // no stream; the state is made odd
let d = Pcg64Dxsm::from_state(1, 2);       // no step at the start, unlike new
```

- **`Pcg32` is 32-bit**: `next_u64` is two words, the first one low, and two steps. The other three give 64 bits a
  step, and `next_u32` is the low half of one.
- **`fill_bytes` takes a whole word for each part of one**: 10 bytes from `Pcg64` take two steps.
- **`stream()` gives back the stream without its highest bit**, since the increment is `2 * stream + 1`.
- **`new` takes one step after setting the state; `from_state` takes the state as it is.** `Pcg64Mcg` has only `new`.
- `Debug` shows no state. It is tested, and has no contract.

## Prove with it

`Rattle.rand_pcg.specs` has the definitions, on numbers:

| Word | Meaning |
|:--|:--|
| `lcg size mul inc state`, `run size mul inc k state` | One step, and `k` steps |
| `size64`, `mul64`, `xsh_rr`, `start64` | `Pcg32`: the modulus, the multiplier, the output, the state after `new` |
| `size128`, `mul128`, `xsl_rr`, `xsl_rr_after`, `start128` | `Pcg64` and `Pcg64Mcg` (output after the step) |
| `mul_cm`, `dxsm`, `start_cm` | `Pcg64Dxsm` (output before the step) |
| `increment size stream` | The odd increment of a stream |
| `outputs out size mul inc k state` | The outputs of `k` steps in turn |

A generator's fields are `it.state` and `it.increment`. `advance` says
`self.new.state ≡ run size64 mul64 self.old.increment delta self.old.state`, and `next_u32` and the others say it
through the `TryRng` laws `gives_u32`, `gives_u64` and `gives_bytes` of each type, which `rand_core`'s `Rng` passes on.

`Rattle.rand_pcg.specs.Lemmas` has `run-add size mul inc a b s`: `a + b` steps are `b` steps and then `a`.
[`example/src/main.rt`](../../example/src/main.rt) proves that `advance(n)` and `n` calls of `next_u32` leave two
generators alike, with one loop invariant.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
