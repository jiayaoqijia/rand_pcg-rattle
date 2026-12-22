# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each generator gives exactly the numbers of the definition.** For `Pcg32`, `Pcg64`, `Pcg64Mcg` and `Pcg64Dxsm`,
`next_u32`, `next_u64` and `fill_bytes` give the output function of the state, and take the step of the linear
congruential generator, as [`rand_pcg/specs/Lib.antt`](rand_pcg/specs/Lib.antt) defines them. `fill_bytes` gives the
bytes of the next words, lowest byte first, and takes one step for each word that it starts. The contracts are in
`rand_pcg/src`, on the methods and in the generators' `TryRng` and `SeedableRng` laws.

**`advance(delta)` lands where `delta` steps do**, for every `delta` up to 2^64 - 1 (or 2^128 - 1): the state is
`run` of the steps. The loop is the crate's, Brown's jump-ahead, and its proof goes over each bit of `delta`. The lemma
`run-add` in [`rand_pcg/specs/Lemmas.antt`](rand_pcg/specs/Lemmas.antt) says that two jumps make one with the sum.

**Making a generator.** `new`, `from_state`, `from_seed` and `seed_from_u64` give the state and the increment of the
definition; `state` and `stream` give them back. The increment is always odd.

**The stream stays the same.** No call but `new`, `from_state` and the seeding changes the increment.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the numbers random enough? | Nothing. The proofs say which numbers come out, not how good they are. PCG is not a cryptographic generator |
| Is `Debug` right? | It is tested against the crate, and has no contract |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 24,033 cases give the same results. The contracts say nothing of the crate |
| Is the output function right for the PCG paper? | The definition follows the crate and the paper, and the crate's own test values are computed from it in [`rand_pcg/proofs/Examples.antt`](rand_pcg/proofs/Examples.antt) |
| Serde | The crate's optional `serde` feature is not ported |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is about 90 lines. The examples above check it against the crate's test values.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **The port of `rand_core`**, whose traits and `seed_from_u64` this library uses. It comes with its own proofs, which
  each build checks too.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
