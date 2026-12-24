// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbling Slum {1}{R}{G}{G}
//! Creature — Elemental, 5/5
//!
//! At the beginning of your upkeep, this creature deals 1 damage to each player.
// End of the generated card header.
// Provisional (unread f271670a562c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RumblingSlum
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_player()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();
