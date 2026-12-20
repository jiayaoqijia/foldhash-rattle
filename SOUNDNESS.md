# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The hashers give the hash that the definition in [`foldhash/specs/Lib.antt`](foldhash/specs/Lib.antt) gives.** This
holds for every seed, all six shared words, every integer, every slice of every length, and every order of the calls.
The contracts are in [`foldhash/src/fast.rt`](foldhash/src/fast.rt) and
[`foldhash/src/quality.rt`](foldhash/src/quality.rt). The definition is the Rust crate's own, taken from its source,
since no standard has one. So the proof says that the code does the same as a definition of two pages. It doesn't say
that the definition is a good hash.

**A hash depends on the calls, the seed and the shared words, and on nothing else.** Each call's contract gives the new
state as a function of the old one and the argument, so equal sequences of calls on equal states give equal hashes.
`write` depends on the bytes and the state only, and not on where the slice lies or what is around it.

**The states make the hashers that the definition says**: `FixedState` and `SeedableRandomState` in both modules, with
and without a seed, and `SharedSeed::from_u64`.

**Some laws of the hash**, in [`foldhash/specs/Lemmas.antt`](foldhash/specs/Lemmas.antt). They are small: what one
integer gives, that the shared words are never changed, and several things that the hash doesn't tell apart.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Do different keys have different hashes? | Nothing, for any pair of keys. Nothing is proved about collisions, about how the hashes are spread, or about attacks |
| Is `quality` better than `fast`? | Nothing is proved. The crate's author measured it. Here it is one more multiplication, and the proof says only that |
| What does a `HashMap` with these states give for a key? | [Tests](README.md#tests). The contracts of Rattle's maps say it only for hashers that take a number as they take its bytes, and this hash doesn't |
| What does a hasher do in code that takes any `Hasher`, such as `hash_one`? | The trait's contracts promise such code nothing. Inside the methods, `prove!` states the right result, so the build checks them, but a caller can't use it. The tests compare `hash_one` with the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 32,435 cases give the same results. The contracts say nothing of the crate |
| What does the crate give on other targets? | Not looked at. Without a wide multiplication the crate folds in another way, and gives other numbers |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the hash.** It is about two pages. If it copied the crate's source wrongly, the code would do the
  same wrong thing, and the proofs would hold. Against that, the proof checker computes 20 hashes that the crate
  printed from it, in [`foldhash/proofs/Examples.antt`](foldhash/proofs/Examples.antt), and the vector test compares the
  code with the crate.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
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
