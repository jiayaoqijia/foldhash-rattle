# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `foldhash`

By Orson Peters, under the [zlib license](licenses/foldhash/LICENSE). That license asks that altered versions be plainly
marked as such: everything here is an altered version, rewritten in another language, and not the original software.

| Files | Follow |
|:--|:--|
| `foldhash/specs/Lib.antt` | `folded_multiply`, `hash_bytes_short` and `hash_bytes_long` in `src/lib.rs` of version 0.2.0, the hasher in `src/fast.rs` and `src/quality.rs`, and `SharedSeed::from_u64` in `src/seed.rs`, with their constants, written as a definition on numbers and lists |
| `foldhash/src/bytes.rt` | The same three functions of `src/lib.rs` as code. The long one is cut into three functions, and reads by index where the crate moves a slice along |
| `foldhash/src/fast.rt`, `foldhash/src/quality.rt` | `FoldHasher`, `FixedState` and `SeedableRandomState` in `src/fast.rs` and `src/quality.rs`, with the crate's names and signatures |
| `foldhash/src/seed.rt` | `SharedSeed`, `from_u64` and the fixed shared seed in `src/seed.rs` |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository. The
numbers in `foldhash/proofs/Examples.antt` were printed by `tests/oracle`.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
