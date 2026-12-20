// Copyright 2026 The foldhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `foldhash` 0.2.0 gives.
//!
//! A line is `KIND START PATTERN SEED LENGTH` and then the six numbers of `cases.rs`, all in base 10. START is the
//! seed of the hasher. PATTERN, SEED and LENGTH name the bytes (`bytes.rs`), and SEED also gives the shared words.
//! The kinds are:
//!
//! - `w`: one slice
//! - `p`: the same bytes in pieces
//! - `i`: in pieces, with one integer of each type after each
//! - `n`: LENGTH integers of one type, for each type
//! - `k`: keys of some types, as the standard library writes them
//! - `m`: what maps and sets give

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

/// The numbers that `foldhash/proofs/Examples.antt` has the checker compute from the definition.
fn examples() {
    use foldhash::fast::{FixedState, FoldHasher};
    use foldhash::SharedSeed;
    use std::hash::{BuildHasher, Hasher};
    let pattern = |len: usize| -> Vec<u8> { (0..len).map(|i| (i * 7 + 3) as u8).collect() };
    let fast = |data: &[u8]| {
        let mut hasher = FixedState::default().build_hasher();
        hasher.write(data);
        hasher.finish()
    };
    let careful = |data: &[u8]| {
        let mut hasher = foldhash::quality::FixedState::with_seed(7).build_hasher();
        hasher.write(data);
        hasher.finish()
    };
    println!("empty {}", fast(b""));
    println!("a {}", fast(b"a"));
    println!("hello {}", fast(b"hello"));
    println!("hello_world {}", fast(b"hello world"));
    for len in [16, 17, 40, 100, 129, 200, 257, 300, 400] {
        println!("pattern-{len} {} {}", fast(&pattern(len)), careful(&pattern(len)));
    }
    let mut hasher = FixedState::with_seed(1).build_hasher();
    hasher.write_u64(42);
    println!("u64 {}", hasher.finish());
    let mut hasher = FixedState::with_seed(1).build_hasher();
    hasher.write_u32(1);
    hasher.write_u8(2);
    hasher.write_u16(3);
    hasher.write_u64(4);
    hasher.write_u64(5);
    hasher.write_u128(6 << 64 | 7);
    println!("integers {}", hasher.finish());
    let shared = SharedSeed::from_u64(1);
    let mut hasher = FoldHasher::with_seed(5, &shared);
    hasher.write(&pattern(300));
    hasher.write_u16(9);
    println!("from_u64 {}", hasher.finish());
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write, or `examples`");
    if path == "examples" {
        return examples();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    let mut lengths: Vec<usize> = (0..=1100).collect();
    lengths.extend([65_535, 65_536, 65_537, (1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..200 {
        lengths.push((1100 + random.next() % 20_000) as usize);
    }
    for len in lengths {
        for pattern in 0..5 {
            for kind in [b'w', b'p', b'i', b'n', b'k', b'm'] {
                if (kind == b'm' && (len > 1100 || len % 7 != 0)) || (kind == b'n' && len > 1100) {
                    continue;
                }
                let start = match random.next() % 8 {
                    0 => 0,
                    1 => u64::MAX,
                    2 => 1,
                    _ => random.next(),
                };
                let seed = match random.next() % 16 {
                    0 => 0,
                    1 => u64::MAX,
                    _ => random.next(),
                };
                write!(out, "{} {start} {pattern} {seed} {len}", kind as char).unwrap();
                for hash in cases::hashes(kind, start, pattern, seed, len) {
                    write!(out, " {hash}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
