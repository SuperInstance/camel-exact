# PRE-REGISTRATION — camel-exact 0.3.0

Frozen before the first 0.3.0 candidate test. Kills below are not re-tuned after any run.
A kill that fails stays a failed kill. Negatives are deliverables.

## Start point

- Published crate: camel-exact 0.2.0 from crates.io.
- Tarball: `https://static.crates.io/crates/camel-exact/camel-exact-0.2.0.crate`
- Checksum [verified-by-fetch] 2027-01-01T05:21:31Z: `1f8e3ff77b21d751b4833a1ae4822b7e8612292c73ae9120989322fff6a9dd93`
- rust-version 1.70. License MIT OR Apache-2.0. Zero dependencies.
- Worktree: `/home/proart/tmp/wt-grok2-camel-exact` on branch `grok/grok2-camel-exact-20270101` from main `f35dae201f97d106bdfaaf57be2481d4b9918ff9`.
- Local calendar date at freeze is 20261231; UTC date is 2027-01-01. Branch suffix is `20270101`. Disclosed.
- Reserved tarball files `Cargo.toml.orig` and `.cargo_vcs_info.json` were not copied into the worktree. The working manifest is restored from `Cargo.toml.orig` at implementation time.
- The 0.2.0 freeze is preserved as `PRE-REGISTRATION-0.2.0.md`.

## Carve decision (frozen)

Published 0.2.0 `src/lib.rs` starts with `#![cfg_attr(not(feature = "std"), no_std)]`.
Default features are `std`. `--no-default-features` is `no_std` without alloc.
`--features alloc` restores the String/Vec helpers.

The audit rank 14 note was written against 0.1.2, which was std-only. Published 0.2.0 already carries the carve.

**Frozen: skip the carve.** 0.3.0 does not re-carve. Kernel sources `src/lib.rs`, `src/rat.rs`, and `src/geom.rs` stay byte-identical to the 0.2.0 tarball. No golden is expected to move. If a golden moves, RESULTS prints both numbers.

## Consult that changed the freeze

Claude Haiku 4.5 and Gemini 3.5 Flash were asked whether to skip the carve, which campaign is the kill, which laws to freeze, and how to treat the camel umbrella.

Agreed and frozen:

- Skip the carve. 0.2.0 is already `no_std`.
- The frozen kill campaign is a seeded property suite inside `cargo test`, zero third-party deps, runnable on MSRV 1.70 and `--locked`.
- camel 0.1.3 umbrella has no `camel-exact` dependency; it vendors its own `rat`/`geom`. Disclose that. Still run the umbrella's published suite in scratch as a non-link observation.

Disagreed:

- Haiku skipped the multiplicative inverse. Gemini included inverse.
- Gemini said the umbrella needs no re-gate. The task names the umbrella.

Frozen choices owned by this lane:

- Inverse is in the campaign: nonzero `a/a == 1`, and `a/0` is `ZeroDenominator`. The task names div.
- cargo-fuzz is installed on this box. It is **not** the frozen kill: libfuzzer-sys is a third-party dep, cargo-fuzz wants nightly, and a time-bounded fuzz run does not print a frozen N/N. Disclose that. The kill is the seeded suite.
- The umbrella published suite is run in scratch and disclosed as not linked to the candidate.

## Scope frozen

1. Version 0.2.0 → 0.3.0. Additive. Default `std` API unchanged.
2. Add `tests/properties.rs`: exhaustive small grid + seeded LCG campaign over add/sub/mul/div/compare, hostile inputs, overflow refusal.
3. `src/*.rs` and the 0.2.0 test files stay byte-identical.
4. `exclude = ["target"]` added to the manifest. LICENSE-MIT and LICENSE-APACHE stay shipped.
5. README keeps the compiling doctest. A short 0.3.0 note may be added; the doctest is not rewritten.
6. MSRV stays 1.70. Zero third-party deps. `#![forbid(unsafe_code)]`.

## Published 0.2.0 baseline, measured before this freeze

Scratch run of the published tarball, `cargo test --locked --offline`:

- lib unit tests 0/0
- geom_tests 8/8
- rat_tests 8/8
- doctest 1/1
- total 17/17

Source hashes of the copied 0.2.0 tree:

- src/geom.rs `b6358a6eb71b752e75f5849481dc4cffe0be8b2b3616461bd2feb40c2369ffc9`
- src/lib.rs `8b297b3824590642a32f5422437bbf5704706f9fbb4848830009d2a4b8e7b559`
- src/rat.rs `35f741b907b8e7a9b353a17fccf57d388674c40a8c35ab53fcf15fe54bef2401`
- tests/geom_tests.rs `cc60fb98908916eaddc3a8fb953731dde98f3aa3ec134b5377c4f50003937b4b`
- tests/rat_tests.rs `c6da0c28ecd9828d870c81a41617055a3c16e09dbbb729124fb019113e3e2091`

