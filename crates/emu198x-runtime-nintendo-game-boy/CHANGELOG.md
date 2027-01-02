# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.4](https://github.com/emu198x/nintendo-game-boy/compare/emu198x-runtime-nintendo-game-boy-v0.54.3...emu198x-runtime-nintendo-game-boy-v0.54.4) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-nintendo-game-boy, emu198x-machine-nintendo-game-boy, emu198x-machine-nintendo-game-boy-advance, emu198x-machine-nintendo-game-boy-color, emu198x-machine-nintendo-game-boy-pocket, emu198x-machine-nintendo-super-game-boy, emu198x-machine-nintendo-super-game-boy-2

## [0.54.3](https://github.com/emu198x/nintendo-game-boy/compare/emu198x-runtime-nintendo-game-boy-v0.54.2...emu198x-runtime-nintendo-game-boy-v0.54.3) - 2026-12-30

### Added

- *(runtime)* let hosts see which cartridge is in the console

## [0.54.2](https://github.com/emu198x/nintendo-game-boy/compare/emu198x-runtime-nintendo-game-boy-v0.54.1...emu198x-runtime-nintendo-game-boy-v0.54.2) - 2026-12-29

### Dependencies

- updated the following local packages: emu198x-common-nintendo-game-boy, emu198x-machine-nintendo-game-boy, emu198x-machine-nintendo-game-boy-advance, emu198x-machine-nintendo-game-boy-color, emu198x-machine-nintendo-game-boy-pocket, emu198x-machine-nintendo-super-game-boy, emu198x-machine-nintendo-super-game-boy-2

## [0.54.1](https://github.com/emu198x/nintendo-game-boy/compare/emu198x-runtime-nintendo-game-boy-v0.54.0...emu198x-runtime-nintendo-game-boy-v0.54.1) - 2026-12-23

### Fixed

- play Game Boy sound with the hardware's timing

## [0.54.0](https://github.com/emu198x/nintendo-game-boy/compare/emu198x-runtime-nintendo-game-boy-v0.53.4...emu198x-runtime-nintendo-game-boy-v0.54.0) - 2026-12-22

### Added

- [**breaking**] recognise ROMs by checksum and move to shell 0.45

## [0.53.4](https://github.com/emu198x/nintendo-game-boy/compare/emu198x-runtime-nintendo-game-boy-v0.53.3...emu198x-runtime-nintendo-game-boy-v0.53.4) - 2026-12-22

### Dependencies

- updated the following local packages: emu198x-common-nintendo-game-boy, emu198x-machine-nintendo-game-boy, emu198x-machine-nintendo-game-boy-advance, emu198x-machine-nintendo-game-boy-color, emu198x-machine-nintendo-game-boy-pocket, emu198x-machine-nintendo-super-game-boy, emu198x-machine-nintendo-super-game-boy-2

### Changed

- First release under the `emu198x-runtime-nintendo-game-boy` name. Until now the crate was
  `runtime-nintendo-game-boy`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-nintendo-game-boy-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Tree housekeeping: project relocation paths + Cargo.lock
- Post-track tidy: rustfmt sweep + motorola-68000 doc accuracy
- directed-test passes across the runtime family
- Split Game Boy runtime into queries / snapshot / input modules
- persist battery save sidecars
- add native apu channel controls
- Refresh Game Boy documentation status
- Add Game Boy skipped boot profiles
- Improve Game Boy mooneye baseline
- add mooneye sweep and close timer reload coverage
- pass phase 2 verification gates
- fix phase 2 verification harness
- add phase 2 verification harness
- normalize family profile layout and game boy contract
- Add runtime-nintendo-game-boy: Game Boy at the host boundary
