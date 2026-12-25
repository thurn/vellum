// Generated from the card store by `just card header`: notes go below the end marker.
//! Riveteers Requisitioner {1}{R}
//! Creature — Lizard Rogue, 3/1
//!
//! When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Blitz {2}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread 0fefebf716c8, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RiveteersRequisitioner
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&TREASURE]);
