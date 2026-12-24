// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoverguard Sweepers {6}{U}{U}
//! Creature — Drone, 5/6
//!
//! Flying
//! When this creature enters, you may return up to two target creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread b8ba9cb8299b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoverguardSweepers
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
