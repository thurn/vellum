// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Snare {U}
//! Sorcery
//!
//! Return target nonland permanent to its owner's hand.
// End of the generated card header.
// Phase draft 088a89ac548f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidSnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
