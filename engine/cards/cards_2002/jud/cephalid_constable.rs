// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Constable {1}{U}{U}
//! Creature — Octopus Wizard, 1/1
//!
//! Whenever this creature deals combat damage to a player, return up to that many target permanents
//! that player controls to their owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidConstable
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::up_to_carried(TargetKind::Permanent, Filter::Any)
                    .that_player_controls(),
            )
            .effect(&return_to_hand(target())),
    ])
    .card();
