// Copyright 2026 The either-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random calls on an `Either`, with what the Rust crate `either` gives. A line is
// `NAME SIDE VALUE C = ANSWER`, where ANSWER is numbers with commas between them, `-` if there are none, and `!` if the
// crate panicked. `tests/vector_test/src/ops.rs` says what each call does, and the proved program replays them.

#[path = "../../vector_test/src/ops.rs"]
mod ops;

use std::fmt::Write;
use std::panic::{catch_unwind, set_hook};

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    // Mostly small numbers, so that sides, tests and ranges meet, and sometimes any number.
    fn number(&mut self) -> u32 {
        let r = self.next();
        match r % 8 {
            0 => (r >> 8) as u32,
            1 => u32::MAX - (r >> 8) as u32 % 4,
            _ => (r >> 8) as u32 % 20,
        }
    }
}

const NAMES: [&str; 59] = [
    "is_left", "is_right", "left", "right", "as_ref", "as_mut", "flip", "flip_once", "map_left", "map_right",
    "map_either", "map_either_with", "either", "either_with", "left_and_then", "right_and_then", "left_and",
    "right_and", "left_or", "right_or", "left_or_default", "right_or_default", "left_or_else", "right_or_else",
    "is_left_and", "is_right_and", "is_left_or", "is_right_or", "map_left_or", "map_right_or", "unwrap_left",
    "unwrap_right", "expect_left", "expect_right", "inspect_left", "inspect_right", "into_inner", "map", "cloned",
    "copied", "clone", "into_either", "factor_none", "factor_err", "factor_ok", "factor_first", "factor_second",
    "from_result", "to_result", "eq", "lt", "cmp", "partial_cmp", "max", "min", "iter_collect", "iter_rev",
    "iter_hint", "iter_both",
];
fn shown(answer: &[u32]) -> String {
    if answer.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = answer.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

fn main() {
    let per_name: usize = std::env::args().nth(1).map_or(1500, |n| n.parse().unwrap());
    set_hook(Box::new(|_| {}));
    let mut random = Random(0x2026_1220_u64 << 8 | 1);
    let mut out = String::new();
    let mut panics = 0;
    for name in NAMES {
        for _ in 0..per_name {
            let (side, v, c) = ((random.next() % 2) as u32, random.number(), random.number());
            let answer = catch_unwind(|| ops::call(name.as_bytes(), side, v, c));
            let text = match answer {
                Ok(answer) => shown(&answer),
                Err(_) => {
                    panics += 1;
                    "!".to_string()
                }
            };
            writeln!(out, "{name} {side} {v} {c} = {text}").unwrap();
        }
    }
    print!("{out}");
    eprintln!("{} calls, {} panics", NAMES.len() * per_name, panics);
}
