// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarland Thrinax {B}{R}{G}
//! Creature — Lizard, 2/2
//!
//! Sacrifice a creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread bc738ef7ddf0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarlandThrinax
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
