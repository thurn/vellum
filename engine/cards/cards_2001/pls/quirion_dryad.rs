// Generated from the card store by `just card header`: notes go below the end marker.
//! Quirion Dryad {1}{G}
//! Creature — Dryad, 1/1
//!
//! Whenever you cast a spell that's white, blue, black, or red, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuirionDryad
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Colors(
            Colors::WHITE
                .union(Colors::BLUE)
                .union(Colors::BLACK)
                .union(Colors::RED),
        ),
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
