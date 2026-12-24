// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounce Off {U}
//! Instant
//!
//! Return target creature or Vehicle to its owner's hand.
// End of the generated card header.
// Provisional (unread 38a718a7f580, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BounceOff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
