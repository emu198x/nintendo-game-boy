# Pre-split Game Boy version-4 state and native output

Captured at `82baa05ef` before moving the shared machine. The recipe is
`emu198x-runtime-nintendo-game-boy/examples/board_baseline.rs`; all cartridge and
firmware bytes are generated project code, with no Nintendo firmware.

Seven existing profiles plus five optional-firmware cases retain the v4
machine/envelope exactly. Normal cases include joypad, timer, OAM DMA and,
on colour boards, banked WRAM/VRAM, palettes, HDMA and a speed switch. Their
CPU executes from HRAM when OAM DMA blocks ROM. Boot cases instead capture
still-mapped firmware and verify its subsequent unmap/handoff; SGB boot-ROM
execution is not implemented and has no fabricated boot case (#326).

Each `.frames` file is the postcard-encoded vector of all three emitted
`CapturedFrame`s, including timestamps, dimensions, format, palette and every
pixel. `.audio` retains every stereo float's little-endian bits; `.after.state`
retains the entire continued state. The debugger initially advances the
machine without advancing runtime time. Already-produced host audio is drained
before capture: the APU intentionally excludes that queue from saves, and the
recipe verifies draining leaves the serialized hardware bytes unchanged. Keep these observations fixed across
the split and retain the independently generated genuine v3 fixtures.

On 23 December 2026 the sound chip's channel timing was corrected against
SameSuite. That changed every `.audio` file and the sound chip's bytes in
every `.after.state`, and in the two v3 `-next.state` files, so those were
updated. The comparison first confirmed that no byte outside the sound chip
had changed, that all the frames were identical, and that every original
`.state` still saves back to the same bytes.

- `agb-boot.after.state`: SHA-256 `227b200b468d2b6d634f927eac9d5baf911b993fd1fa2e34af76605849eac86f`
- `agb-boot.audio`: SHA-256 `1bda7c8b82a010bc72cdd426a9188bd7c4b9ac1df56dd5ae9a346668864150cd`
- `agb-boot.frames`: SHA-256 `2d7a83fdd607964889f21d88d5ee233b93a218200ffe8bd8a386fd26ea0773c5`
- `agb-boot.state`: SHA-256 `c9e1c80bf196f653a71bcd6997da246753e30d501293fdc3b7c5fe5f4e6ca966`
- `agb.after.state`: SHA-256 `2bc25ee9303b6b274950f19a24e50a57911ab05bc5067dbefe1cd910aeb7fea3`
- `agb.audio`: SHA-256 `0b6b4dea5d3b2ee2725d2a302b22e654ebac904adca32b4395066f858ec152d7`
- `agb.frames`: SHA-256 `73aa860338dd2218aaace98ed4d92f2371015cdffd61a97d2469fe08bb9a47d6`
- `agb.state`: SHA-256 `98e1d885eae923f8eed79200de0378e2ed9db48cf1cd3d75b25bbc22ddef6dcd`
- `cgb-boot.after.state`: SHA-256 `c229da8726de009458aba5c6cc9a229f2fc00382fe33822afb9c4de01bfe08ed`
- `cgb-boot.audio`: SHA-256 `1bda7c8b82a010bc72cdd426a9188bd7c4b9ac1df56dd5ae9a346668864150cd`
- `cgb-boot.frames`: SHA-256 `2d7a83fdd607964889f21d88d5ee233b93a218200ffe8bd8a386fd26ea0773c5`
- `cgb-boot.state`: SHA-256 `c0b3adc75e505e468c3f6aa214b21bac3bc0e865358a42712f6849f5e85da277`
- `cgb.after.state`: SHA-256 `527ddb1f2a7470ffda4fda5bf6c77ab81f5a3fcc15e5ab0ed934eedcf345f90a`
- `cgb.audio`: SHA-256 `0b6b4dea5d3b2ee2725d2a302b22e654ebac904adca32b4395066f858ec152d7`
- `cgb.frames`: SHA-256 `73aa860338dd2218aaace98ed4d92f2371015cdffd61a97d2469fe08bb9a47d6`
- `cgb.state`: SHA-256 `13287041dbd71fd7779d343fed49f7deb19b35531faf86582d77349fd05e20dc`
- `dmg-boot.after.state`: SHA-256 `2712f0f3a44662ac6c5c45877352f69f58bcdac8c6baecde974910594fb6e0aa`
- `dmg-boot.audio`: SHA-256 `1bda7c8b82a010bc72cdd426a9188bd7c4b9ac1df56dd5ae9a346668864150cd`
- `dmg-boot.frames`: SHA-256 `79cb66ef9efadddef4352905dcbc1e274d01be2cbebe4a033d1e4d18a25b9157`
- `dmg-boot.state`: SHA-256 `d8457a06d3054a1a993659111460347e58b3c2fafdfa4e395805389f14ea887b`
- `dmg.after.state`: SHA-256 `4758fbfa89a455b73efe2bdd72724c6eedbf1a79f260c9e3184dffedeaecf0d3`
- `dmg.audio`: SHA-256 `ee958c06f609a0159116197b3ded5e3ab4b7bb5c8edacf8be55732401d3893ae`
- `dmg.frames`: SHA-256 `79cb66ef9efadddef4352905dcbc1e274d01be2cbebe4a033d1e4d18a25b9157`
- `dmg.state`: SHA-256 `2dcb08d3a21d040871a3c15a912ee6d275025f0fff61bf460f130d2b0af442a4`
- `dmg0-boot.after.state`: SHA-256 `c10d74de85b415dc08c6af905e301ed767f436a946b405010514524f41f9c328`
- `dmg0-boot.audio`: SHA-256 `1bda7c8b82a010bc72cdd426a9188bd7c4b9ac1df56dd5ae9a346668864150cd`
- `dmg0-boot.frames`: SHA-256 `79cb66ef9efadddef4352905dcbc1e274d01be2cbebe4a033d1e4d18a25b9157`
- `dmg0-boot.state`: SHA-256 `39c5e58611c6f5a0e14d4e3ff38d00280de84d8fbfbbfef10d806d8fa41cde33`
- `dmg0.after.state`: SHA-256 `8aee15843bc423bb2951cda5147d53ec0aaea6fa04f63e1bd427ab43eca9a9ac`
- `dmg0.audio`: SHA-256 `d4a151ceb5dc68c9f5af6150d7e9cd4f377c638c2e5beffc366f847de82f90d5`
- `dmg0.frames`: SHA-256 `79cb66ef9efadddef4352905dcbc1e274d01be2cbebe4a033d1e4d18a25b9157`
- `dmg0.state`: SHA-256 `b143586fcfbaa83e60fe3879b3ae1b1d7c7bd3d49f4e4ccaacd226d4daf47635`
- `mgb-boot.after.state`: SHA-256 `f1b4b70a5baf29a0d74d1ddb9c125cd1d2239df59a99f5f33b0c199d464e2123`
- `mgb-boot.audio`: SHA-256 `1bda7c8b82a010bc72cdd426a9188bd7c4b9ac1df56dd5ae9a346668864150cd`
- `mgb-boot.frames`: SHA-256 `79cb66ef9efadddef4352905dcbc1e274d01be2cbebe4a033d1e4d18a25b9157`
- `mgb-boot.state`: SHA-256 `cb5bb1fd7100f22230dc936e8bf634557f269215d052997155497b3ff191613e`
- `mgb.after.state`: SHA-256 `cc5b072908529c29cc7d56946bdd316c76fb03f62b1e35a22660ae6ad2a88f52`
- `mgb.audio`: SHA-256 `ee958c06f609a0159116197b3ded5e3ab4b7bb5c8edacf8be55732401d3893ae`
- `mgb.frames`: SHA-256 `79cb66ef9efadddef4352905dcbc1e274d01be2cbebe4a033d1e4d18a25b9157`
- `mgb.state`: SHA-256 `25f78c3de5de35e8c3419c8c8f7adb91b45a0dc50d1861fb112396499174567d`
- `sgb.after.state`: SHA-256 `1a508dd108baba62c45c81b44fd29bcdfd1b588ddf18cf5ec1340085825484d2`
- `sgb.audio`: SHA-256 `9fe9fe731780a57a44dd53f8342150e066ce606dd456ea7f2726e4e9d5bf4c95`
- `sgb.frames`: SHA-256 `79cb66ef9efadddef4352905dcbc1e274d01be2cbebe4a033d1e4d18a25b9157`
- `sgb.state`: SHA-256 `9922b6f8cd04ef2bbef8406347a7d7ed1457e5aae589dbb1442490d4486f09f0`
- `sgb2.after.state`: SHA-256 `04ee34d2a4cdc339e16e249232fff8eb8ba68131075da4b0ac0d550056a2794f`
- `sgb2.audio`: SHA-256 `9fe9fe731780a57a44dd53f8342150e066ce606dd456ea7f2726e4e9d5bf4c95`
- `sgb2.frames`: SHA-256 `79cb66ef9efadddef4352905dcbc1e274d01be2cbebe4a033d1e4d18a25b9157`
- `sgb2.state`: SHA-256 `77d552ea53424a5b5cfe9ccc224f1bb51cafb7f08292ff7227d6981d77b2d5bf`

## External colour validation

The split was also checked against Matt Currie's MIT-licensed
[cgb-acid2 v1.1](https://github.com/mattcurrie/cgb-acid2/releases/tag/v1.1),
using the upstream `img/reference.png`. These external inputs are not needed
for the synthetic replay above and are not included here. To repeat the pixel
check, set `EMU198X_GB_CGB_ACID2_ROM` and `EMU198X_GB_CGB_ACID2_REFERENCE`,
then run `cargo test -p emu198x-machine-nintendo-game-boy-color --test cgb_acid2`.
Verify the input SHA-256 identities first:

- `cgb-acid2.gbc`: `197fb0bcec544f0400527fc707e0a94f55435974986e6986b424ace5de81720e`
- `reference.png`: `9ea9c262c5383353e77d715d021a0f7c5ccbe438f88082cb225756e50c4fdf01`

The complete framebuffer matches. A 160×144 black RGB reference makes the
same test fail with 19,667 differing pixels, confirming the fixture path
actually reaches the pixel comparison. A missing external input records a
skip; that result does not establish cgb-acid2 conformance.
