// Generated from the card store by `just card header`: notes go below the end marker.
//! Talruum Champion {4}{R}
//! Creature — Minotaur, 3/3
//!
//! First strike
//! Whenever this creature blocks or becomes blocked by a creature, that creature loses first strike
//! until end of turn.
// End of the generated card header.
// Provisional (unread b7d12a604843, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalruumChampion
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        Objects::TriggeredOn,
        &[Modification::LoseKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
