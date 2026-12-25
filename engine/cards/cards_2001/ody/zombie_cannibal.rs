// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Cannibal {B}
//! Creature — Zombie, 1/1
//!
//! Whenever this creature deals combat damage to a player, you may exile target card from that
//! player's graveyard.
// End of the generated card header.
// Provisional (unread 8d8aad75c274, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieCannibal
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any).that_player_controls())
            .effect(&may(you(), &exile(target()))),
    ])
    .card();
