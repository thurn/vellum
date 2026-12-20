// Generated from the card store by `just card header`: notes go below the end marker.
//! Drain the Well {2}{B/G}{B/G}
//! Sorcery
//!
//! Destroy target land. You gain 2 life.
// End of the generated card header.
// Phase draft 6dc10b73c5d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrainTheWell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
