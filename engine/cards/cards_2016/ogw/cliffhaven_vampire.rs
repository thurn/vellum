// Generated from the card store by `just card header`: notes go below the end marker.
//! Cliffhaven Vampire {2}{W}{B}
//! Creature — Vampire Warrior Ally, 2/4
//!
//! Flying
//! Whenever you gain life, each opponent loses 1 life.
// End of the generated card header.
// Phase draft 83f385f7b084: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CliffhavenVampire
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&lose_life(each_opponent(), 1))],
    )
    .card();
