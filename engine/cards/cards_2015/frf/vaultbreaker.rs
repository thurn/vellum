// Generated from the card store by `just card header`: notes go below the end marker.
//! Vaultbreaker {3}{R}
//! Creature — Orc Rogue, 4/2
//!
//! Whenever this creature attacks, you may discard a card. If you do, draw a card.
//! Dash {2}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft 23df3de490ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vaultbreaker
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{2}{R}"))])
    .card();
