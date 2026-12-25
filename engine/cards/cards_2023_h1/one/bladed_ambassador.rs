// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladed Ambassador {1}{W}
//! Creature — Phyrexian Soldier, 3/1
//!
//! This creature enters with an oil counter on it.
//! {1}, Remove an oil counter from this creature: This creature gains indestructible until end of
//! turn.
// End of the generated card header.
// Provisional (unread f3bd8f657499, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladedAmbassador
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::remove(CounterKind::Oil)])).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
