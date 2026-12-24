// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolaghan Aspirant {1}{R}
//! Creature — Human Warrior, 2/1
//!
//! Whenever this creature becomes blocked by a creature, this creature deals 1 damage to that
//! creature.
// End of the generated card header.
// Phase draft b04788224b8c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KolaghanAspirant
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::TriggeredOn),
        amount: Amount::Fixed(1),
    })])
    .card();
