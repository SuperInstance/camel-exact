# RESULTS — camel-exact 0.3.0

Measured on this box after PRE-REGISTRATION.md was frozen
(sha256 `7d66df9b9a66c4d7bc4082b3d4e7bc657a14989a992bba3e3549f363706fea18`).
Kills were not re-tuned.

## Carve

Published 0.2.0 is already `no_std` (`#![cfg_attr(not(feature = "std"), no_std)]`).
The carve was **not** needed. Kernel sources stayed byte-identical to the 0.2.0
tarball. No golden moved.

Source: crates.io tarball checksum
`1f8e3ff77b21d751b4833a1ae4822b7e8612292c73ae9120989322fff6a9dd93`.

## Consult

Claude Haiku 4.5 and Gemini 3.5 Flash both recommended skipping the carve and
using a seeded property suite as the kill. Haiku skipped inverse; the freeze
kept inverse because the task names div. cargo-fuzz is installed and was not
the kill: the leaf stays zero third-party, and the house gates run on MSRV
1.70 with `--locked`.

## 0.2.0 suite re-fire

| gate | result |
| --- | --- |
| published 0.2.0 baseline `cargo test --locked` | 16/16 integration + 1/1 doctest |
| 0.3.0 default `std` stable | 16/16 integration + 5/5 property + 1/1 doctest = 22/22 |
| 0.3.0 default `std` 1.70 | 22/22 |
| 0.3.0 `--no-default-features --features alloc` stable | 22/22 |
| `cargo build --lib --no-default-features` | ok |
| clippy 1.101 `-D warnings` | clean |
| `cargo fmt --check` | clean |

0.2.0 file hashes unchanged:

- src/lib.rs `8b297b3824590642a32f5422437bbf5704706f9fbb4848830009d2a4b8e7b559`
- src/rat.rs `35f741b907b8e7a9b353a17fccf57d388674c40a8c35ab53fcf15fe54bef2401`
- src/geom.rs `b6358a6eb71b752e75f5849481dc4cffe0be8b2b3616461bd2feb40c2369ffc9`
- tests/geom_tests.rs `cc60fb98908916eaddc3a8fb953731dde98f3aa3ec134b5377c4f50003937b4b`
- tests/rat_tests.rs `c6da0c28ecd9828d870c81a41617055a3c16e09dbbb729124fb019113e3e2091`

## Property campaign `[measured]`

| corpus | cases | laws_held |
| --- | --- | --- |
| exhaustive grid, rats=300 | 90000/90000 | 1706400/1706400 |
| seeded LCG, seed `0xC0FFEE20270001` | 8192/8192 | 145874/145874 |

Planted overflow refused 5/5.

## Negative `[measured]`

`i128::MIN/1 - i128::MIN/1` returns `Overflow` (2/2 with `MIN/MIN`).
`checked_neg` cannot negate `i128::MIN`. The freeze checks a law only when the
operation returns `Ok`. The refusal is disclosed here and was not patched in
0.3.0, because the kernel sources stay those of 0.2.0.

The first seeded run, before the oracle was aligned to that freeze sentence,
printed laws_held 145874/146326. That miss was the MIN identity/inverse
refusals. The corpus and seed were not changed.

## Blast radius `[measured]`

Published pins remain `camel-exact ^0.1.0`, so caret consumers will not select
0.3.0 until their requirement is bumped. Scratch copies widened the requirement
to 0.3.0 and patched to the candidate. Resolved version: 0.3.0.

| consumer | result |
| --- | --- |
| camel-cam-core 0.1.4 | 38/38 |
| camel-codec 0.1.3 | 18/18 integration + 1/1 doctest = 19/19 |
| camel 0.1.3 umbrella | 55/55 published suite; lock has no camel-exact; vendored kernel, not linked to the candidate |

## Honest limits

- 2D only.
- `i128::MIN` identities refuse with Overflow.
- cargo-fuzz was not the kill battery.
- crates.io still serves camel-exact 0.2.0. This lane did not publish.
