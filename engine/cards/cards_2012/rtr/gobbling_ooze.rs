// Generated from the card store by `just card header`: notes go below the end marker.
//! Gobbling Ooze {4}{G}
//! Creature — Ooze, 3/3
//!
//! {G}, Sacrifice another creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread bb44990d7a24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GobblingOoze
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
