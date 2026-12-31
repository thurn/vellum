//! Deep-Fried Plague Myr.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[whenever_attacks(&scry(you(), 1))],
    &[
        when_leaves(&may(you(), &destroy(target()))).target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
        )),
    ],
);
