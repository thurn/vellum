// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlit Lamenter {2}{W}
//! Creature — Treefolk Cleric, 2/5
//!
//! This creature enters with a -1/-1 counter on it.
//! {1}{W}, Remove a counter from this creature: Draw a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 3dd5e2738cd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonlitLamenter
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::remove_any()]))
            .as_a_sorcery()
            .effect(&draw(you(), 1)),
    ])
    .card();
