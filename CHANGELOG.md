# Changelog

All notable changes to this project will be documented in this file.

## 0.3.0 — 2027-01-01

### Added

- Seeded property campaign over rational add/sub/mul/div/compare, hostile
  inputs, and planted overflow refusal. The 0.2.0 kernel sources are unchanged.
  Published 0.2.0 was already `no_std`; this release does not re-carve.

## 0.2.0 — 2027-01-01

### Added

- Additive `no_std` carve-out. Default features remain `std` and keep the 0.1.2
  host API. `--no-default-features` builds the kernel as `no_std`.
  `--features alloc` restores `Rat::to_canonical_string` and
  `Rat::write_canonical`.
- `examples/hostile_cost.rs`, a `std::time` bench for the hostile-input cost
  claim. `RESULTS.md` prints the measured ratio with denominators.

### Changed

- README states what is `no_std` now and what stays `std`.
- README `polygon_is_simple` sentence corrected to the implemented §4.2 reading:
  a straight continuation stays simple; collinear overlap or fold-back is
  non-simple. The predicate is unchanged.
- Default-`std` rational results and predicate verdicts stay those of 0.1.2.

## 0.1.2 — 2026-12-30

### Changed

- Metadata: keywords set to `exact-arithmetic`, `rational`, `geometry`,
  `predicates`, `polygon`; categories set to `mathematics` and
  `algorithms`. The `no-std` category was removed: the published crate is a
  host (`std`) crate — it uses `std::error::Error`, `String` and `Vec` and
  carries no `#![no_std]` attribute.
- README: the line that advertised `no_std` now reads `Zero dependencies. Host
  crate (std); the geometric kernel avoids all float types and could be carved to
  no_std in a future release.`. The zero-dependency claim was accurate; the
  `no_std` claim was not.
