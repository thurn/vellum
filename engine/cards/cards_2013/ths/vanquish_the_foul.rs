// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanquish the Foul {5}{W}
//! Sorcery
//!
//! Destroy target creature with power 4 or greater. Scry 1. (Look at the top card of your library.
//! You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 33ec23976102: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanquishTheFoul
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 1)]))])
    .card();
