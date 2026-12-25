// Generated from the card store by `just card header`: notes go below the end marker.
//! Jori En, Ruin Diver {1}{U}{R}
//! Legendary Creature — Merfolk Wizard, 2/3
//!
//! Whenever you cast your second spell each turn, draw a card.
// End of the generated card header.
// Provisional (unread 069168c698c9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoriEnRuinDiver
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&draw(you(), 1))])
    .card();
