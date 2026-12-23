# nintendo-game-boy

The Nintendo Game Boy family: shared Game Boy wiring, the Game Boy, Pocket, Color, Advance and Super Game Boy boards, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-nintendo-game-boy`](crates/emu198x-common-nintendo-game-boy) | [crates.io](https://crates.io/crates/emu198x-common-nintendo-game-boy) |
| [`emu198x-machine-nintendo-game-boy`](crates/emu198x-machine-nintendo-game-boy) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-game-boy) |
| [`emu198x-machine-nintendo-game-boy-pocket`](crates/emu198x-machine-nintendo-game-boy-pocket) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-game-boy-pocket) |
| [`emu198x-machine-nintendo-game-boy-color`](crates/emu198x-machine-nintendo-game-boy-color) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-game-boy-color) |
| [`emu198x-machine-nintendo-game-boy-advance`](crates/emu198x-machine-nintendo-game-boy-advance) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-game-boy-advance) |
| [`emu198x-machine-nintendo-super-game-boy`](crates/emu198x-machine-nintendo-super-game-boy) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-super-game-boy) |
| [`emu198x-machine-nintendo-super-game-boy-2`](crates/emu198x-machine-nintendo-super-game-boy-2) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-super-game-boy-2) |
| [`emu198x-runtime-nintendo-game-boy`](crates/emu198x-runtime-nintendo-game-boy) | [crates.io](https://crates.io/crates/emu198x-runtime-nintendo-game-boy) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Game Boy binary and the browser fleet.

The runtime recognises the boot ROMs in MAME's `gameboy` and `gbpocket` sets by
checksum, so it finds them in the ROM directory as zips or loose files under any
name. The Game Boy Color's boot ROM is still found by name only.

## SameSuite

[SameSuite](https://github.com/LIJI32/SameSuite) tests the sound chip, DMA and
interrupts to the cycle. The Game Boy Color passes 69 of its 76 programs here
and the original Game Boy 6. A nightly job checks that none is lost. The
[full record](test-data/game-boy-same-suite.md) lists them and what the
failures have in common.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
