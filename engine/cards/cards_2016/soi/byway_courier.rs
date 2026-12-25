// Generated from the card store by `just card header`: notes go below the end marker.
//! Byway Courier {2}{G}
//! Creature — Human Scout, 3/2
//!
//! When this creature dies, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 2c2cc4577f1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::BywayCourier
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
