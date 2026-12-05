# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/sunsided/fake-bus/compare/v0.1.0...v0.2.0) - 2026-12-05

### Fixed

- `Ticks<0>::advance` returned no ticks and kept the time pending instead of panicking on a division by zero.

## [0.1.0] - 2026-11-15

[0.1.0]: https://github.com/sunsided/fake-bus/releases/tag/v0.1.0

### Added

- `I2cTarget`, `SpiTarget` and `Clock` traits for chip models.
- `FakeI2c`: blocking and async `embedded-hal` I²C bus on one model or on several models
  sharing a bus (arrays and slices of `&RefCell<dyn I2cTarget>`), with address and data
  NACKs and repeated starts only where the transfer direction changes.
- `FakeSpi`: blocking and async `SpiDevice`, one chip-select cycle per transaction.
- `FakeDelay`: blocking and async `DelayNs` that advances the model's clock in nanoseconds.
- `Ticks` (with the `Micros` and `Millis` aliases): converts nanoseconds into the whole
  ticks of a coarser model clock, carrying the remainder, optionally as `u32` chunks.
- Re-exports of `embedded_hal` and `embedded_hal_async`.