## Property campaign (frozen)

No third-party RNG. LCG: `state = state.wrapping_mul(6364136223846793005).wrapping_add(1)`, seed `0xC0FFEE20270001`.

Two corpora, both run:

1. Exhaustive grid: every `Rat::new(n, d)` with `n` in `-12..=12` and `d` in `1..=12` that constructs. Every ordered pair of those rationals.
2. Seeded sample: 8192 pairs. Each operand is either a hostile constant or a random `Rat::new` with numerator in `-1_000_000..=1_000_000` and denominator in `1..=10_000`. Hostile constants: `0/1`, `1/1`, `-1/1`, `i128::MAX/1`, `i128::MIN/1`, `(i128::MAX/2)/1`, `1/(i128::MAX)`, `-1/(i128::MAX)`.

Laws, checked only when the named operations return `Ok` unless the law is itself a refusal:

- L1 normalize: `den > 0`; `Rat::new(num, den)` equals the value; zero is `0/1`.
- L2 add commutative: `a+b == b+a`.
- L3 mul commutative: `a*b == b*a`.
- L4 identities: `a+0 == a`, `a*1 == a`, `a-a == 0/1`.
- L5 inverse: if `a != 0` then `a/a == 1/1`; `a/0` is `ZeroDenominator`.
- L6 compare antisymmetry: `a.cmp(b) == b.cmp(a).reverse()`.
- L7 add/sub inverse: if `a+b` succeeds then `(a+b)-b == a`.
- L8 mul/div inverse: if `b != 0` and `a*b` succeeds then `(a*b)/b == a`.
- L9 associativity when no overflow: if `a+b`, `(a+b)+c`, `b+c`, and `a+(b+c)` all succeed, the two sides are equal. Same shape for mul.

Print `laws_held N/N` and `cases N/N` for each corpus. A law violation is a failed kill.

## Planted overflow (frozen)

Each of these must return `Err(ExactError::Overflow)`:

- `Rat::from_int(i128::MAX).add(Rat::from_int(1))`
- `Rat::from_int(i128::MIN).sub(Rat::from_int(1))`
- `Rat::from_int(i128::MAX).mul(Rat::from_int(2))`
- `Rat::new(1, i128::MIN)` (sign normalize cannot negate `i128::MIN`)
- `Rat::parse_canonical("170141183460469231731687303715884105728/1")` (2^127, one past `i128::MAX`)

Print `overflow_refused N/N`. Denominator 5.

## Kills (frozen)

### K1 — 0.2.0 suite re-fires byte-identical

- Procedure: default `std` `cargo test --locked` on stable and on 1.70.
- Pass: geom 8/8, rat 8/8, doctest 1/1. The 0.2.0 test files and `src/*.rs` hashes match the start-point hashes above.
- Denominator: 17/17 of the 0.2.0 suite. Property tests are counted separately.

### K2 — no law violation over the property campaign

- Procedure: `tests/properties.rs` on default `std`.
- Pass: exhaustive grid `laws_held N/N` with zero violations; seeded sample `laws_held N/N` with zero violations.
- Denominator: printed `cases N/N` and `laws_held N/N`.

### K3 — planted overflow is refused

- Procedure: the five planted inputs.
- Pass: 5/5 return `Overflow`.
- Denominator: 5.

### K4 — house gates

- `cargo test --locked` stable
- `cargo +1.70.0 test --locked`
- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`
- v3 lock from `cargo +1.70.0 generate-lockfile` if the lock is regenerated. Published lock is already version 3.

## Blast radius (frozen)

Live consumers [verified-by-fetch]:

- camel-cam-core 0.1.4 checksum `693d2279af324f555b03e8c3ec58f7bcd6a4cfea271d28654bf26cf03b94a588`, pins `camel-exact` `^0.1.0`
- camel-codec 0.1.3 checksum `b4bd90c53fe77f62748065ce1aabef46f1e7dc06f5bb81bc7a310edea1bb25c5`, pins `camel-exact` `^0.1.0`
- camel 0.1.3 checksum `5a682528c612cefed42fbfb52ee3a9eccc64f3114976fb7cb6cc030035ef2901`, no `camel-exact` dependency; vendored kernel

Scratch copies under `/home/proart/tmp/grok2-camel-exact-blast/`. Do not edit estate trees.

Caret `^0.1.0` will not select 0.3.0. Re-gate procedure: widen only the scratch requirement to `0.3.0` and add `[patch.crates-io] camel-exact = { path = candidate }`. Print each consumer `cargo test` count with its denominator. Resolved camel-exact version must be 0.3.0.

Umbrella: run published 0.1.3 suite in scratch and disclose that it does not link the candidate.

## After the freeze

No threshold, seed, corpus size, or planted input is edited to make a run pass. A miss is recorded in RESULTS.md with its denominator.
