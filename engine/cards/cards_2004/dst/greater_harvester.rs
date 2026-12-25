// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Harvester {2}{B}{B}{B}
//! Creature — Horror, 5/6
//!
//! At the beginning of your upkeep, sacrifice a permanent.
//! Whenever this creature deals combat damage to a player, that player sacrifices two permanents of
//! their choice.
// End of the generated card header.
// Provisional (unread 93a590ba4e53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::GreaterHarvester
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&sacrifice_chosen(you(), Filter::Any, 1)),
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&sacrifice_chosen(that_player(), Filter::Any, 2)),
        ])
        .card();
