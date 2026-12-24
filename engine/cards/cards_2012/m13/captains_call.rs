// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain's Call {3}{W}
//! Sorcery
//!
//! Create three 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (unread 7a908494b723, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Captain's Call
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::CaptainsCall
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 3))])
    .card()
    .creating(&[&SOLDIER]);
