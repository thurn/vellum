// Generated from the card store by `just card header`: notes go below the end marker.
//! Angler Drake {4}{U}{U}
//! Creature — Drake, 4/4
//!
//! Flying
//! When this creature enters, you may return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread d8cc43581bbf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnglerDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
