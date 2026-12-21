// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursebreak {1}{W}
//! Instant
//!
//! Destroy target enchantment. You gain 2 life.
// End of the generated card header.
// Phase draft 907d9feefed2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cursebreak
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
