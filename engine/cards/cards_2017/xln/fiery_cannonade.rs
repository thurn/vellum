// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Cannonade {2}{R}
//! Instant
//!
//! Fiery Cannonade deals 2 damage to each non-Pirate creature.
// End of the generated card header.
// Phase draft aedef62399ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryCannonade
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Pirate)),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
