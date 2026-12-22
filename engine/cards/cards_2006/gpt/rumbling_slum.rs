// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbling Slum {1}{R}{G}{G}
//! Creature — Elemental, 5/5
//!
//! At the beginning of your upkeep, this creature deals 1 damage to each player.
// End of the generated card header.
// Phase draft f271670a562c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
