// Generated from the card store by `just card header`: notes go below the end marker.
//! Epicure of Blood {4}{B}
//! Creature — Vampire, 4/4
//!
//! Whenever you gain life, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread 0b3cece4e7fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpicureOfBlood
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&lose_life(each_opponent(), 1))],
    )
    .card();
