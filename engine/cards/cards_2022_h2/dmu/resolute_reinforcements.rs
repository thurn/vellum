// Generated from the card store by `just card header`: notes go below the end marker.
//! Resolute Reinforcements {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, create a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (unread 1505e468a8d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Resolute Reinforcements
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::ResoluteReinforcements
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&create_tokens(you(), &SOLDIER, 1))])
    .card()
    .creating(&[&SOLDIER]);
