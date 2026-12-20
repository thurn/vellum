// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist Raven {2}{U}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, return target creature to its owner's hand.
// End of the generated card header.
// Phase draft ed5a1f987abf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistRaven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
