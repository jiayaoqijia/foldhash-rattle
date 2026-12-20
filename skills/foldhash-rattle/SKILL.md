---
name: foldhash-rattle
description: "Use foldhash-rattle, the fast hash for hash maps of the Rust crate foldhash 0.2.0, with proofs for Rattle. Use when Rattle code (.rt files) uses `foldhash::fast` or `foldhash::quality`, `FoldHasher`, `FixedState`, `SeedableRandomState` or `SharedSeed`, when porting Rust code that uses the `foldhash` crate, or when a proof has to say what such a hash is."
license: GPL-3.0-only
---

# foldhash-rattle

The hash of the Rust crate `foldhash` 0.2.0, as it is on x86-64. Its contracts are proved from a definition of two
pages, which is the crate's own, so your proofs can build on them.

**Nothing is proved about collisions, and it is no cryptographic hash.** This port also has no random seed: every state
here has a seed that the program gives it. Don't use it for keys that strangers choose, unless the program brings a
secret seed, and even then the proofs promise nothing.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `foldhash-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/foldhash-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "foldhash_rattle")
   local_path_override(module_name = "foldhash_rattle", path = "../foldhash-rattle")
   ```

3. Add `"@foldhash_rattle//foldhash"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use foldhash::SharedSeed;
use foldhash::fast::{FixedState, FoldHasher};
use foldhash::quality;
use std::collections::HashMap;

let mut hasher = FixedState::default().build_hasher();     // or FixedState::with_seed(seed)
hasher.write_u32(id);
hasher.write(name);
let hash = hasher.finish();

let mut careful = quality::FixedState::with_seed(seed).build_hasher();

let shared = SharedSeed::from_u64(2026);                   // six shared words from one number
let mut own = FoldHasher::with_seed(seed, &shared);

let mut stock: HashMap<u32, u32, FixedState> = HashMap::with_hasher(FixedState::with_seed(3));
```

- **`RandomState` is missing**, and so are `SeedableRandomState::random`, `SharedSeed::global_random`, and the crate's
  `HashMap`, `HashSet` and their `Ext` traits. Write `std::collections::HashMap<K, V, FixedState>` and
  `HashMap::with_hasher`.
- `SeedableRandomState::with_seed` takes a `&'static SharedSeed`. `SharedSeed::global_fixed()` is one. A `SharedSeed`
  of your own lives as long as its variable, so give it to `FoldHasher::with_seed` directly.
- **Integers wait in a sponge of 128 bits**, and nothing marks their types. So `write_u8(a)` and `write_u8(b)` give
  what `write_u16` of the two gives, and a slice written after an integer may be hashed before it.
- **How a slice is cut matters**: `write(b"ab")` isn't `write(b"a")` and `write(b"b")`.
- **Don't store the hashes.** Other versions of the crate and other targets give other numbers.
- A contract says nothing of a lookup in a map with these states. If a proof needs that, use the standard library's
  default hasher.

## Prove with it

A contract sees a hasher as a record `Hasher` with the fields `accumulator`, `sponge`, `sponge_len` and `seeds`, the
last being the list of the six shared words. A `FixedState` is a number, the accumulator that its hashers start with.
`Rattle.foldhash.specs` has the definitions:

| Word | Meaning |
|:--|:--|
| `new seed seeds` | A new hasher |
| `write bytes h` | The hasher after a slice |
| `write_bits 32 number h` | The hasher after an integer of 32 bits. `usize` has 64 |
| `write_wide number h` | The hasher after a `u128` |
| `modulo number (2 ^ 32)` | The unsigned number with the bits of a negative one, here for `i32` |
| `finish h`, `finish_quality h` | What `finish` gives in `fast`, and in `quality` |
| `fast_seed seed`, `quality_seed seed` | The accumulator that a state with this seed gives its hashers |
| `fixed_seeds`, `shared_seed number` | The shared words of `global_fixed()`, and of `from_u64(number)` |
| `fold x y` | The folded multiply |

| After | The fact is |
|:--|:--|
| `FixedState::default()`, `FixedState::with_seed(seed)` | `result ≡ fast_seed 0`, `result ≡ fast_seed seed` |
| `quality::FixedState::with_seed(seed)` | `result ≡ quality_seed seed` |
| `state.build_hasher()` on a `FixedState` | `result ≡ new self.now fixed_seeds` |
| `FoldHasher::with_seed(seed, &shared)` | `result ≡ new seed shared_seed.now` |
| `hasher.write_u32(number)` | `self.new ≡ write_bits 32 number self.old` |
| `hasher.write_u128(number)` | `self.new ≡ write_wide number self.old` |
| `hasher.write(bytes)` | `self.new ≡ write bytes.now self.old` |
| `hasher.finish()` | `result ≡ finish self.now`, or `finish_quality self.now` in `quality` |

These hold for calls on a `FoldHasher` or a state itself. In code that is generic over `H: Hasher` or
`S: BuildHasher`, and so for `hash_one`, nothing is known of it.

So a function that hashes a record can promise the exact value, and the default tactic proves it:

```rattle
ghost { from Rattle.foldhash.specs use fast_seed, finish, fixed_seeds, new, write, write_bits };

#[total]
pub fn of_record(id: u32, name: &[u8]) -> u64
    ensures { result ≡ finish (write name.now (write_bits 32 id (new (fast_seed 0) fixed_seeds))) }
{
    let mut hasher = FixedState::default().build_hasher();
    hasher.write_u32(id);
    hasher.write(name);
    hasher.finish()
}
```

`Rattle.foldhash.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `one-word x seed seeds small` | One `u64` from a new hasher hashes to `fold (bit_xor x seed) (seed 0 seeds)` |
| `finish-new` | A hasher that was given nothing gives back its seed |
| `run`, `hash`, `run-append` | The hasher after a list of calls, and that calls can be made in two runs |
| `step-seeds`, `run-seeds` | No call changes the shared words |
| `fold-small`, `fold_comm`, `fold-zero` | The folded multiply stays below `2 ^ 64`, takes its words in either order, and gives 0 for 0 |
| `fast-default`, `quality-default` | A seed of 0 is the default, in both modules |
| `shared-count`, `shared-forced` | `from_u64` gives six words, and each has the bits 0, 31 and 63 set |
| `own-seed`, `two-bytes`, `write-bits-swap`, `wide-bits-swap`, `cuts-count` | What the hash doesn't tell apart, or does |

No lemma says that two keys have different hashes. If a proof of yours needs that, this hash can't give it.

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
