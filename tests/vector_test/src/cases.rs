// Copyright 2026 The foldhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The hashes of one line of the test file. tests/oracle compiles this file too, against the Rust crate, so both
// programs make the same calls.

use crate::bytes;
use foldhash::fast::{self, FixedState, SeedableRandomState};
use foldhash::quality;
use foldhash::SharedSeed;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};

/// Writes an integer of each type, in an order that depends on the seed.
macro_rules! integers {
    ($hasher:expr, $seed:expr) => {
        for i in 0..12 {
            let seed: u64 = $seed;
            let x = seed.rotate_left(5 * i as u32);
            match (seed % 12 + 5 * i) % 12 {
                0 => $hasher.write_u8(x as u8),
                1 => $hasher.write_u16(x as u16),
                2 => $hasher.write_u32(x as u32),
                3 => $hasher.write_u64(x),
                4 => $hasher.write_usize(x as usize),
                5 => $hasher.write_u128((x as u128) << 64 | (x ^ 0x5a5a) as u128),
                6 => $hasher.write_i8(x as i8),
                7 => $hasher.write_i16(x as i16),
                8 => $hasher.write_i32(x as i32),
                9 => $hasher.write_i64(x as i64),
                10 => $hasher.write_isize(x as isize),
                _ => $hasher.write_i128((x as i128) << 64 | (x ^ 0xa5a5) as i128),
            }
        }
    };
}

/// The same through the trait, as a `Hash` does it
fn all<H: Hasher>(hasher: &mut H, data: &[u8], cuts: &[usize], seed: u64, with_integers: bool) -> u64 {
    let mut from = 0;
    for &to in cuts {
        hasher.write(&data[from..to]);
        if with_integers {
            integers!(hasher, seed ^ to as u64);
        }
        from = to;
    }
    hasher.finish()
}

pub fn hashes(kind: u8, start: u64, pattern: u64, seed: u64, len: usize) -> [u64; 6] {
    if kind == b'n' {
        return numbers(start, seed, len);
    }
    let data = bytes::bytes(pattern, seed, len);
    match kind {
        b'w' => whole(start, seed, &data),
        b'k' => keys(&data, start, seed),
        b'm' => maps(&data, start),
        _ => pieces(start, seed, &data, &bytes::cuts(seed, len), kind == b'i'),
    }
}

/// One slice
fn whole(start: u64, seed: u64, data: &[u8]) -> [u64; 6] {
    let shared = SharedSeed::from_u64(seed);
    let mut speedy = fast::FoldHasher::with_seed(start, &shared);
    speedy.write(data);
    let mut careful = quality::FoldHasher::with_seed(start, &shared);
    careful.write(data);
    let mut fixed = FixedState::with_seed(start).clone().build_hasher();
    let mut fixed_careful = quality::FixedState::with_seed(start).clone().build_hasher();
    let mut plain = FixedState::default().build_hasher();
    plain.write(data);
    let mut seedable = quality::SeedableRandomState::with_seed(start, SharedSeed::global_fixed()).build_hasher();
    seedable.write(data);
    [
        speedy.finish(),
        careful.finish(),
        all(&mut fixed, data, &[data.len()], 0, false),
        all(&mut fixed_careful, data, &[data.len()], 0, false),
        plain.finish(),
        seedable.finish(),
    ]
}

/// Slices one after the other, and integers between them
fn pieces(start: u64, seed: u64, data: &[u8], cuts: &[usize], with_integers: bool) -> [u64; 6] {
    let shared = SharedSeed::from_u64(seed ^ start);
    let mut speedy = fast::FoldHasher::with_seed(start, &shared);
    let mut careful = quality::FoldHasher::with_seed(start, &shared);
    let mut from = 0;
    let mut on_the_way: u64 = 0;
    let mut careful_on_the_way: u64 = 0;
    for &to in cuts {
        speedy.write(&data[from..to]);
        careful.write(&data[from..to]);
        if with_integers {
            integers!(speedy, seed ^ to as u64);
            integers!(careful, seed ^ to as u64);
        }
        on_the_way ^= speedy.clone().finish();
        careful_on_the_way ^= careful.clone().finish();
        from = to;
    }
    let mut seedable = SeedableRandomState::with_seed(start, SharedSeed::global_fixed()).build_hasher();
    let mut fixed_careful = quality::FixedState::with_seed(seed).build_hasher();
    [
        speedy.finish(),
        on_the_way,
        careful.finish(),
        careful_on_the_way,
        all(&mut seedable, data, cuts, seed, with_integers),
        all(&mut fixed_careful, data, cuts, seed, with_integers),
    ]
}

