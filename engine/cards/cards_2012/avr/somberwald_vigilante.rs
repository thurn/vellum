// Generated from the card store by `just card header`: notes go below the end marker.
//! Somberwald Vigilante {R}
//! Creature — Human Warrior, 1/1
//!
//! Whenever this creature becomes blocked by a creature, this creature deals 1 damage to that
//! creature.
// End of the generated card header.
// Provisional (unread a911e8ea7e04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SomberwaldVigilante
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::TriggeredOn),
        amount: Amount::Fixed(1),
    })])
    .card();
