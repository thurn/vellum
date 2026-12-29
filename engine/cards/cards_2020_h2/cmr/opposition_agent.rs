// Generated from the card store by `just card header`: notes go below the end marker.
//! Opposition Agent {2}{B}
//! Creature — Human Rogue, 3/2
//!
//! Flash
//! You control your opponents while they're searching their libraries.
//! While an opponent is searching their library, they exile each card they find. You may play those
//! cards for as long as they remain exiled, and you may spend mana as though it were mana of any
//! color to cast them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROL_SEARCH: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::ControlSearchAndExileFound,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::OppositionAgent
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::rule_change(&CONTROL_SEARCH)])
    .card();
