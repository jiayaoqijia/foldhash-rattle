// Copyright 2026 The foldhash-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The bytes that a line of the test file names. tests/oracle compiles this file too.

/// SplitMix64, by Sebastiano Vigna (public domain).
pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

pub fn bytes(pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let mut random = Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    for i in 0..len {
        let byte = match pattern {
            0 => 0,
            1 => 255,
            2 => random.next() >> 56,
            3 => random.next() >> 60 | 240,
            _ => i as u64 & 255,
        };
        out.push(byte as u8);
    }
    out
}

/// Where to cut: up to 8 places, in order.
pub fn cuts(seed: u64, len: usize) -> Vec<usize> {
    let mut random = Random { state: seed ^ 0xadc83b19e793491b };
    let mut out: Vec<usize> = Vec::new();
    let mut at = 0;
    for _ in 0..random.next() % 8 {
        at += (random.next() % (len - at + 1) as u64) as usize;
        out.push(at);
    }
    out.push(len);
    out
}
