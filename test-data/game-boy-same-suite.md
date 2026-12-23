# SameSuite

[SameSuite](https://github.com/LIJI32/SameSuite) by Lior Halphon tests the
Game Boy's sound chip, DMA and interrupts to the cycle. It is under the X11
licence. The ROMs are the build in
[game-boy-test-roms v7.0](https://github.com/c-sp/game-boy-test-roms/releases/tag/v7.0),
and [`game-boy-same-suite.sha256`](game-boy-same-suite.sha256) identifies
them. A ROM passes when it reaches `LD B,B` with 3, 5, 8, 13, 21 and 34 in B,
C, D, E, H and L.

## Result, 23 December 2026

| Programs | ROMs | Game Boy Color | Game Boy |
|---|---:|---:|---:|
| Sound, divider | 5 | 5 | 2 |
| Sound, channel 1 | 21 | 18 | 1 |
| Sound, channel 2 | 15 | 14 | 0 |
| Sound, channel 3 | 16 | 14 | 2 |
| Sound, channel 4 | 13 | 12 | 0 |
| DMA, interrupts and palette | 6 | 6 | 1 |

## What the results mean

- **The seven that fail on the Color are for other revisions.** Their
  filenames say so: `channel_1_freq_change_timing-A` and `-cgb0BC`, and five
  `extra_length_clocking` programs for a CPU CGB B or older. The frequency
  ones can't pass together with `channel_1_freq_change_timing-cgbDE`, which
  does. Our Color follows the revision that one names.
- **The original Game Boy can't pass most of them.** They read the Game Boy
  Color's PCM12 and PCM34 registers. The README has a DMG-B passing only two
  of the sound programs, `div_write_trigger` and `div_write_trigger_10`.
- **Three passes on the original Game Boy are suspect.** That README doesn't
  list `channel_1_sweep_restart_2`, `channel_3_wave_ram_dac_on_rw` or
  `channel_3_wave_ram_locked_write` as passing on a DMG-B, but they pass here.

The two Super Game Boy ROMs need that machine's own wiring. They have not been
run on it, so they are left out.

## Reproduce

```sh
export EMU198X_GB_SAME_SUITE_ROOT=/path/to/same-suite
cargo test --release -p emu198x-common-nintendo-game-boy same_suite_passes_are_the_recorded_ones -- --ignored
```
