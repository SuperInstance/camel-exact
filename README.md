# camel-exact

`camel-exact` is checked exact rational arithmetic and 2D geometric predicates. It uses no floating point.

- `Rat` — i128-backed exact rationals: add/sub/mul/div/cmp/abs/neg, with cross-cancellation. Every operation is checked. Overflow is a typed error.
- `orient(a, b, c)` — exact orientation, with a fast path and a reduced-cofactor fallback.
- `segments_intersect`, `point_in_polygon`, `polygon_is_simple` — exact over the rationals.

Zero third-party dependencies. `#![forbid(unsafe_code)]`. `#![deny(clippy::float_arithmetic)]`.

## What is `no_std`, and what stays `std`

Default features enable `std`. That is the published host behaviour:

- `Rat::to_canonical_string` returns a `String`
- `Rat::write_canonical` appends to a `Vec<u8>`
- `ExactError` implements `std::error::Error`

`--no-default-features` builds the same kernel as `no_std` without an allocator. Arithmetic, canonical parse, comparison, and the 2D predicates stay available. The `String` and `Vec` helpers are absent.

`--no-default-features --features alloc` restores those two helpers through `alloc`. `std::error::Error` stays a `std` impl. This crate's MSRV is 1.70, which has no stable `core::error::Error`.

`camel-cam-core` and `camel-codec` remain std host crates. This kernel does not make them `no_std`.

## Use

```rust
use camel_exact::{orient, Pt2, Rat};

let a = Pt2::new(Rat::from_int(0), Rat::from_int(0));
let b = Pt2::new(Rat::from_int(1), Rat::from_int(0));
let c = Pt2::new(Rat::from_int(0), Rat::from_int(1));
assert_eq!(orient(a, b, c).unwrap(), 1);
```

## What was measured

The older README sentence said exact predicates cost ~3-5x over f64 on hostile inputs, and shipped no bench. Version 0.2.0 ships `examples/hostile_cost.rs` (`std::time`). On the frozen 32-triple corpus, 2000 timed passes after 200 warm-up passes (`orient_calls=64000`): exact median 1052 ns, f64 median 1082 ns, ratio 0.972, exact misclassification 0/64000, f64 misclassification 8000/64000 `[measured]`. That run does not reproduce the ~3-5x claim. See `RESULTS.md`.

`polygon_is_simple` follows the literal §4.2 reading used by the tests: collinear overlap or fold-back is non-simple; a straight continuation of three collinear vertices stays simple.

## Property campaign

Version 0.3.0 adds a seeded property suite over add/sub/mul/div/compare. It
prints every rate with its denominator. Overflow stays a typed refusal. The
0.2.0 kernel is unchanged.

## Honest limits

- 2D only. 3D predicates are a separate crate.
- `i128` checked arithmetic. Overflow fails closed. There is no float fallback.
- The hostile-cost bench is a host/`std` example. It is not part of the `no_std` kernel.
- Latency numbers are for one machine and the frozen 32-triple corpus.

## License

MIT OR Apache-2.0. The crate ships `LICENSE-MIT` and `LICENSE-APACHE`.
