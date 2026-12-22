// Generated from the card store by `just card header`: notes go below the end marker.
//! Despoil {3}{B}
//! Sorcery
//!
//! Destroy target land. Its controller loses 2 life.
// End of the generated card header.
// Phase draft 72de741f20c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Despoil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 2),
        ]))])
    .card();
