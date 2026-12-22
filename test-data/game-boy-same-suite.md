# SameSuite

[SameSuite](https://github.com/LIJI32/SameSuite) by Lior Halphon tests the
Game Boy's sound chip, DMA and interrupts to the cycle. It is under the X11
licence. The ROMs are the build in
[game-boy-test-roms v7.0](https://github.com/c-sp/game-boy-test-roms/releases/tag/v7.0),
and [`game-boy-same-suite.sha256`](game-boy-same-suite.sha256) identifies
them. A ROM passes when it reaches `LD B,B` with 3, 5, 8, 13, 21 and 34 in B,
C, D, E, H and L.

## Result, 22 December 2026

| Programs | ROMs | Game Boy Color | Game Boy |
|---|---:|---:|---:|
| Sound, divider | 5 | 5 | 2 |
| Sound, channel 1 | 21 | 0 | 0 |
| Sound, channel 2 | 15 | 0 | 0 |
| Sound, channel 3 | 16 | 6 | 2 |
| Sound, channel 4 | 13 | 1 | 0 |
| DMA, interrupts and palette | 6 | 5 | 0 |

The Game Boy Advance profile gives the same results as the Color, and the
Pocket and Super Game Boy profiles the same as the original Game Boy.

## What the results mean

- **Hardware passes far more of them.** SameSuite's README has a CPU CGB E
  passing every sound test and a CPU CGB D all but one. Our Game Boy Color
  isn't tied to one revision.
- **Some ROMs name another revision.** Seven sound ROMs have one in their
  filename, such as `-cgb0B`. The README doesn't say how those fit its results.
- **The original Game Boy can't pass most of them.** They read the Game Boy
  Color's PCM12 and PCM34 registers. The README has a DMG-B passing only
  `div_write_trigger` and `div_write_trigger_10`.
- **Two passes on the original Game Boy are suspect.** That README doesn't
  list `channel_3_wave_ram_dac_on_rw` or `channel_3_wave_ram_locked_write` as
  passing on a DMG-B, but they pass here.
- **`interrupt/ei_delay_halt` fails on every model.** An interrupt that is
  already waiting when `EI` and `HALT` run should return to the `HALT`.

The two Super Game Boy ROMs need that machine's own wiring. They have not been
run on it, so they are left out.

## Reproduce

```sh
export EMU198X_GB_SAME_SUITE_ROOT=/path/to/same-suite
cargo test --release -p emu198x-common-nintendo-game-boy same_suite_passes_are_the_recorded_ones -- --ignored
```
