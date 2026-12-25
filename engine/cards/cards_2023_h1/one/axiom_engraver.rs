// Generated from the card store by `just card header`: notes go below the end marker.
//! Axiom Engraver {1}{R}
//! Creature — Phyrexian Wizard, 1/3
//!
//! This creature enters with two oil counters on it.
//! {T}, Remove an oil counter from this creature, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread ba9153d7d34c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AxiomEngraver
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Oil),
            CostPart::discard(Filter::Any),
        ]))
        .effect(&draw(you(), 1)),
    ])
    .card();
