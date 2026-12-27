// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Plasma {3}{U}
//! Creature — Elemental Shapeshifter, */*
//!
//! As this creature enters, it becomes your choice of a 3/3 creature, a 2/2 creature with flying,
//! or a 1/6 creature with defender.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalPlasma
    .excepts(&[
        CopyException(&[CopyChange::PowerToughness(3, 3)]),
        CopyException(&[
            CopyChange::PowerToughness(2, 2),
            CopyChange::AddKeywords(Keywords::FLYING),
        ]),
        CopyException(&[
            CopyChange::PowerToughness(1, 6),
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
