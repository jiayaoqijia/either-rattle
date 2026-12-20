<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">either-rattle</h1>

<p align="center">
  <strong>A value of one of two types, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/rayon-rs/either"><code>either</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20either%201.19.0-88%2C500%20calls-blue" alt="tested against either 1.19.0: 88,500 calls" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rayon-rs/either"><img src="https://img.shields.io/badge/port%20of-either-dea584?logo=rust&amp;logoColor=white" alt="port of: either" /></a>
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

An `Either<L, R>` is a `Left(L)` or a `Right(R)`. Neither side is an error: use it when a function can give one of two
kinds of value, or when two kinds of iterator have to be one type. Rust's `Result` is the same shape with a meaning.

```rust
use either::Either::{self, Left, Right};

let word: Either<usize, &str> = Left(3);
let doubled = word.map_left(|n| n.wrapping_mul(2));
assert!(doubled == Left(6));

let size = doubled.either(|n| n, |s| s.len()); // one closure for each side
assert!(size == 6);

assert!(doubled.flip() == Right(6));
assert!(Right::<usize, &str>("x").left().is_none());
```

| Claim | Basis |
|:--|:--|
| Each function does what its contract says, for every `L` and `R`, and nothing reads or writes memory that it shouldn't | **Proved** |
| What each function calls its closures with, and which side it drops | **Proved**, in the contracts |
| `unwrap_left`, `unwrap_right`, `expect_left` and `expect_right` panic only on the wrong side | **Proved** |
| It behaves as the Rust crate does, on 85,492 random calls and 3,008 panics | **Tested** |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

## Features

- **Proved for every `L` and `R`**: each function does what its contract says, for all inputs and not only for tested
  ones, including what its closures are called with.
- **No `unsafe`.**
- **Every call ends**, if the closures that you pass in do. The only panics are the four that the crate has, and a
  caller proves that they can't happen.
