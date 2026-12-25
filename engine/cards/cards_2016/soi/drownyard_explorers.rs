// Generated from the card store by `just card header`: notes go below the end marker.
//! Drownyard Explorers {3}{U}
//! Creature — Human Wizard, 2/4
//!
//! When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 924824ce3696, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::DrownyardExplorers
    .abilities(&[when_enters(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
