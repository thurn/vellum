// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptborn Horror {1}{B/R}{B/R}
//! Creature — Horror, 0/0
//!
//! Trample
//! This creature enters with X +1/+1 counters on it, where X is the total life lost by your
//! opponents this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptbornHorror
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
    ))])
    .card();
