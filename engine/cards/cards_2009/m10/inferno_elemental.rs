// Generated from the card store by `just card header`: notes go below the end marker.
//! Inferno Elemental {4}{R}{R}
//! Creature — Elemental, 4/4
//!
//! Whenever this creature blocks or becomes blocked by a creature, this creature deals 3 damage to
//! that creature.
// End of the generated card header.
// Provisional (unread 66150b6c1588, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernoElemental
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::TriggeredOn),
        amount: Amount::Fixed(3),
    })])
    .card();
