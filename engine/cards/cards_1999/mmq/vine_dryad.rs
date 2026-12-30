// Generated from the card store by `just card header`: notes go below the end marker.
//! Vine Dryad {3}{G}
//! Creature — Dryad, 1/3
//!
//! You may exile a green card from your hand rather than pay this spell's mana cost.
//! Flash
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VineDryad
    .keywords(Keywords::FLASH.union(Keywords::FORESTWALK))
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::Colors(Colors::GREEN),
        )],
    )])
    .card();
