// Generated from the card store by `just card header`: notes go below the end marker.
//! Anguished Unmaking {1}{W}{B}
//! Instant
//!
//! Exile target nonland permanent. You lose 3 life.
// End of the generated card header.
// Phase draft ee40e9bf124c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnguishedUnmaking
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[exile(target()), lose_life(you(), 3)]))])
    .card();
