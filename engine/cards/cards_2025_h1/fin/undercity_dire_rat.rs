// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Dire Rat {1}{B}
//! Creature — Rat, 2/2
//!
//! Rat Tail — When this creature dies, create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::UndercityDireRat
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &TREASURE, 1))])
    .flavor_words(&[FlavorWord::new(0, "Rat Tail")])
    .card()
    .creating(&[&TREASURE]);
