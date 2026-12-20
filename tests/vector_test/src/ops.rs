// Copyright 2026 The either-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// One call on an `Either`, with the answer written as numbers. This file is compiled twice: by tests/oracle against
// the Rust crate `either`, which writes what it gives, and by tests/vector_test against this repository's `either`,
// which has to give the same. A call is `NAME SIDE VALUE C`: the value is `Left` for SIDE 0 and `Right` for 1, and C
// is a number that the closures and other arguments use.

use either::{Either, IntoEither, Left, Right};
use std::cmp::Ordering;

fn make(side: u32, value: u32) -> Either<u32, u32> {
    if side == 0 { Left(value) } else { Right(value) }
}

fn put(e: Either<u32, u32>) -> Vec<u32> {
    match e {
        Left(x) => vec![0, x],
        Right(x) => vec![1, x],
    }
}

fn opt(o: Option<u32>) -> Vec<u32> {
    match o {
        Some(x) => vec![x],
        None => vec![],
    }
}

fn flag(b: bool) -> Vec<u32> {
    vec![b as u32]
}

fn order(o: Ordering) -> u32 {
    match o {
        Ordering::Less => 0,
        Ordering::Equal => 1,
        Ordering::Greater => 2,
    }
}

// A value on one side, from the number C: a `Left` for an even C, and a `Right` if odd.
fn other(c: u32) -> Either<u32, u32> {
    make(c % 2, c / 2)
}

// An iterator of up to seven numbers, the same kind of iterator on both sides.
fn ranges(side: u32, value: u32, c: u32) -> Either<std::ops::Range<u32>, std::ops::Range<u32>> {
    let start = c % 8;
    if side == 0 { Left(start..start + value % 8) } else { Right(start + 100..start + 100 + value % 8) }
}

