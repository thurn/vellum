// Generated from the card store by `just card header`: notes go below the end marker.
//! Angler Drake {4}{U}{U}
//! Creature — Drake, 4/4
//!
//! Flying
//! When this creature enters, you may return target creature to its owner's hand.
// End of the generated card header.
// Phase draft d8cc43581bbf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnglerDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
