//! The published dumps of the Game Boy firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM sets `gameboy` and
//! `gbpocket`. `emu198x-shell` finds a chip by them whatever its file is
//! called, on its own or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{DMG_BOOT_ROM_ID, DMG0_BOOT_ROM_ID, MGB_BOOT_ROM_ID, Model};

const DMG0: &[KnownFirmware] = &[KnownFirmware::new(
    DMG0_BOOT_ROM_ID,
    &[DumpPart::whole(
        "dmg_v0.rom",
        0x100,
        "8bd501e31921e9601788316dbd3ce9833a97bcbc",
    )],
)];
const DMG: &[KnownFirmware] = &[KnownFirmware::new(
    DMG_BOOT_ROM_ID,
    &[DumpPart::whole(
        "dmg_boot.bin",
        0x100,
        "4ed31ec6b0b175bb109c0eb5fd3d193da823339f",
    )],
)];
const MGB: &[KnownFirmware] = &[KnownFirmware::new(
    MGB_BOOT_ROM_ID,
    &[DumpPart::whole(
        "mgb_boot.bin",
        0x100,
        "4e68f9da03c310e84c523654b9026e51f26ce7f0",
    )],
)];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::Dmg0 => DMG0,
        Model::Dmg => DMG,
        Model::Mgb => MGB,
        Model::Sgb | Model::Sgb2 => &[],
        // MAME's two parts leave out the gap our 0x900-byte image keeps for
        // the cartridge header, so this one is found by name only.
        Model::Cgb | Model::Agb => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(entry.image_size(), 0x100, "{model:?}: {}", entry.id);
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
