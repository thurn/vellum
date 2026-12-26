// Generated from the card store by `just card header`: notes go below the end marker.
//! Hobgoblin Captain {1}{R}
//! Creature — Goblin Barbarian, 3/1
//!
//! Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6
//! or greater this combat, this creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HobgoblinCaptain
    .abilities(&[pack_tactics(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
