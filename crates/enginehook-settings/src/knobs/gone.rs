//! Settings of the title without a row in [`KNOBS`](super::KNOBS): this version
//! of the title does nothing with them, and a setting of ours or another of its
//! own does their work. Earlier builds
//! listed them, so a settings file can still have their line
//! ([`crate::file`]), and the title's own hidden menu still has their place.

use super::{NO_MEMBER, Section, section_at};

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gone {
    /// Its key in an earlier build's settings file, behind `title.`.
    pub key: &'static str,
    /// The member's joaat hash in the title's parser record.
    pub hash: u32,
    /// Byte offset of the member in the collection, or [`NO_MEMBER`].
    pub offset: u32,
    /// The bytes it takes there.
    pub width: u8,
}

const fn gone(key: &'static str, hash: u32, offset: u32, width: u8) -> Gone {
    Gone { key, hash, offset, width }
}

pub const GONE: &[Gone] = &[
    gone("desired_fps", 0x64c0_d88e, 0x4c, 4),
    gone("title_upscaler_level", 0x7cef_da56, 0x54, 4),
    gone("overall_quality", 0x6fa3_00dc, 0x5c, 4),
    gone("textures", 0x8605_863e, 0x84, 4),
    gone("volumetrics", 0x9fa6_fd24, 0x88, 4),
    gone("water", 0xfbba_0e4b, 0x8c, 4),
    gone("async_compute", 0x2fce_5d4f, 0xa0, 1),
    gone("grass_distance", 0xe19d_3da4, 0xc8, 4),
    gone("scene_scale", 0x56d2_5a85, 0x144, 4),
    gone("transfer_queues", 0x53ae_4af3, 0x174, 1),
    gone("tree_tessellation", 0x0db5_2c49, 0x17c, 1),
    // [`crate::speed`] does their work, under the same names without `title.`.
    gone("people_density", 0x1d87_d273, 0x280, 4),
    gone("traffic_density", 0x1b79_fb20, 0x284, 4),
    gone("pause_on_focus_loss", 0xea59_fe08, NO_MEMBER, 1),
    gone("card_name", 0x861a_2960, NO_MEMBER, 4),
];

impl Gone {
    /// The section of the title's own hidden graphics menu that has it.
    pub fn section(&self) -> Option<Section> {
        section_at(self.offset)
    }

    /// The bytes it takes in the collection.
    pub fn span(&self) -> Option<std::ops::Range<usize>> {
        let at = self.offset as usize;
        (self.offset != NO_MEMBER).then(|| at..at + usize::from(self.width))
    }
}

/// Whether `key` is one of them.
pub fn is_gone(key: &str) -> bool {
    GONE.iter().any(|gone| gone.key == key)
}
