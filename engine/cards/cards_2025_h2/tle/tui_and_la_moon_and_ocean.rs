// Generated from the card store by `just card header`: notes go below the end marker.
//! Tui and La, Moon and Ocean {3}{U}
//! Legendary Creature — Fish Spirit, 3/3
//!
//! Whenever Tui and La become tapped, draw a card.
//! Whenever Tui and La become untapped, put a +1/+1 counter on them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuiAndLaMoonAndOcean
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::BECOMES_UNTAPPED).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
