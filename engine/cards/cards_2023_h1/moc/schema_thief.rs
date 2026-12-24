// Generated from the card store by `just card header`: notes go below the end marker.
//! Schema Thief {3}{U}
//! Creature — Vedalken Rogue Artificer, 3/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player, create a token that's a copy of target
//! artifact that player controls.
// End of the generated card header.
// Provisional (unread ccb3c8e699b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SchemaThief
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                    .that_player_controls(),
            )
            .effect(&create_copy(you(), target())),
    ])
    .card();
