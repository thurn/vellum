// Generated from the card store by `just card header`: notes go below the end marker.
//! Trygon Predator {1}{G}{U}
//! Creature — Beast, 2/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may destroy target artifact or
//! enchantment that player controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrygonPredator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&may(you(), &destroy(target()))),
    ])
    .card();
