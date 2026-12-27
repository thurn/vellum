// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon of Death's Gate {6}{B}{B}{B}
//! Creature — Demon, 9/9
//!
//! You may pay 6 life and sacrifice three black creatures rather than pay this spell's mana cost.
//! Flying, trample
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonOfDeathsGate
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[
            CostPart::Life(6),
            CostPart::sacrifice_n(Filter::All(&[creature(), Filter::Colors(Colors::BLACK)]), 3),
        ],
    )])
    .card();
