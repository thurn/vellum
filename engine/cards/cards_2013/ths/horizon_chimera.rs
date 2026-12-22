// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon Chimera {2}{G}{U}
//! Creature — Chimera, 3/2
//!
//! Flash
//! Flying, trample
//! Whenever you draw a card, you gain 1 life.
// End of the generated card header.
// Phase draft 158e7421304d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorizonChimera
    .keywords(
        Keywords::FLASH
            .union(Keywords::FLYING)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&gain_life(you(), 1))
    ])
    .card();
