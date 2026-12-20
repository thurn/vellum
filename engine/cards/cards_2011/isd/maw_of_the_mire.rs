// Generated from the card store by `just card header`: notes go below the end marker.
//! Maw of the Mire {4}{B}
//! Sorcery
//!
//! Destroy target land. You gain 4 life.
// End of the generated card header.
// Phase draft 60661cc639a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MawOfTheMire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 4)]))])
    .card();
