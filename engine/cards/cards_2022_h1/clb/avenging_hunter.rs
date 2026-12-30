// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenging Hunter {4}{G}
//! Creature — Dragon Ranger, 5/4
//!
//! Trample
//! When this creature enters, you take the initiative.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvengingHunter
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you()))])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