/// `count` integers of one type, so that the sponge fills at every place
fn numbers(start: u64, seed: u64, count: usize) -> [u64; 6] {
    let shared = SharedSeed::from_u64(seed);
    let mut random = bytes::Random { state: seed };
    let mut bytes = fast::FoldHasher::with_seed(start, &shared);
    let mut shorts = fast::FoldHasher::with_seed(start, &shared);
    let mut words = quality::FoldHasher::with_seed(start, &shared);
    let mut longs = FixedState::with_seed(start).build_hasher();
    let mut sizes = quality::FixedState::with_seed(start).build_hasher();
    let mut mixed = SeedableRandomState::fixed().build_hasher();
    for i in 0..count {
        let x = random.next();
        bytes.write_u8(x as u8);
        shorts.write_u16(x as u16);
        words.write_u32(x as u32);
        longs.write_u64(x);
        sizes.write_usize(x as usize);
        match x % 5 {
            0 => mixed.write_u8((x >> 8) as u8),
            1 => mixed.write_u16((x >> 8) as u16),
            2 => mixed.write_u32((x >> 8) as u32),
            3 => mixed.write_u64(x >> 8),
            _ => mixed.write_u128((x as u128) << 61 | i as u128),
        }
    }
    [bytes.finish(), shorts.finish(), words.finish(), longs.finish(), sizes.finish(), mixed.finish()]
}

/// Keys of some types, as the standard library writes them
fn keys(data: &[u8], start: u64, seed: u64) -> [u64; 6] {
    let mut text = String::new();
    for &byte in data {
        text.push((b'a' + byte % 26) as char);
    }
    let state = FixedState::with_seed(start);
    let careful = quality::FixedState::with_seed(start);
    let seedable = SeedableRandomState::fixed();
    let careful_seedable = quality::SeedableRandomState::fixed();
    let one = state.hash_one(data) ^ state.hash_one(seed as i32);
    let two = careful.hash_one(text.as_str());
    let three = state.hash_one((seed as u8, seed ^ 99, data.len() % 2 == 0));
    let four = careful.hash_one(text) ^ careful.hash_one('x');
    let five = seedable.hash_one(seed) ^ seedable.hash_one((seed as u32, (seed >> 32) as u32));
    let six = careful_seedable.hash_one(seed as u128 * 0x1_0000_0000_0000_0001)
        ^ careful_seedable.hash_one((seed, seed ^ 1, seed as u16));
    [one, two, three, four, five, six]
}

macro_rules! fill {
    ($map:expr, $set:expr, $data:expr) => {{
        let (mut map, mut set) = ($map, $set);
        let mut sum: u64 = 0;
        for (i, &byte) in $data.iter().enumerate() {
            let key = byte as u64 * 0x0101_0000_0001 ^ i as u64 / 3;
            if let Some(old) = map.insert(key, i as u32) {
                sum += old as u64;
            }
            if i % 5 == 0 {
                set.insert(key);
            }
            if i % 7 == 0 {
                map.remove(&(key ^ 1));
            }
        }
        for i in 0..$data.len() as u64 * 2 {
            let key = i * 0x0101_0000_0001;
            sum += map.get(&key).copied().unwrap_or(3) as u64;
            if set.contains(&key) {
                sum += 1 << 40;
            }
        }
        sum ^ (map.len() as u64) << 48 ^ (set.len() as u64) << 56
    }};
}

/// What maps and sets give doesn't depend on the hash.
fn maps(data: &[u8], start: u64) -> [u64; 6] {
    let map: HashMap<u64, u32, FixedState> = HashMap::with_hasher(FixedState::with_seed(start));
    let set: HashSet<u64, FixedState> = HashSet::with_hasher(FixedState::with_seed(start));
    let one = fill!(map, set, data);
    let map: HashMap<u64, u32, quality::FixedState> = HashMap::with_hasher(quality::FixedState::with_seed(start));
    let set: HashSet<u64, quality::FixedState> = HashSet::with_hasher(quality::FixedState::with_seed(start));
    let two = fill!(map, set, data);
    let map: HashMap<u64, u32, SeedableRandomState> = HashMap::with_hasher(SeedableRandomState::fixed());
    let set: HashSet<u64, SeedableRandomState> = HashSet::with_hasher(SeedableRandomState::fixed());
    let three = fill!(map, set, data);
    let mut words: HashMap<Vec<u8>, usize, FixedState> = HashMap::with_hasher(FixedState::default());
    for piece in data.chunks(3) {
        *words.entry(piece.to_vec()).or_insert(0) += 1;
    }
    let mut most: u64 = 0;
    for (_, &count) in &words {
        most = most.max(count as u64);
    }
    [one, two, three, most << 32 | words.len() as u64, data.len() as u64, start]
}
