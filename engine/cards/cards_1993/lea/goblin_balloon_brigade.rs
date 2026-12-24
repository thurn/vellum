// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Balloon Brigade {R}
//! Creature — Goblin Warrior, 1/1
//!
//! {R}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 01a0e78e84cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBalloonBrigade
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
