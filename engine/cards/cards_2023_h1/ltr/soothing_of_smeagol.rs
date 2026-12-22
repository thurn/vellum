// Generated from the card store by `just card header`: notes go below the end marker.
//! Soothing of Sméagol {1}{U}
//! Instant
//!
//! Return target nontoken creature to its owner's hand. The Ring tempts you.
// End of the generated card header.
// Phase draft 0fe133f4bebb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoothingOfSmeagol
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), ring_tempts(you())]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
