// Generated from the card store by `just card header`: notes go below the end marker.
//! Canker Abomination {2}{B/G}{B/G}
//! Creature — Treefolk Horror, 6/6
//!
//! As this creature enters, choose an opponent. This creature enters with a -1/-1 counter on it for
//! each creature that player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::Chosen),
])));

pub static CARD: CardDef = Printed::CankerAbomination
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &THEIR_CREATURES,
        )),
    ])
    .card();
