// Generated from the card store by `just card header`: notes go below the end marker.
//! Captivating Gyre {4}{U}{U}
//! Sorcery
//!
//! Return up to three target creatures to their owners' hands.
// End of the generated card header.
// Phase draft b5984891035d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptivatingGyre
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
