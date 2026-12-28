// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Sentry {3}{R}
//! Creature — Elemental, */*
//!
//! As this creature enters, flip a coin. If the coin comes up heads, this creature enters as a 5/2
//! creature with haste. If it comes up tails, this creature enters as a 2/5 creature with defender.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenSentry
    .excepts(&[
        CopyException(&[
            CopyChange::PowerToughness(5, 2),
            CopyChange::AddKeywords(Keywords::HASTE),
        ]),
        CopyException(&[
            CopyChange::PowerToughness(2, 5),
            CopyChange::AddKeywords(Keywords::DEFENDER),
        ]),
    ])
    .abilities(&[Ability::replacing(&Replacement::enters_as_flipped_form(&[
        ExceptIx::new(0),
        ExceptIx::new(1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
