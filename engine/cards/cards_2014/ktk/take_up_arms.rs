// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Up Arms {4}{W}
//! Instant
//!
//! Create three 1/1 white Warrior creature tokens.
// End of the generated card header.
// Provisional (unread ee0da02cfe12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Take Up Arms
static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::TakeUpArms
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &WARRIOR, 3))])
    .card()
    .creating(&[&WARRIOR]);
