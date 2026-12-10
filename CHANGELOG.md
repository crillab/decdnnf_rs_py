# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.1] - 2026-12-10

### Added

- Added Windows (MinGW/ucrt64) build support
- Documented the Windows build procedure in the README

### Changed

- Enabled the PyO3 `abi3-py38` feature, so the wheel is compatible with all Python versions >= 3.8
- Bumped `requires-python` to `>=3.8`
- Gated the `gmp-mpfr-sys` direct dependency (with the `c-no-tests` feature) behind `cfg(target_os = "windows")`, so GMP/MPFR's `make check` self-tests are skipped on Windows/MinGW

## [0.2.0] - 2026-12-09

### Added

- Added support for counting over arbitrary semirings in `PyDecisionDNNF.count_models`, with the new `semiring`, `dtype` and `weights` arguments
- The `semiring` argument accepts `counting` (default), `min-sum`, `max-sum`, `min-product` and `max-product`
- The `dtype` argument selects the item type used by the semiring, either `int` (default) or `float`

### Changed

- Updated the `decdnnf_rs` dependency to version 3.0.1
- `PyDecisionDNNF.count_models` now returns an `int` or a `float` depending on `dtype`

### Fixed

- Fixed the documentation of the `direct_access` and `sampling` examples

## [0.1.0] - 2026-03-03

### Added

- Added Python bindings for `decdnnf-rs`
- Added model counting, with support for assumptions
- Added model enumeration, with support for assumptions
- Added compact model enumeration, with support for assumptions
- Added model sampling, with support for assumptions
- Added direct access to the models of a Decision-DNNF
- Added support for the d4 format
