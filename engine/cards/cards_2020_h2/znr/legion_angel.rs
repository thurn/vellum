// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion Angel {2}{W}{W}
//! Creature — Angel Warrior, 4/3
//!
//! Flying
//! When this creature enters, you may reveal a card you own named Legion Angel from outside the
//! game and put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegionAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&wish(Filter::Named("Legion Angel")))])
    .card();
