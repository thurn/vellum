// Generated from the card store by `just card header`: notes go below the end marker.
//! Cliffhaven Vampire {2}{W}{B}
//! Creature — Vampire Warrior Ally, 2/4
//!
//! Flying
//! Whenever you gain life, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread 83f385f7b084, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CliffhavenVampire
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&lose_life(each_opponent(), 1))],
    )
    .card();
