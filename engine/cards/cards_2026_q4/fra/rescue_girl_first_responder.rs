// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescue Girl, First Responder {2}{W}
//! Legendary Creature — Human Cleric, 1/3
//!
//! Flying
//! {T}: Return another target permanent you control to its owner's hand. Activate only during your
//! turn.
// End of the generated card header.
// Provisional (unread ca888d46f61b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RescueGirlFirstResponder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .during_your_turn()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
        .effect(&return_to_hand(target()))])
    .card();
