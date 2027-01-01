# PRE-REGISTRATION — camel-exact 0.2.0 no_std carve-out

Frozen before the first test run of this patch.
Worktree: `/home/proart/tmp/wt-grok7-exact`
Branch: `grok/grok7-exact-refine-20270101`
Source of truth: published crates.io tarball `camel-exact` 0.1.2, checksum `8c14928575e1d68d0e131466627671d72b44f812b079053008f55403c30c5da3`. Reserved files `Cargo.toml.orig` and `.cargo_vcs_info.json` were excluded from the worktree copy.
This file is not edited after the sha256 below is recorded. Kill text is never retuned.

Evidence labels: `[measured]` observed on this machine; `[design]` a choice, not an observation; `[inferred]` a reading of sources, not a run.

## Scope frozen here

Additive `no_std` + `alloc` carve-out. Default `std` behavior stays byte-identical to published 0.1.2.

- Default features remain `std`. Existing consumers that enable default features keep `Rat::to_canonical_string`, `Rat::write_canonical`, and `std::error::Error`.
- `--no-default-features` builds the kernel as `#![no_std]` without `alloc`. Arithmetic, parse, compare, and the 2D predicates stay available. `String` / `Vec` APIs are absent.
- `--no-default-features --features alloc` restores `to_canonical_string` and `write_canonical` via `alloc`.
- `std::error::Error` stays a `std`-feature impl. MSRV 1.70 has no stable `core::error::Error`.
- README is rewritten to the truth: what is `no_std` now, what stays `std`. The local research-cache 0.1.1 README still says `no_std` while that tree's `src/lib.rs` says std. Published 0.1.2 README already says host/std and "could be carved". This patch starts from published 0.1.2 and states the 0.2.0 carve-out.
- Published 0.1.2 README also says `polygon_is_simple` treats collinear adjacent triples as non-simple. The published tests and `camel/SPEC.md` §4.2 literal reading say a straight continuation stays simple, while collinear overlap/fold-back is non-simple. The README is corrected to that implemented reading. The predicate is not changed.
- Ship `RESULTS.md` with a `std::time` hostile-input cost bench. The README claim "~3-5x over f64 on hostile inputs" is quoted today without a shipped bench. The bench prints every rate with its denominator. The measured ratio is disclosed. The corpus is not retuned after measurement to land inside 3-5x.
- 3D stays a separate crate. This patch does not add 3D predicates.
- Bump 0.1.2 → 0.2.0. MSRV remains 1.70.
- LICENSE-MIT and LICENSE-APACHE stay shipped. Zero third-party dependencies.

Out of scope, recorded so it is not silently absorbed:
- camel-cam-core and camel-codec stay std host crates. This patch does not make them `no_std`.
- Published camel-cam-core 0.1.3 and camel-codec 0.1.2 pin `camel-exact` `0.1.0` (caret `^0.1.0`). Caret will not select 0.2.0. Blast-radius re-gates use `[patch.crates-io]`.
- The `camel` umbrella is named in the chain and is not rebuilt here.
- crates.io publish is root's job. This lane publishes nothing.

## Published-tarball facts recorded before the first test

- camel-exact 0.1.2 tarball file list: CHANGELOG.md, Cargo.lock, Cargo.toml, Cargo.toml.orig, LICENSE-APACHE, LICENSE-MIT, README.md, src/{geom,lib,rat}.rs, tests/{geom,rat}_tests.rs. No RESULTS.md. No bench. `[measured]` download 2027-01-01.
- Published README line: `Host crate (std); the geometric kernel avoids all float types and could be carved to no_std in a future release.`
- Published `src/lib.rs` states the crate uses std. There is no `#![no_std]`. There is no `[features]` table.
- `src/rat.rs` uses `std::error::Error`, `String`, and `Vec`. `src/geom.rs` uses slices and checked `Rat` arithmetic only.
- Test inventory from reading the published sources, not from a cargo run: `rat_tests` 8 named tests; `geom_tests` 9 named tests; total 17. No lib unit tests. No doctest.
- Source hashes of the copied 0.1.2 tree:
  - src/geom.rs `b6358a6eb71b752e75f5849481dc4cffe0be8b2b3616461bd2feb40c2369ffc9`
  - src/lib.rs `3a3c2f5281f64fa957624e8ecc0ca29104c59ef93314698b2d8949a1b867a270`
  - src/rat.rs `dae34195cc031b37cf5c987eb4ec3358779229d3e5cc66398162a1d2e5c04e25`
  - tests/geom_tests.rs `cc60fb98908916eaddc3a8fb953731dde98f3aa3ec134b5377c4f50003937b4b`
  - tests/rat_tests.rs `790a5128842988882e2da8318a516080fd8cb338381596445d92f133888a92ca`

## Pre-registered kills

A miss is disclosed with both numbers. Thresholds and corpora are not retuned after measurement.

### K1. Std default suite re-fires identically

On default features (`std`):

- `cargo test --locked` on stable
- `cargo +1.70.0 test --locked`

Pass token: the same 17 named tests from the 0.1.2 inventory pass, 17/17. A different count or a renamed/removed 0.1.2 test is a finding.

Also required on default std:

- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`

If 0.1.2 already has fmt or clippy drift, repair behavior-preservingly and disclose in RESULTS. Pinned tests discriminate any behavior change.

MSRV cargo 1.70 cannot read lockfile version 4. Procedure, recorded here: move the v4 lock aside, generate a lock the MSRV cargo can read, run `cargo +1.70.0 test --locked`, restore the v4 lock byte-identical. That procedure is not a kill retune.

### K2. no_std + alloc passes the same kernel tests

- `cargo test --locked --no-default-features --features alloc` on stable
- same on `cargo +1.70.0`

Pass token: 17/17 of the same named kernel tests. Alloc-dependent tests may be `cfg`-gated so they compile only when `alloc` is on. Gating must be honest: a test that calls `to_canonical_string` is alloc-dependent. A geom test that only calls predicates is a kernel test and must still run.

Also compile-check, not a substitute for K2:

- `cargo build --locked --lib --no-default-features`
- `cargo build --locked --lib --no-default-features --features alloc`
- the same two builds for `--target thumbv7em-none-eabihf` if that target remains installed

### K3. Goldens byte-identical

After this freeze and before any source edit, run the published 0.1.2 library once to capture goldens from a real run. After the 0.2.0 edit, run the same dump on default `std`. The two dumps must be byte-identical.

Frozen dump cases, one `name=value` line each, UTF-8, trailing newline:

- `norm_2_4` = `Rat::new(2,4)` canonical
- `norm_neg2_neg4` = `Rat::new(-2,-4)` canonical
- `norm_0_5` = `Rat::new(0,5)` canonical
- `norm_1_neg2` = `Rat::new(1,-2)` canonical
- `add_1_3_1_6` = `(1/3)+(1/6)` canonical
- `sub_1_3_1_6` = `(1/3)-(1/6)` canonical
- `mul_1_3_1_6` = `(1/3)*(1/6)` canonical
- `div_1_3_1_6` = `(1/3)/(1/6)` canonical
- `mul_6_35_10_9` = `(6/35)*(10/9)` canonical
- `parse_3_1`, `parse_neg5_2`, `parse_0_1`, `parse_7_3`
- `orient_ccw` = orient((0,0),(1,0),(0,1))
- `orient_cw` = orient((0,0),(0,1),(1,0))
- `orient_col` = orient((0,0),(1,1),(2,2))
- `pip_square_in`, `pip_square_out`, `pip_square_boundary`
- `simple_square` = polygon_is_simple(square)
- `simple_bowtie` = polygon_is_simple(bowtie)
- `simple_straight` = polygon_is_simple(straight continuation)
- `area_square_ccw`, `area_square_cw`

Pass token: dump sha256 after the edit equals dump sha256 of the 0.1.2 real run. Any byte difference is a finding.

### K4. Hostile-input cost bench (measurement, not a retune target)

Ship `examples/hostile_cost.rs` using `std::time`. Default `std` only.

Frozen corpus, 32 orient triples, constructed in the example, no RNG:

Class A, 8 near-collinear integer triples with coordinates in `0..=1_000_000`, including at least one triple whose exact orient is 0 and at least one whose exact orient is nonzero.
Class B, 8 triples with integer coordinates strictly above `2^53`, so f64 cannot represent every coordinate exactly.
Class C, 8 triples whose coordinates are non-integer rationals with denominators in `3..=97`.
Class D, 8 triples with numerators at least `i128::MAX/8` so the integer fast path can overflow and the reduced path is the one timed.

Frozen timing:

- warmup: 200 full passes over the 32-triple corpus
- timed: 2000 full passes over the 32-triple corpus
- denominator printed: `cases=32` and `passes=2000` and `orient_calls=64000`
- for each pass, time exact `orient` over the 32 triples, then time f64 cross-product sign over the same 32 triples converted with `num as f64 / den as f64`
- report median_ns and p99_ns of the per-pass exact times and of the per-pass f64 times
- report ratio = exact_median_ns / f64_median_ns
- report exact_misclass and f64_misclass against the exact orient sign, each over `orient_calls=64000`

The README "~3-5x" sentence is the comparison claim. The measured ratio is printed with the denominators above. A ratio outside 3-5x is disclosed. The corpus, warmup, and pass counts are not changed after the first timed run.

The bench is a host/`std` example. It is not part of the `no_std` kernel.

## Blast radius frozen here

Chain: camel-exact → camel-cam-core / camel-codec → camel umbrella.

Re-gate in scratch copies under `/home/proart/tmp/grok7-exact-blast/`, never by editing estate trees:

- published camel-cam-core 0.1.3 tarball, checksum `eda016f26c65b0b59e7465b0ceb525a75cc5d599f7e809b89087164e2208add0`
- published camel-codec 0.1.2 tarball, checksum `8e4f57c2d902df09d212f2340f95f5298b0ada1f0dfa4a64315066fd65062534`

Each scratch consumer keeps its published `camel-exact` version requirement and adds:

```toml
[patch.crates-io]
camel-exact = { path = ".../camel-exact candidate" }
```

Print each consumer's `cargo test` count with its denominator. The resolved `camel-exact` version in the consumer lock must be 0.2.0.

The camel umbrella is not rebuilt. That limit is disclosed.

## What this freeze does not authorize

- Changing predicate verdicts, rational normalization, or canonical parse rules.
- Retuning the hostile corpus after seeing the bench.
- Making camel-cam-core or camel-codec `no_std`.
- Adding 3D.
- Publishing to crates.io.
- Pushing `main`, force-pushing, or deleting.
