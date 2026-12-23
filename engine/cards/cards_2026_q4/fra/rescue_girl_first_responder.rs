// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescue Girl, First Responder {2}{W}
//! Legendary Creature — Human Cleric, 1/3
//!
//! Flying
//! {T}: Return another target permanent you control to its owner's hand. Activate only during your
//! turn.
// End of the generated card header.
// Phase draft ca888d46f61b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RescueGirlFirstResponder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .during_your_turn()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
        .effect(&return_to_hand(target()))])
    .card();
