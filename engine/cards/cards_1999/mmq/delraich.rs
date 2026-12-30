// Generated from the card store by `just card header`: notes go below the end marker.
//! Delraich {6}{B}
//! Creature — Horror, 6/6
//!
//! You may sacrifice three black creatures rather than pay this spell's mana cost.
//! Trample
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Delraich
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::sacrifice_n(
            Filter::All(&[creature(), Filter::Colors(Colors::BLACK)]),
            3,
        )],
    )])
    .card();
