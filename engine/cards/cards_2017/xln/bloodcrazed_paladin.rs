// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodcrazed Paladin {1}{B}
//! Creature — Vampire Knight, 1/1
//!
//! Flash
//! This creature enters with a +1/+1 counter on it for each creature that died this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodcrazedPaladin
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    ))])
    .card();
