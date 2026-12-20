// Copyright 2026 The either-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times an `Either`. This file also compiles against the Rust crate `either`, with which it compares: see README.md.

use either::Either::{self, Left, Right};
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>4}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

const SIZE: usize = 1000;

// Values on random sides.
fn values() -> Vec<Either<u64, u64>> {
    let mut all: Vec<Either<u64, u64>> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..SIZE {
        state = next(state);
        let x = state >> 20;
        all.push(if state & 1 == 0 { Left(x) } else { Right(x) });
    }
    all
}

fn maps() {
    let all = values();
    let start = Instant::now();
    let mut sum: u64 = 0;
    for _ in 0..200000 {
        for &e in black_box(&all) {
            let m = e.map_left(|x| x.wrapping_add(1)).map_right(|x| x.wrapping_mul(3));
            sum = sum.wrapping_add(m.into_inner());
        }
    }
    black_box(sum);
    report("map_left, map_right, into_inner", start, 200000 * SIZE);
}

fn eithers() {
    let all = values();
    let start = Instant::now();
    let mut sum: u64 = 0;
    for _ in 0..400000 {
        for &e in black_box(&all) {
            sum = sum.wrapping_add(e.either(|x| x ^ 5, |x| x.wrapping_mul(7)));
        }
    }
    black_box(sum);
    report("either", start, 400000 * SIZE);
}

fn flips() {
    let all = values();
    let start = Instant::now();
    let mut lefts: u64 = 0;
    for _ in 0..400000 {
        for &e in black_box(&all) {
            lefts += e.flip().is_left() as u64;
        }
    }
    black_box(lefts);
    report("flip, is_left", start, 400000 * SIZE);
}

fn options() {
    let all = values();
    let start = Instant::now();
    let mut sum: u64 = 0;
    for _ in 0..400000 {
        for &e in black_box(&all) {
            sum = sum.wrapping_add(e.left().unwrap_or(1)).wrapping_add(e.right().unwrap_or(2));
        }
    }
    black_box(sum);
    report("left, right, unwrap_or", start, 400000 * SIZE);
}

fn compares() {
    let all = values();
    let mut other = values();
    other[SIZE - 1] = Left(0);
    let start = Instant::now();
    let mut less: u64 = 0;
    for _ in 0..100000 {
        for (a, b) in black_box(&all).iter().zip(black_box(&other).iter()) {
            less += (a < b) as u64 + (a == b) as u64;
        }
    }
    black_box(less);
    report("< and ==", start, 100000 * SIZE);
}

fn iterate() {
    let start = Instant::now();
    let mut sum: u64 = 0;
    for round in 0..200000u64 {
        let it: Either<std::ops::Range<u64>, std::ops::Range<u64>> =
            if round % 2 == 0 { Left(0..SIZE as u64) } else { Right(5..SIZE as u64 + 5) };
        for x in black_box(it) {
            sum = sum.rotate_left(3) ^ x;
        }
    }
    black_box(sum);
    report("iterator, two ranges", start, 200000 * SIZE);
}

pub fn all() {
    maps();
    eithers();
    flips();
    options();
    compares();
    iterate();
}
