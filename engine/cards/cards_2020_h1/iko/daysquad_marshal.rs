// Generated from the card store by `just card header`: notes go below the end marker.
//! Daysquad Marshal {3}{W}
//! Creature — Human Soldier, 3/3
//!
//! When this creature enters, create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Provisional (unread 2d2ee069097d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Daysquad Marshal
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::DaysquadMarshal
    .abilities(&[when_enters(&create_tokens(you(), &HUMAN_SOLDIER, 1))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
