// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Sandstorm {2}{R}
//! Sorcery
//!
//! Desert Sandstorm deals 1 damage to each creature.
// End of the generated card header.
// Provisional (unread 893fbed19a7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertSandstorm
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(1),
    })])
    .card();
