// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Ghoul {1}{B}
//! Creature — Zombie, 2/2
//!
//! {1}, Sacrifice another creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 73486355d2da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungryGhoul
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
