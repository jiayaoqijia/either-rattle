# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `either`

Copyright (c) 2015 (its license files name no holder), under the [MIT license](licenses/either/LICENSE-MIT) or the [Apache License,
version 2.0](licenses/either/LICENSE-APACHE), as you choose. The crate is developed in
[rayon-rs/either](https://github.com/rayon-rs/either).

| Files | Follow |
|:--|:--|
| `either/src` | The interface of version 1.19.0, in its `src/lib.rs` and `src/into_either.rs`: the names, the order of the arguments, and what each function does |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
