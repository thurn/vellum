// Generated from the card store by `just card header`: notes go below the end marker.
//! Cold Case Cracker {3}{U}
//! Creature — Spirit Detective, 3/3
//!
//! Flying
//! When this creature dies, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread d863487e90fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::ColdCaseCracker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
