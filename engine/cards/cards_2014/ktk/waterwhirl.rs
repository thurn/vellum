// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterwhirl {4}{U}{U}
//! Instant
//!
//! Return up to two target creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread 9ec187c265a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Waterwhirl
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
