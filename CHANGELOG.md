# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres
to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.1] - 2026-12-30

### Added

- The paper with the proofs and the tests, in the README and in `CITATION.cff`.

### Changed

- The README and the documentation say with which conditions the tolerance is proved. The README also says what the limit of 16 readings costs.

## [1.0.0] - 2026-12-29

First release.

### Added

- `SwingingDoor`, which decides which readings to keep as they arrive.
- `compress`, for all the readings of an iterator.
- `interpolate`, the value at any time between the kept readings.

[Unreleased]: https://github.com/fernandodilland/swinging-door/compare/v1.0.1...HEAD
[1.0.1]: https://github.com/fernandodilland/swinging-door/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/fernandodilland/swinging-door/releases/tag/v1.0.0
