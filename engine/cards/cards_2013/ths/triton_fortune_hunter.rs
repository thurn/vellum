// Generated from the card store by `just card header`: notes go below the end marker.
//! Triton Fortune Hunter {2}{U}
//! Creature — Merfolk Soldier, 2/2
//!
//! Heroic — Whenever you cast a spell that targets this creature, draw a card.
// End of the generated card header.
// Provisional (unread 2afc068fc7c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TritonFortuneHunter
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&draw(you(), 1)),
    ])
    .card();
