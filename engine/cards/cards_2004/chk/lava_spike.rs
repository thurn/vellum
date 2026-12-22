// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Spike {R}
//! Sorcery — Arcane
//!
//! Lava Spike deals 3 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft f18fcdd087ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaSpike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(3))])
    .card();
