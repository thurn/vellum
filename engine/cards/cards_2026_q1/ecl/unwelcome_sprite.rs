// Generated from the card store by `just card header`: notes go below the end marker.
//! Unwelcome Sprite {1}{U}
//! Creature — Faerie Rogue, 2/1
//!
//! Flying
//! Whenever you cast a spell during an opponent's turn, surveil 2. (Look at the top two cards of
//! your library. You may put any number of them into your graveyard and the rest on top of your
//! library in any order.)
// End of the generated card header.
// Provisional (unread 92c13e290852, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnwelcomeSprite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .effect(&surveil(you(), 2)),
    ])
    .card();
