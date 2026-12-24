// Generated from the card store by `just card header`: notes go below the end marker.
//! Protector of Gondor {3}{W}
//! Creature — Human Soldier, 3/3
//!
//! When this creature enters, create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Provisional (unread 3e061626d8fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Protector of Gondor
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::ProtectorOfGondor
    .abilities(&[when_enters(&create_tokens(you(), &HUMAN_SOLDIER, 1))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
