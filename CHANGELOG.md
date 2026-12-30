# Changelog

All notable changes to this project will be documented in this file.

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
