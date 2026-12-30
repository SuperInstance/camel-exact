# camel-exact

Checked exact rational arithmetic and 2D geometric predicates with **no floating point**.

- `Rat` — i128-backed exact rationals: add/sub/mul/div/cmp/abs/neg, cross-cancellation, checked
  everywhere (typed error on overflow — never silent wrap).
- `orient(a, b, c)` — exact orientation predicate (fast path + reduced-cofactor fallback).
- `segments_intersect`, `point_in_polygon`, `polygon_is_simple` — all exact over the rationals.

Zero dependencies. Host crate (std); the geometric kernel avoids all float types and could be carved to no_std in a future release. `#![forbid(unsafe_code)]`, `#![deny(clippy::float_arithmetic)]`.

## Honest status

Part of the Camel D1 MVP (see `camel-cam-core` for the verifier that consumes this kernel).
Exact predicates cost ~3-5x over f64 on hostile inputs but never misclassify. `polygon_is_simple`
uses the strict §4.2 reading (collinear adjacent triples are non-simple) — fail-closed, documented.

## Scope

General-purpose checked exact rational arithmetic and 2D predicates: use it when a floating
point misclassification near a tolerance boundary is unacceptable. Exact predicates cost ~3-5x
over f64 on hostile inputs but never guess. `polygon_is_simple` takes the strict reading
(collinear overlap is non-simple) — fail-closed and documented.

## License

MIT OR Apache-2.0.
