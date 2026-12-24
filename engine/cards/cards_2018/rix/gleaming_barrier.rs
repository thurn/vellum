// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleaming Barrier {2}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 12f32894d1b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GleamingBarrier
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
