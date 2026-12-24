// Generated from the card store by `just card header`: notes go below the end marker.
//! Effortless Master {2}{U}{R}
//! Creature — Orc Monk, 4/3
//!
//! Vigilance
//! Menace (This creature can't be blocked except by two or more creatures.)
//! This creature enters with two +1/+1 counters on it if you've cast two or more spells this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_SPELLS: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::EffortlessMaster
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&TWO_SPELLS)])
    .card();
