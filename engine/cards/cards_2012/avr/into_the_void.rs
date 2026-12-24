// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Void {3}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owners' hands.
// End of the generated card header.
// Phase draft 365671fdbd3d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheVoid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
