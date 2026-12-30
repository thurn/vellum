// Generated from the card store by `just card header`: notes go below the end marker.
//! Aarakocra Sneak {3}{U}
//! Creature — Bird Rogue, 1/4
//!
//! Flying
//! When this creature enters, you take the initiative.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AarakocraSneak
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you()))])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
