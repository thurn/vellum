// Generated from the card store by `just card header`: notes go below the end marker.
//! Apostle of Invasion {4}{W}{W}
//! Creature — Phyrexian Angel, 4/4
//!
//! Flying
//! Corrupted — As long as an opponent has three or more poison counters, this creature has double
//! strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::ApostleOfInvasion
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(CORRUPTED),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })
    .corrupted()])
    .card();
