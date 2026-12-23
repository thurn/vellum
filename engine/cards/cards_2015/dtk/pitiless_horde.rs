// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitiless Horde {2}{B}
//! Creature — Orc Berserker, 5/3
//!
//! At the beginning of your upkeep, you lose 2 life.
//! Dash {2}{B}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft f1084a8c2e1e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitilessHorde
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 2)),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{2}{B}{B}"))])
    .card();
