// Generated from the card store by `just card header`: notes go below the end marker.
//! Glistener Seer {U}
//! Creature — Phyrexian Advisor, 0/3
//!
//! This creature enters with three oil counters on it.
//! {T}, Remove an oil counter from this creature: Scry 1. (Look at the top card of your library.
//! You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread c0510d4b06a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlistenerSeer
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Oil),
        ]))
        .effect(&scry(you(), 1)),
    ])
    .card();
