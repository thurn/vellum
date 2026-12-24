// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Cannonade {2}{R}
//! Instant
//!
//! Fiery Cannonade deals 2 damage to each non-Pirate creature.
// End of the generated card header.
// Provisional (unread aedef62399ca, rulings, ui): `just set debt` says what is left to settle.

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
