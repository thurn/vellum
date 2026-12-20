// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounce Off {U}
//! Instant
//!
//! Return target creature or Vehicle to its owner's hand.
// End of the generated card header.
// Phase draft 38a718a7f580: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
