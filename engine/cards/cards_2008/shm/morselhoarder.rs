// Generated from the card store by `just card header`: notes go below the end marker.
//! Morselhoarder {4}{R/G}{R/G}
//! Creature — Elemental, 6/4
//!
//! This creature enters with two -1/-1 counters on it.
//! Remove a -1/-1 counter from this creature: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 5676d0b2e5cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Morselhoarder
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::MinusOne)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
