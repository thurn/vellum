// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath Weapon {2}{R}
//! Instant
//!
//! Breath Weapon deals 2 damage to each non-Dragon creature.
// End of the generated card header.
// Phase draft 0a21dc9c2730: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathWeapon
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Dragon)),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();
