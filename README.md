<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">foldhash-rattle</h1>

<p align="center">
  <strong>foldhash, a fast hash for hash maps, proved equal to a written definition</strong>
  <br />
  The Rust crate <a href="https://github.com/orlp/foldhash"><code>foldhash</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20foldhash%200.2.0-32%2C435%20cases-blue" alt="tested against foldhash 0.2.0: 32,435 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/orlp/foldhash"><img src="https://img.shields.io/badge/port%20of-foldhash-dea584?logo=rust&amp;logoColor=white" alt="port of: foldhash" /></a>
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

foldhash multiplies two words of 64 bits to 128 bits and joins the two halves by xor. That one step, the folded
multiply, takes in 16 bytes at a time, and an integer key costs one of them. The crate has two hashers: `fast` for hash
maps, and `quality`, which multiplies once more at the end.

**Nothing here is proved about collisions or about how good the hash is.** The proofs say which number comes out, and
no more. The crate's own page says that the hash is not for any cryptographic purpose, and this port also leaves out
the states that seed themselves at random.

```rust
use foldhash::fast::FixedState;
use foldhash::quality;
use std::collections::HashMap;

let mut hasher = FixedState::default().build_hasher();
hasher.write_u32(7);
hasher.write(b"lamp");
assert!(hasher.finish() == 0xa981_af6a_2fd8_9acc);

let mut careful = quality::FixedState::with_seed(1).build_hasher();
careful.write_u32(7);
careful.write(b"lamp");
assert!(careful.finish() == 0xcb36_466c_2617_d680);

let mut stock: HashMap<u32, u32, FixedState> = HashMap::with_hasher(FixedState::with_seed(3));
stock.insert(22, 44);
assert!(stock[&22] == 44);
```

| Claim | Basis |
|:--|:--|
| Each hash is the one of a [definition of two pages](foldhash/specs/Lib.antt), for every seed, all shared words, every integer, every slice of every length and every order of the calls | **Proved** |
| A hash depends on the calls, the seed and the shared words only, so equal calls give equal hashes | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate on x86-64, in 32,435 cases | **Tested** |
| Compared with the Rust crate it takes 0.6 times as long for integer keys, about the same for 32 and 64 bytes and from 1 KiB on, 1.4 times as long for 1 to 3 bytes, a fifth longer around 200 bytes, and 30 % longer for `get` in a map | **Measured**, on one machine |
| The definition is the right one | **Tested** only: no standard has one, so it is the crate's own, taken from its source |
| Few keys collide, the hashes are spread well, or the hash resists attacks | **No claim** |

**Related work.** The default hasher of Rattle's own maps is also called
[`FoldHasher`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/hash/fold.rt).
It uses the same folded multiply with one fixed seed and one multiplier, and has contracts that say which number it
gives. Its numbers are others than those of the crate, and it has no seeds to choose, no sponge for integers and no
`quality` variant. [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d)
has other hashes in Rattle, such as xxHash and SipHash, and not this one. A search of GitHub on 2026-12-20 found no
other port of the crate `foldhash` to Rattle; there may be one that the search didn't show. This one has the interface
and the numbers of the Rust crate, and proofs that its hashes are those of the definition.

## Features

- **The numbers of `foldhash` 0.2.0** on x86-64, for integers and slices, with any seed and any shared words.
- **Both hashers**, `fast` and `quality`, with every method of `Hasher`.
- **Proved from a definition on numbers and lists**, for slices of every length: the short way up to 16 bytes, the
  medium way up to 128, and the blocks on four and on six lanes above that.
