// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupted Shapeshifter {3}{U}
//! Creature — Eldrazi Shapeshifter, */*
//!
//! Devoid (This card has no color.)
//! As this creature enters, it becomes your choice of a 3/3 creature with flying, a 2/5 creature
//! with vigilance, or a 0/12 creature with defender.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptedShapeshifter
    .keywords(Keywords::DEVOID)
    .excepts(&[
        CopyException(&[
            CopyChange::PowerToughness(3, 3),
            CopyChange::AddKeywords(Keywords::FLYING),
        ]),
        CopyException(&[
            CopyChange::PowerToughness(2, 5),
            CopyChange::AddKeywords(Keywords::VIGILANCE),
        ]),
        CopyException(&[
            CopyChange::PowerToughness(0, 12),
            CopyChange::AddKeywords(Keywords::DEFENDER),
        ]),
    ])
    .abilities(&[Ability::replacing(&Replacement::enters_as_form(&[
        ExceptIx::new(0),
        ExceptIx::new(1),
        ExceptIx::new(2),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
