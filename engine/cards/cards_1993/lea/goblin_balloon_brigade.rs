// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Balloon Brigade {R}
//! Creature — Goblin Warrior, 1/1
//!
//! {R}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 01a0e78e84cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
