// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Spike {R}
//! Sorcery — Arcane
//!
//! Lava Spike deals 3 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread f18fcdd087ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaSpike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(3))])
    .card();
