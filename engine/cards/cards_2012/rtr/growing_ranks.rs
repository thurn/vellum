// Generated from the card store by `just card header`: notes go below the end marker.
//! Growing Ranks {2}{G/W}{G/W}
//! Enchantment
//!
//! At the beginning of your upkeep, populate. (Create a token that's a copy of a creature token you
//! control.)
// End of the generated card header.
// Provisional (unread c5e6885e165f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrowingRanks
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&populate()),
    ])
    .card();