- **The interface of the Rust crate**, without [a few parts](#what-is-missing).
- **An `Iterator` of two iterators**, and a `DoubleEndedIterator`, with the contracts of their parts.
- **About as fast** as the Rust crate in the [benchmarks](#benchmarks), and slower in some, as that section says.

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

# This repository, beside it
git clone https://github.com/jiayaoqijia/either-rattle.git
cd either-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/either.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/either.txt
```

The first build also checks the proofs of Rattle's standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "either_rattle")
local_path_override(module_name = "either_rattle", path = "../either-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@either_rattle//either",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees an `Either` as
`Left l` or `Right r`. [`either/specs/Lib.antt`](either/specs/Lib.antt) has the plain functions that the contracts
use, in 54 lines.

```mermaid
flowchart LR
    src["<b>either/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>either/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>either/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `is_left`, `is_right` | They say which side it is. |
| `left`, `right` | The value of that side as an `Option`, and `None` on the other. The other side is dropped. |
| `as_ref`, `as_mut` | They lend the value on its own side, and a change goes back into the same side. |
| `flip` | The same value on the other side. |
| `map_left`, `map_right`, `map_either`, `map_either_with` | The closure for the side that it has is called once with the value, and its result stays on that side. The other closure is dropped, unused. |
| `either`, `either_with` | The result is that of the closure for the side that it has, called once with the value. The other closure is dropped, unused. |
| `left_and_then`, `right_and_then` | A `Left` goes to the closure and gives what it gives. A `Right` stays as it is. |
| `left_or`, `left_or_default`, `left_or_else`, and the same for the right | A `Left` gives its value. Otherwise they give the argument, a default or the closure's result for the `Right` value. |
| `is_left_and`, `is_right_and`, `is_left_or`, `is_right_or`, `map_left_or`, `map_right_or` | The closure is called once, for one side only. On the other side the answer is `false`, `true` or the argument. |
| `left_and`, `right_and` | The argument if the value is on that side, and the value otherwise. |
| `inspect_left`, `inspect_right` | The result is the value. The closure is called once with a borrow of it, if it is on that side. |
| `unwrap_left`, `unwrap_right`, `expect_left`, `expect_right` | The value of that side. They panic only if it is on the other side, so a caller that has to be total proves that it isn't. |
| `into_inner`, `map` on `Either<T, T>` | The value, whichever side it is on, and the mapped value on its own side. |
| `factor_none`, `factor_err`, `factor_ok`, `factor_first`, `factor_second` | The common part moves out, and each side keeps its own. |
| `copied`, `cloned` on `Either<&L, &R>` | The same side with a copy, or with a value that `Clone` says is a clone. |
| `From<Result<R, L>>`, `From<Either<L, R>>` for `Result` | `Err l` is `Left l`, and `Ok r` is `Right r`, and back. |
| `IntoEither::into_either` | `Left` if the flag is true, and `Right` if not. |
| `Iterator`, `DoubleEndedIterator` | A call of `next` or `next_back` is a call of that method on the iterator inside, and the `Either` keeps its side. |

The derived `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` and `Clone` come from Rattle.
[`either/src/laws.rt`](either/src/laws.rt) has functions that nothing calls, each with a proved contract about them: a `Left` and a `Right` are never equal, a
`Left` is below a `Right`, two values on one side compare as their contents compare, and a clone is a clone of its
side. A change that breaks one of these fails the build.

[`either/specs/Lemmas.antt`](either/specs/Lemmas.antt) has laws for callers, for example that `flip (flip e) ≡ e` and
that the two conversions between `Either` and `Result` undo each other. [`example`](example) uses the first in a proof.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`either/src`](either/src) and the 54 lines of
  [`either/specs/Lib.antt`](either/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

### Advisories

[RustSec](https://rustsec.org) has no advisory for `either`: its page for the crate doesn't exist, and the advisory
database has no folder for it. So there is none that the proofs could rule out.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 518 | 268 | 44 |

The code is a few lines for each function, and its contracts are most of the work: they have to say what each closure is
called with and which side is dropped. The proofs are short, because Rattle's default tactic closes every goal of
the contracts. By hand there are two things: the laws of `specs/Lemmas.antt`, and the one proof in
[`example/proofs`](example/proofs/Lib.antt). A reader can skip the proofs, since the build checks them. The contracts
and the specification have to be read.

## Design

`Either<L, R>` is an enum with two variants, as in the Rust crate. Each function is a `match` on it. Rattle's types
can't go out of scope unless they are `Drop`, so a function that throws away one side has to ask for `Drop` on it, and
its contract says that the value was dropped.

```mermaid
flowchart LR
    e(["<b>e : Either&lt;L, R&gt;</b>"]) --> m{"match e"}
    m -- "Left l" --> f["f(l)<br/>called once"]
    m -- "Right r" --> g["g(r)<br/>called once"]
    f --> out(["result"])
    g --> out
    m -. "the closure of the other side" .-> d["dropped, never called"]
    classDef used fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef free fill:#f1f3f5,stroke:#868e96,color:#1b1b1b
    class f,g used
    class d free
```

The drawing is `either(f, g)`. A contract says, for each side, what the closure is called with (`F-FnOnce.pre f l`),
what it gave (`F-FnOnce.post f l result`), and that the other one was dropped (`G-Drop.dropped g`).

## API

| Part | Available |
|:--|:--|
| The type | `Either` with `Left` and `Right`, and `Copy`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` where the sides have them |
| Tests and borrows | `is_left`, `is_right`, `as_ref`, `as_mut`, `left`, `right`, `flip` |
| Mapping | `map_left`, `map_right`, `map_either`, `map_either_with`, `map_left_or`, `map_right_or`, `either`, `either_with`, `inspect_left`, `inspect_right` |
| Predicates | `is_left_and`, `is_right_and`, `is_left_or`, `is_right_or` |
| Chaining | `left_and`, `right_and`, `left_and_then`, `right_and_then` |
| Defaults | `left_or`, `left_or_default`, `left_or_else`, `right_or`, `right_or_default`, `right_or_else` |
| Unwrapping | `unwrap_left`, `unwrap_right`, `expect_left`, `expect_right` |
| Same type | `into_inner`, `map` on `Either<T, T>`, and `IntoEither::into_either` |
| Factoring | `factor_none`, `factor_err`, `factor_ok`, `factor_first`, `factor_second` |
| Borrows to values | `copied`, `cloned` on `Either<&L, &R>` |
| Other types | `From` between `Result<R, L>` and `Either<L, R>`, `Iterator` and `DoubleEndedIterator` |

### What is missing

- The macros `for_both!`, `map_both!`, `try_left!` and `try_right!`: not ported. Use `either`, `map_either` and `match`.
- `into_iter`, `iter`, `iter_mut`, `factor_into_iter`, `factor_iter`, `factor_iter_mut` and `IterEither`: they need
  contracts for the iterators of any collection, which Rattle's library doesn't have yet.
- `as_pin_ref`, `as_pin_mut`, `either_into`, and `cloned` and `copied` on `Either<&mut L, &mut R>`.
- `IntoEither::into_either_with`: Rattle doesn't let a trait's method name its closure's contract.
- `clone_from` and `ExactSizeIterator`. `size_hint` of the iterators forwards to the iterator inside and has no
  contract.
  The other iterator methods that the crate overrides (`fold`, `count`, `collect` and so on) are Rattle's own, which
  call `next`.
- The traits `Future`, `Read`, `Write`, `Seek`, `BufRead`, `Error`, `Extend`, `FromIterator` for pairs, `AsRef`,
  `AsMut`, `Deref`, `DerefMut`, `Debug`, `Display` and the other formatting traits, and the `serde` features.

## Differences from the Rust crate

- `unwrap_left`, `unwrap_right`, `expect_left` and `expect_right` have no `Debug` bound, and a panic prints no message,
  because Rattle's aborts have none. `expect_*` takes its message and ignores it.
- A closure has to be `Drop`, as in `F: FnOnce(L) -> M + Drop`, and a side that a function throws away has to be `Drop`
  too, since Rattle's types can't go out of scope otherwise. So `left` asks for `R: Drop`. A function that throws
  nothing away, such as `either`, asks only for the closures.
- A call of a closure is checked against the closure's own contract, which the Rust crate has no way to say.
- `Either` is declared with `#[derive(Clone, Copy, Drop, PartialEq, Eq, PartialOrd, Ord, Hash)]`, which is Rattle's
  derive. Rust's `Debug` is not derived.
- The 3,008 calls in which the crate panicked were all `unwrap_*` and `expect_*` on the wrong side. Nothing in the
  crate's behaviour contradicts its documentation that the tests found.

## Use it with an AI model

[`skills/either-rattle`](skills/either-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/either-rattle
/plugin install either-rattle@either-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/either-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that parses a field into a number or a word as an `Either`, and prove that it gives a `Left` exactly
> when the field is digits.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`either/src`](either/src) | The code, with its contracts |
| [`either/specs`](either/specs) | The definitions that the contracts use, and laws for callers |
| [`either/proofs`](either/proofs) | The proofs |
| [`example`](example) | A small program with contracts and a proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 88,500 random calls on an `Either<u32, u32>` and on iterators of two ranges. 85,492 of them
are run and give what the Rust crate 1.19.0 gave. In the other 3,008 the crate panicked, and the program checks
that each was an `unwrap_*` or `expect_*` call on the wrong side, which the contracts allow, and doesn't run them. The
[quickstart](#quickstart) has the commands. The 59 calls are in
[`tests/vector_test/src/ops.rs`](tests/vector_test/src/ops.rs), which both programs compile.

<details>
<summary><b>24 planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `is_left` says `false` for a `Left`
- `is_right` says `true` for a `Left`
- `left` gives `None` for a `Left`
- `right` gives `None` for a `Right`
- `left_or` gives the argument for a `Left`
- `right_or` gives the argument for a `Right`
- `left_or_default` gives the default for a `Left`
- `right_or_default` gives the default for a `Right`
- `map_left_or` never calls its closure
- `map_right_or` never calls its closure
- `is_left_and` says `true` for a `Left`, without calling its closure
- `is_right_and` says `true` for a `Left`
- `is_left_or` says `false` for a `Left`
- `is_right_or` says `false` for a `Right`
- `map` on `Either<T, T>` puts a `Right` on the left
- `left_and` gives its argument for a `Right`
- `right_and` gives its argument for a `Left`
- `IntoEither::into_either` takes the wrong side
- `next_back` takes from the front
- `inspect_left` never calls its closure
- `unwrap_left` panics on a `Left`
- a law: a `Left` compared with a `Right` gives `Greater`
- a law: the comparison of a `Left` with a `Right` is negated
- a law: two values on the left compared the wrong way round

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. A bug is counted here
only if the log shows a goal of its contract that stays open. Each was read against its contract too.

</details>

## Benchmarks

Nanoseconds for one call, and the lower the better, over 1,000 values of 8 bytes on random sides. `Rust` is `either`
1.19.0, compiled by rustc 1.97 with LTO. A Rattle program always needs a processor with AVX2, and Rust's default is any
x86-64, so there is a column for each.

| | This crate | Rust, with AVX2 | Rust, as it comes |
|:--|--:|--:|--:|
| `map_left`, `map_right`, `into_inner` | 0.72 | **0.45** | 0.90 |
| `either` | 0.68 | **0.50** | 0.80 |
| `flip`, `is_left` | 0.26 | **0.19** | 0.24 |
| `left`, `right`, `unwrap_or` | **0.40** | 0.53 | 0.96 |
| `<` and `==` | 2.71 | 3.61 | **2.19** |
| `Iterator`, two ranges | 0.78 | 0.75 | **0.75** |

These are the best of three runs on a shared cloud machine (Intel Xeon at 2.2 GHz, 32 cores) that other jobs were also
using, so small differences mean little. Where Rust is faster with AVX2 (the first three rows), this crate takes between
1.4 and 1.6 times as long. I did not find out why. The functions are one `match` each and are inlined, so I don't think
that the library can change it, but that is a guess. `bazel run //bench` and `cargo run --release` in `bench/rust` time
the same source. For AVX2 in Rust, set `RUSTFLAGS="-C target-feature=+avx2"`.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //either:either.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Is there another Rattle port of `either`?

A search of GitHub found none. Rattle's own library has `Option` and `Result`, which are sum types of two cases with
the same kind of contracts, and this port follows their style. [rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d)
has other proved Rattle libraries, none of them for this crate.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/either-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

either-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface follows [`either`](https://github.com/rayon-rs/either), which is under the [MIT](licenses/either/LICENSE-MIT)
or the [Apache 2.0](licenses/either/LICENSE-APACHE) license, as you choose. Its authors have no part in this port.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
