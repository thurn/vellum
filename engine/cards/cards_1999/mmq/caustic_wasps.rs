// Generated from the card store by `just card header`: notes go below the end marker.
//! Caustic Wasps {2}{G}
//! Creature — Insect, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may destroy target artifact that
//! player controls.
// End of the generated card header.
// Provisional (unread 1c70328191ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CausticWasps
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                    .that_player_controls(),
            )
            .effect(&may(you(), &destroy(target()))),
    ])
    .card();
