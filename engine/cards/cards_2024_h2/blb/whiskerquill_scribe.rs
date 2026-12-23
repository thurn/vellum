// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiskerquill Scribe {1}{R}
//! Creature — Mouse Citizen, 2/2
//!
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiskerquillScribe
    .abilities(&[Ability::triggered(
        &Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You),
    )
    .first_time_each_turn()
    .valiant()
    .effect(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
