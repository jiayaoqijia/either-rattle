---
name: either-rattle
description: "Use either-rattle, a proved `Either<L, R>` for Rattle, a sum type with two cases, Left and Right, with the functions of the Rust crate `either`. Use when Rattle code (.rt files) needs a value that is one of two types, a result with two kinds of success, an iterator that is one of two iterators, when porting Rust code that uses the `either` crate, or when a proof has to say what a `map_left`, `either` or `flip` gives."
license: GPL-3.0-only
---

# either-rattle

`Either<L, R>` holds a `Left(L)` or a `Right(R)`, and neither is an error. Here its contracts are proved, so your own
proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `either-rattle`. If there is none, clone `https://github.com/jiayaoqijia/either-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "either_rattle")
   local_path_override(module_name = "either_rattle", path = "../either-rattle")
   ```

3. Add `"@either_rattle//either"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and a proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use either::Either::{self, Left, Right};

let e: Either<u32, &str> = Left(3);
assert!(e.is_left());
let f = e.map_left(|n| n + 1);              // Left(4)
let n = f.either(|n| n * 2, |s| s.len());   // 8: one closure for each side
let r: Either<&str, u32> = f.flip();        // Right(4)
let o = Right::<u32, u32>(5).left();        // None
```

Also there are `is_right`, `right`, `as_ref`, `as_mut`, `map_right`, `map_either`, `map_either_with`, `either_with`,
`left_and_then`, `right_and_then`, `left_and`, `right_and`, `left_or`, `left_or_else`, `left_or_default` and the same
for the right, `is_left_and`, `is_left_or`, `map_left_or`, `inspect_left`, `unwrap_left`, `expect_left`,
`into_inner` and `map` for `Either<T, T>`, `factor_none`, `factor_err`, `factor_ok`, `factor_first`,
`factor_second`, `cloned` and `copied`, `From` to and from `Result<R, L>` (a `Right` is an `Ok`), `IntoEither`, the
derived comparisons and `Clone`, and `Iterator` and `DoubleEndedIterator` when both sides are one.

A side that a function throws away has to be `Drop`: Rattle's types can't go out of scope otherwise. So `left` needs
`R: Drop`, and `left_or` needs `L: Drop` and `R: Drop`. The unwrapping functions panic on the wrong side, and have
no `Debug` bound. Missing are `Future`, `Read`, `Write`, `Seek`, `BufRead`, `Error`, `Display`, `Deref`, `AsRef`,
`Extend`, `iter`, `iter_mut`, `factor_iter`, `as_pin_ref`, `into_either_with`, `either_into`, `cloned` and `copied`
on `&mut`, `clone_from`, the macros, and `serde`.

## Prove with it

A contract sees an `Either<L, R>` as `Left l` or `Right r`. In a `.rt` file bring those in with
`ghost { from Rattle.either.types use Left, Right };`. The plain functions are in `Rattle.either.specs`:

| Word | Meaning |
|:--|:--|
| `is_left e`, `is_right e` | A `Bool` |
| `left e`, `right e` | An `Option` of the value on that side |
| `flip e` | The same value on the other side |
| `to_result e`, `from_result r` | `Left l` is `Err l`, and `Right r` is `Ok r` |
| `into_inner e` | The value of an `Either<T, T>` |
| `factor_none`, `factor_err`, `factor_ok`, `factor_first`, `factor_second` | What the function of that name gives |

A function that takes a closure `f` asks for `F-FnOnce.pre f value` for each case that can happen, and says what the
closure did with `F-FnOnce.post f value result`. The side that it doesn't call is dropped: `F-Drop.dropped f`.

`Rattle.either.specs.Lemmas` has laws for callers, such as `flip_flip`. The default tactic may not know them, so name
them in the proof. `example/proofs/Lib.antt` shows one.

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
