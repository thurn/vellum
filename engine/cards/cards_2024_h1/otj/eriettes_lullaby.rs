// Generated from the card store by `just card header`: notes go below the end marker.
//! Eriette's Lullaby {1}{W}
//! Sorcery
//!
//! Destroy target tapped creature. You gain 2 life.
// End of the generated card header.
// Phase draft e1ed6033971d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EriettesLullaby
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
