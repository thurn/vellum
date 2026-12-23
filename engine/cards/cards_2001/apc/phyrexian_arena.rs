// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Arena {1}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, you draw a card and lose 1 life.
// End of the generated card header.
// Phase draft bfb7082daaf4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianArena
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card();
