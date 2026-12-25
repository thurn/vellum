// Generated from the card store by `just card header`: notes go below the end marker.
//! Sengir Connoisseur {3}{B}{B}
//! Creature — Vampire, 3/3
//!
//! Flying
//! Whenever one or more other creatures die, put a +1/+1 counter on this creature. This ability
//! triggers only once each turn.
// End of the generated card header.
// Provisional (unread a28a97008446, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SengirConnoisseur
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .batched()
        },
    )
    .triggers_once_each_turn()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
