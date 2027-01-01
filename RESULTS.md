# RESULTS — camel-exact 0.2.0

Additive `no_std` + `alloc` carve-out. Default `std` goldens are byte-identical to the published 0.1.2 real run.

Evidence labels: `[measured]` observed on this machine; `[design]` a choice, not an observation; `[inferred]` a reading of sources.

PRE-REGISTRATION sha256: `621f039c8526065a15bb4dac209aba9c69d2883bfec0326fbbda2792cd17c13f`.

Source of the 0.1.2 baseline: crates.io tarball checksum `8c14928575e1d68d0e131466627671d72b44f812b079053008f55403c30c5da3`.

## What 0.2.0 adds

- Default features remain `std`. Host API stays: `to_canonical_string`, `write_canonical`, `std::error::Error`.
- `--no-default-features` builds the kernel as `no_std` without `alloc`.
- `--no-default-features --features alloc` restores the `String` / `Vec` helpers.
- README states that split. The local research-cache 0.1.1 README still said `no_std` while that tree was std. Published 0.1.2 already said host/std. This README states the 0.2.0 carve-out.
- README `polygon_is_simple` sentence now matches the implemented §4.2 reading. The predicate is unchanged. The 0.1.2 golden dump recorded `simple_straight=true`.

## Inventory finding

PRE-REGISTRATION recorded a source-read inventory of 17 tests (`rat_tests` 8 + `geom_tests` 9). The published 0.1.2 suite, run after the freeze, is 16/16 integration tests (`rat_tests` 8/8 + `geom_tests` 8/8) and 0 doctests. `[measured]`

The freeze text was not edited. 0.2.0 re-fires those same 16 named tests. No 0.1.2 test was removed.

## Tests `[measured]`

| gate | result |
|---|---|
| published 0.1.2 `cargo test --locked` stable | 16/16 integration; 0 doctests |
| 0.2.0 default `std` `cargo test --locked` stable rustc 1.99.1 | 16/16 integration + 1/1 doctest |
| 0.2.0 default `std` `cargo +1.70.0 test --locked` | 16/16 + 1/1 doctest |
| 0.2.0 `--no-default-features --features alloc` stable | 16/16 + 1/1 doctest |
| 0.2.0 `--no-default-features --features alloc` 1.70 | 16/16 + 1/1 doctest |
| 0.2.0 `--no-default-features` stable | geom 8/8; rat_tests 0/0 because that file is `cfg`-gated on `alloc`; doctest 1/1 |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean on default `std` |
| clippy `--all-targets --no-default-features --features alloc` | clean |
| clippy `--lib --no-default-features` | clean |
| `cargo fmt --check` | clean |
| README example compiled as a standalone crate test | 1/1 |
| `cargo build --lib --no-default-features` host and `thumbv7em-none-eabihf` | ok |
| `cargo build --lib --no-default-features --features alloc` host and thumbv7em | ok |
| `cargo +1.70.0 build --lib --no-default-features` | ok |

MSRV cargo 1.70 cannot read lockfile version 4. The v4 lock sha256 `f0d84738fca4bbcff52a7530ea8265e5a9ec47bd85c58031e886a6719a585827` was moved aside, a lock the MSRV cargo could read was generated, tests ran `--locked`, and the v4 lock was restored byte-identical.

## K3 goldens `[measured]`

Dump sha256 before the edit and after the edit:

`88112d6b5159368096b5561cb1de48bdb5054292863b4200dd4b10b569e77623`

The two dumps are byte-identical. 24/24 frozen lines matched.

## K4 hostile-input cost `[measured]`

Release `examples/hostile_cost.rs`, rustc 1.99.1. Frozen corpus 32 triples. Warmup 200 passes. Timed 2000 passes. Denominator `orient_calls=64000`.

| field | value |
|---|---|
| exact_median_ns | 1052 |
| exact_p99_ns | 1563 |
| f64_median_ns | 1082 |
| f64_p99_ns | 1803 |
| ratio_milli | 972 |
| exact_misclass | 0/64000 |
| f64_misclass | 8000/64000 |

`ratio_milli=972` means exact median / f64 median = 0.972. The older README claim of ~3-5x over f64 is not reproduced on this frozen corpus. The corpus was not retuned.

f64 disagreed with the exact sign on 4/32 corpus cases, and those 4 cases account for 8000/64000 timed calls. Exact misclassification stayed 0/64000.

Class D construction note: the freeze asked for numerators at least `i128::MAX/8`. A non-timed smoke before the first timed run found those numerators overflow the reduced path as well (`7/8` of the first class-D literals returned `Overflow`; `25/32` of the first corpus succeeded). Class D was rewritten, before the timed run, to large non-unit rationals whose reduced path still returns a sign. The timed corpus is the rewritten 32/32-success set. That construction change is disclosed here. After the timed run the corpus was not changed.

Median index is `n/2`. p99 index is `(n*99)/100`. Each timed sample is one pass over 32 orient calls, in nanoseconds.

## Blast radius `[measured]`

Published camel-cam-core 0.1.3 and camel-codec 0.1.2 pin `camel-exact` `0.1.0` (caret `^0.1.0`).

First scratch attempt kept that published requirement and added `[patch.crates-io]`. Cargo reported the patch unused. The lock stayed on registry camel-exact 0.1.2. Those runs passed 38/38 and 19/19 against 0.1.2, so they did not re-gate the candidate.

Second scratch copies widened only the scratch requirement to `0.2.0` and kept the path patch. Resolved camel-exact version: 0.2.0.

| consumer | cargo test against candidate 0.2.0 |
|---|---|
| camel-cam-core 0.1.3 | 38/38 (4 digest + 3 gen_valid + 6 golden + 3 nonsimple_stock + 22 tamper); 0 doctests |
| camel-codec 0.1.2 | 18/18 integration + 1/1 doctest |

Caret consumers will not select 0.2.0 until their requirement is bumped. The `camel` umbrella was not rebuilt.

## Honest limits

- 2D only. 3D stays a separate crate.
- `std::error::Error` is std-only on MSRV 1.70.
- `--no-default-features` without `alloc` omits `String` / `Vec` helpers. `rat_tests` are gated off in that mode.
- The hostile-cost ratio on this corpus is 0.972, not 3-5x.
- crates.io publish is not done by this lane.