- **States with a seed that you give**: `FixedState` and `SeedableRandomState`, and `SharedSeed::from_u64`.
- **Laws for your own proofs**, and for a fair picture also some things that the hash doesn't tell apart.
- **No `unsafe`.** The crate reads its bytes through raw pointers, and here every read is in bounds by proof.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/foldhash-rattle.git
cd foldhash-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/foldhash.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/foldhash.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "foldhash_rattle")
local_path_override(module_name = "foldhash_rattle", path = "../foldhash-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@foldhash_rattle//foldhash",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of the hash on numbers and lists of bytes, [`foldhash/specs/Lib.antt`](foldhash/specs/Lib.antt).

No standard and no paper defines this hash. So the definition is the crate's own, read from the source of version 0.2.0
and its comments, and **the proof says that the code does the same as this definition**, and no more. These are its
main lines. `word 8 at bytes` is the number that the 8 bytes from `at` on make, the lowest first, and `seed k seeds` is
one of the six shared words:

```
fold x y = bit_xor (x * y % 2 ^ 64) (x * y / 2 ^ 64)

-- Up to 16 bytes: two words that may overlap
ends bytes =
    cond (leb 8 len) (word 8 0 bytes, word 8 (len - 8) bytes) (
      cond (leb 4 len) (word 4 0 bytes, word 4 (len - 4) bytes) (
        cond (leb 1 len) (word 1 0 bytes, word 1 (len - 1) bytes * 2 ^ 8 + word 1 (len / 2) bytes)
          (0, 0)))

hash_short bytes accumulator seeds =
    fold (bit_xor accumulator (ends bytes).0) (bit_xor (seed 1 seeds) (ends bytes).1)

-- More than 16 bytes: lanes, each of which takes two words at a time
mix bytes key a b lane = fold (bit_xor (word 8 a bytes) lane) (bit_xor (word 8 b bytes) key)

lane stride at zero bytes key start = start
lane stride at (suc n) bytes key start =
    mix bytes key (at + stride * n) (at + stride * n + stride / 2) (lane stride at n bytes key start)

closing at end zero bytes key start = start
closing at end (suc n) bytes key start =
    mix bytes key (at + 16 * n) (end - 16 * suc n) (closing at end n bytes key start)

wide_blocks len = (len - 161) / 96             -- blocks of 96 bytes on six lanes, above 256 bytes
narrow_blocks left = (left - 65) / 64          -- blocks of 64 bytes on four lanes, above 128 bytes

close bytes key from lane0 lane1 =
    let steps = min 4 ((len - from) / 32 + 1) in
    bit_xor (closing from len steps bytes key lane0) (closing (from + 8) (len + 8) steps bytes key lane1)

hash_long bytes accumulator seeds =
    let before = narrow bytes accumulator seeds in
    close bytes (seed 0 seeds) (rest (length bytes)) before.0 before.1

-- The hasher: an accumulator, and a sponge of 128 bits that collects integers
absorb number accumulator seeds =
    fold (bit_xor (number % 2 ^ 64) accumulator) (bit_xor (number / 2 ^ 64) (seed 0 seeds))

write bytes h =
    let turned = rotate h.accumulator (length bytes) in
    record h {
      accumulator = cond (leb (length bytes) 16) (hash_short bytes turned h.seeds) (hash_long bytes turned h.seeds);
    }

write_bits bits number h =
    cond (ltb 128 (h.sponge_len + bits))
      (record h { accumulator = absorb h.sponge h.accumulator h.seeds; sponge = number; sponge_len = bits })
      (record h {
        sponge = bit_or h.sponge (number * 2 ^ h.sponge_len % 2 ^ 128);
        sponge_len = h.sponge_len + bits;
      })

write_wide number h = record h { accumulator = absorb number h.accumulator h.seeds }

finish h = cond (ltb 0 h.sponge_len) (absorb h.sponge h.accumulator h.seeds) h.accumulator

finish_quality h = fold (finish h) arbitrary0
```

The file has the rest: `wide` and `narrow`, which say how the lanes start and how six become four and four become two,
the constants, and how the states make a hasher's seed. The proof checker also computes
[twenty hashes](foldhash/proofs/Examples.antt) from the definition, of all the ways above, and they are the numbers
that the Rust crate printed.

```mermaid
flowchart LR
    src["<b>foldhash/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>foldhash/specs</b><br/>the definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>foldhash/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a hasher as a record of four parts: the accumulator, the sponge, the number of bits in the sponge, and
the six shared words.

| Function | Promise |
|:--|:--|
| `FoldHasher::with_seed` | The accumulator is the seed, the sponge is empty, and the shared words are those given |
| `write` | The hasher becomes `write bytes` of the one before |
| `write_u8` to `write_u64`, `write_usize` | It becomes `write_bits` of the one before, with 8 to 64 bits |
| `write_i8` to `write_i64`, `write_isize` | The same, with the unsigned number that has the same bits |
| `write_u128`, `write_i128` | It becomes `write_wide` of the one before |
| `finish` | `finish` of the hasher, and in `quality` `finish_quality`. The hasher stays as it was |
| `FixedState::with_seed`, `default` | Its hashers start with `fast_seed` of the seed, in `quality` with `quality_seed`, and for `default` with the seed 0 |
| `FixedState::build_hasher` | A new hasher with that accumulator and the fixed shared words |
| `SeedableRandomState::with_seed`, `fixed`, `build_hasher` | The same, with the shared words that it was given |
| `SharedSeed::from_u64`, `global_fixed` | The six words of `shared_seed`, and the fixed ones |

So for any list of calls, the hash is a function of the calls, the seed and the shared words, and of nothing else:
[`foldhash/specs/Lemmas.antt`](foldhash/specs/Lemmas.antt) writes that function down as `hash`. Equal lists of calls
then have equal hashes, which is what a hash map needs from a hasher. The same file has laws for callers. Some say what
the hash gives:

- `one-word`: one `u64` from a new hasher hashes to `fold (bit_xor x seed) (seed 0 seeds)`, a single folded multiply.
- `finish-new`: a hasher that was given nothing gives back its seed.
- `fast-default`, `quality-default`: a seed of 0 is the default, in both modules.
- `shared-forced`: each word that `from_u64` makes has the bits 0, 31 and 63 set, so none is zero.
- `run-append`, `run-seeds`: calls can be made in two runs, and none changes the shared words.

The others say what it doesn't give:

- `own-seed`: **the key that equals a hasher's own seed has the hash 0**, whatever the shared words are. With
  `FixedState::default()` that key is the constant `ARBITRARY3`.
- `two-bytes`: **integers carry no mark of their type.** `write_u8(a)` and `write_u8(b)` leave the hasher as
  `write_u16` of the two does.
- `write-bits-swap`, `wide-bits-swap`: integers wait in the sponge while slices and `u128` go straight to the
  accumulator. So while the sponge has room, the hash is the same whether a slice comes before an integer or after it.
- `cuts-count`: **it matters how a slice is cut.** The bytes 1 and 2 in one `write` and in two make different hashes.
  The checker computes both.
- `fold-zero`: a folded multiply by 0 is 0. The crate's comments name this as the weak point of the step.

No lemma says that two keys have different hashes.

### Maps, and the trait `Hasher`

Rattle's contracts for maps say what a lookup gives only if the hasher takes a number as it takes the number's bytes,
and this hash doesn't. So a `HashMap` with these states is memory safe and [tested](#tests), and no contract says what
its lookups give. The same holds for the traits `std::hash::Hasher` and `BuildHasher`, and so for `hash_one`: their
contracts promise nothing about these types. The methods that you call on a `FoldHasher` or a state directly are its
own, with the contracts of the table above. In the trait's methods, `prove!` states the same results, so the build
checks them, but a caller can't build on that.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Here the definition comes from the same source as the code, so a slip in reading it could be in both. The
  known hashes and the test against the crate are there to find that.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, or how often the keys of a real program collide. A program can still
end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 693 | 217 | 830 |

Much of the code is the methods of `Hasher`, four times over: for two hashers, on the type and in the trait. Most of the
proofs are on long slices: that the loops over blocks of 96 and of 64 bytes leave each lane as the definition says, for
every length, and that the last steps read the right overlapping words. The sponge needs a little arithmetic on bits.

## Design

A hasher holds one word, the accumulator, and a sponge of 128 bits. Integers go into the sponge, and the sponge goes
into the accumulator with one folded multiply when it is full, or at the end. A slice goes to the accumulator at once,
on one of four ways by its length:

```mermaid
flowchart LR
    int["an integer<br/>up to 64 bits"] --> sponge["<b>sponge</b><br/>128 bits"]
    sponge -- "full, or at the end" --> acc["<b>accumulator</b><br/>64 bits"]
    wide["a u128"] --> acc
    slice["a slice"] --> len{"length"}
    len -- "0 to 16" --> short["two words<br/>that may overlap"]
    len -- "17 to 128" --> close["<b>two lanes</b><br/>16 bytes from each end,<br/>up to four times"]
    len -- "129 to 256" --> four["<b>four lanes</b><br/>blocks of 64 bytes"]
    len -- "above 256" --> six["<b>six lanes</b><br/>blocks of 96 bytes"]
    six --> four
    four --> close
    short --> acc
    close --> acc
    acc --> fin["<b>finish</b><br/>in quality: one more multiply"]
    fin --> out["hash<br/>64 bits"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class short,close,four,six,fin step
    class out done
```

The lanes don't wait for each other, so the processor multiplies for several at once. Each lane takes two words in a
step and makes one folded multiply of them. After the blocks, lanes 4 and 5 are joined to lanes 0 and 1 by xor, and
then lanes 2 and 3. The last 17 to 128 bytes are read from both ends towards the middle, so the words may overlap and
no length needs a loop over single bytes. Before a slice goes in, the accumulator is rotated by the slice's length, so
the length counts too.

The code differs from the crate's in how it is written, and not in what it computes:

- The crate moves a slice along and reads it through raw pointers. Here the loops keep an index, and each read is
  proved to be in bounds.
- The crate's `hash_bytes_long` is one function. Here it is three: one for the blocks, one for 17 to 128 bytes, and the
  last steps that both share, so that the common medium lengths don't pay for the blocks' registers.
- Only the code for processors with a multiplication of 64 by 64 to 128 bits is here. The crate has another folded
  multiply for targets without one, which gives other numbers. Bytes are read the lowest first, as on x86-64.

## API

| Part | Available |
|:--|:--|
| `fast::FoldHasher`, `quality::FoldHasher` | `with_seed`, `write`, `write_u8` to `write_u128`, `write_usize`, `write_i8` to `write_i128`, `write_isize`, `finish`, `Clone`, `std::hash::Hasher` |
| `fast::FixedState`, `quality::FixedState` | `with_seed`, `default`, `build_hasher`, `BuildHasher` with `hash_one`, `Default`, `Clone` |
| `fast::SeedableRandomState`, `quality::SeedableRandomState` | `with_seed`, `fixed`, `build_hasher`, `BuildHasher` with `hash_one`, `Clone` |
| `SharedSeed` | `from_u64`, `global_fixed`, `Clone` |

### What is missing

- **`RandomState`**, in both modules, and with it `SeedableRandomState::random`, its `Default`, and
  `SharedSeed::global_random`. In the crate they take their seed from the process: addresses, the time, and a counter.
  This port has no such source. Use `SeedableRandomState::with_seed` or `FoldHasher::with_seed` with a seed that the
  program brings.
- The aliases `HashMap` and `HashSet` and the traits `HashMapExt` and `HashSetExt`, whose `new` makes a `RandomState`.
  Write `std::collections::HashMap<K, V, FixedState>` and `HashMap::with_hasher`.
- The code for targets without a wide multiplication, and for big-endian ones.
- `write_str` and `write_length_prefix`, which the crate has only with the feature `nightly`.
- `Copy` and `Debug` for the states, and a `no_std` build.
- A hasher whose map lookups can be proved, for the reason [above](#maps-and-the-trait-hasher).

### What differs

No hash differs in the [tests](#tests). These things do:

- Rattle's standard library writes a slice of integers such as `[u32]` number by number, and Rust's writes all its
  bytes at once. So `hash_one` of such a slice gives another number here than in Rust. Integers, `bool`, `char`,
  strings, `[u8]` and tuples of these agree, and the tests cover them. `write` itself gives the same in both.
- The methods of a hasher and `build_hasher` can be called without the traits in scope.
- `quality::FoldHasher::with_seed` takes the seed as it is, as in the crate: only the states of `quality` stir the seed
  first.
- One comment in the crate doesn't fit its code. In `fast::SeedableRandomState::with_seed`, the seed is joined with a
  constant "such that with_seed(0) matches default". But `SeedableRandomState::default()` is random, so nothing matches
  it. What does hold is that `with_seed(0, SharedSeed::global_fixed())` is `fixed()`, and that
  `FixedState::with_seed(0)` is `FixedState::default()`. Both are proved here. This port does what the code does.

## Use it with an AI model

[`skills/foldhash-rattle`](skills/foldhash-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code, once the repository is on GitHub:

```
/plugin marketplace add jiayaoqijia/foldhash-rattle
/plugin install foldhash-rattle@foldhash-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/foldhash-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Hash each record of a slice with foldhash and a seed, and prove which number each hash is.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`foldhash/src`](foldhash/src) | The code, with its contracts |
| [`foldhash/specs`](foldhash/specs) | The definition of the hash, and laws for callers |
| [`foldhash/proofs`](foldhash/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes the hashes of 32,435 cases, six in each, and compares them with those of the Rust crate
0.2.0. A case has a seed, some bytes, and a number from which the shared words are made. The six hashes come from the
`fast` and the `quality` hasher with shared words of `from_u64`, from both kinds of `FixedState`, from the default one,
and from a `SeedableRandomState`. A fifth of the cases write one slice, a fifth write it in pieces, a fifth write pieces
with an integer of each type after each, signed ones too, a sixth write only integers, and a fifth hash keys of several
types with `hash_one`. In 790 cases, maps with these states take keys and give them back. The lengths are all from 0 to
1,100, some around 64 KiB and 1 MiB, 3,000,001 and 200 random ones. The bytes are random, all 0, all 255, all high or
counting up, and the seeds are 0, 1, the largest and random ones. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-nine planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- the folded multiply gets a carry of 1 into its product
- 8 to 16 bytes: the second word is the first again
- 4 to 7 bytes: the second word is the first again
- 1 to 3 bytes: the first byte stands for the middle one
- no bytes: one of the two words is 1
- up to 16 bytes: the shared word 0 is used for the shared word 1
- 17 to 128 bytes: lane 1 starts with the shared word 2
- the last steps: those at 32, 64 and 96 bytes come one byte late
- the last steps: a wrong word in the third step
- the last steps: a wrong word in the fourth step
- blocks of 64 bytes: a wrong word for lane 2
- blocks of 64 bytes: one block too few
- blocks of 64 bytes: the lanes are joined crosswise
- lanes 2 and 3 start with each other's shared word
- blocks of 96 bytes: a wrong word for lane 1
- blocks of 96 bytes: lane 5 is joined to lane 0
- blocks of 96 bytes: one block more when exactly 256 bytes are left
- `from_u64`: the third word is made from the first
- `from_u64`: bit 30 is forced, and not bit 31
- `ARBITRARY5` has a wrong digit
- `ARBITRARY9`, one of the fixed shared words, has a wrong digit
- the sponge counts 8 bits after it was emptied, whatever the integer was
- the sponge is tested as if every integer had 8 bits
- an integer goes one bit too high in the sponge
- `write` rotates by the length modulo 32
- `write` hashes a short slice with the accumulator before it was rotated
- `write_u8` counts as 16 bits
- `write_u32` counts as 64 bits
- `write_u128` loses the top bit of its low half
- `finish` puts the sponge in with the shared word 1
- `finish` turns the accumulator by one bit if the sponge is empty
- the trait's `write_u16` writes 32 bits
- `ARBITRARY3` has a wrong digit
- `FixedState::build_hasher` changes the seed
- `SeedableRandomState::build_hasher` changes the seed
- `quality`: `finish` multiplies by `ARBITRARY4`
- `quality`: `ARBITRARY4` has a wrong digit
- `quality`: `write_u64` writes a `u128`
- `quality`: `FixedState::default` has the seed 1

Some proofs name the steps of the code, so a build also refuses a change there that does no harm: of three harmless
changes that were tried, it refused one. So only those bugs are counted for which the build showed a contract's goal
that stays open, or a proof that fails over a value. Six more bugs were refused only because a step had another name,
and aren't in the list. Each was planted again in a way that keeps the names.

</details>

## Benchmarks

The lower the better. `Rust` is `foldhash` 0.2.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the
last column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `write_u32` and `finish` | **0.63 ns** | 0.98 ns | 1.23 ns |
| `write_u64` and `finish` | **0.59 ns** | 0.97 ns | 1.21 ns |
| Two `write_u32` and `finish` | **0.63 ns** | 0.98 ns | 1.17 ns |
| Two `write_u64` and `finish` | **0.74 ns** | 1.18 ns | 1.44 ns |
| `write_u128` and `finish` | **0.72 ns** | 1.13 ns | 1.37 ns |
| Four `write_u8` and `finish` | **0.61 ns** | 0.98 ns | 1.15 ns |
| `quality`: `write_u32` and `finish` | **0.91 ns** | 1.56 ns | 1.65 ns |
| `quality`: `write_u64` and `finish` | **0.90 ns** | 1.66 ns | 1.66 ns |
| `hash_one` of a `u64` | **0.60 ns** | 1.02 ns | 1.14 ns |
| `write_u64`, one after the other, each | **0.95 ns** | 1.40 ns | 2.24 ns |
| 3 bytes | 4.41 ns | 3.14 ns | **3.07 ns** |
| `quality`: 3 bytes | 4.02 ns | **2.89 ns** | 3.39 ns |
| 8 bytes | **2.23 ns** | 2.78 ns | 2.48 ns |
| `quality`: 8 bytes | 2.89 ns | **2.15 ns** | 3.17 ns |
| 16 bytes | **2.32 ns** | 2.73 ns | 2.48 ns |
| `quality`: 16 bytes | 3.00 ns | **2.13 ns** | 3.19 ns |
| 32 bytes | 5.33 ns | **4.93 ns** | 5.61 ns |
| `quality`: 32 bytes | 5.85 ns | **5.53 ns** | 5.94 ns |
| 64 bytes | 6.30 ns | **6.17 ns** | 6.52 ns |
| `quality`: 64 bytes | 7.38 ns | 7.19 ns | **7.05 ns** |
| 200 bytes | 15.61 ns | **12.69 ns** | 14.23 ns |
| `quality`: 200 bytes | 15.17 ns | **12.99 ns** | 14.49 ns |
| 1 to 32 bytes, in no order | **3.18 ns** | 3.51 ns | 4.15 ns |
| 1 KiB | 51.46 ns | **50.00 ns** | 51.64 ns |
| `quality`: 1 KiB | 52.43 ns | **50.74 ns** | 52.27 ns |
| 64 KiB | 3,333 ns | 3,397 ns | **3,227 ns** |
| `quality`: 64 KiB | 3,345 ns | 3,353 ns | **3,258 ns** |
| `HashMap` with `fast::FixedState`, 10,000 inserts, each | **15.32 ns** | 20.38 ns | 20.30 ns |
| `HashMap` with `fast::FixedState`, `get` | 4.57 ns | **3.47 ns** | 3.69 ns |
| `HashMap` with `quality::FixedState`, 10,000 inserts, each | **17.22 ns** | 20.74 ns | 19.88 ns |
| `HashMap` with `quality::FixedState`, `get` | 5.24 ns | 4.13 ns | **4.10 ns** |

The rows on integers hash 1,024 numbers, each with a hasher of its own, and the rows on bytes hash 64 slices of the
same length. The processor works on several at once, so these are times for many hashes in a row, and not for one
alone.

**Where this port is slower.** For slices of 1 to 3 bytes it takes about 1.4 times as long, close to a nanosecond more.
Around 200 bytes, where blocks of 64 bytes are used, it is slower by a fifth. The `quality` hasher on 8 and 16 bytes is
slower by a third than Rust as it comes, and a little faster than Rust with AVX2. `get` in a map is slower by 28 to
32 %, which compares the maps of the two standard libraries and not only the hashes: Rattle's inserts quicker, and
Rust's finds quicker. For 32 and 64 bytes and from 1 KiB on, the three columns are within 9 % of each other, which is
within what the machine varies by. Long slices take about 20 GB in a second in all three.

**Where it is faster.** For integer keys it takes about 0.6 times as long as Rust, and for slices of 8 and 16 bytes with
the `fast` hasher 0.8 to 0.9 times.

These are the best of 270 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Should my map use it?

In Rattle, mostly not yet. Rattle's default hasher is quick too, folds in the same way, and has lookups with proofs, so
it is the first choice for a map that has no special needs. Use this library when you want the numbers or the interface
of the Rust crate, or a seed for each map.

### Does a seed protect a map against chosen keys?

Nothing is proved about that, and this port has no random seed of its own. The crate's page calls the hash "minimally
DoS-resistant" with a random state, and warns against `FixedState` for keys from strangers. If you need a hash with a
secret key and a known design, use [siphasher-rattle](https://github.com/jiayaoqijia/siphasher-rattle).

### `fast` or `quality`?

The crate's page says: `fast` for hash maps, and `quality` where an algorithm counts on the spread of the hashes, such
as HyperLogLog. Here `quality` is proved to be one more folded multiply at the end, and nothing is proved about what
that gains.

### May I store the hashes, or send them to another program?

No. The crate says that its hashes may change between versions and between platforms. This library follows 0.2.0 on
x86-64.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `foldhash` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //foldhash:foldhash.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine.

## Security

Nobody has audited this code. Keys that collide are no bug, since nothing is claimed about them. If you think that you
have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/foldhash-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.
[RustSec](https://rustsec.org) lists no advisory for the crate `foldhash` (looked up on 2026-12-20).

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

foldhash-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The hash and the interface are those of [`foldhash`](https://github.com/orlp/foldhash), copyright (c) 2024 Orson
Peters, which is under the [zlib license](licenses/foldhash/LICENSE). This is an altered version in another language,
and not the original software. Its author has no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes
from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
