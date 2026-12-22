// Generated from the card store by `just card header`: notes go below the end marker.
//! Victorious Destruction {4}{R}
//! Sorcery
//!
//! Destroy target artifact or land. Its controller loses 1 life.
// End of the generated card header.
// Phase draft d2e6793ba862: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VictoriousDestruction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 1),
        ]))])
    .card();
