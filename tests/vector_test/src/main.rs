// Copyright 2026 The either-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the calls in the files named on the command line, which tests/oracle wrote with the Rust crate `either`, and
// checks that this repository's `either` gives the same answers. A call that panicked in the crate is a call that
// the contract allows to panic, so it is checked to be one on the wrong side, and not run.

mod ops;

use std::fs;

fn number(shown: &[u8]) -> u32 {
    let mut n: u32 = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as u32;
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<u32> {
    let mut all: Vec<u32> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]));
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

// Whether the crate's panic is where the contract allows one.
fn may_panic(name: &[u8], side: u32) -> bool {
    let wants_left = name == b"unwrap_left" || name == b"expect_left";
    let wants_right = name == b"unwrap_right" || name == b"expect_right";
    (wants_left && side == 1) || (wants_right && side == 0)
}

fn main() {
    let mut calls = 0;
    let mut panics = 0;
    for path in std::env::args().skip(1) {
        let text = fs::read(&path).unwrap();
        for line in text.split(|&b| b == b'\n') {
            if line.is_empty() {
                continue;
            }
            let w = words(line);
            let (name, side, v, c) = (w[0], number(w[1]), number(w[2]), number(w[3]));
            assert!(w[4] == b"=");
            if w[5] == b"!" {
                assert!(may_panic(name, side), "the crate panicked where the contract doesn't allow it");
                panics += 1;
                continue;
            }
            let want = numbers(w[5]);
            let got = ops::call(name, side, v, c);
            assert!(got == want, "a call gives another answer than the crate's");
            calls += 1;
        }
    }
    println!("{calls} calls give what the Rust crate gave, and {panics} panics are where the contract allows them");
}
