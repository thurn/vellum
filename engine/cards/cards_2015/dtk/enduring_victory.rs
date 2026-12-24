// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Victory {4}{W}
//! Instant
//!
//! Destroy target attacking or blocking creature. Bolster 1. (Choose a creature with the least
//! toughness among creatures you control and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 9a87ae92b56f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnduringVictory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), bolster(1)]))])
    .card();
