// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunder Shaman {R}{R}{G}{G}
//! Creature — Giant Shaman, 5/5
//!
//! This creature can't be blocked by more than one creature.
//! Whenever this creature deals combat damage to a player, destroy target artifact or enchantment
//! that player controls.
// End of the generated card header.
// Provisional (unread c1c1d29b9c1e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunderShaman
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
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
            .effect(&destroy(target())),
    ])
    .card();
