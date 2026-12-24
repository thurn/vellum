// Generated from the card store by `just card header`: notes go below the end marker.
//! Man-o'-War {2}{U}
//! Creature — Jellyfish, 2/2
//!
//! When this creature enters, return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 9d234f17a1e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManOWar
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
