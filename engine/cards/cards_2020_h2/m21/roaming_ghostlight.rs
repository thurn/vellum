// Generated from the card store by `just card header`: notes go below the end marker.
//! Roaming Ghostlight {3}{U}{U}
//! Creature — Spirit, 3/2
//!
//! Flying
//! When this creature enters, return up to one target non-Spirit creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 9141998fb754, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoamingGhostlight
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Spirit)),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