pub fn call(name: &[u8], side: u32, v: u32, c: u32) -> Vec<u32> {
    let e = make(side, v);
    if name == b"is_left" {
        flag(e.is_left())
    } else if name == b"is_right" {
        flag(e.is_right())
    } else if name == b"left" {
        opt(e.left())
    } else if name == b"right" {
        opt(e.right())
    } else if name == b"as_ref" {
        put(match e.as_ref() {
            Left(x) => Left(*x),
            Right(x) => Right(*x),
        })
    } else if name == b"as_mut" {
        let mut e = e;
        match e.as_mut() {
            Left(x) => *x = x.wrapping_add(c),
            Right(x) => *x = x.wrapping_mul(c),
        }
        put(e)
    } else if name == b"flip" {
        put(e.flip().flip().flip())
    } else if name == b"flip_once" {
        let f = e.flip();
        vec![f.is_left() as u32, f.either(|x| x, |x| x)]
    } else if name == b"map_left" {
        put(e.map_left(|x| x.wrapping_mul(3).wrapping_add(c)))
    } else if name == b"map_right" {
        put(e.map_right(|x| x.wrapping_mul(5).wrapping_add(c)))
    } else if name == b"map_either" {
        put(e.map_either(|x| x.wrapping_add(c), |x| x ^ c))
    } else if name == b"map_either_with" {
        put(e.map_either_with(c, |k, x| x.wrapping_add(k), |k, x| x.wrapping_mul(k)))
    } else if name == b"either" {
        vec![e.either(|x| x.wrapping_add(c), |x| x ^ c)]
    } else if name == b"either_with" {
        vec![e.either_with(c, |k, x| x.wrapping_add(k), |k, x| x.wrapping_mul(k))]
    } else if name == b"left_and_then" {
        put(e.left_and_then(|x| if x % 2 == 0 { Left((x / 2).wrapping_add(c)) } else { Right(x) }))
    } else if name == b"right_and_then" {
        put(e.right_and_then(|x| if x % 2 == 0 { Left(x) } else { Right((x / 2).wrapping_add(c)) }))
    } else if name == b"left_and" {
        put(e.left_and(other(c)))
    } else if name == b"right_and" {
        put(e.right_and(other(c)))
    } else if name == b"left_or" {
        vec![e.left_or(c)]
    } else if name == b"right_or" {
        vec![e.right_or(c)]
    } else if name == b"left_or_default" {
        vec![e.left_or_default()]
    } else if name == b"right_or_default" {
        vec![e.right_or_default()]
    } else if name == b"left_or_else" {
        vec![e.left_or_else(|x| x.wrapping_add(c))]
    } else if name == b"right_or_else" {
        vec![e.right_or_else(|x| x.wrapping_add(c))]
    } else if name == b"is_left_and" {
        flag(e.is_left_and(|x| x > c))
    } else if name == b"is_right_and" {
        flag(e.is_right_and(|x| x > c))
    } else if name == b"is_left_or" {
        flag(e.is_left_or(|x| x > c))
    } else if name == b"is_right_or" {
        flag(e.is_right_or(|x| x > c))
    } else if name == b"map_left_or" {
        vec![e.map_left_or(c, |x| x.wrapping_add(1))]
    } else if name == b"map_right_or" {
        vec![e.map_right_or(c, |x| x.wrapping_add(1))]
    } else if name == b"unwrap_left" {
        vec![e.unwrap_left()]
    } else if name == b"unwrap_right" {
        vec![e.unwrap_right()]
    } else if name == b"expect_left" {
        vec![e.expect_left("left")]
    } else if name == b"expect_right" {
        vec![e.expect_right("right")]
    } else if name == b"inspect_left" {
        let mut seen = 0;
        let back = e.inspect_left(|x| seen = *x);
        let mut r = put(back);
        r.push(seen);
        r
    } else if name == b"inspect_right" {
        let mut seen = 0;
        let back = e.inspect_right(|x| seen = *x);
        let mut r = put(back);
        r.push(seen);
        r
    } else if name == b"into_inner" {
        vec![e.into_inner()]
    } else if name == b"map" {
        put(e.map(|x| x.wrapping_mul(7).wrapping_add(c)))
    } else if name == b"cloned" {
        let (a, b) = (v, c);
        let r: Either<&u32, &u32> = if side == 0 { Left(&a) } else { Right(&b) };
        put(r.cloned())
    } else if name == b"copied" {
        let (a, b) = (v, c);
        let r: Either<&u32, &u32> = if side == 0 { Left(&a) } else { Right(&b) };
        put(r.copied())
    } else if name == b"clone" {
        put(e.clone())
    } else if name == b"into_either" {
        put(v.into_either(side == 0))
    } else if name == b"factor_none" {
        let inner: Option<u32> = if c % 3 == 0 { None } else { Some(v) };
        let x: Either<Option<u32>, Option<u32>> = if side == 0 { Left(inner) } else { Right(inner) };
        match x.factor_none() {
            Some(r) => put(r),
            None => vec![],
        }
    } else if name == b"factor_err" {
        let inner: Result<u32, u32> = if c % 3 == 0 { Err(c) } else { Ok(v) };
        let x: Either<Result<u32, u32>, Result<u32, u32>> = if side == 0 { Left(inner) } else { Right(inner) };
        match x.factor_err() {
            Ok(r) => {
                let mut o = vec![0];
                o.extend(put(r));
                o
            }
            Err(e) => vec![1, e],
        }
    } else if name == b"factor_ok" {
        let inner: Result<u32, u32> = if c % 3 == 0 { Err(c) } else { Ok(v) };
        let x: Either<Result<u32, u32>, Result<u32, u32>> = if side == 0 { Left(inner) } else { Right(inner) };
        match x.factor_ok() {
            Ok(t) => vec![0, t],
            Err(r) => {
                let mut o = vec![1];
                o.extend(put(r));
                o
            }
        }
    } else if name == b"factor_first" {
        let x: Either<(u32, u32), (u32, u32)> = if side == 0 { Left((c, v)) } else { Right((c, v)) };
        let (t, r) = x.factor_first();
        let mut o = vec![t];
        o.extend(put(r));
        o
    } else if name == b"factor_second" {
        let x: Either<(u32, u32), (u32, u32)> = if side == 0 { Left((v, c)) } else { Right((v, c)) };
        let (r, t) = x.factor_second();
        let mut o = put(r);
        o.push(t);
        o
    } else if name == b"from_result" {
        // SIDE 0 is `Ok(v)`, and 1 is `Err(v)`.
        let r: Result<u32, u32> = if side == 0 { Ok(v) } else { Err(v) };
        put(Either::from(r))
    } else if name == b"to_result" {
        let r: Result<u32, u32> = Result::from(e);
        match r {
            Ok(x) => vec![0, x],
            Err(x) => vec![1, x],
        }
    } else if name == b"eq" {
        flag(e == other(c))
    } else if name == b"lt" {
        flag(e < other(c))
    } else if name == b"cmp" {
        vec![order(e.cmp(&other(c)))]
    } else if name == b"partial_cmp" {
        vec![order(e.partial_cmp(&other(c)).unwrap())]
    } else if name == b"max" {
        put(e.max(other(c)))
    } else if name == b"min" {
        put(e.min(other(c)))
    } else if name == b"iter_collect" {
        ranges(side, v, c).collect()
    } else if name == b"iter_rev" {
        ranges(side, v, c).rev().collect()
    } else if name == b"iter_hint" {
        let (low, high) = ranges(side, v, c).size_hint();
        vec![low as u32, high.map_or(1000, |h| h as u32)]
    } else if name == b"iter_both" {
        let mut it = ranges(side, v, c);
        let mut o: Vec<u32> = Vec::new();
        loop {
            let Some(x) = it.next() else { break };
            o.push(x);
            let Some(y) = it.next_back() else { break };
            o.push(y);
        }
        o
    } else {
        panic!("no call")
    }
}
