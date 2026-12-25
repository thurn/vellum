// Generated from the card store by `just card header`: notes go below the end marker.
//! Greedy Freebooter {B}
//! Creature — Human Pirate, 1/1
//!
//! When this creature dies, scry 1 and create a Treasure token. (To scry 1, look at the top card of
//! your library. You may put that card on the bottom. A Treasure token is an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GreedyFreebooter
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        scry(you(), 1),
        create_tokens(you(), &TREASURE, 1),
    ]))])
    .card()
    .creating(&[&TREASURE]);
