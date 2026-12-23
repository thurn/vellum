// Generated from the card store by `just card header`: notes go below the end marker.
//! Looter il-Kor {1}{U}
//! Creature — Kor Rogue, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever this creature deals damage to an opponent, draw a card, then discard a card.
// End of the generated card header.
// Phase draft 88878ab2695c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LooterIlKor
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
