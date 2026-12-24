// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist Raven {2}{U}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread ed5a1f987abf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistRaven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
