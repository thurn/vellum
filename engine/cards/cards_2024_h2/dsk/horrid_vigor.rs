// Generated from the card store by `just card header`: notes go below the end marker.
//! Horrid Vigor {1}{G}
//! Instant
//!
//! Target creature gains deathtouch and indestructible until end of turn.
// End of the generated card header.
// Phase draft 1dafd3722a33: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorridVigor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
