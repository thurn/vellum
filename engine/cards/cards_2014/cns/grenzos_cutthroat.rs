// Generated from the card store by `just card header`: notes go below the end marker.
//! Grenzo's Cutthroat {1}{R}
//! Creature — Goblin Rogue, 1/1
//!
//! First strike
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrenzosCutthroat
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::DETHRONE])
    .card();
