// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost in the Mist {3}{U}{U}
//! Instant
//!
//! Counter target spell. Return target permanent to its owner's hand.
// End of the generated card header.
// Phase draft 6d3af94e2a9d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostInTheMist
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::spell(),
            TargetSpec::one(TargetKind::Permanent, Filter::Any),
        ])
        .effect(&sequence(&[
            counter(target()),
            return_to_hand(nth_target(1)),
        ]))])
    .card();
