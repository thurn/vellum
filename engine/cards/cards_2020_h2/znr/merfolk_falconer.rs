// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Falconer {3}{U}{U}
//! Creature — Merfolk Wizard, 4/4
//!
//! Flying
//! Whenever you cast a kicked spell, scry 2.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkFalconer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked))
            .effect(&scry(you(), 2)),
    ])
    .card();
