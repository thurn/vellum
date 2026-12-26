// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm's Wrath {2}{R}{R}
//! Sorcery
//!
//! Storm's Wrath deals 4 damage to each creature and each planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormsWrath
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        ))),
        amount: Amount::Fixed(4),
    })])
    .card();
