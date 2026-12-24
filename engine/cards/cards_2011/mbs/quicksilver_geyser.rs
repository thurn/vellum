// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Geyser {4}{U}
//! Instant
//!
//! Return up to two target nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread 61ec3a5b6987, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksilverGeyser
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
