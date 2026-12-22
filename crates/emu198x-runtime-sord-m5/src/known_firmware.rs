//! The published dumps of the M5 firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM sets `m5` and `m5p`.
//! `emu198x-shell` finds a chip by them whatever its file is called, on its own
//! or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{Model, ROM_FIRMWARE_ID};

const JAPAN: DumpPart = DumpPart::whole(
    "sordjap.ic21",
    0x2000,
    "b0a4b3658fde68cb1f344dfb095bac16a78e9b3e",
);
const EUROPE: DumpPart = DumpPart::whole(
    "sordint.ic21",
    0x2000,
    "ac042c4ae8272ad6abe09ae83492ef9a0026d0b2",
);

const NTSC: &[KnownFirmware] = &[
    KnownFirmware::new(ROM_FIRMWARE_ID, &[JAPAN]),
    KnownFirmware::new(ROM_FIRMWARE_ID, &[EUROPE]),
];
const PAL: &[KnownFirmware] = &[
    KnownFirmware::new(ROM_FIRMWARE_ID, &[EUROPE]),
    KnownFirmware::new(ROM_FIRMWARE_ID, &[JAPAN]),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::M5Ntsc => NTSC,
        Model::M5Pal => PAL,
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
                assert_eq!(entry.image_size(), 0x2000, "{model:?}: {}", entry.id);
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
